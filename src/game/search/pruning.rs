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
        square::SquareValue,
        transposition_cache_entry::{AlphaBetaBound, TranspositionCacheEntry},
    },
    game::{evaluation::evaluate::Evaluate, position::Position, search::search::Search},
    utils::consts::{
        self, FUTILITY_MARGIN, FUTILITY_MAX_DEPTH, MATE_VALUE, MAX_PLY, NULL_MOVE_PRUNING_DEPTH,
        RFP_MARGIN, RFP_MAX_DEPTH,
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

    pub(super) fn static_evaluation_exchange(mv: Move, pos: &mut Position) -> bool {
        let to_sq = SquareValue::new(mv.get_to_sq());
        let from_sq = SquareValue::new(mv.get_from_sq());

        let piece_from = pos.piece_at(from_sq.value);
        let piece_to = pos.piece_at(to_sq.value);

        if Self::exclude_moves(mv, piece_to) {
            return true;
        }
        let gain = piece_to.get_value() - piece_from.get_value();

        if gain >= 0 {
            return true;
        }

        let mut gain = vec![piece_to.get_value()];
        let mut on_square = piece_from.get_value();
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
                    next = Some((p, bb & bb.wrapping_neg()));
                    break;
                }
            }
            let (p, bit) = next.unwrap();
            occupancy.board &= !bit;
            side = !side;
            gain.push(on_square - gain.last().unwrap());
            on_square = p.get_value();
        }
        for i in (1..gain.len()).rev() {
            gain[i - 1] = -cmp::max(-gain[i - 1], gain[i]);
        }

        gain[0] >= 0
    }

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
        let eval = Evaluate::evaluate_pos(pos);

        let remaining = depth - current_depth;
        if ply > 0
            && remaining <= RFP_MAX_DEPTH
            && !pos.in_check()
            && beta.abs() < MATE_VALUE - MAX_PLY
        {
            if eval - (RFP_MARGIN * remaining) as i32 >= beta {
                return (eval, Some(beta));
            }
        }
        return (eval, None);
    }

    pub(super) fn null_move_pruning(
        &mut self,
        eval: i32,
        pos: &mut Position,
        params: SearchParams,
        stop: &Arc<AtomicBool>,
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
        let undo_move = pos.make_move(Move::default(), true);
        let result = -self.search_negamax(pos, params, stop).1;
        pos.unmake_move(undo_move);

        if self.stopped {
            return None;
        }

        if result >= original_beta {
            let index = Self::get_table_index(pos.hash);
            let old = self.transposition_table[index];
            let best_move = if old.key == pos.hash {
                old.best_move
            } else {
                None
            };
            self.transposition_table[index] = TranspositionCacheEntry::new(
                pos.hash,
                best_move,
                self.score_to_tt(original_beta, original_ply),
                remaining_depth as u8,
                AlphaBetaBound::Lower, // proven: score ≥ beta, nothing more
            );
            return Some(original_beta);
        }

        return None;
    }
}
