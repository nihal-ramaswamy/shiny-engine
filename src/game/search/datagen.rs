use rand::seq::IndexedRandom;
use shakmaty::{CastlingMode, Chess, fen::Fen};
use shakmaty_syzygy::{Tablebase, Wdl};

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

use crate::{
    DatagenArgs,
    dto::{color::Color, datapoints::DataPoints, game_state::GameState, go_params::SearchLimits},
    game::{position::Position, search::search::Search},
    utils::consts::{MATE_VALUE, MAX_PLY},
};

const WHITE_WIN: f32 = 1.0;
const DRAW: f32 = 0.5;
const BLACK_WIN: f32 = 0.0;

impl Search {
    /// Exact result from White's point of view, or None if the tables can't answer.
    fn tablebase_result(pos: &Position, tables: &Tablebase<Chess>) -> Option<f32> {
        if pos.piece_count() > 5 {
            return None;
        }

        // Our Position -> FEN -> the crate's position type
        let fen: Fen = pos.to_fen().parse().ok()?;
        let chess: Chess = fen.into_position(CastlingMode::Standard).ok()?;

        // The tables answer for the side to move
        let stm_result = match tables.probe_wdl_after_zeroing(&chess).ok()? {
            Wdl::Win => 1.0,
            Wdl::Loss => 0.0,
            _ => DRAW, // draws, and wins the 50-move rule would spoil
        };

        // Our labels are from White's point of view
        Some(match pos.turn {
            Color::White => stm_result,
            Color::Black => 1.0 - stm_result,
        })
    }

    /// Plays one self-play game from `pos` and returns its quiet positions with
    /// White-relative scores, plus the result from White's point of view.
    /// Returns `None` if the game is discarded (bad opening, or `stop` was set).
    pub fn datagen(
        &mut self,
        pos: &mut Position,
        args: &DatagenArgs,
        stop: &Arc<AtomicBool>,
        eg_tables: Option<&Tablebase<Chess>>,
    ) -> Option<(Vec<DataPoints>, f32)> {
        let search_limits = SearchLimits {
            depth: Some(args.depth),
            nodes: Some(args.nodes),
            soft_deadline: None,
            hard_deadline: None,
            start_time: Instant::now(),
        };
        let adj = &args.adjudication;

        self.clear_for_new_game();
        let mut rng = rand::rng();

        for _ in 0..args.opening.random_plies {
            let mvs = pos.get_legal_moves();
            let mv = *mvs.as_slice().choose(&mut rng)?; // None: no legal moves
            pos.make_move(mv, false);
        }

        let mut datapoints: Vec<DataPoints> = vec![];
        let mut plies = 0;
        let mut white_win_plies = 0;
        let mut black_win_plies = 0;
        let mut draw_plies = 0;
        let mut adjudicated: Option<f32> = None;

        while pos.get_game_state() == GameState::ONGOING {
            if stop.load(Ordering::Relaxed) {
                return None;
            }

            if let Some(result) = eg_tables.and_then(|t| Self::tablebase_result(pos, t)) {
                adjudicated = Some(result);
                break;
            }

            let (best, stm_score) = self.search(pos, &search_limits, stop, false);
            let best = best?;
            let score = match pos.turn {
                Color::White => stm_score,
                Color::Black => -stm_score,
            };

            if plies == 0 && score.abs() > args.opening.opening_max_score {
                return None;
            }

            let flag = best.get_flag()?;
            let noisy = pos.in_check() || flag.is_capture() || flag.is_promotion();
            let is_mate = score.abs() >= MATE_VALUE - MAX_PLY;
            if !noisy && !is_mate {
                datapoints.push(DataPoints::new(pos.to_fen(), score));
            }

            pos.make_move(best, false);
            plies += 1;

            // Consecutive-ply counters; each resets the others
            if score >= adj.win_score {
                (white_win_plies, black_win_plies, draw_plies) = (white_win_plies + 1, 0, 0);
            } else if score <= -adj.win_score {
                (white_win_plies, black_win_plies, draw_plies) = (0, black_win_plies + 1, 0);
            } else if score.abs() <= adj.draw_score {
                (white_win_plies, black_win_plies, draw_plies) = (0, 0, draw_plies + 1);
            } else {
                (white_win_plies, black_win_plies, draw_plies) = (0, 0, 0);
            }

            adjudicated = if white_win_plies >= adj.win_plies {
                Some(WHITE_WIN)
            } else if black_win_plies >= adj.win_plies {
                Some(BLACK_WIN)
            } else if (plies >= adj.draw_after && draw_plies >= adj.draw_plies)
                || plies >= adj.max_plies
            {
                Some(DRAW)
            } else {
                None
            };
            if adjudicated.is_some() {
                break;
            }
        }

        // 6+ pieces and no progress: we can't tell a real draw from a missed win
        if pos.get_game_state() == GameState::FIFTYMOVERULE {
            return None;
        }

        // A real game end beats adjudication (e.g. the adjudicated move was mate)
        let result = match pos.get_game_state() {
            GameState::CHECKMATE => match pos.turn {
                Color::White => BLACK_WIN, // side to move is mated
                Color::Black => WHITE_WIN,
            },
            GameState::ONGOING => adjudicated.unwrap_or(DRAW),
            _ => DRAW,
        };

        Some((datapoints, result))
    }

