use std::cmp;

use crate::{
    dto::{
        board::Board, color::Color, move_flag::MoveFlag, moves::Move, piece::Piece,
        square::SquareValue,
    },
    game::position::Position,
    utils::consts,
};

pub struct SearchUtils;

impl SearchUtils {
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
    pub fn delta_pruning(mv: Move, eval: i32, alpha: i32, pos: &Position) -> bool {
        let to_sq_piece = pos.piece_at(SquareValue::new(mv.get_to_sq()).value);
        if SearchUtils::exclude_moves(mv, to_sq_piece) {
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

    pub fn static_evaluation_exchange(mv: Move, pos: &mut Position) -> bool {
        let to_sq = SquareValue::new(mv.get_to_sq());
        let from_sq = SquareValue::new(mv.get_from_sq());

        let piece_from = pos.piece_at(from_sq.value);
        let piece_to = pos.piece_at(to_sq.value);

        if SearchUtils::exclude_moves(mv, piece_to) {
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
}
