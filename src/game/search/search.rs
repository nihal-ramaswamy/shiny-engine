use std::{
    cmp::max,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Instant,
};

use crate::{
    dto::{
        go_params::SearchLimits,
        move_flag::MoveFlag::{self},
        move_list::MoveList,
        moves::Move,
        piece::Piece,
        search_params::{
            NullMovePruningState::{self},
            SearchParams,
        },
        square::Square,
        transposition_cache_entry::{AlphaBetaBound, TranspositionCacheEntryReadOnly},
        transposition_table::TranspositionTable,
    },
    game::{
        evaluation::{evaluate::Evaluator, linear::LinearNet, pesto::EvaluatePesto},
        position::Position,
        search::lmr::Lmr,
    },
    utils::consts::{
        ASPIRATION_DELTA, ASPIRATION_MIN_DEPTH, INF_MATE_VALUE, LMR_MIN_DEPTH, LMR_MIN_MOVES,
        MATE_VALUE, MAX_PLY, MODEL_PATH, NODES_CHECK_MASK, ONE_YEAR,
    },
};

#[derive(Debug)]
pub struct Search {
    pub transposition_table: Arc<TranspositionTable>,
    /// Two quiet moves per ply that recently caused a beta cutoff at that ply.
    /// Slot 0 is the most recent.
    pub killer_moves: [[Option<Move>; 2]; MAX_PLY as usize],
    pub nodes_limit: u64,   // Limit for nodes to be searched
    pub nodes_counted: u64, // Nodes evaluated in search
    pub hard_deadline: Instant,
    pub stopped: bool,
    pub can_stop: bool,
    pub quiet_move_history: [[[i32; 64]; 64]; 2],
    pub capture_history: [[[i32; 6]; 64]; 12], // [moved_piece][to_square][piece type]
    pub continuation_history: Box<[[[[i16; 64]; 12]; 64]]>, // Box<[[[[i16; 64]; 12]; 64]]>,
    pub root_index: usize,
    pub shared_nodes: Arc<AtomicU64>, // same Arc in every thread, owned by the pool
    nodes_reported: u64,              // how much of nodes_counted is already in shared_nodes
    pub evaluate: Evaluator,
    #[cfg(test)]
    pub selective: bool,
}

impl Default for Search {
    fn default() -> Self {
        let path = Path::new(MODEL_PATH);
        let eval = if path.exists() {
            Evaluator::Linear(LinearNet::load(path))
        } else {
            Evaluator::Pesto(EvaluatePesto::default())
        };
        Search {
            transposition_table: Arc::new(TranspositionTable::default()),
            killer_moves: [[None; 2]; MAX_PLY as usize],
            nodes_limit: u64::MAX,
            nodes_counted: 0,
            hard_deadline: Instant::now() + ONE_YEAR,
            stopped: false,
            can_stop: false,
            quiet_move_history: [[[0; 64]; 64]; 2],
            capture_history: [[[0; 6]; 64]; 12],
            continuation_history: vec![[[[0; 64]; 12]; 64]; 12].into_boxed_slice(),
            root_index: 0,
            nodes_reported: 0,
            shared_nodes: Arc::new(AtomicU64::new(0)),
            evaluate: eval,
            #[cfg(test)]
            selective: true,
        }
    }
}

impl Search {
    pub fn flush_nodes(&mut self) {
        self.shared_nodes
            .fetch_add(self.nodes_counted - self.nodes_reported, Ordering::Relaxed);
        self.nodes_reported = self.nodes_counted;
    }

    pub fn with_tt(tt: Arc<TranspositionTable>, shared_nodes: Arc<AtomicU64>) -> Self {
        let path = Path::new(MODEL_PATH);
        let eval = if path.exists() {
            Evaluator::Linear(LinearNet::load(path))
        } else {
            Evaluator::Pesto(EvaluatePesto::default())
        };

        Search {
            transposition_table: tt,
            killer_moves: [[None; 2]; MAX_PLY as usize],
            nodes_limit: u64::MAX,
            nodes_counted: 0,
            hard_deadline: Instant::now() + ONE_YEAR,
            stopped: false,
            can_stop: false,
            quiet_move_history: [[[0; 64]; 64]; 2],
            capture_history: [[[0; 6]; 64]; 12],
            continuation_history: vec![[[[0; 64]; 12]; 64]; 12].into_boxed_slice(),
            root_index: 0,
            nodes_reported: 0,
            shared_nodes, // the pool's counter, not a new one
            evaluate: eval,
            #[cfg(test)]
            selective: true,
        }
    }

    fn set_stopped(&mut self, stop: &Arc<AtomicBool>) {
        if self.nodes_counted & (NODES_CHECK_MASK) == 0 {
            self.flush_nodes();
        }

        if !self.can_stop {
            self.stopped = false;
            return;
        }
        if self.nodes_counted & (NODES_CHECK_MASK) == 0
            && (self.nodes_counted >= self.nodes_limit
                || (Instant::now() >= self.hard_deadline)
                || stop.load(std::sync::atomic::Ordering::Relaxed))
        {
            self.stopped = true;
        }
    }

    #[cfg(not(test))]
    pub(super) fn selective(&self) -> bool {
        true
    }

    #[cfg(test)]
    pub(super) fn selective(&self) -> bool {
        self.selective
    }

