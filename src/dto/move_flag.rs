use crate::dto::color::Color;
use crate::dto::piece::Piece;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveFlag {
    QuietMove,
    DoublePawnPush,
    KingCastle,
    QueenCastle,
    Capture,
    EnPassantCapture,
    KnightPromotion,
    BishopPromotion,
    RookPromotion,
    QueenPromotion,
    KnightPromotionCapture,
    BishopPromotionCapture,
    RookPromotionCapture,
    QueenPromotionCapture,
}

impl MoveFlag {
    pub fn get_code(&self) -> u8 {
        match self {
            MoveFlag::QuietMove => 0,
            MoveFlag::DoublePawnPush => 1,
            MoveFlag::KingCastle => 2,
            MoveFlag::QueenCastle => 3,
            MoveFlag::Capture => 4,
            MoveFlag::EnPassantCapture => 5,
            MoveFlag::KnightPromotion => 8,
            MoveFlag::BishopPromotion => 9,
            MoveFlag::RookPromotion => 10,
            MoveFlag::QueenPromotion => 11,
            MoveFlag::KnightPromotionCapture => 12,
            MoveFlag::BishopPromotionCapture => 13,
            MoveFlag::RookPromotionCapture => 14,
            MoveFlag::QueenPromotionCapture => 15,
        }
    }

    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(MoveFlag::QuietMove),
            1 => Some(MoveFlag::DoublePawnPush),
            2 => Some(MoveFlag::KingCastle),
            3 => Some(MoveFlag::QueenCastle),
            4 => Some(MoveFlag::Capture),
            5 => Some(MoveFlag::EnPassantCapture),
            8 => Some(MoveFlag::KnightPromotion),
            9 => Some(MoveFlag::BishopPromotion),
            10 => Some(MoveFlag::RookPromotion),
            11 => Some(MoveFlag::QueenPromotion),
            12 => Some(MoveFlag::KnightPromotionCapture),
            13 => Some(MoveFlag::BishopPromotionCapture),
            14 => Some(MoveFlag::RookPromotionCapture),
            15 => Some(MoveFlag::QueenPromotionCapture),
            _ => None,
        }
    }

    pub fn is_promotion(&self) -> bool {
        match self {
            MoveFlag::QuietMove
            | MoveFlag::DoublePawnPush
            | MoveFlag::KingCastle
            | MoveFlag::QueenCastle
            | MoveFlag::Capture
            | MoveFlag::EnPassantCapture => false,
            MoveFlag::KnightPromotion
            | MoveFlag::BishopPromotion
            | MoveFlag::RookPromotion
            | MoveFlag::QueenPromotion
            | MoveFlag::KnightPromotionCapture
            | MoveFlag::BishopPromotionCapture
            | MoveFlag::RookPromotionCapture
            | MoveFlag::QueenPromotionCapture => true,
        }
    }

    /// Every capture has bit 2 set
    pub fn is_capture(&self) -> bool {
        self.get_code() & 0b0100 != 0
    }

    pub fn promotion_piece(&self, turn: Color) -> Option<Piece> {
        let (w, b) = match self {
            MoveFlag::KnightPromotion | MoveFlag::KnightPromotionCapture => {
                (Piece::WhiteKnight, Piece::BlackKnight)
            }
            MoveFlag::BishopPromotion | MoveFlag::BishopPromotionCapture => {
                (Piece::WhiteBishop, Piece::BlackBishop)
            }
            MoveFlag::RookPromotion | MoveFlag::RookPromotionCapture => {
                (Piece::WhiteRook, Piece::BlackRook)
            }
            MoveFlag::QueenPromotion | MoveFlag::QueenPromotionCapture => {
                (Piece::WhiteQueen, Piece::BlackQueen)
            }
            _ => return None,
        };
        Some(if turn == Color::White { w } else { b })
    }

    pub fn promotion_char(&self) -> Option<char> {
        match self {
            MoveFlag::KnightPromotion | MoveFlag::KnightPromotionCapture => Some('n'),
            MoveFlag::BishopPromotion | MoveFlag::BishopPromotionCapture => Some('b'),
            MoveFlag::RookPromotion | MoveFlag::RookPromotionCapture => Some('r'),
            MoveFlag::QueenPromotion | MoveFlag::QueenPromotionCapture => Some('q'),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every flag with its code, as in the Chess Programming Wiki layout.
    const ALL: [(MoveFlag, u8); 14] = [
        (MoveFlag::QuietMove, 0),
        (MoveFlag::DoublePawnPush, 1),
        (MoveFlag::KingCastle, 2),
        (MoveFlag::QueenCastle, 3),
        (MoveFlag::Capture, 4),
        (MoveFlag::EnPassantCapture, 5),
        (MoveFlag::KnightPromotion, 8),
        (MoveFlag::BishopPromotion, 9),
        (MoveFlag::RookPromotion, 10),
        (MoveFlag::QueenPromotion, 11),
        (MoveFlag::KnightPromotionCapture, 12),
        (MoveFlag::BishopPromotionCapture, 13),
        (MoveFlag::RookPromotionCapture, 14),
        (MoveFlag::QueenPromotionCapture, 15),
    ];

    #[test]
    fn codes_match_layout() {
        for (flag, code) in ALL {
            assert_eq!(flag.get_code(), code, "{flag:?}");
        }
    }

    #[test]
    fn from_code_round_trip() {
        for (flag, code) in ALL {
            assert_eq!(MoveFlag::from_code(code), Some(flag), "code {code}");
        }
    }

    #[test]
    fn from_code_rejects_unused_codes() {
        for code in [6, 7, 16, 100, 255] {
            assert_eq!(MoveFlag::from_code(code), None, "code {code}");
        }
    }

    #[test]
    fn is_capture() {
        for (flag, code) in ALL {
            let expected = matches!(code, 4 | 5 | 12..=15);
            assert_eq!(flag.is_capture(), expected, "{flag:?}");
            // bit 2 (value 4) marks a capture in this layout
            assert_eq!(code & 4 != 0, expected, "{flag:?}");
        }
    }

    #[test]
    fn is_promotion() {
        for (flag, code) in ALL {
            let expected = code >= 8;
            assert_eq!(flag.is_promotion(), expected, "{flag:?}");
            // bit 3 (value 8) marks a promotion in this layout
            assert_eq!(code & 8 != 0, expected, "{flag:?}");
        }
    }

    #[test]
    fn promotion_piece() {
        let cases = [
            (
                MoveFlag::KnightPromotion,
                Piece::WhiteKnight,
                Piece::BlackKnight,
            ),
            (
                MoveFlag::BishopPromotion,
                Piece::WhiteBishop,
                Piece::BlackBishop,
            ),
            (MoveFlag::RookPromotion, Piece::WhiteRook, Piece::BlackRook),
            (
                MoveFlag::QueenPromotion,
                Piece::WhiteQueen,
                Piece::BlackQueen,
            ),
            (
                MoveFlag::KnightPromotionCapture,
                Piece::WhiteKnight,
                Piece::BlackKnight,
            ),
            (
                MoveFlag::BishopPromotionCapture,
                Piece::WhiteBishop,
                Piece::BlackBishop,
            ),
            (
                MoveFlag::RookPromotionCapture,
                Piece::WhiteRook,
                Piece::BlackRook,
            ),
            (
                MoveFlag::QueenPromotionCapture,
                Piece::WhiteQueen,
                Piece::BlackQueen,
            ),
        ];
        for (flag, white, black) in cases {
            assert_eq!(
                flag.promotion_piece(Color::White),
                Some(white),
                "{flag:?} white"
            );
            assert_eq!(
                flag.promotion_piece(Color::Black),
                Some(black),
                "{flag:?} black"
            );
        }
    }

    #[test]
    fn promotion_piece_none_for_other_moves() {
        for (flag, _) in ALL.iter().filter(|(f, _)| !f.is_promotion()) {
            assert_eq!(flag.promotion_piece(Color::White), None, "{flag:?}");
            assert_eq!(flag.promotion_piece(Color::Black), None, "{flag:?}");
        }
    }

    #[test]
    fn promotion_char() {
        let cases = [
            (MoveFlag::KnightPromotion, 'n'),
            (MoveFlag::BishopPromotion, 'b'),
            (MoveFlag::RookPromotion, 'r'),
            (MoveFlag::QueenPromotion, 'q'),
            (MoveFlag::KnightPromotionCapture, 'n'),
            (MoveFlag::BishopPromotionCapture, 'b'),
            (MoveFlag::RookPromotionCapture, 'r'),
            (MoveFlag::QueenPromotionCapture, 'q'),
        ];
        for (flag, c) in cases {
            assert_eq!(flag.promotion_char(), Some(c), "{flag:?}");
        }
        for (flag, _) in ALL.iter().filter(|(f, _)| !f.is_promotion()) {
            assert_eq!(flag.promotion_char(), None, "{flag:?}");
        }
    }
}
