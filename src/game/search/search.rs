use std::cmp::max;

use crate::{
    dto::{
        move_flag::MoveFlag,
        moves::Move,
        piece::Piece,
        square::SquareValue,
        transposition_cache_entry::{AlphaBetaBound, TranspositionCacheEntry},
    },
    game::{evaluation::evaulate::Evaluate, position::Position},
    utils::consts::{INF_MATE_VALUE, MATE_VALUE, MAX_PLY, TRANSPOSITION_CACHE_SIZE},
};

#[derive(Debug)]
pub struct Search {
    pub transposition_table: Box<[TranspositionCacheEntry]>,
}

impl Default for Search {
    fn default() -> Self {
        Search {
            transposition_table: vec![TranspositionCacheEntry::default(); TRANSPOSITION_CACHE_SIZE]
                .into_boxed_slice(),
        }
    }
}

impl Search {
    fn get_table_index(hash: u64) -> usize {
        (hash as usize & (TRANSPOSITION_CACHE_SIZE - 1)) as usize
    }

    fn score_to_tt(&self, score: i32, ply: i32) -> i32 {
        if score > (MATE_VALUE - MAX_PLY) {
            return score + ply; // we're mating: remove the plies above this position
        }
        if score < -MATE_VALUE + MAX_PLY {
            return score - ply; // we're being mated
        }
        score // normal scores are unchanged
    }

    fn score_from_tt(&self, stored: i32, ply: i32) -> i32 {
        if stored > MATE_VALUE - MAX_PLY {
            return stored - ply; // add back this position's distance from the root
        }
        if stored < -MATE_VALUE + MAX_PLY {
            return stored + ply;
        }
        stored
    }

    fn get_mvv_lva_value(pos: &Position, m1: Move) -> i32 {
        if m1.get_flag().unwrap() == MoveFlag::EnPassantCapture {
            return 9;
        }
        let promotion_bonus = match m1.get_flag().unwrap() {
            MoveFlag::BishopPromotion | MoveFlag::BishopPromotionCapture => {
                Piece::BlackBishop.get_value() * 10
            }
            MoveFlag::KnightPromotion | MoveFlag::KnightPromotionCapture => {
                Piece::BlackKnight.get_value() * 10
            }
            MoveFlag::RookPromotion | MoveFlag::RookPromotionCapture => {
                Piece::BlackRook.get_value() * 10
            }
            MoveFlag::QueenPromotion | MoveFlag::QueenPromotionCapture => {
                Piece::BlackQueen.get_value() * 10
            }
            _ => 0,
        };
        pos.piece_at(SquareValue::new(m1.get_to_sq()).value)
            .get_value()
            * 10
            - pos
                .piece_at(SquareValue::new(m1.get_from_sq()).value)
                .get_value()
            + promotion_bonus
    }