    pub(crate) fn search_negamax(
        &mut self,
        pos: &mut Position,
        params: SearchParams,
        stop: &Arc<AtomicBool>,
        move_stack: &mut Vec<Option<(Piece, Square)>>,
    ) -> (Option<Move>, i32) {
        let SearchParams {
            depth,
            current_depth,
            ply,
            mut alpha,
            beta,
            ..
        } = params;
        if ply > 0 {
            self.set_stopped(stop);
            if self.stopped {
                return (None, 0);
            }
        }

        if ply > 0
            && (pos.halfmoves >= 100 || pos.is_threefold_repetition_in_search(self.root_index))
        {
            return (None, 0);
        }

        if depth == current_depth {
            return (
                None,
                self.quiesce(
                    pos,
                    SearchParams {
                        qply: 0,
                        alpha,
                        beta,
                        null_pruning_allowed: NullMovePruningState::ALLOWED,
                        ..params
                    },
                    stop,
                ),
            );
        }

        let cont_hist_1 = if ply >= 1 {
            move_stack[ply as usize - 1]
        } else {
            None
        };
        let cont_hist_2 = if ply >= 2 {
            move_stack[ply as usize - 2]
        } else {
            None
        };

        self.nodes_counted += 1;
        let entry = self.transposition_table.tt_probe(pos.hash);

        if entry.depth() >= (depth - current_depth) as u8
            && AlphaBetaBound::get_bound(self.score_from_tt(entry.score(), ply), alpha, beta)
                == entry.bound()
            && entry.key() == pos.hash
            && ply > 0
        {
            return (entry.best_move(), self.score_from_tt(entry.score(), ply));
        }

        let res = if self.selective() && beta - alpha == 1 {
            self.reverse_futility_pruning(
                pos,
                params.depth,
                params.current_depth,
                params.beta,
                params.ply,
            )
        } else {
            (self.evaluate.evaluate(pos), None)
        };
        if let Some(beta) = res.1 {
            return (None, beta);
        }

        let eval = res.0;

        let res = if self.selective() {
            self.null_move_pruning(eval, pos, params, stop, move_stack)
        } else {
            None
        };
        if let Some(score) = res {
            return (None, score);
        }

        let mut moves = pos.get_legal_moves();
        let killers = self
            .killer_moves
            .get(ply as usize)
            .copied()
            .unwrap_or([None; 2]);
        moves.sort_by_cached_key(|m1| {
            -self.get_move_order_value(pos, *m1, killers, cont_hist_1, cont_hist_2)
        });
        if moves.is_empty() {
            return if pos.in_check() {
                (None, -MATE_VALUE + ply)
            } else {
                (None, 0)
            };
        }

        if entry.key() == pos.hash
            && let Some(current_best_move) = entry.best_move()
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

        let mut best_move: Move = Move::default();

        let original_alpha = alpha;

        let child = |child_depth: usize, alpha_child: i32, beta_child: i32| SearchParams {
            current_depth: child_depth,
            ply: ply + 1,
            alpha: alpha_child,
            beta: beta_child,
            null_pruning_allowed: NullMovePruningState::ALLOWED,
            ..params
        };

        let mut quiet_moves_history: MoveList = MoveList::default();
        let mut capture_history: MoveList = MoveList::default();

        let in_check = pos.in_check();
        for (i, mv) in moves.into_iter().enumerate() {
            let flag = mv.get_flag().unwrap();
            let is_quiet = !flag.is_capture() && !flag.is_promotion();
            let is_capture = flag.is_capture();
            let is_killer = killers.contains(&Some(mv));
            let h = self.quiet_score(pos, mv, cont_hist_1, cont_hist_2);

            if i > 0
                && self.selective()
                && self.futility_prune(
                    eval,
                    depth,
                    current_depth,
                    in_check,
                    is_killer,
                    is_quiet,
                    beta,
                    alpha,
                )
            {
                continue;
            }

            move_stack.push(Some((
                pos.piece_at(mv.get_from_sq().get_square().value),
                mv.get_to_sq(),
            )));
            let undo_move = pos.make_move(mv, false);
            let gives_check = pos.in_check();

            // Late Move Pruning
            if self.late_move_pruning(
                depth - current_depth,
                beta,
                alpha,
                in_check,
                gives_check,
                is_quiet,
                quiet_moves_history.len(),
            ) {
                pos.unmake_move(undo_move);
                move_stack.pop();
                continue;
            }

            let new_depth = if gives_check && self.selective() && ply < MAX_PLY / 2 {
                depth + 1
            } else {
                depth
            };

            if is_quiet {
                quiet_moves_history.push(mv);
            }
            if is_capture {
                capture_history.push(mv);
            }

            let new_eval = if i == 0 {
                -self
                    .search_negamax(
                        pos,
                        SearchParams {
                            current_depth: current_depth + 1,
                            ply: ply + 1,
                            alpha: -beta,
                            beta: -alpha,
                            depth: new_depth,
                            null_pruning_allowed: NullMovePruningState::ALLOWED,
                            ..params
                        },
                        stop,
                        move_stack,
                    )
                    .1
            } else {
                let reduce = self.selective()
                    && i >= LMR_MIN_MOVES
                    && depth - current_depth >= LMR_MIN_DEPTH
                    && is_quiet
                    && !is_killer
                    && !in_check
                    && !gives_check;
                let mut score = alpha + 1;
                // LMR Reduction
                if reduce {
                    score = -self
                        .search_negamax(
                            pos,
                            child(
                                current_depth + 1 + Lmr::lmr(h, depth - current_depth, i),
                                -alpha - 1,
                                -alpha,
                            ),
                            stop,
                            move_stack,
                        )
                        .1;
                }
                // PVS
                if score > alpha {
                    let mut new_search_params = child(current_depth + 1, -alpha - 1, -alpha);
                    new_search_params.depth = new_depth;
                    score = -self
                        .search_negamax(pos, new_search_params, stop, move_stack)
                        .1;
                }
                if score > alpha && score < beta {
                    let mut new_search_params = child(current_depth + 1, -beta, -alpha);
                    new_search_params.depth = new_depth;
                    score = -self
                        .search_negamax(pos, new_search_params, stop, move_stack)
                        .1;
                }
                score
            };
            pos.unmake_move(undo_move);
            move_stack.pop();

            self.set_stopped(stop);
            if self.stopped {
                return (None, 0);
            }
            if alpha < new_eval {
                alpha = new_eval;
                best_move = mv;
            }
            if alpha >= beta {
                self.store_quiet_move_history(
                    pos,
                    mv,
                    depth - current_depth,
                    &quiet_moves_history,
                    cont_hist_1,
                    cont_hist_2,
                );
                self.store_capture_move_history(pos, mv, depth - current_depth, &capture_history);
                self.store_killer(mv, ply);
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

        if params.null_pruning_allowed != NullMovePruningState::ONGOING {
            self.transposition_table
                .tt_store(&mut TranspositionCacheEntryReadOnly::new(
                    pos.hash,
                    best_move,
                    self.score_to_tt(alpha, ply),
                    (depth - current_depth) as u8,
                    bound,
                ));
        }

        let best_move = if best_move == Move::default() {
            None
        } else {
            Some(best_move)
        };
        (best_move, alpha)
    }

    fn quiesce(&mut self, pos: &mut Position, params: SearchParams, stop: &Arc<AtomicBool>) -> i32 {
        let SearchParams {
            ply,
            qply,
            mut alpha,
            beta,
            ..
        } = params;
        if qply > 0 {
            self.set_stopped(stop);
            if self.stopped {
                return 0;
            }
        }
        let entry = self.transposition_table.tt_probe(pos.hash);
        if AlphaBetaBound::get_bound(self.score_from_tt(entry.score(), ply), alpha, beta)
            == entry.bound()
            && entry.key() == pos.hash
            && ply > 0
        {
            return self.score_from_tt(entry.score(), ply);
        }

        self.nodes_counted += 1;
        let in_check = pos.in_check();
        let original_alpha = alpha;
        let eval = self.evaluate.evaluate(pos);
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

        captures.retain(|f| {
            let flag = f.get_flag().unwrap();
            !flag.is_promotion()
                || flag == MoveFlag::QueenPromotion
                || flag == MoveFlag::QueenPromotionCapture
        });

        if !in_check {
            captures.sort_by_cached_key(|m1| -Self::get_mvv_lva_value(pos, *m1));
        }

        if captures.is_empty() && in_check {
            return -MATE_VALUE + ply;
        }

        if !in_check {
            captures.retain(|f| Self::delta_pruning(f, eval, alpha, pos));
            captures.retain(|f| Self::static_evaluation_exchange(f, pos, 0));
        }

        let mut best_move: Move = Move::default();

        for capture in captures {
            let undo_move = pos.make_move(capture, false);
            let score = -self.quiesce(
                pos,
                SearchParams {
                    ply: ply + 1,
                    qply: qply + 1,
                    alpha: -beta,
                    beta: -alpha,
                    ..params
                },
                stop,
            );

            pos.unmake_move(undo_move);

            self.set_stopped(stop);
            if self.stopped {
                return 0;
            }

            if score >= beta {
                let entry = self.transposition_table.tt_probe(pos.hash);
                if entry.depth() == 0 || entry.key() != pos.hash {
                    self.transposition_table
                        .tt_store(&mut TranspositionCacheEntryReadOnly::new(
                            pos.hash,
                            capture,
                            self.score_to_tt(score, ply),
                            0,
                            AlphaBetaBound::Lower,
                        ));
                }
                return score;
            }
            best_score = max(best_score, score);
            if alpha < score {
                alpha = score;
                best_move = capture;
            }
        }
        let entry = self.transposition_table.tt_probe(pos.hash);
        if entry.depth() == 0 || entry.key() != pos.hash {
            let bound = if alpha >= beta {
                AlphaBetaBound::Lower // beta cutoff: true score ≥ alpha
            } else if alpha <= original_alpha {
                AlphaBetaBound::Upper // no move beat alpha: true score ≤ alpha
            } else {
                AlphaBetaBound::Exact // a move landed inside the window: exact score
            };

            self.transposition_table
                .tt_store(&mut TranspositionCacheEntryReadOnly::new(
                    pos.hash,
                    best_move,
                    self.score_to_tt(best_score, ply),
                    0,
                    bound,
                ));
        }

        best_score
    }

    pub fn reset(&mut self) {
        self.quiet_move_history
            .iter_mut()
            .flatten()
            .flatten()
            .for_each(|h| *h /= 2);
        self.killer_moves = [[None; 2]; MAX_PLY as usize];
        self.hard_deadline = Instant::now() + ONE_YEAR;
        self.stopped = false;
        self.can_stop = false;
        self.nodes_counted = 0;
        self.root_index = 0;
        self.nodes_reported = 0;
    }

    pub fn search(
        &mut self,
        pos: &mut Position,
        limits: &SearchLimits,
        stop: &Arc<AtomicBool>,
        print_info: bool,
    ) -> (Option<Move>, i32) {
        self.reset();

        self.root_index = pos.history.len() - 1;

        let mut result: (Option<Move>, i32) = (None, 0);
        self.nodes_limit = limits.nodes.unwrap_or(u64::MAX);
        if let Some(hard_deadline) = limits.hard_deadline {
            self.hard_deadline = hard_deadline;
        }

        let max_depth = limits
            .depth
            .unwrap_or(MAX_PLY as usize - 1)
            .clamp(1, MAX_PLY as usize - 1);

        for i in 1..=max_depth {
            if stop.load(std::sync::atomic::Ordering::Relaxed) && i != 1 {
                break;
            }

            // Aspirational window
            let use_full_window =
                i < ASPIRATION_MIN_DEPTH || result.1.abs() >= MATE_VALUE - MAX_PLY;

            let mut delta = ASPIRATION_DELTA;
            let mut alpha = result.1 - delta;
            let mut beta = result.1 + delta;

            let r = if use_full_window {
                self.search_negamax(
                    pos,
                    SearchParams {
                        depth: i,
                        current_depth: 0,
                        ply: 0,
                        alpha: -INF_MATE_VALUE,
                        beta: INF_MATE_VALUE,
                        ..Default::default()
                    },
                    stop,
                    &mut vec![],
                )
            } else {
                // Aspirational window

                loop {
                    let temp = self.search_negamax(
                        pos,
                        SearchParams {
                            depth: i,
                            current_depth: 0,
                            ply: 0,
                            alpha,
                            beta,
                            ..Default::default()
                        },
                        stop,
                        &mut vec![],
                    );

                    self.set_stopped(stop);
                    if self.stopped {
                        break temp;
                    }
                    if temp.1 <= alpha {
                        alpha = (alpha - delta).max(-INF_MATE_VALUE);
                    } else if temp.1 >= beta {
                        beta = (beta + delta).min(INF_MATE_VALUE);
                    } else {
                        break temp;
                    }
                    delta *= 2;
                }
            };

            self.set_stopped(stop);
            if self.stopped {
                break;
            }

            result = r;

            self.can_stop = true;

            if print_info {
                println!(
                    "{}",
                    self.get_info(i as u8, result.1, limits.start_time, pos)
                );
            }

            if self.nodes_counted >= self.nodes_limit || Instant::now() >= self.hard_deadline {
                break;
            }

            // Do not start a new depth if half the soft deadline has passed
            if let Some(soft_deadline) = limits.soft_deadline
                && Instant::now() >= limits.start_time + (soft_deadline - limits.start_time) / 2
            {
                break;
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use crate::{game::evaluation::evaluate::Evaluate, utils::consts::TRANSPOSITION_CACHE_SIZE};

    use super::*;

    /// Runs the iterative-deepening search to a fixed depth: no time limits, and a stop
    /// flag that nobody sets.
    fn search_to_depth(
        search: &mut Search,
        pos: &mut Position,
        depth: usize,
    ) -> (Option<Move>, i32) {
        let limits = SearchLimits {
            depth: Some(depth),
            nodes: None,
            soft_deadline: None,
            hard_deadline: None,
            start_time: Instant::now(),
        };
        search.search(pos, &limits, &Arc::new(AtomicBool::new(false)), false)
    }

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

    /// A search with RFP, null move, futility pruning, LMR and check extensions switched
    /// off, so its score must match plain alpha-beta exactly
    fn exact_search_fen(fen: &str, depth: usize) -> i32 {
        let mut search = Search {
            selective: false,
            ..Search::default()
        };
        let mut pos = Position::from_fen(fen).unwrap();
        search_to_depth(&mut search, &mut pos, depth).1
    }

    fn search_fen(fen: &str, depth: usize) -> (Option<String>, i32) {
        let mut search = Search::default();
        let mut pos = Position::from_fen(fen).unwrap();

        let (mv, score) = search_to_depth(&mut search, &mut pos, depth);
        (mv.map(|m| m.to_uci().unwrap()), score)
    }

    /// Searches `plies` deep from a position one move below the root (ply 1), where
    /// the draw checks and the table cutoff apply. Uses a fresh table.
    fn below_root(pos: &mut Position, plies: usize) -> (Option<Move>, i32) {
        Search::default().search_negamax(
            pos,
            SearchParams {
                depth: plies + 1,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        )
    }

    fn quiesce_fen(fen: &str) -> i32 {
        let mut pos = Position::from_fen(fen).unwrap();
        Search::default().quiesce(
            &mut pos,
            SearchParams {
                ply: 0,
                qply: 0,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
        )
    }

    fn play(pos: &mut Position, moves: &[&str]) {
        for uci in moves {
            let mv = pos
                .get_legal_moves()
                .into_iter()
                .find(|m| m.to_uci().as_deref() == Some(*uci))
                .unwrap_or_else(|| panic!("{uci} is not legal"));
            pos.make_move(mv, false);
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

            let (mv, _) = search_to_depth(&mut search, &mut pos, depth);

            assert_eq!(pos.to_fen(), fen_before, "{fen}: position changed");
            assert_eq!(pos.hash, hash_before, "{fen}: hash changed");
            assert_eq!(pos.history.len(), history_before, "{fen}: history changed");
            let mv = mv.expect("a position with legal moves must return a move");
            assert!(pos.get_legal_moves().contains(&mv), "{fen}: illegal move");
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
        assert!(pos.is_threefold_repetition_in_search(7));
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
        assert!(pos.is_threefold_repetition_in_search(7));
        let (mv, _) = search_to_depth(&mut search, &mut pos, 2);
        assert!(mv.is_some());
    }

    // ---------- quiescence ----------

    #[test]
    fn quiesce_with_nothing_to_capture_returns_static_eval() {
        for fen in ["4k3/8/8/8/8/8/8/4K3 w - - 0 1", START] {
            let pos = Position::from_fen(fen).unwrap();
            assert_eq!(
                quiesce_fen(fen),
                EvaluatePesto::default().evaluate(&pos),
                "{fen}"
            );
        }
    }

    #[test]
    fn quiesce_does_not_take_a_defended_pawn_with_the_queen() {
        // Qxd5 exd5 loses the queen, so standing pat is best
        let fen = "4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert_eq!(quiesce_fen(fen), EvaluatePesto::default().evaluate(&pos));
    }

    #[test]
    fn quiesce_takes_a_free_piece() {
        let fen = "4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(quiesce_fen(fen) > EvaluatePesto::default().evaluate(&pos) + 800);
    }

    #[test]
    fn quiesce_handles_en_passant() {
        // exd6 e.p. wins a pawn
        let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(quiesce_fen(fen) > EvaluatePesto::default().evaluate(&pos));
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
            EvaluatePesto::default().evaluate(&pos) > 0,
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
        let stand_pat = EvaluatePesto::default().evaluate(&pos);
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
    fn reference(
        search: &mut Search,
        pos: &mut Position,
        depth: usize,
        ply: i32,
        mut alpha: i32,
        beta: i32,
    ) -> i32 {
        if ply > 0
            && (pos.halfmoves >= 100 || pos.is_threefold_repetition_in_search(search.root_index))
        {
            return 0;
        }
        if depth == 0 {
            return search.quiesce(
                pos,
                SearchParams {
                    ply,
                    qply: 0,
                    alpha,
                    beta,
                    ..Default::default()
                },
                &Arc::new(AtomicBool::new(false)),
            );
        }
        let moves = pos.get_legal_moves();
        if moves.is_empty() {
            return if pos.in_check() { -MATE_VALUE + ply } else { 0 };
        }
        for mv in moves {
            let undo = pos.make_move(mv, false);
            let score = -reference(search, pos, depth - 1, ply + 1, -beta, -alpha);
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
        reference(
            &mut Search::default(),
            &mut pos,
            depth,
            0,
            -INF_MATE_VALUE,
            INF_MATE_VALUE,
        )
    }

    #[test]
    fn table_size_is_a_power_of_two() {
        assert!(TRANSPOSITION_CACHE_SIZE.is_power_of_two());
        assert_eq!(
            Search::default().transposition_table.table.len(),
            TRANSPOSITION_CACHE_SIZE
        );
    }

    #[test]
    fn table_gives_the_same_scores_as_plain_alpha_beta() {
        // with the selective parts switched off, PVS and the table must give exactly the
        // plain alpha-beta score. Also catches iterative deepening getting stuck: the start
        // position scores 0 at depth 2 and 35 at depth 3, so a search that stops deepening
        // fails at depth 3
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
                    exact_search_fen(fen, depth),
                    reference_fen(fen, depth),
                    "{fen} depth {depth}"
                );
            }
        }
    }

    #[test]
    fn reusing_the_table_across_searches_gives_the_same_result() {
        // one Search for several positions in a row, like a game: old entries must not
        // leak into the answers for new positions. Selective parts are off so the score
        // can be compared with plain alpha-beta
        let mut search = Search {
            selective: false,
            ..Search::default()
        };
        for fen in [
            START,
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1",
            START,
        ] {
            let mut pos = Position::from_fen(fen).unwrap();
            let (_, score) = search_to_depth(&mut search, &mut pos, 3);
            assert_eq!(score, reference_fen(fen, 3), "{fen}");
        }
    }

    #[test]
    fn root_result_is_stored_with_the_remaining_depth() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        let (mv, score) = search_to_depth(&mut search, &mut pos, 3);
        let entry = search.transposition_table.tt_probe(pos.hash);
        assert_eq!(entry.key(), pos.hash);
        assert_eq!(entry.depth(), 3);
        assert_eq!(entry.best_move(), mv);
        assert_eq!(entry.score(), score);
        assert_eq!(entry.bound(), AlphaBetaBound::Exact);
    }

    #[test]
    fn a_matching_entry_below_the_root_is_used() {
        // plant a deep, exact entry with an impossible score: the search must return it
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash,
                Move::default(),
                12345,
                50,
                AlphaBetaBound::Exact,
            ));
        let (_, score) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
        assert_eq!(score, 12345);
    }

    #[test]
    fn an_entry_for_another_position_is_ignored() {
        // same slot, different key: must not be used
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash ^ 1,
                Move::default(),
                12345,
                50,
                AlphaBetaBound::Exact,
            ));
        let (_, score) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
        assert_ne!(score, 12345);
        assert_eq!(score, below_root(&mut pos, 2).1);
    }

    #[test]
    fn a_shallower_entry_is_not_used_for_its_score() {
        // 2 plies are needed below this position, the entry only has 1
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let mut search = Search::default();
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash,
                Move::default(),
                12345,
                1,
                AlphaBetaBound::Exact,
            ));
        let (_, score) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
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
            search
                .transposition_table
                .tt_write(TranspositionCacheEntryReadOnly::new(
                    pos.hash,
                    Move::default(),
                    score,
                    50,
                    bound,
                ));
            let (_, got) = search.search_negamax(
                &mut pos,
                SearchParams {
                    depth: 3,
                    current_depth: 1,
                    ply: 1,
                    alpha: -1000,
                    beta: 1000,
                    ..Default::default()
                },
                &Arc::new(AtomicBool::new(false)),
                &mut vec![None; 1],
            );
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
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash,
                Move::default(),
                12345,
                50,
                AlphaBetaBound::Exact,
            ));
        let (mv, score) = search_to_depth(&mut search, &mut pos, 2);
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
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash,
                foreign,
                0,
                0,
                AlphaBetaBound::Exact,
            ));

        let (mv, score) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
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
        let first = search_to_depth(&mut search, &mut pos, 3);
        let second = search_to_depth(&mut search, &mut pos, 3);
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
        let (_, got) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: real + 100,
                beta: real + 200,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
        let entry = search.transposition_table.tt_probe(pos.hash);
        assert_eq!(entry.bound(), AlphaBetaBound::Upper);
        assert!(got <= real + 100 && entry.score() <= real + 100);

        // window entirely below the real score: a move reaches beta (fail high)
        let mut search = Search::default();
        let (_, got) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: real - 200,
                beta: real - 100,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
        let entry = search.transposition_table.tt_probe(pos.hash);
        assert_eq!(entry.bound(), AlphaBetaBound::Lower);
        assert!(got >= real - 100 && entry.score() >= real - 100);
        assert!(
            entry.best_move().is_some(),
            "the move that caused the cutoff is stored"
        );

        // full window: exact
        let mut search = Search::default();
        let (_, got) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 3,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
        let entry = search.transposition_table.tt_probe(pos.hash);
        assert_eq!(entry.bound(), AlphaBetaBound::Exact);
        assert_eq!((got, entry.score()), (real, real));
    }

    // ---------- mate scores in the table ----------

    const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

    /// Searches `plies` deep from a position `ply` moves below the root.
    fn at_ply(search: &mut Search, pos: &mut Position, ply: i32, plies: usize) -> i32 {
        let ply_u = ply as usize;
        search
            .search_negamax(
                pos,
                SearchParams {
                    depth: ply_u + plies,
                    current_depth: ply_u,
                    ply,
                    alpha: -INF_MATE_VALUE,
                    beta: INF_MATE_VALUE,
                    ..Default::default()
                },
                &Arc::new(AtomicBool::new(false)),
                &mut vec![None; ply_u],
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
        assert_eq!(
            search.transposition_table.tt_probe(pos.hash).score(),
            MATE_VALUE - 1
        );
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
            search
                .transposition_table
                .tt_write(TranspositionCacheEntryReadOnly::new(
                    pos.hash,
                    Move::default(),
                    stored,
                    50,
                    AlphaBetaBound::Exact,
                ));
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
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash,
                Move::default(),
                MATE_VALUE - 1,
                50,
                AlphaBetaBound::Lower,
            ));
        let (_, got) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 5,
                current_depth: 3,
                ply: 3,
                alpha: MATE_VALUE - 10,
                beta: MATE_VALUE - 3,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 3],
        );
        // there is no real mate here, so the search fails low and returns alpha
        assert_eq!(got, MATE_VALUE - 10);
    }

    // ---------- killer moves ----------

    fn find_move(fen: &str, uci: &str) -> Move {
        Position::from_fen(fen)
            .unwrap()
            .get_legal_moves()
            .into_iter()
            .find(|m| m.to_uci().as_deref() == Some(uci))
            .unwrap_or_else(|| panic!("{uci} is not legal in {fen}"))
    }

    #[test]
    fn killer_is_stored_in_slot_zero_and_shifts_the_old_one() {
        let a = find_move(START, "g1f3");
        let b = find_move(START, "e2e4");
        let mut search = Search::default();

        search.store_killer(a, 3);
        assert_eq!(search.killer_moves[3], [Some(a), None]);

        search.store_killer(b, 3);
        assert_eq!(search.killer_moves[3], [Some(b), Some(a)]);

        // storing the current first killer again does not push it into both slots
        search.store_killer(b, 3);
        assert_eq!(search.killer_moves[3], [Some(b), Some(a)]);

        // other plies are untouched
        assert_eq!(search.killer_moves[2], [None, None]);
    }

    #[test]
    fn captures_and_promotions_are_not_stored_as_killers() {
        let capture = find_move("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", "d2d5");
        let promotion = find_move("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", "a7a8q");
        let mut search = Search::default();
        search.store_killer(capture, 1);
        search.store_killer(promotion, 1);
        assert_eq!(search.killer_moves[1], [None, None]);
    }

    #[test]
    fn killers_order_after_captures_and_before_quiet_moves() {
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let quiet_1 = find_move(KIWIPETE, "a2a3");
        let quiet_2 = find_move(KIWIPETE, "g2g3");
        let other_quiet = find_move(KIWIPETE, "b2b3");
        let pawn_takes_pawn = find_move(KIWIPETE, "g2h3");
        let killers = [Some(quiet_1), Some(quiet_2)];

        let first = Search::default().get_move_order_value(&mut pos, quiet_1, killers, None, None);
        let second = Search::default().get_move_order_value(&mut pos, quiet_2, killers, None, None);
        let other =
            Search::default().get_move_order_value(&mut pos, other_quiet, killers, None, None);
        let capture =
            Search::default().get_move_order_value(&mut pos, pawn_takes_pawn, killers, None, None);

        assert!(capture > first, "capture {capture}, killer {first}");
        assert!(first > second);
        assert!(second > other, "killer {second}, quiet {other}");
    }

    #[test]
    fn search_stores_only_quiet_killers() {
        let mut search = Search::default();
        // the start position has plenty of quiet cutoffs (in Kiwipete at low depth,
        // almost every cutoff is a capture)
        let mut pos = Position::from_fen(START).unwrap();
        search_to_depth(&mut search, &mut pos, 4);
        let stored: Vec<Move> = search
            .killer_moves
            .iter()
            .flatten()
            .flatten()
            .copied()
            .collect();
        assert!(!stored.is_empty(), "a depth-4 search has quiet cutoffs");
        for mv in stored {
            let flag = mv.get_flag().unwrap();
            assert!(
                !flag.is_capture() && !flag.is_promotion(),
                "{:?}",
                mv.to_uci()
            );
        }
    }

    #[test]
    fn killers_are_cleared_at_the_start_of_a_search() {
        let mut search = Search::default();
        let leftover = find_move(START, "g1f3");
        search.killer_moves[100] = [Some(leftover), Some(leftover)];
        let mut pos = Position::from_fen(START).unwrap();
        search_to_depth(&mut search, &mut pos, 2);
        // a depth-2 search never reaches ply 100, so only clearing can empty it
        assert_eq!(search.killer_moves[100], [None, None]);
    }

    #[test]
    fn killers_from_another_position_do_not_change_the_result() {
        // killers are only an ordering hint: moves that are not legal here are never played
        let foreign = find_move("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", "a1a8");
        let mut pos = Position::from_fen(START).unwrap();
        let mut search = Search::default();
        search.killer_moves[1] = [Some(foreign), Some(foreign)];
        let (_, score) = search.search_negamax(
            &mut pos,
            SearchParams {
                depth: 4,
                current_depth: 1,
                ply: 1,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &Arc::new(AtomicBool::new(false)),
            &mut vec![None; 1],
        );
        assert_eq!(score, below_root(&mut pos, 3).1);
    }

    // ---------- limits and stopping ----------

    fn limits(depth: Option<usize>, nodes: Option<u64>, hard_ms: Option<u64>) -> SearchLimits {
        SearchLimits {
            depth,
            nodes,
            soft_deadline: None,
            hard_deadline: hard_ms.map(|ms| Instant::now() + std::time::Duration::from_millis(ms)),
            start_time: Instant::now(),
        }
    }

    fn no_stop() -> Arc<AtomicBool> {
        Arc::new(AtomicBool::new(false))
    }

    /// The answer of a plain depth-1 search: what every stopped search must fall back to
    /// at the very least.
    fn depth_one(fen: &str) -> (Option<Move>, i32) {
        let mut pos = Position::from_fen(fen).unwrap();
        search_to_depth(&mut Search::default(), &mut pos, 1)
    }

    #[test]
    fn hard_deadline_stops_the_search_in_time() {
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let start = Instant::now();
        let (mv, _) = Search::default().search(
            &mut pos,
            &limits(Some(6), None, Some(50)),
            &no_stop(),
            false,
        );
        let took = start.elapsed();
        assert!(mv.is_some());
        // generous: depth 1 always finishes first, and debug builds are slow
        assert!(took.as_millis() < 2000, "took {took:?}");
        assert_eq!(pos.to_fen(), Position::from_fen(KIWIPETE).unwrap().to_fen());
    }

    #[test]
    fn node_limit_stops_the_search() {
        // depth 6 takes seconds: only the node limit can end this quickly
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let start = Instant::now();
        let (mv, _) = Search::default().search(
            &mut pos,
            &limits(Some(6), Some(20_000), None),
            &no_stop(),
            false,
        );
        assert!(mv.is_some());
        assert!(
            start.elapsed().as_millis() < 2000,
            "took {:?}",
            start.elapsed()
        );
        assert_eq!(pos.to_fen(), Position::from_fen(KIWIPETE).unwrap().to_fen());
    }

    #[test]
    fn depth_one_always_finishes() {
        // a node limit of 1, and a stop flag set before the search starts: both must
        // still return the full depth-1 answer, never "no move"
        let expected = depth_one(KIWIPETE);
        assert!(expected.0.is_some());

        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let tiny =
            Search::default().search(&mut pos, &limits(Some(5), Some(1), None), &no_stop(), false);
        assert_eq!(tiny, expected);

        let stop = Arc::new(AtomicBool::new(true));
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let stopped =
            Search::default().search(&mut pos, &limits(Some(5), None, None), &stop, false);
        assert_eq!(stopped, expected);
    }

    #[test]
    fn stop_from_another_thread_ends_the_search() {
        let stop = no_stop();
        let setter = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(30));
            setter.store(true, std::sync::atomic::Ordering::Relaxed);
        });

        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let start = Instant::now();
        let (mv, _) =
            Search::default().search(&mut pos, &limits(Some(6), None, None), &stop, false);
        let took = start.elapsed();
        handle.join().unwrap();

        assert!(mv.is_some());
        // generous: depth 1 always finishes first, and debug builds are slow
        assert!(took.as_millis() < 2000, "took {took:?}");
        assert_eq!(pos.to_fen(), Position::from_fen(KIWIPETE).unwrap().to_fen());
    }

    #[test]
    fn a_stopped_search_restores_the_position() {
        // stopping deep inside the tree must unmake every move on the way back up
        for fen in [START, KIWIPETE] {
            let mut pos = Position::from_fen(fen).unwrap();
            let hash = pos.hash;
            let history = pos.history.len();
            Search::default().search(
                &mut pos,
                &limits(Some(6), Some(3000), None),
                &no_stop(),
                false,
            );
            assert_eq!(
                pos.to_fen(),
                Position::from_fen(fen).unwrap().to_fen(),
                "{fen}"
            );
            assert_eq!(pos.hash, hash);
            assert_eq!(pos.history.len(), history);
        }
    }

    #[test]
    fn a_stopped_depth_does_not_replace_the_last_finished_one() {
        // 2,500 nodes finish depth 1 of the start position but run out before depth 6:
        // the search stops either partway through a depth or right after one, and the
        // result must be a complete depth's answer
        let mut pos = Position::from_fen(START).unwrap();
        let mut search = Search::default();
        let (mv, score) = search.search(
            &mut pos,
            &limits(Some(6), Some(2_500), None),
            &no_stop(),
            false,
        );
        assert!(
            search.stopped || search.nodes_counted >= 2_500,
            "the node limit should have stopped this search"
        );
        let finished: Vec<i32> = (1..=6)
            .map(|d| {
                search_to_depth(
                    &mut Search::default(),
                    &mut Position::from_fen(START).unwrap(),
                    d,
                )
                .1
            })
            .collect();
        assert!(mv.is_some());
        assert!(
            finished.contains(&score),
            "score {score} is not from any finished depth {finished:?}"
        );
    }

    #[test]
    fn table_is_still_usable_after_a_stopped_search() {
        // after the stop, the table must hold only results from finished subtrees; a
        // second search with the same table must still give a legal move and restore
        // the position
        let mut search = Search::default();
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        search.search(
            &mut pos,
            &limits(Some(6), Some(5_000), None),
            &no_stop(),
            false,
        );
        let (mv, _) = search.search(&mut pos, &limits(Some(3), None, None), &no_stop(), false);
        let mv = mv.unwrap();
        assert!(pos.get_legal_moves().contains(&mv));
        assert_eq!(pos.to_fen(), Position::from_fen(KIWIPETE).unwrap().to_fen());
    }

    #[test]
    fn set_stopped_checks_nodes_time_and_the_flag() {
        let far = Instant::now() + std::time::Duration::from_secs(3600);
        let past = Instant::now() - std::time::Duration::from_millis(1);
        let flag_set = Arc::new(AtomicBool::new(true));

        for (label, nodes, limit, deadline, flag, expected) in [
            ("nothing reached", 0, u64::MAX, far, no_stop(), false),
            ("node limit reached", 0, 0, far, no_stop(), true),
            ("deadline passed", 0, u64::MAX, past, no_stop(), true),
            ("stop flag set", 0, u64::MAX, far, flag_set.clone(), true),
        ] {
            let mut search = Search {
                can_stop: true,
                nodes_limit: limit,
                hard_deadline: deadline,
                nodes_counted: nodes,
                ..Default::default()
            };
            search.set_stopped(&flag);
            assert_eq!(search.stopped, expected, "{label}");
        }
    }

    #[test]
    fn set_stopped_does_nothing_during_depth_one() {
        let mut search = Search {
            can_stop: false,
            nodes_limit: 0,
            nodes_counted: 0,
            ..Default::default()
        };
        search.set_stopped(&Arc::new(AtomicBool::new(true)));
        assert!(!search.stopped);
    }

    #[test]
    fn search_uses_the_hard_deadline_from_the_limits() {
        let deadline = Instant::now() + std::time::Duration::from_secs(3600);
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        let lim = SearchLimits {
            depth: Some(1),
            nodes: None,
            soft_deadline: None,
            hard_deadline: Some(deadline),
            start_time: Instant::now(),
        };
        search.search(&mut pos, &lim, &no_stop(), false);
        assert_eq!(search.hard_deadline, deadline);
    }

    // ---------- node counter ----------

    #[test]
    fn nodes_are_counted_across_all_depths() {
        // the counter covers the whole search, not just the last depth
        let nodes_at = |depth| {
            let mut search = Search::default();
            let mut pos = Position::from_fen(KIWIPETE).unwrap();
            search_to_depth(&mut search, &mut pos, depth);
            search.nodes_counted
        };
        let (one, two, three) = (nodes_at(1), nodes_at(2), nodes_at(3));
        assert!(one > 0);
        assert!(one < two && two < three, "{one} {two} {three}");
    }

    #[test]
    fn quiescence_nodes_are_counted() {
        // a depth-1 search of a tactical position visits far more positions than it has
        // root moves: almost all of them are quiescence nodes
        let mut search = Search::default();
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        let root_moves = pos.get_legal_moves().len() as u64;
        search_to_depth(&mut search, &mut pos, 1);
        assert!(
            search.nodes_counted > root_moves * 2,
            "{}",
            search.nodes_counted
        );
    }

    #[test]
    fn node_counter_starts_from_zero_for_every_search() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        search_to_depth(&mut search, &mut pos, 4);
        let first = search.nodes_counted;
        search_to_depth(&mut search, &mut pos, 1);
        assert!(
            search.nodes_counted < first,
            "{} >= {first}",
            search.nodes_counted
        );

        let mut fresh = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        search_to_depth(&mut fresh, &mut pos, 1);
        // the reused search can read entries left by the earlier search (including
        // quiescence entries), so it never needs more nodes than a fresh search
        assert!(
            search.nodes_counted <= fresh.nodes_counted,
            "{} > {}",
            search.nodes_counted,
            fresh.nodes_counted
        );
    }

    #[test]
    fn node_limit_applies_to_the_whole_search() {
        // the limit is checked every NODES_CHECK_MASK + 1 nodes, and depth 1 always
        // finishes, so the search may go a little past it, but never by a whole depth
        let mut depth_one = Search::default();
        search_to_depth(&mut depth_one, &mut Position::from_fen(START).unwrap(), 1);
        let limit = 20_000;
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        search.search(
            &mut pos,
            &limits(Some(20), Some(limit), None),
            &no_stop(),
            false,
        );
        let max_allowed = limit.max(depth_one.nodes_counted) + NODES_CHECK_MASK + 1;
        assert!(
            search.nodes_counted <= max_allowed,
            "{} > {max_allowed}",
            search.nodes_counted
        );
        assert!(
            search.nodes_counted >= limit,
            "{} < {limit}",
            search.nodes_counted
        );
    }

    #[test]
    fn total_is_the_sum_of_every_depth() {
        // a depth-2 search = depth 1 + depth 2 run on the same table and killers.
        // Rebuild that by hand and compare exactly
        let mut whole = Search::default();
        search_to_depth(&mut whole, &mut Position::from_fen(KIWIPETE).unwrap(), 2);

        let mut by_hand = Search::default();
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        search_to_depth(&mut by_hand, &mut pos, 1);
        let depth_one = by_hand.nodes_counted;
        by_hand.nodes_counted = 0;
        by_hand.search_negamax(
            &mut pos,
            SearchParams {
                depth: 2,
                current_depth: 0,
                ply: 0,
                alpha: -INF_MATE_VALUE,
                beta: INF_MATE_VALUE,
                ..Default::default()
            },
            &no_stop(),
            &mut Vec::new(),
        );
        let depth_two = by_hand.nodes_counted;

        assert_eq!(whole.nodes_counted, depth_one + depth_two);
    }

    #[test]
    fn each_position_is_counted_once() {
        // depth 1 from a position with a single legal move (Kxb2): the root, plus the one
        // position after that move, which goes straight to quiescence. With no
        // captures or checks available there, that is exactly 2 positions. With more
        // than one move, PVS re-searches would visit some positions twice
        let fen = "7k/8/8/8/8/8/1q6/K7 w - - 0 1";
        let mut pos = Position::from_fen(fen).unwrap();
        let moves = pos.get_legal_moves().len() as u64;
        assert_eq!(moves, 1);
        let mut search = Search::default();
        search_to_depth(&mut search, &mut pos, 1);
        // root + one node per root move (each a quiescence leaf with nothing to search)
        assert_eq!(search.nodes_counted, 1 + moves);
    }

    // ---------- info line ----------

    fn info_after_search(fen: &str, depth: usize) -> (String, Option<Move>) {
        let mut search = Search::default();
        let mut pos = Position::from_fen(fen).unwrap();
        let (mv, score) = search_to_depth(&mut search, &mut pos, depth);
        let line = search.get_info(depth as u8, score, Instant::now(), &mut pos);
        assert_eq!(
            pos.to_fen(),
            Position::from_fen(fen).unwrap().to_fen(),
            "PV walk changed the position"
        );
        (line, mv)
    }

    #[test]
    fn info_line_has_every_field_in_uci_order() {
        let (line, _) = info_after_search(START, 3);
        let words: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(words[0], "info");
        let positions: Vec<usize> = ["depth", "score", "nodes", "nps", "time", "pv"]
            .iter()
            .map(|key| {
                words
                    .iter()
                    .position(|w| w == key)
                    .unwrap_or_else(|| panic!("no {key} in {line}"))
            })
            .collect();
        assert!(positions.windows(2).all(|w| w[0] < w[1]), "{line}");
        assert!(line.starts_with("info depth 3 score cp "), "{line}");
    }

    #[test]
    fn info_line_reports_the_node_count() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        let (_, score) = search_to_depth(&mut search, &mut pos, 3);
        let line = search.get_info(3, score, Instant::now(), &mut pos);
        assert!(
            line.contains(&format!(" nodes {} ", search.nodes_counted)),
            "{line}"
        );
    }

    #[test]
    fn mate_scores_are_reported_in_moves() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        for (score, expected) in [
            (MATE_VALUE - 1, "score mate 1 "),   // we mate with our next move
            (MATE_VALUE - 3, "score mate 2 "),   // with our second move
            (-MATE_VALUE + 2, "score mate -1 "), // we are mated after their next move
            (-MATE_VALUE + 4, "score mate -2 "),
            (35, "score cp 35 "),
            (-120, "score cp -120 "),
        ] {
            let line = search.get_info(1, score, Instant::now(), &mut pos);
            assert!(line.contains(expected), "{score}: {line}");
        }
    }

    #[test]
    fn pv_starts_with_the_best_move() {
        for (fen, depth) in [
            ("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", 3),
            ("r5k1/8/8/8/8/8/5PPP/6K1 b - - 0 1", 2),
            (START, 4),
            (KIWIPETE, 3),
        ] {
            let (line, mv) = info_after_search(fen, depth);
            let best = mv.unwrap().to_uci().unwrap();
            let pv = line.split(" pv ").nth(1).unwrap_or("");
            assert_eq!(
                pv.split_whitespace().next(),
                Some(best.as_str()),
                "{fen}: {line}"
            );
        }
    }

    #[test]
    fn pv_moves_are_a_legal_sequence() {
        let (line, _) = info_after_search(KIWIPETE, 4);
        let pv: Vec<&str> = line
            .split(" pv ")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .collect();
        assert!(!pv.is_empty());
        let mut pos = Position::from_fen(KIWIPETE).unwrap();
        play(&mut pos, &pv); // panics if any move is not legal at its turn
    }

    #[test]
    fn mate_in_one_info_line() {
        let (line, _) = info_after_search("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", 2);
        assert!(line.contains("score mate 1 "), "{line}");
        assert!(line.ends_with("pv a1a8"), "{line}");
    }

    #[test]
    fn pv_ignores_a_stored_move_that_is_not_legal_here() {
        // right key, but the move belongs to another position: it must not be played
        let foreign = find_move("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", "a1a8");
        let mut search = Search::default();
        let mut pos = Position::from_fen(START).unwrap();
        search
            .transposition_table
            .tt_write(TranspositionCacheEntryReadOnly::new(
                pos.hash,
                foreign,
                0,
                5,
                AlphaBetaBound::Exact,
            ));
        let line = search.get_info(1, 0, Instant::now(), &mut pos);
        assert!(line.ends_with(" pv "), "{line}");
        assert_eq!(pos.to_fen(), Position::from_fen(START).unwrap().to_fen());
    }

    #[test]
    fn a_search_stopped_at_any_moment_returns_a_legal_move() {
        // The node limit is only checked every 4,096 nodes, so each multiple of 4,096
        // stops the search at a different point: inside a depth, inside an aspiration
        // re-search, or right after a depth. Whatever the point, the answer must be a
        // legal move and the position must be restored.
        let positions = [
            START,
            KIWIPETE,
            // middlegame from a real game, where aspiration re-searches happen
            "8/p1kr3p/2n5/2B2Q2/5P2/2P2K2/P1P3PP/3r4 w - - 5 36",
            // a mate is found: the window switches to full
            "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1",
            // only one legal move
            "8/8/8/8/8/2k5/8/K1q5 w - - 0 1",
        ];
        let step = NODES_CHECK_MASK + 1;
        for fen in positions {
            for k in [1, 2, 3, 5, 8, 13] {
                let mut pos = Position::from_fen(fen).unwrap();
                let (mv, _) = Search::default().search(
                    &mut pos,
                    &limits(None, Some(k * step), None),
                    &no_stop(),
                    false,
                );
                let mv = mv.unwrap_or_else(|| panic!("{fen}: no move with {} nodes", k * step));
                assert!(
                    pos.get_legal_moves().contains(&mv),
                    "{fen}: {} is not legal",
                    mv.to_uci().unwrap()
                );
                assert_eq!(pos.to_fen(), Position::from_fen(fen).unwrap().to_fen());
            }
        }
    }

    #[test]
    fn a_search_stopped_from_another_thread_at_any_moment_returns_a_legal_move() {
        for delay_ms in [0, 1, 2, 5, 10, 20, 40, 80] {
            let stop = no_stop();
            let setter = Arc::clone(&stop);
            let handle = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                setter.store(true, std::sync::atomic::Ordering::Relaxed);
            });
            let mut pos = Position::from_fen(KIWIPETE).unwrap();
            let (mv, _) =
                Search::default().search(&mut pos, &limits(None, None, None), &stop, false);
            handle.join().unwrap();
            let mv = mv.unwrap_or_else(|| panic!("no move after {delay_ms} ms"));
            assert!(pos.get_legal_moves().contains(&mv));
            assert_eq!(pos.to_fen(), Position::from_fen(KIWIPETE).unwrap().to_fen());
        }
    }
}
