use std::{
    cmp,
    sync::{Arc, atomic::AtomicBool},
};

use crate::{
    dto::{
        board::Board,
        color::Color,
        move_flag::MoveFlag,
        moves::Move,
        piece::Piece,
        search_params::{NullMovePruningState, SearchParams},
        square::{Square, SquareValue},
        transposition_cache_entry::{AlphaBetaBound, TranspositionCacheEntryReadOnly},
    },
    game::{position::Position, search::search::Search},
    utils::consts::{
        self, FUTILITY_MARGIN, FUTILITY_MAX_DEPTH, LMP_BASE, LMP_DEPTH, MATE_VALUE, MAX_PLY,
        NULL_MOVE_PRUNING_DEPTH, RFP_MARGIN, RFP_MAX_DEPTH,
    },
};

impl Search {
    fn exclude_moves(mv: Move, piece_at_to_sq: Piece) -> bool {
        let mv_flag = mv.get_flag().unwrap();
        if mv_flag == MoveFlag::EnPassantCapture || mv_flag.is_promotion() {
            return true;
        }
        if piece_at_to_sq == Piece::Empty {
            return true;
        }
        false
    }
    pub(super) fn delta_pruning(mv: Move, eval: i32, alpha: i32, pos: &Position) -> bool {
        let to_sq_piece = pos.piece_at(SquareValue::new(mv.get_to_sq()).value);
        if Self::exclude_moves(mv, to_sq_piece) {
            return true;
        }
        let victim_value = to_sq_piece.get_value() * 100;
        eval + victim_value + consts::MARGIN > alpha
    }

    fn pieces_in_value_order(turn: Color) -> [Piece; 6] {
        let mut pieces = Piece::get_pieces_for_color(turn);
        pieces.sort();
        pieces
    }

    fn see_value(p: Piece) -> i32 {
        match p {
            Piece::WhitePawn | Piece::BlackPawn => 100,
            Piece::WhiteKnight | Piece::BlackKnight | Piece::WhiteBishop | Piece::BlackBishop => {
                300
            }
            Piece::WhiteRook | Piece::BlackRook => 500,
            Piece::WhiteQueen | Piece::BlackQueen => 900,
            Piece::WhiteKing | Piece::BlackKing => 20_000,
            Piece::Empty => 0,
        }
    }

