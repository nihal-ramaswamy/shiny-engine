use crate::{
    dto::{move_flag::MoveFlag, moves::Move, piece::Piece, square::SquareValue},
    game::{position::Position, search::search::Search},
    utils::consts::{
        CAPTURE_HISTORY_BIAS, CAPTURE_SCORE, HISTORY_MAX, KILLER_1_SCORE, KILLER_2_SCORE,
    },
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
                .min(10)
            + promotion_bonus
    }

    fn history_bonus(depth: usize) -> i32 {
        ((depth * depth) as i32).min(HISTORY_MAX)
    }

    fn apply_gravity(entry: &mut i32, bonus: i32) {
        *entry += bonus - *entry * bonus.abs() / HISTORY_MAX;
    }

    fn quiet_index(pos: &Position, mv: Move) -> (usize, usize, usize) {
        (
            pos.turn as usize,
            mv.get_from_sq() as usize,
            mv.get_to_sq() as usize,
        )
    }

    fn capture_index(pos: &Position, mv: Move) -> (usize, usize, usize) {
        let moved_piece = pos.piece_at(mv.get_from_sq().get_square().value).to_index();
        let captured_piece = if mv.get_flag().unwrap() == MoveFlag::EnPassantCapture {
            Piece::BlackPawn.to_index()
        } else {
            pos.piece_at(mv.get_to_sq().get_square().value).to_index()
        } % 6;
        (
            moved_piece as usize,
            mv.get_to_sq() as usize,
            captured_piece as usize,
        )
    }

    pub(super) fn quiet_history(&self, pos: &Position, mv: Move) -> i32 {
        let (side, from, to) = Self::quiet_index(pos, mv);
        self.quiet_move_history[side][from][to]
    }

    fn capture_history_score(&self, pos: &Position, mv: Move) -> i32 {
        let (piece, to, captured) = Self::capture_index(pos, mv);
        self.capture_history[piece][to][captured]
    }

    pub(super) fn store_capture_move_history(
        &mut self,
        pos: &Position,
        mv: Move,
        depth: usize,
        move_history: &[Move],
    ) {
        let cutoff_is_capture = mv.get_flag().unwrap().is_capture();
        let bonus = Self::history_bonus(depth);

        for m in move_history {
            let (piece, to, captured) = Self::capture_index(pos, *m);
            let bonus = if cutoff_is_capture && mv == *m {
                bonus
            } else {
                -bonus
            };
            Self::apply_gravity(&mut self.capture_history[piece][to][captured], bonus);
        }
    }

    pub(super) fn store_quiet_move_history(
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
        let bonus = Self::history_bonus(depth);

        for m in move_history {
            let (side, from, to) = Self::quiet_index(pos, *m);
            let bonus = if mv == *m { bonus } else { -bonus };
            Self::apply_gravity(&mut self.quiet_move_history[side][from][to], bonus);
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
            let history = if flag.is_capture() {
                self.capture_history_score(pos, mv)
            } else {
                0
            };
            CAPTURE_SCORE + Self::get_mvv_lva_value(pos, mv) * CAPTURE_HISTORY_BIAS + history
        } else {
            self.quiet_history(pos, mv)
        }
    }
}