    fn search_negamax(
        &mut self,
        pos: &mut Position,
        depth: usize,
        current_depth: usize,
        ply: i32,
        mut alpha: i32,
        beta: i32,
    ) -> (Option<Move>, i32) {
        if ply > 0 && (pos.halfmoves >= 100 || pos.is_threefold_repitition()) {
            return (None, 0);
        }

        if depth == current_depth {
            return (None, Self::quiesce(pos, alpha, beta, ply, 0));
        }

        let index = Search::get_table_index(pos.hash);
        let entry = self.transposition_table[index];

        if entry.depth >= (depth - current_depth) as u8
            && AlphaBetaBound::get_bound(self.score_from_tt(entry.score, ply), alpha, beta)
                == entry.bound
            && entry.key == pos.hash
            && ply > 0
        {
            return (entry.best_move, self.score_from_tt(entry.score, ply));
        }

        let mut moves = pos.get_legal_moves();
        moves.sort_by_cached_key(|m1| -Self::get_mvv_lva_value(pos, *m1));
        if moves.is_empty() {
            return if pos.in_check() {
                (None, -MATE_VALUE + ply)
            } else {
                (None, 0)
            };
        }

        if entry.key == pos.hash
            && let Some(current_best_move) = entry.best_move
        {
            let index = moves
                .as_mut_slice()
                .iter()
                .position(|f| *f == current_best_move);
            match index {
                None => {}
                Some(i) => moves.moves.swap(0, i),
            }
        }

        let mut best_move: Option<Move> = None;

        let original_alpha = alpha;

        for mv in moves {
            let undo_move = pos.make_move(mv);

            let new_eval = -self
                .search_negamax(pos, depth, current_depth + 1, ply + 1, -beta, -alpha)
                .1;
            if alpha < new_eval {
                alpha = new_eval;
                best_move = Some(mv);
            }

            pos.unmake_move(undo_move);

            if alpha >= beta {
                break;
            }
        }

        let bound = if alpha >= beta {
            AlphaBetaBound::Lower // beta cutoff: true score ≥ alpha
        } else if alpha <= original_alpha {
            AlphaBetaBound::Upper // no move beat alpha: true score ≤ alpha
        } else {
            AlphaBetaBound::Exact // a move landed inside the window: exact score
        };

        self.transposition_table[Search::get_table_index(pos.hash)] = TranspositionCacheEntry::new(
            pos.hash,
            best_move,
            self.score_to_tt(alpha, ply),
            (depth - current_depth) as u8,
            bound,
        );

        (best_move, alpha)
    }

    fn quiesce(pos: &mut Position, mut alpha: i32, beta: i32, ply: i32, qply: i32) -> i32 {
        let in_check = pos.in_check();

        let eval = Evaluate::evaluate_pos(pos);
        let mut best_score = eval;

        if in_check {
            best_score = -MATE_VALUE + ply;
        } else {
            if best_score >= beta {
                return best_score;
            }
            alpha = max(best_score, alpha);
        }

        let mut captures = if in_check {
            pos.get_legal_moves()
        } else {
            if qply == 0 {
                pos.get_legal_captures_and_checks()
            } else {
                pos.get_legal_captures()
            }
        };

        if !in_check {
            captures.sort_by_cached_key(|m1| -Self::get_mvv_lva_value(pos, *m1));
        }

        if captures.is_empty() && in_check {
            return -MATE_VALUE + ply;
        }
        for capture in captures {
            let undo_move = pos.make_move(capture);
            let score = -Self::quiesce(pos, -beta, -alpha, ply + 1, qply + 1);

            pos.unmake_move(undo_move);

            if score >= beta {
                return score;
            }
            best_score = max(best_score, score);
            alpha = max(alpha, score);
        }

        best_score
    }