    /// Clears everything one game could leak into the next: TT and all history
    /// tables (`reset()` only halves quiet history between moves).
    fn clear_for_new_game(&mut self) {
        self.transposition_table.clear();
        self.quiet_move_history = [[[0; 64]; 64]; 2];
        self.capture_history = [[[0; 6]; 64]; 12];
        self.continuation_history
            .iter_mut()
            .for_each(|table| *table = [[[0; 64]; 12]; 64]);
    }
}

#[cfg(test)]
mod tests {
    use std::{path::Path, sync::atomic::AtomicU64};

    use clap::Parser;

    use super::*;
    use crate::{Cli, Command, dto::transposition_table::TranspositionTable};

    const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    /// White is a queen up, Black to move
    const WHITE_UP_QUEEN: &str = "4k3/8/8/8/8/8/8/3QK3 b - - 0 1";
    /// Black is a queen up, White to move
    const BLACK_UP_QUEEN: &str = "3qk3/8/8/8/8/8/8/4K3 w - - 0 1";

    /// DatagenArgs exactly as the CLI would build them, defaults included.
    /// Random plies are off unless a test asks, so games are deterministic.
    fn args(extra: &[&str]) -> DatagenArgs {
        let mut argv = vec!["shiny_engine", "datagen", "--out", "unused"];
        // clap rejects a repeated flag, so these apply only when the test doesn't set them
        for (flag, value) in [("--random-plies", "0"), ("--nodes", "300")] {
            if !extra.contains(&flag) {
                argv.extend([flag, value]);
            }
        }
        argv.extend(extra);
        match Cli::try_parse_from(argv).expect("valid args").command {
            Some(Command::Datagen(args)) => args,
            _ => unreachable!(),
        }
    }

    fn search() -> Search {
        Search::with_tt(
            Arc::new(TranspositionTable::with_size_mb(1)),
            Arc::new(AtomicU64::new(0)),
        )
    }

    fn no_stop() -> Arc<AtomicBool> {
        Arc::new(AtomicBool::new(false))
    }

    fn play(fen: &str, extra: &[&str]) -> Option<(Vec<DataPoints>, f32)> {
        let mut pos = Position::from_fen(fen).expect("valid fen");
        search().datagen(&mut pos, &args(extra), &no_stop(), None)
    }

    // ---------- results ----------

