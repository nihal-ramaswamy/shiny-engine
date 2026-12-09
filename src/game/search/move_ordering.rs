use crate::{
    dto::{move_flag::MoveFlag, moves::Move, piece::Piece, square::SquareValue},
    game::{position::Position, search::search::Search},
};

/// Move-ordering score for the first killer move of a ply. Above quiet moves (score <= 0)
/// and below most captures (pawn takes pawn is 9).
const KILLER_1_SCORE: i32 = 8;
/// Move-ordering score for the second killer move of a ply.
const KILLER_2_SCORE: i32 = 7;

impl Search {
    pub(super) fn get_mvv_lva_value(pos: &Position, m1: Move) -> i32 {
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

    /// Remembers a quiet move that caused a beta cutoff at `ply`.
    pub(super) fn store_killer(&mut self, mv: Move, ply: i32) {
        let flag = mv.get_flag().unwrap();
        if flag.is_capture() || flag.is_promotion() {
            return; // captures and promotions are already ordered by MVV-LVA
        }
        let Some(killers) = self.killer_moves.get_mut(ply as usize) else {
            return;
        };
        if killers[0] != Some(mv) {
            killers[1] = killers[0];
            killers[0] = Some(mv);
        }
    }

    /// MVV-LVA, with this ply's killer moves placed between captures and quiet moves.
    pub(super) fn get_move_order_value(
        pos: &Position,
        mv: Move,
        killers: [Option<Move>; 2],
    ) -> i32 {
        if killers[0] == Some(mv) {
            KILLER_1_SCORE
        } else if killers[1] == Some(mv) {
            KILLER_2_SCORE
        } else {
            Self::get_mvv_lva_value(pos, mv)
        }
    }
}
