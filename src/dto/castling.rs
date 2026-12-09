use crate::dto::color::Color;

/// Castling rights stored as 0b0000KQkq.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CastlingRights {
    pub rights: u8,
}

impl CastlingRights {
    pub const ALLOWED_FEN: &str = "KQkq-";
    pub const WHITE_KINGSIDE: u8 = 0b1000;
    pub const WHITE_QUEENSIDE: u8 = 0b0100;
    pub const BLACK_KINGSIDE: u8 = 0b0010;
    pub const BLACK_QUEENSIDE: u8 = 0b0001;

    /// All four castling rights (the starting position).
    pub fn all() -> Self {
        Self { rights: 0b1111 }
    }

    /// No castling rights.
    pub fn none() -> Self {
        Self { rights: 0 }
    }

    pub fn from_fen(rights_str: &str) -> CastlingRights {
        let mut rights: u8 = 0;

        rights |= if rights_str.contains("K") {
            CastlingRights::WHITE_KINGSIDE
        } else {
            0u8
        };

        rights |= if rights_str.contains("Q") {
            CastlingRights::WHITE_QUEENSIDE
        } else {
            0u8
        };

        rights |= if rights_str.contains("k") {
            CastlingRights::BLACK_KINGSIDE
        } else {
            0u8
        };

        rights |= if rights_str.contains("q") {
            CastlingRights::BLACK_QUEENSIDE
        } else {
            0u8
        };

        CastlingRights { rights }
    }

    /// FEN castling field, e.g. "KQkq", "Kq" or "-".
    pub fn to_fen(&self) -> String {
        let mut fen = String::new();
        for (bit, c) in [
            (CastlingRights::WHITE_KINGSIDE, 'K'),
            (CastlingRights::WHITE_QUEENSIDE, 'Q'),
            (CastlingRights::BLACK_KINGSIDE, 'k'),
            (CastlingRights::BLACK_QUEENSIDE, 'q'),
        ] {
            if self.rights & bit != 0 {
                fen.push(c);
            }
        }
        if fen.is_empty() {
            fen.push('-');
        }
        fen
    }

    pub fn is_king_side_castling_allowed(&self, turn: Color) -> bool {
        self.rights
            & match turn {
                Color::White => CastlingRights::WHITE_KINGSIDE,
                Color::Black => CastlingRights::BLACK_KINGSIDE,
            }
            > 0
    }

    pub fn is_queen_side_castling_allowed(&self, turn: Color) -> bool {
        self.rights
            & match turn {
                Color::White => CastlingRights::WHITE_QUEENSIDE,
                Color::Black => CastlingRights::BLACK_QUEENSIDE,
            }
            > 0
    }
}