    #[test]
    fn side_to_move_that_is_already_mated_loses() {
        let white_mated = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
        let black_mated = "rnbqkbnr/ppppp2p/5p2/6pQ/4P3/8/PPPP1PPP/RNB1KBNR b KQkq - 1 3";

        let (points, result) = play(white_mated, &[]).expect("not discarded");
        assert!(points.is_empty());
        assert_eq!(result, BLACK_WIN);

        let (points, result) = play(black_mated, &[]).expect("not discarded");
        assert!(points.is_empty());
        assert_eq!(result, WHITE_WIN);
    }

    #[test]
    fn stalemate_is_a_draw() {
        let (points, result) = play("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", &[]).expect("not discarded");
        assert!(points.is_empty());
        assert_eq!(result, DRAW);
    }

    #[test]
    fn mate_is_played_out_but_mate_scores_are_not_recorded() {
        // Ra8# is found at depth 1; the mate score must not end up in the data
        let (points, result) = play(
            "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1",
            &["--opening-max-score", "2000000000"],
        )
        .expect("not discarded");
        assert!(points.is_empty(), "mate score was recorded");
        assert_eq!(result, WHITE_WIN);
    }

    // ---------- scores ----------

    #[test]
    fn scores_are_from_whites_point_of_view() {
        let adjudicate = ["--opening-max-score", "5000", "--win-score", "500"];

        for (fen, sign, expected_result) in [
            (WHITE_UP_QUEEN, 1, WHITE_WIN),
            (BLACK_UP_QUEEN, -1, BLACK_WIN),
        ] {
            let (points, result) = play(fen, &adjudicate).expect("not discarded");
            assert!(!points.is_empty(), "{fen}: no positions recorded");
            // Both sides get to move, so a missing flip would show up as a wrong sign
            assert!(points.iter().any(|p| p.fen.contains(" w ")), "{fen}");
            assert!(points.iter().any(|p| p.fen.contains(" b ")), "{fen}");
            for p in &points {
                assert!(p.score * sign > 0, "{fen}: {} scored {}", p.fen, p.score);
            }
            assert_eq!(result, expected_result, "{fen}");
        }
    }

    // ---------- discarding ----------

    #[test]
    fn lopsided_opening_is_discarded() {
        assert!(play(WHITE_UP_QUEEN, &["--opening-max-score", "100"]).is_none());
    }

    #[test]
    fn stop_flag_discards_the_game() {
        let mut pos = Position::default();
        let stop = Arc::new(AtomicBool::new(true));
        assert!(
            search()
                .datagen(&mut pos, &args(&[]), &stop, None)
                .is_none()
        );
    }

    #[test]
    fn fifty_move_games_are_discarded() {
        assert!(play("8/8/8/4k3/8/8/4P3/4K3 w - - 100 80", &[]).is_none());
    }

    // ---------- tablebases ----------

    #[test]
    fn tablebase_results_are_from_whites_point_of_view() {
        // The tables aren't in git, so CI and fresh clones don't have them
        let dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/syzygy"));
        if !dir.exists() {
            eprintln!("skipped: no syzygy folder");
            return;
        }
        let mut tables = Tablebase::new();
        tables.add_directory(dir).expect("readable syzygy folder");

        for (fen, expected) in [
            // A queen up, with either side to move
            ("4k3/8/8/8/8/8/8/3QK3 w - - 0 1", Some(WHITE_WIN)),
            ("4k3/8/8/8/8/8/8/3QK3 b - - 0 1", Some(WHITE_WIN)),
            ("3qk3/8/8/8/8/8/8/4K3 w - - 0 1", Some(BLACK_WIN)),
            ("3qk3/8/8/8/8/8/8/4K3 b - - 0 1", Some(BLACK_WIN)),
            // Wrong-coloured bishop: a piece and a pawn up, but drawn
            ("k7/P4K2/8/8/3B4/8/8/8 b - - 0 1", Some(DRAW)),
            // Too many pieces for the tables
            (STARTPOS, None),
        ] {
            let pos = Position::from_fen(fen).expect("valid fen");
            assert_eq!(Search::tablebase_result(&pos, &tables), expected, "{fen}");
        }
    }

