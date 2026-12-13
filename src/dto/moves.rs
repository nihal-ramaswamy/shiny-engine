use crate::dto::{
    move_flag::MoveFlag,
    square::{Square, SquareValue},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Move(u16);

impl Move {
    #[allow(clippy::unusual_byte_groupings)]
    const FROM_SQ_BITS: u16 = 0b111111_000000_0000;
    #[allow(clippy::unusual_byte_groupings)]
    const TO_SQ_BITS: u16 = 0b000000_111111_0000;
    #[allow(clippy::unusual_byte_groupings)]
    const FLAG_BITS: u16 = 0b000000_000000_1111;

    const FROM_SQ_BIT_SHIFT: u16 = 10;
    const TO_SQ_BIT_SHIFT: u16 = 4;
    const FLAG_BIT_SHIFT: u16 = 0;

    pub fn new(from: SquareValue, to: SquareValue, flag: MoveFlag) -> Self {
        let mut m: Move = Move::default();
        m.set_flag(flag);
        m.set_from_sq(from);
        m.set_to_sq(to);

        m
    }

    pub fn get_flag(&self) -> Option<MoveFlag> {
        let encoding = ((self.0 & Move::FLAG_BITS) >> Move::FLAG_BIT_SHIFT) as u8;
        MoveFlag::from_code(encoding)
    }

    pub fn get_to_sq(&self) -> Square {
        let encoding = ((self.0 & Move::TO_SQ_BITS) >> Move::TO_SQ_BIT_SHIFT) as u8;
        SquareValue::to_square(encoding)
    }

    pub fn get_from_sq(&self) -> Square {
        let encoding = ((self.0 & Move::FROM_SQ_BITS) >> Move::FROM_SQ_BIT_SHIFT) as u8;
        SquareValue::to_square(encoding)
    }

    pub fn set_flag(&mut self, flag: MoveFlag) {
        self.0 &= !Move::FLAG_BITS;
        self.0 |= flag.get_code() as u16;
    }

    pub fn set_to_sq(&mut self, sq: SquareValue) {
        self.0 &= !Move::TO_SQ_BITS;
        let sq_shifted = (sq.value as u16) << Move::TO_SQ_BIT_SHIFT;
        self.0 |= sq_shifted;
    }

    pub fn set_from_sq(&mut self, sq: SquareValue) {
        self.0 &= !Move::FROM_SQ_BITS;
        let sq_shifted = (sq.value as u16) << Move::FROM_SQ_BIT_SHIFT;
        self.0 |= sq_shifted;
    }

    pub fn to_uci(self) -> Option<String> {
        let to_sq = Square::index_to_name(self.get_to_sq() as u8);
        let from_sq = Square::index_to_name(self.get_from_sq() as u8);
        let flag = self.get_flag()?;

        let mut uci = format!("{from_sq}{to_sq}");
        if let Some(c) = flag.promotion_char() {
            uci.push(c);
        }
        Some(uci)
    }
}

impl From<Move> for u16 {
    fn from(mv: Move) -> u16 {
        mv.0
    }
}

impl From<u16> for Move {
    fn from(raw: u16) -> Move {
        Move(raw)
    }
}

#[cfg(test)]
mod tests {
    use crate::dto::{move_flag::MoveFlag, square::Square};

    use super::*;

    fn sq(s: Square) -> SquareValue {
        s.get_square()
    }

    fn mv(from: Square, to: Square, flag: MoveFlag) -> Move {
        Move::new(sq(from), sq(to), flag)
    }

    const ALL_FLAGS: [MoveFlag; 14] = [
        MoveFlag::QuietMove,
        MoveFlag::DoublePawnPush,
        MoveFlag::KingCastle,
        MoveFlag::QueenCastle,
        MoveFlag::Capture,
        MoveFlag::EnPassantCapture,
        MoveFlag::KnightPromotion,
        MoveFlag::BishopPromotion,
        MoveFlag::RookPromotion,
        MoveFlag::QueenPromotion,
        MoveFlag::KnightPromotionCapture,
        MoveFlag::BishopPromotionCapture,
        MoveFlag::RookPromotionCapture,
        MoveFlag::QueenPromotionCapture,
    ];

    // ---------- encoding ----------

    #[test]
    fn bit_layout() {
        // from in bits 10-15, to in bits 4-9, flag in bits 0-3
        let m = mv(Square::E2, Square::E4, MoveFlag::DoublePawnPush);
        assert_eq!(m.0, (12 << 10) | (28 << 4) | 1);

        let m = mv(Square::H8, Square::H8, MoveFlag::QueenPromotionCapture);
        assert_eq!(m.0, 0xFFFF);
    }

    #[test]
    fn default_is_a1_a1_quiet() {
        let m = Move::default();
        assert_eq!(m.0, 0);
        assert_eq!(m.get_from_sq(), Square::A1);
        assert_eq!(m.get_to_sq(), Square::A1);
        assert_eq!(m.get_flag(), Some(MoveFlag::QuietMove));
    }

    #[test]
    fn round_trip_every_square_and_flag() {
        for from in 0..64u8 {
            for to in 0..64u8 {
                for flag in ALL_FLAGS {
                    let f = SquareValue::to_square(from);
                    let t = SquareValue::to_square(to);
                    let m = mv(f, t, flag);
                    assert_eq!(m.get_from_sq(), f, "from {from}, to {to}, {flag:?}");
                    assert_eq!(m.get_to_sq(), t, "from {from}, to {to}, {flag:?}");
                    assert_eq!(m.get_flag(), Some(flag), "from {from}, to {to}, {flag:?}");
                }
            }
        }
    }

    #[test]
    fn setters_overwrite_only_their_own_field() {
        // start with every bit set so leftovers would show up
        let mut m = mv(Square::H8, Square::H8, MoveFlag::QueenPromotionCapture);

        m.set_from_sq(sq(Square::A1));
        assert_eq!(m.get_from_sq(), Square::A1);
        assert_eq!(m.get_to_sq(), Square::H8);
        assert_eq!(m.get_flag(), Some(MoveFlag::QueenPromotionCapture));

        m.set_to_sq(sq(Square::C3));
        assert_eq!(m.get_from_sq(), Square::A1);
        assert_eq!(m.get_to_sq(), Square::C3);
        assert_eq!(m.get_flag(), Some(MoveFlag::QueenPromotionCapture));

        m.set_flag(MoveFlag::QuietMove);
        assert_eq!(m.get_from_sq(), Square::A1);
        assert_eq!(m.get_to_sq(), Square::C3);
        assert_eq!(m.get_flag(), Some(MoveFlag::QuietMove));

        m.set_from_sq(sq(Square::G7));
        assert_eq!(m.get_from_sq(), Square::G7);
        assert_eq!(m.get_to_sq(), Square::C3);
        assert_eq!(m.get_flag(), Some(MoveFlag::QuietMove));
    }

    #[test]
    fn unused_flag_codes_read_as_none() {
        for code in [6u16, 7] {
            let m = Move((12 << 10) | (28 << 4) | code);
            assert_eq!(m.get_flag(), None, "code {code}");
            assert_eq!(m.to_uci(), None, "code {code}");
        }
    }

    // ---------- to_uci ----------

    #[test]
    fn uci_normal_moves() {
        let cases = [
            (Square::E2, Square::E4, MoveFlag::DoublePawnPush, "e2e4"),
            (Square::G1, Square::F3, MoveFlag::QuietMove, "g1f3"),
            (Square::D4, Square::E5, MoveFlag::Capture, "d4e5"),
            (Square::A1, Square::H8, MoveFlag::QuietMove, "a1h8"),
            (Square::H1, Square::A8, MoveFlag::Capture, "h1a8"),
        ];
        for (from, to, flag, uci) in cases {
            assert_eq!(mv(from, to, flag).to_uci().as_deref(), Some(uci));
        }
    }

    #[test]
    fn uci_castling_is_the_king_move() {
        let cases = [
            (Square::E1, Square::G1, MoveFlag::KingCastle, "e1g1"),
            (Square::E1, Square::C1, MoveFlag::QueenCastle, "e1c1"),
            (Square::E8, Square::G8, MoveFlag::KingCastle, "e8g8"),
            (Square::E8, Square::C8, MoveFlag::QueenCastle, "e8c8"),
        ];
        for (from, to, flag, uci) in cases {
            assert_eq!(mv(from, to, flag).to_uci().as_deref(), Some(uci));
        }
    }

    #[test]
    fn uci_en_passant_is_the_pawn_move() {
        let m = mv(Square::E5, Square::D6, MoveFlag::EnPassantCapture);
        assert_eq!(m.to_uci().as_deref(), Some("e5d6"));
        let m = mv(Square::D4, Square::E3, MoveFlag::EnPassantCapture);
        assert_eq!(m.to_uci().as_deref(), Some("d4e3"));
    }

    #[test]
    fn uci_promotions() {
        let cases = [
            (Square::E7, Square::E8, MoveFlag::KnightPromotion, "e7e8n"),
            (Square::E7, Square::E8, MoveFlag::BishopPromotion, "e7e8b"),
            (Square::E7, Square::E8, MoveFlag::RookPromotion, "e7e8r"),
            (Square::E7, Square::E8, MoveFlag::QueenPromotion, "e7e8q"),
            (
                Square::E7,
                Square::D8,
                MoveFlag::KnightPromotionCapture,
                "e7d8n",
            ),
            (
                Square::E7,
                Square::F8,
                MoveFlag::BishopPromotionCapture,
                "e7f8b",
            ),
            (
                Square::E7,
                Square::D8,
                MoveFlag::RookPromotionCapture,
                "e7d8r",
            ),
            (
                Square::E7,
                Square::F8,
                MoveFlag::QueenPromotionCapture,
                "e7f8q",
            ),
            // black promotions use the same lowercase letters
            (Square::B2, Square::B1, MoveFlag::QueenPromotion, "b2b1q"),
            (
                Square::B2,
                Square::A1,
                MoveFlag::KnightPromotionCapture,
                "b2a1n",
            ),
        ];
        for (from, to, flag, uci) in cases {
            assert_eq!(mv(from, to, flag).to_uci().as_deref(), Some(uci));
        }
    }
}
