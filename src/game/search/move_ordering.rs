use crate::{
    dto::{color::Color, move_flag::MoveFlag, moves::Move, piece::Piece, square::SquareValue},
    game::{position::Position, search::search::Search},
    utils::consts::{CAPTURE_SCORE, HISTORY_MAX, KILLER_1_SCORE, KILLER_2_SCORE},
};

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

    pub(super) fn store_history(
        &mut self,
        pos: &Position,
        mv: Move,
        depth: usize,
        move_history: &[Move],
    ) {
        let flag = mv.get_flag().unwrap();
        if flag.is_capture() || flag.is_promotion() {
            return; // only quiet moves: captures are ordered by MVV-LVA
        }
        let bonus = ((depth * depth) as i32).min(HISTORY_MAX);
        let entry = &mut self.history[pos.turn as usize][mv.get_from_sq() as usize]
            [mv.get_to_sq() as usize];
        *entry += bonus - *entry * bonus.abs() / HISTORY_MAX;

        for m in move_history {
            if mv == *m {
                continue;
            }
            let to = m.get_to_sq().get_square().value;
            let from = m.get_from_sq().get_square().value;
            let entry = &mut self.history[pos.turn as usize][from as usize][to as usize];
            *entry += -bonus - *entry * bonus.abs() / HISTORY_MAX;
        }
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

    pub(super) fn get_move_order_value(
        &self,
        pos: &Position,
        mv: Move,
        killers: [Option<Move>; 2],
    ) -> i32 {
        let flag = mv.get_flag().unwrap();
        if killers[0] == Some(mv) {
            KILLER_1_SCORE
        } else if killers[1] == Some(mv) {
            KILLER_2_SCORE
        } else if flag.is_capture() || flag.is_promotion() {
            CAPTURE_SCORE + Self::get_mvv_lva_value(pos, mv)
        } else {
            self.history[pos.turn as usize][mv.get_from_sq() as usize][mv.get_to_sq() as usize]
        }
    }
}