    // ---------- adjudication ----------

    #[test]
    fn max_plies_ends_the_game_as_a_draw() {
        let (points, result) = play(STARTPOS, &["--max-plies", "3"]).expect("not discarded");
        assert!(points.len() <= 3);
        assert_eq!(result, DRAW);
    }

    #[test]
    fn win_adjudication_ends_the_game_early() {
        // K+Q vs K is a long mate at 300 nodes; adjudication should call it within a few plies
        let (points, result) = play(
            WHITE_UP_QUEEN,
            &[
                "--opening-max-score",
                "5000",
                "--win-score",
                "500",
                "--win-plies",
                "2",
            ],
        )
        .expect("not discarded");
        assert!(
            points.len() <= 2,
            "game ran on for {} records",
            points.len()
        );
        assert_eq!(result, WHITE_WIN);
    }

    #[test]
    fn draw_adjudication_waits_for_draw_after() {
        // Every score counts towards a draw, so the game ends as soon as draw-after allows
        let draw_at = |after: &str| {
            let extra = [
                "--draw-score",
                "100000",
                "--draw-plies",
                "1",
                "--draw-after",
                after,
            ];
            play(STARTPOS, &extra).expect("not discarded")
        };

        let (early, result) = draw_at("0");
        assert!(early.len() <= 1, "ended after {} records", early.len());
        assert_eq!(result, DRAW);

        let (late, result) = draw_at("20");
        assert!(late.len() > early.len(), "draw-after was ignored");
        assert!(late.len() <= 20);
        assert_eq!(result, DRAW);
    }

    // ---------- recorded positions ----------

    #[test]
    fn records_are_quiet_parse_and_come_after_the_random_plies() {
        let args = args(&["--random-plies", "8", "--max-plies", "40"]);
        let mut search = search();

        // Random openings can be discarded; try until one is kept
        let (points, _) = (0..20)
            .find_map(|_| search.datagen(&mut Position::default(), &args, &no_stop(), None))
            .expect("every opening was discarded");

        assert!(!points.is_empty());
        for p in &points {
            let pos = Position::from_fen(&p.fen).expect("recorded fen must parse");
            assert!(!pos.in_check(), "{} is in check", p.fen);
            assert!(
                p.score.abs() < MATE_VALUE - MAX_PLY,
                "{} has a mate score",
                p.fen
            );
            // 8 random plies from the start position: White to move on move 5 at the earliest
            assert!(pos.fullmoves >= 5, "{} is inside the random opening", p.fen);
        }
    }

    #[test]
    fn games_with_the_same_start_are_identical() {
        // Nothing may leak from one game into the next (TT, history tables)
        let args = args(&["--max-plies", "20"]);
        let mut search = search();
        let mut first = || {
            let (points, result) = search
                .datagen(&mut Position::default(), &args, &no_stop(), None)
                .expect("not discarded");
            (
                points
                    .into_iter()
                    .map(|p| (p.fen, p.score))
                    .collect::<Vec<_>>(),
                result,
            )
        };
        assert_eq!(first(), first());
    }

    #[test]
    fn clear_for_new_game_zeroes_every_history_table() {
        let mut search = search();
        search.quiet_move_history[1][2][3] = 7;
        search.capture_history[4][5][1] = 7;
        search.continuation_history[6][7][8][9] = 7;

        search.clear_for_new_game();

        assert!(
            search
                .quiet_move_history
                .iter()
                .flatten()
                .flatten()
                .all(|&h| h == 0)
        );
        assert!(
            search
                .capture_history
                .iter()
                .flatten()
                .flatten()
                .all(|&h| h == 0)
        );
        assert!(
            search
                .continuation_history
                .iter()
                .flatten()
                .flatten()
                .flatten()
                .all(|&h| h == 0)
        );
    }
}