    pub(super) fn static_evaluation_exchange(mv: Move, pos: &mut Position, threshold: i32) -> bool {
        let to_sq = SquareValue::new(mv.get_to_sq());
        let from_sq = SquareValue::new(mv.get_from_sq());

        let piece_from = pos.piece_at(from_sq.value);
        let piece_to = pos.piece_at(to_sq.value);

        let flag = mv.get_flag().unwrap();
        if flag == MoveFlag::EnPassantCapture || flag.is_promotion() {
            return true;
        }

        let gain = Self::see_value(piece_to) - Self::see_value(piece_from);

        if gain >= threshold {
            return true;
        }

        let mut gain = vec![Self::see_value(piece_to)];
        let mut on_square = Self::see_value(piece_from);
        let mut side = !pos.turn;
        let mut occupancy = Board {
            board: pos.get_occupancy(Color::White).board | pos.get_occupancy(Color::Black).board,
        };
        occupancy.board &= !(1u64 << from_sq.value);

        loop {
            let attackers = pos.get_all_attackers_or_defenders_current_pos(to_sq, side, occupancy);
            if attackers.board == 0 {
                break;
            }

            let mut next = None;

            for p in Self::pieces_in_value_order(side) {
                let bb = attackers.board & pos.get_board_for_piece(p).board;
                if bb != 0 {
                    next = Some((p, bb.isolate_lowest_one()));
                    break;
                }
            }
            let (p, bit) = next.unwrap();
            occupancy.board &= !bit;
            side = !side;
            gain.push(on_square - gain.last().unwrap());
            on_square = Self::see_value(p);
        }
        for i in (1..gain.len()).rev() {
            gain[i - 1] = -cmp::max(-gain[i - 1], gain[i]);
        }

        gain[0] >= threshold
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn futility_prune(
        &self,
        eval: i32,
        depth: usize,
        current_depth: usize,
        in_check: bool,
        is_killer: bool,
        is_quiet: bool,
        beta: i32,
        alpha: i32,
    ) -> bool {
        let remaining = depth - current_depth;
        beta - alpha == 1
            && !in_check
            && remaining <= FUTILITY_MAX_DEPTH
            && alpha.abs() < MATE_VALUE - MAX_PLY
            && eval + (FUTILITY_MARGIN * remaining) as i32 <= alpha
            && !is_killer
            && is_quiet
    }

    pub(super) fn reverse_futility_pruning(
        &self,
        pos: &Position,
        depth: usize,
        current_depth: usize,
        beta: i32,
        ply: i32,
    ) -> (i32, Option<i32>) {
        let eval = self.evaluate.evaluate(pos);

        let remaining = depth - current_depth;
        if ply > 0
            && remaining <= RFP_MAX_DEPTH
            && !pos.in_check()
            && beta.abs() < MATE_VALUE - MAX_PLY
            && eval - (RFP_MARGIN * remaining) as i32 >= beta
        {
            return (eval, Some(beta));
        }
        (eval, None)
    }

    // in_check -> current node was in check
    // gives_check -> current move gives check
    #[allow(clippy::too_many_arguments)]
    pub(super) fn late_move_pruning(
        &self,
        remaining_depth: usize,
        beta: i32,
        alpha: i32,
        in_check: bool,
        gives_check: bool,
        is_quiet: bool,
        quiet_moves_searched: usize,
    ) -> bool {
        beta - alpha == 1 // is not a PV node
            && !in_check
            && !gives_check
            && is_quiet
            && remaining_depth <= LMP_DEPTH
            && quiet_moves_searched >= LMP_BASE + (remaining_depth * remaining_depth)
            && self.selective()
    }

    pub(super) fn null_move_pruning(
        &mut self,
        eval: i32,
        pos: &mut Position,
        params: SearchParams,
        stop: &Arc<AtomicBool>,
        move_stack: &mut Vec<Option<(Piece, Square)>>,
    ) -> Option<i32> {
        if params.null_pruning_allowed == NullMovePruningState::ONGOING || params.ply == 0 {
            return None;
        }
        let pawns_and_king = match pos.turn {
            Color::White => pos.w_king.board | pos.w_pawns.board,
            Color::Black => pos.b_king.board | pos.b_pawns.board,
        };
        let zugzwang = pos.get_occupancy(pos.turn).board == pawns_and_king;

        let in_check = pos.in_check();

        if in_check || zugzwang {
            return None;
        }
        if params.depth - params.current_depth < NULL_MOVE_PRUNING_DEPTH + 1 {
            return None;
        }
        if eval < params.beta {
            return None;
        }

        let mut params = params;
        let original_ply = params.ply;
        let remaining_depth = params.depth - params.current_depth;

        let original_beta = params.beta;
        params.null_pruning_allowed = NullMovePruningState::ONGOING;
        params.alpha = -params.beta;
        params.beta = -params.beta + 1;
        params.ply += 1;
        params.current_depth += NULL_MOVE_PRUNING_DEPTH + 1;

        move_stack.push(None);
        let undo_move = pos.make_move(Move::default(), true);
        let result = -self.search_negamax(pos, params, stop, move_stack).1;
        pos.unmake_move(undo_move);
        move_stack.pop();

        if self.stopped {
            return None;
        }

        if result >= original_beta {
            let old = self.transposition_table.tt_probe(pos.hash);
            let best_move = if old.key() == pos.hash {
                old.best_move().unwrap_or_default().into()
            } else {
                0
            };
            self.transposition_table
                .tt_store(&mut TranspositionCacheEntryReadOnly::new(
                    pos.hash,
                    best_move.into(),
                    self.score_to_tt(original_beta, original_ply),
                    remaining_depth as u8,
                    AlphaBetaBound::Lower, // proven: score ≥ beta, nothing more
                ));
            return Some(original_beta);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dto::go_params::SearchLimits,
        game::evaluation::{evaluate::Evaluate, pesto::EvaluatePesto},
    };
    use std::time::Instant;

    /// White has king and queen against a lone king: the static eval is far above any
    /// small beta, so a null move should cut off whenever it is allowed.
    const QUEEN_UP: &str = "4k3/8/8/8/8/8/8/3QK3 w - - 0 1";

    fn no_stop() -> Arc<AtomicBool> {
        Arc::new(AtomicBool::new(false))
    }

    /// A non-PV node `remaining` plies above the horizon, with a null window at `beta`.
    fn node(remaining: usize, ply: i32, beta: i32, state: NullMovePruningState) -> SearchParams {
        SearchParams {
            depth: remaining,
            current_depth: 0,
            ply,
            qply: 0,
            alpha: beta - 1,
            beta,
            null_pruning_allowed: state,
        }
    }

    /// Calls `null_move_pruning` the way `search_negamax` does: with the node's static
    /// eval. Returns the result and how many nodes the null-move search visited.
    fn try_null(fen: &str, params: SearchParams) -> (Option<i32>, u64) {
        let mut search = Search::default();
        let mut pos = Position::from_fen(fen).unwrap();
        let eval = search.evaluate.evaluate(&pos);
        let mut move_stack = vec![None; params.ply as usize];
        let result = search.null_move_pruning(eval, &mut pos, params, &no_stop(), &mut move_stack);
        (result, search.nodes_counted)
    }

    const R: usize = NULL_MOVE_PRUNING_DEPTH;

    #[test]
    fn null_move_cuts_off_when_far_ahead() {
        let (result, nodes) = try_null(QUEEN_UP, node(R + 1, 1, 0, NullMovePruningState::ALLOWED));
        assert_eq!(result, Some(0), "a cutoff returns beta");
        assert!(
            nodes > 0,
            "the cutoff must come from an actual reduced search"
        );
    }

    #[test]
    fn null_move_is_skipped_at_the_root() {
        assert_eq!(
            try_null(QUEEN_UP, node(R + 1, 0, 0, NullMovePruningState::ALLOWED)),
            (None, 0)
        );
    }

    #[test]
    fn null_move_is_skipped_when_in_check() {
        // the black rook on e2 checks the white king; White is still far ahead
        let fen = "4k3/8/8/8/8/8/4r3/2Q1K3 w - - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        assert!(pos.in_check());
        assert!(EvaluatePesto::default().evaluate(&pos) > 0);
        assert_eq!(
            try_null(fen, node(R + 1, 1, 0, NullMovePruningState::ALLOWED)),
            (None, 0)
        );
    }

    #[test]
    fn null_move_is_skipped_with_only_king_and_pawns() {
        // White is a pawn up, but has nothing except king and pawns: zugzwang is likely
        let fen = "4k3/8/8/8/8/8/4PP2/4K3 w - - 0 1";
        assert!(EvaluatePesto::default().evaluate(&Position::from_fen(fen).unwrap()) > -500);
        assert_eq!(
            try_null(fen, node(R + 1, 1, -500, NullMovePruningState::ALLOWED)),
            (None, 0)
        );
    }

    #[test]
    fn only_the_side_to_move_counts_for_the_pawn_rule() {
        // Black has only king and pawns, but it is White (with a queen) to move
        let fen = "4k3/4pp2/8/8/8/8/8/3QK3 w - - 0 1";
        let (result, _) = try_null(fen, node(R + 1, 1, 0, NullMovePruningState::ALLOWED));
        assert_eq!(result, Some(0));
    }

    #[test]
    fn null_move_is_skipped_too_close_to_the_horizon() {
        assert_eq!(
            try_null(QUEEN_UP, node(R, 1, 0, NullMovePruningState::ALLOWED)),
            (None, 0)
        );
        assert!(
            try_null(QUEEN_UP, node(R + 1, 1, 0, NullMovePruningState::ALLOWED))
                .0
                .is_some()
        );
    }

    #[test]
    fn null_move_is_skipped_when_eval_is_below_beta() {
        let eval = EvaluatePesto::default().evaluate(&Position::from_fen(QUEEN_UP).unwrap());
        assert_eq!(
            try_null(
                QUEEN_UP,
                node(R + 1, 1, eval + 1, NullMovePruningState::ALLOWED)
            ),
            (None, 0)
        );
    }

    #[test]
    fn null_move_is_never_tried_twice_in_a_row() {
        // a node reached by a null move is ONGOING and must not pass again
        assert_eq!(
            try_null(QUEEN_UP, node(R + 1, 1, 0, NullMovePruningState::ONGOING)),
            (None, 0)
        );
    }

    #[test]
    fn null_move_restores_the_position() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(QUEEN_UP).unwrap();
        let (fen, hash, history) = (pos.to_fen(), pos.hash, pos.history.len());
        let eval = EvaluatePesto::default().evaluate(&pos);
        search.null_move_pruning(
            eval,
            &mut pos,
            node(R + 3, 1, 0, NullMovePruningState::ALLOWED),
            &no_stop(),
            &mut vec![None],
        );
        assert_eq!(pos.to_fen(), fen);
        assert_eq!(pos.hash, hash);
        assert_eq!(pos.history.len(), history);
    }

    #[test]
    fn a_null_move_cutoff_is_stored_as_a_lower_bound() {
        let mut search = Search::default();
        let mut pos = Position::from_fen(QUEEN_UP).unwrap();
        let eval = EvaluatePesto::default().evaluate(&pos);
        let result = search.null_move_pruning(
            eval,
            &mut pos,
            node(R + 2, 1, 0, NullMovePruningState::ALLOWED),
            &no_stop(),
            &mut vec![None],
        );
        assert_eq!(result, Some(0));
        let entry = search.transposition_table.tt_probe(pos.hash);
        assert_eq!(entry.key(), pos.hash);
        assert_eq!(entry.bound(), AlphaBetaBound::Lower);
        assert_eq!(entry.depth() as usize, R + 2);
        assert_eq!(entry.score(), 0);
    }

    #[test]
    fn a_stopped_null_move_search_never_cuts_off() {
        // a node limit of 0 stops the search at the first node below the null move
        let mut search = Search::default();
        search.can_stop = true;
        search.nodes_limit = 0;
        let mut pos = Position::from_fen(QUEEN_UP).unwrap();
        let eval = search.evaluate.evaluate(&pos);
        let result = search.null_move_pruning(
            eval,
            &mut pos,
            node(R + 2, 1, 0, NullMovePruningState::ALLOWED),
            &no_stop(),
            &mut vec![None],
        );
        assert!(search.stopped);
        assert_eq!(result, None);
        let entry = search.transposition_table.tt_probe(pos.hash);
        assert_ne!(entry.key(), pos.hash, "nothing may be stored after a stop");
    }

    fn best_move(fen: &str, depth: usize) -> String {
        let mut pos = Position::from_fen(fen).unwrap();
        let limits = SearchLimits {
            depth: Some(depth),
            nodes: None,
            soft_deadline: None,
            hard_deadline: None,
            start_time: Instant::now(),
        };
        let (mv, _) = Search::default().search(&mut pos, &limits, &no_stop(), true);
        mv.unwrap().to_uci().unwrap()
    }

    #[test]
    fn null_move_still_finds_a_quiet_winning_move_in_zugzwang() {
        // the classic null-move zugzwang test: only Rf1 wins, because it leaves Black
        // with nothing but pawn moves; a null move here would hide the zugzwang
        assert_eq!(
            best_move("8/8/p1p5/1p5p/1P5p/8/PPP2K1p/4R1rk w - - 0 1", 14),
            "e1f1"
        );
    }

    #[test]
    fn null_move_still_finds_short_mates() {
        // a back-rank mate and Scholar's mate
        assert_eq!(
            best_move("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1", 6),
            "d1d8"
        );
        assert_eq!(
            best_move(
                "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
                6
            ),
            "h5f7"
        );
    }
}