    pub fn search(&mut self, pos: &mut Position, depth: usize) -> (Option<Move>, i32) {
        let mut result: (Option<Move>, i32) = (None, 0);
        for i in 1..depth + 1 {
            result = self.search_negamax(pos, i, 0, 0, -INF_MATE_VALUE, INF_MATE_VALUE);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

    fn search_fen(fen: &str, depth: usize) -> (Option<String>, i32) {
        let mut search = Search::default();
        let mut pos = Position::from_fen(fen).unwrap();

        let (mv, score) = search.search(&mut pos, depth);
        (mv.map(|m| m.to_uci().unwrap()), score)
    }

    /// Searches `plies` deep from a position one move below the root (ply 1), where
    /// the draw checks and the table cutoff apply. Uses a fresh table.
    fn below_root(pos: &mut Position, plies: usize) -> (Option<Move>, i32) {
        Search::default().search_negamax(pos, plies + 1, 1, 1, -INF_MATE_VALUE, INF_MATE_VALUE)
    }

    fn quiesce_fen(fen: &str) -> i32 {
        let mut pos = Position::from_fen(fen).unwrap();
        Search::quiesce(&mut pos, -INF_MATE_VALUE, INF_MATE_VALUE, 0, 0)
    }

    fn play(pos: &mut Position, moves: &[&str]) {
        for uci in moves {
            let mv = pos
                .get_legal_moves()
                .into_iter()
                .find(|m| m.to_uci().as_deref() == Some(*uci))
                .unwrap_or_else(|| panic!("{uci} is not legal"));
            pos.make_move(mv);
        }
    }

    // ---------- root: best move and score ----------

    #[test]
    fn finds_mate_in_one_for_white_at_every_depth() {
        for depth in 1..=3 {
            assert_eq!(
                search_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", depth),
                (Some("a1a8".to_string()), MATE_VALUE - 1),
                "depth {depth}"
            );
        }
    }

    #[test]
    fn finds_mate_in_one_for_black_at_every_depth() {
        for depth in 1..=3 {
            assert_eq!(
                search_fen("r5k1/8/8/8/8/8/5PPP/6K1 b - - 0 1", depth),
                (Some("a8a1".to_string()), MATE_VALUE - 1),
                "depth {depth}"
            );
        }
    }

    #[test]
    fn wins_a_hanging_queen() {
        let (mv, score) = search_fen("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", 2);
        assert_eq!(mv.as_deref(), Some("d2d5"));
        assert!(score > 300, "score {score}");
    }

    #[test]
    fn colour_mirrored_positions_score_the_same() {
        // same position with colours swapped: same move (mirrored) and same score
        let white = search_fen("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", 2);
        let black = search_fen("4k3/3r4/8/8/3Q4/8/8/4K3 b - - 0 1", 2);
        assert_eq!(white.0.as_deref(), Some("d2d5"));
        assert_eq!(black.0.as_deref(), Some("d7d4"));
        assert_eq!(white.1, black.1);
    }

    #[test]
    fn checkmated_at_root_returns_no_move_and_mate_score() {
        assert_eq!(
            search_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1", 3),
            (None, -MATE_VALUE)
        );
    }

    #[test]
    fn stalemate_at_root_returns_no_move_and_zero() {
        assert_eq!(search_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", 3), (None, 0));
    }

    #[test]
    fn best_move_is_always_legal_and_position_is_restored() {
        for (fen, depth) in [
            (START, 4),
            (KIWIPETE, 3),
            ("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", 3),
        ] {
            let mut search = Search::default();
            let mut pos = Position::from_fen(fen).unwrap();
            let fen_before = pos.to_fen();
            let hash_before = pos.hash;
            let history_before = pos.history.len();

            let (mv, _) = search.search(&mut pos, depth);

            assert_eq!(pos.to_fen(), fen_before, "{fen}: position changed");
            assert_eq!(pos.hash, hash_before, "{fen}: hash changed");
            assert_eq!(pos.history.len(), history_before, "{fen}: history changed");
            let mv = mv.expect("a position with legal moves must return a move");
            assert!(
                pos.get_legal_moves().iter().any(|m| *m == mv),
                "{fen}: illegal move"
            );
        }
    }

    #[test]
    fn start_position_is_roughly_equal() {
        let (_, score) = search_fen(START, 4);
        assert!(score.abs() < 100, "score {score}");
    }

    // ---------- draws inside the tree ----------

    #[test]
    fn repetition_below_the_root_is_a_draw() {
        // start position reached for the third time
        let mut pos = Position::default();
        play(
            &mut pos,
            &[
                "g1f3", "g8f6", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1", "f6g8",
            ],
        );
        assert!(pos.is_threefold_repitition());
        let (_, score) = below_root(&mut pos, 2);
        assert_eq!(score, 0);
    }

    #[test]
    fn fifty_move_rule_below_the_root_is_a_draw() {
        // white is a queen up, but the halfmove clock has reached 100
        let drawn = "4k3/8/8/8/8/8/8/Q3K3 w - - 100 80";
        let normal = "4k3/8/8/8/8/8/8/Q3K3 w - - 0 80";

        let mut pos = Position::from_fen(drawn).unwrap();
        let (_, score) = below_root(&mut pos, 2);
        assert_eq!(score, 0);

        let mut pos = Position::from_fen(normal).unwrap();
        let (_, score) = below_root(&mut pos, 2);
        assert!(score > 500, "score {score}");
    }

    #[test]
    fn root_still_returns_a_move_when_the_position_is_a_repetition() {
        // the draw check only applies below the root: the engine must still answer "go"
        let mut search = Search::default();
        let mut pos = Position::default();
        play(
            &mut pos,
            &[
                "g1f3", "g8f6", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1", "f6g8",
            ],
        );
        assert!(pos.is_threefold_repitition());
        let (mv, _) = search.search(&mut pos, 2);
        assert!(mv.is_some());
    }

    // ---------- quiescence ----------

    #[test]
    fn quiesce_with_nothing_to_capture_returns_static_eval() {
        for fen in ["4k3/8/8/8/8/8/8/4K3 w - - 0 1", START] {
            let pos = Position::from_fen(fen).unwrap();
            assert_eq!(quiesce_fen(fen), Evaluate::evaluate_pos(&pos), "{fen}");
        }
    }

    #[test]
    fn quiesce_does_not_take_a_defended_pawn_with_the_queen() {
        // Qxd5 exd5 loses the queen, so standing pat is best
        let fen = "4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert_eq!(quiesce_fen(fen), Evaluate::evaluate_pos(&pos));
    }

    #[test]
    fn quiesce_takes_a_free_piece() {
        let fen = "4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(quiesce_fen(fen) > Evaluate::evaluate_pos(&pos) + 800);
    }

    #[test]
    fn quiesce_handles_en_passant() {
        // exd6 e.p. wins a pawn
        let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(quiesce_fen(fen) > Evaluate::evaluate_pos(&pos));
    }

    #[test]
    fn quiesce_detects_checkmate() {
        assert_eq!(
            quiesce_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1"),
            -MATE_VALUE
        );
    }

    #[test]
    fn quiesce_in_check_does_not_stand_pat() {
        // black has five pawns about to promote, so the static eval says black is
        // winning, but black is checkmated: standing pat here would be wrong
        let fen = "R5k1/5ppp/8/8/8/8/ppppp3/6K1 b - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(pos.in_check());
        assert!(
            Evaluate::evaluate_pos(&pos) > 0,
            "static eval should favour black"
        );
        assert_eq!(quiesce_fen(fen), -MATE_VALUE);
    }

    #[test]
    fn quiesce_in_check_searches_the_evasions() {
        // knight on f6 checks the king and attacks the queen on e8. Black is a queen
        // for a knight up, but every king move loses the queen to Nxe8
        let fen = "4q1k1/8/5N2/8/8/8/8/7K b - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(pos.in_check());
        let stand_pat = Evaluate::evaluate_pos(&pos);
        let score = quiesce_fen(fen);
        assert!(
            score < stand_pat - 300,
            "stand pat {stand_pat}, quiesce {score}"
        );
    }

    #[test]
    fn quiet_checks_do_not_make_quiescence_endless() {
        // queen vs rook: endless checks were possible when checks were searched at every ply
        let (mv, score) = search_fen("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", 3);
        assert_eq!(mv.as_deref(), Some("d2d5"));
        assert!(score > 300);
    }

    // ---------- transposition table ----------

    /// Plain alpha-beta with no table: the search as it was before the table was added.
    /// The table must never change the result, only make it faster.
    fn reference(pos: &mut Position, depth: usize, ply: i32, mut alpha: i32, beta: i32) -> i32 {
        if ply > 0 && (pos.halfmoves >= 100 || pos.is_threefold_repitition()) {
            return 0;
        }
        if depth == 0 {
            return Search::quiesce(pos, alpha, beta, ply, 0);
        }
        let moves = pos.get_legal_moves();
        if moves.is_empty() {
            return if pos.in_check() { -MATE_VALUE + ply } else { 0 };
        }
        for mv in moves {
            let undo = pos.make_move(mv);
            let score = -reference(pos, depth - 1, ply + 1, -beta, -alpha);
            pos.unmake_move(undo);
            alpha = max(alpha, score);
            if alpha >= beta {
                break;
            }
        }
        alpha
    }

    fn reference_fen(fen: &str, depth: usize) -> i32 {
        let mut pos = Position::from_fen(fen).unwrap();
        reference(&mut pos, depth, 0, -INF_MATE_VALUE, INF_MATE_VALUE)
    }

    fn slot<'a>(search: &'a mut Search, pos: &Position) -> &'a mut TranspositionCacheEntry {
        &mut search.transposition_table[Search::get_table_index(pos.hash)]
    }

    #[test]
    fn table_size_is_a_power_of_two() {
        assert!(TRANSPOSITION_CACHE_SIZE.is_power_of_two());
        assert_eq!(
            Search::default().transposition_table.len(),
            TRANSPOSITION_CACHE_SIZE
        );
        assert!(Search::get_table_index(u64::MAX) < TRANSPOSITION_CACHE_SIZE);
    }

    #[test]
    fn table_gives_the_same_scores_as_plain_alpha_beta() {
        // also catches iterative deepening getting stuck: the start position scores 0 at
        // depth 2 and 35 at depth 3, so a search that stops deepening fails at depth 3
        for (fen, max_depth) in [
            (START, 3),
            (KIWIPETE, 2),
            (
                "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
                3,
            ),
            ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4),
            (
                "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
                2,
            ),
            (
                "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
                2,
            ),
        ] {
            for depth in 1..=max_depth {
                assert_eq!(
                    search_fen(fen, depth).1,
                    reference_fen(fen, depth),
                    "{fen} depth {depth}"
                );
            }
        }
    }

    #[test]
    fn reusing_the_table_across_searches_gives_the_same_result() {
        // one Search for several positions in a row, like a game: old entries must not
        // leak into the answers for new positions
        let mut search = Search::default();
        for fen in [
            START,
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1",
            START,
        ] {
            let mut pos = Position::from_fen(fen).unwrap();
            let (_, score) = search.search(&mut pos, 3);
            assert_eq!(score, reference_fen(fen, 3), "{fen}");
        }
    }

    #[test]
    fn root_result_is_stored_with_the_remaining_depth() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        let (mv, score) = search.search(&mut pos, 3);
        let entry = *slot(&mut search, &pos);
        assert_eq!(entry.key, pos.hash);
        assert_eq!(entry.depth, 3);
        assert_eq!(entry.best_move, mv);
        assert_eq!(entry.score, score);
        assert_eq!(entry.bound, AlphaBetaBound::Exact);
    }

    #[test]
    fn a_matching_entry_below_the_root_is_used() {
        // plant a deep, exact entry with an impossible score: the search must return it
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        *slot(&mut search, &pos) =
            TranspositionCacheEntry::new(pos.hash, None, 12345, 50, AlphaBetaBound::Exact);
        let (_, score) = search.search_negamax(&mut pos, 3, 1, 1, -INF_MATE_VALUE, INF_MATE_VALUE);
        assert_eq!(score, 12345);
    }

    #[test]
    fn an_entry_for_another_position_is_ignored() {
        // same slot, different key: must not be used
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        *slot(&mut search, &pos) =
            TranspositionCacheEntry::new(pos.hash ^ 1, None, 12345, 50, AlphaBetaBound::Exact);
        let (_, score) = search.search_negamax(&mut pos, 3, 1, 1, -INF_MATE_VALUE, INF_MATE_VALUE);
        assert_ne!(score, 12345);
        assert_eq!(score, below_root(&mut pos, 2).1);
    }

    #[test]
    fn a_shallower_entry_is_not_used_for_its_score() {
        // 2 plies are needed below this position, the entry only has 1
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        *slot(&mut search, &pos) =
            TranspositionCacheEntry::new(pos.hash, None, 12345, 1, AlphaBetaBound::Exact);
        let (_, score) = search.search_negamax(&mut pos, 3, 1, 1, -INF_MATE_VALUE, INF_MATE_VALUE);
        assert_ne!(score, 12345);
    }

    #[test]
    fn bounds_are_only_used_when_they_decide_the_window() {
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let real = below_root(&mut pos, 2).1;
        for (bound, score, used) in [
            (AlphaBetaBound::Lower, 5000, true), // true score >= 5000 >= beta: cutoff
            (AlphaBetaBound::Lower, -5000, false), // only says >= -5000: not enough
            (AlphaBetaBound::Upper, -5000, true), // true score <= -5000 <= alpha: cutoff
            (AlphaBetaBound::Upper, 5000, false), // only says <= 5000: not enough
        ] {
            let mut search = Search::default();
            *slot(&mut search, &pos) =
                TranspositionCacheEntry::new(pos.hash, None, score, 50, bound);
            let (_, got) = search.search_negamax(&mut pos, 3, 1, 1, -1000, 1000);
            if used {
                assert_eq!(got, score, "{bound:?} {score}");
            } else {
                assert_eq!(got, real.clamp(-1000, 1000), "{bound:?} {score}");
            }
        }
    }

    #[test]
    fn root_never_returns_a_stored_score() {
        // even a deep exact entry for the root position must not skip the search:
        // the root always has to produce a move
        let mut pos = Position::from_fen(START).unwrap();
        let mut search = Search::default();
        *slot(&mut search, &pos) =
            TranspositionCacheEntry::new(pos.hash, None, 12345, 50, AlphaBetaBound::Exact);
        let (mv, score) = search.search(&mut pos, 2);
        assert!(mv.is_some());
        assert_ne!(score, 12345);
    }

    #[test]
    fn a_stored_move_that_is_not_legal_here_is_ignored() {
        // right key, but the move is from a different position (a1a8 is not legal at
        // the start): it must not be played
        let mut other = Position::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
        let foreign = other
            .get_legal_moves()
            .into_iter()
            .find(|m| m.to_uci().as_deref() == Some("a1a8"))
            .unwrap();

        let mut pos = Position::from_fen(START).unwrap();
        let fen_before = pos.to_fen();
        let mut search = Search::default();
        *slot(&mut search, &pos) =
            TranspositionCacheEntry::new(pos.hash, Some(foreign), 0, 0, AlphaBetaBound::Exact);

        let (mv, score) = search.search_negamax(&mut pos, 3, 1, 1, -INF_MATE_VALUE, INF_MATE_VALUE);
        assert_eq!(pos.to_fen(), fen_before);
        assert_ne!(mv, Some(foreign));
        assert_eq!(score, below_root(&mut pos, 2).1);
    }

    #[test]
    fn stored_move_does_not_change_the_answer() {
        // searching the same position again with a filled table: same move and score
        let fen = "4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1";
        let mut pos = Position::from_fen(fen).unwrap();
        let mut search = Search::default();
        let first = search.search(&mut pos, 3);
        let second = search.search(&mut pos, 3);
        assert_eq!(first, second);
        assert_eq!(second.0.and_then(|m| m.to_uci()).as_deref(), Some("d2d5"));
        assert_eq!(second.1, reference_fen(fen, 3));
    }

    #[test]
    fn stored_bound_matches_how_the_search_ended() {
        let fen = KIWIPETE;
        let mut pos = Position::from_fen(fen).unwrap();
        let real = below_root(&mut pos, 2).1;

        // window entirely above the real score: no move reaches alpha (fail low)
        let mut search = Search::default();
        let (_, got) = search.search_negamax(&mut pos, 3, 1, 1, real + 100, real + 200);
        let entry = *slot(&mut search, &pos);
        assert_eq!(entry.bound, AlphaBetaBound::Upper);
        assert!(got <= real + 100 && entry.score <= real + 100);

        // window entirely below the real score: a move reaches beta (fail high)
        let mut search = Search::default();
        let (_, got) = search.search_negamax(&mut pos, 3, 1, 1, real - 200, real - 100);
        let entry = *slot(&mut search, &pos);
        assert_eq!(entry.bound, AlphaBetaBound::Lower);
        assert!(got >= real - 100 && entry.score >= real - 100);
        assert!(
            entry.best_move.is_some(),
            "the move that caused the cutoff is stored"
        );

        // full window: exact
        let mut search = Search::default();
        let (_, got) = search.search_negamax(&mut pos, 3, 1, 1, -INF_MATE_VALUE, INF_MATE_VALUE);
        let entry = *slot(&mut search, &pos);
        assert_eq!(entry.bound, AlphaBetaBound::Exact);
        assert_eq!((got, entry.score), (real, real));
    }

    // ---------- mate scores in the table ----------

    const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

    /// Searches `plies` deep from a position `ply` moves below the root.
    fn at_ply(search: &mut Search, pos: &mut Position, ply: i32, plies: usize) -> i32 {
        let ply_u = ply as usize;
        search
            .search_negamax(
                pos,
                ply_u + plies,
                ply_u,
                ply,
                -INF_MATE_VALUE,
                INF_MATE_VALUE,
            )
            .1
    }

    #[test]
    fn mate_is_stored_as_distance_from_the_position() {
        // found 3 plies below the root: the search returns MATE - 4 (mate 4 plies from
        // the root), but the table must hold MATE - 1 (mate 1 ply from this position)
        let mut pos = Position::from_fen(MATE_IN_ONE).unwrap();
        let mut search = Search::default();
        assert_eq!(at_ply(&mut search, &mut pos, 3, 1), MATE_VALUE - 4);
        assert_eq!(slot(&mut search, &pos).score, MATE_VALUE - 1);
    }

    #[test]
    fn mate_stored_at_one_ply_is_read_correctly_at_another() {
        // store the mate while the position is 3 plies deep, read it back 1 ply deep:
        // must equal what a fresh search 1 ply deep finds
        let mut pos = Position::from_fen(MATE_IN_ONE).unwrap();
        let fresh = at_ply(&mut Search::default(), &mut pos, 1, 1);
        assert_eq!(fresh, MATE_VALUE - 2);

        let mut search = Search::default();
        at_ply(&mut search, &mut pos, 3, 1);
        assert_eq!(at_ply(&mut search, &mut pos, 1, 1), fresh);

        // and the other way round: stored at ply 1, read at ply 3
        let mut search = Search::default();
        at_ply(&mut search, &mut pos, 1, 1);
        assert_eq!(at_ply(&mut search, &mut pos, 3, 1), MATE_VALUE - 4);
    }

    #[test]
    fn stored_mate_scores_are_shifted_by_the_ply_when_read() {
        // entries hold distance-to-mate from the position itself
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        for (stored, ply, expected) in [
            (MATE_VALUE - 1, 3, MATE_VALUE - 4), // we mate in 1 from here, 3 plies down
            (-MATE_VALUE + 2, 3, -MATE_VALUE + 5), // we get mated in 2 from here
            (150, 3, 150),                       // normal scores are not touched
        ] {
            let mut search = Search::default();
            *slot(&mut search, &pos) =
                TranspositionCacheEntry::new(pos.hash, None, stored, 50, AlphaBetaBound::Exact);
            assert_eq!(
                at_ply(&mut search, &mut pos, ply, 2),
                expected,
                "stored {stored}"
            );
        }
    }

    #[test]
    fn mate_bound_is_checked_after_converting_the_score() {
        // stored "mate in 1 from here" as a lower bound; at ply 3 it means MATE - 4.
        // with beta = MATE - 3 the converted score (MATE - 4) is below beta, so the
        // bound does not decide the window and the position must be searched
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        *slot(&mut search, &pos) =
            TranspositionCacheEntry::new(pos.hash, None, MATE_VALUE - 1, 50, AlphaBetaBound::Lower);
        let (_, got) = search.search_negamax(&mut pos, 5, 3, 3, MATE_VALUE - 10, MATE_VALUE - 3);
        // there is no real mate here, so the search fails low and returns alpha
        assert_eq!(got, MATE_VALUE - 10);
    }
}
