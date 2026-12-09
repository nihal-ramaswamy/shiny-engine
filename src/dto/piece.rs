use crate::{
    dto::{board::Board, color::Color, square::Square},
    utils::consts,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default, PartialOrd, Ord)]
pub enum Piece {
    WhitePawn,
    WhiteKnight,
    WhiteBishop,
    WhiteRook,
    WhiteQueen,
    WhiteKing,
    BlackPawn,
    BlackKnight,
    BlackBishop,
    BlackRook,
    BlackQueen,
    BlackKing,
    #[default]
    Empty,
}

impl Piece {
    /// FEN letter: uppercase for white, lowercase for black.
    pub fn to_char(&self) -> char {
        match self {
            Piece::WhitePawn => 'P',
            Piece::WhiteKnight => 'N',
            Piece::WhiteBishop => 'B',
            Piece::WhiteRook => 'R',
            Piece::WhiteQueen => 'Q',
            Piece::WhiteKing => 'K',
            Piece::BlackPawn => 'p',
            Piece::BlackKnight => 'n',
            Piece::BlackBishop => 'b',
            Piece::BlackRook => 'r',
            Piece::BlackQueen => 'q',
            Piece::BlackKing => 'k',
            Piece::Empty => '_',
        }
    }

    pub fn get_all_pieces() -> [Self; 12] {
        [
            Piece::WhitePawn,
            Piece::WhiteKnight,
            Piece::WhiteBishop,
            Piece::WhiteRook,
            Piece::WhiteQueen,
            Piece::WhiteKing,
            Piece::BlackPawn,
            Piece::BlackKnight,
            Piece::BlackBishop,
            Piece::BlackRook,
            Piece::BlackQueen,
            Piece::BlackKing,
        ]
    }

    pub fn get_piece_color(&self) -> Color {
        match self {
            Piece::WhitePawn
            | Piece::WhiteKnight
            | Piece::WhiteBishop
            | Piece::WhiteRook
            | Piece::WhiteQueen
            | Piece::WhiteKing => Color::White,

            Piece::BlackPawn
            | Piece::BlackKnight
            | Piece::BlackBishop
            | Piece::BlackRook
            | Piece::BlackQueen
            | Piece::BlackKing => Color::Black,

            Piece::Empty => panic!("No piece found"),
        }
    }

    pub fn get_value(&self) -> i32 {
        match self {
            Piece::WhitePawn | Piece::BlackPawn => 1,
            Piece::WhiteBishop | Piece::BlackBishop | Piece::BlackKnight | Piece::WhiteKnight => 3,
            Piece::BlackRook | Piece::WhiteRook => 5,
            Piece::WhiteQueen | Piece::BlackQueen => 9,
            Piece::BlackKing | Piece::WhiteKing => consts::MATE_VALUE,
            Piece::Empty => 0,
        }
    }

    // Used for zobrist indexing
    pub const fn to_index(&self) -> u8 {
        match self {
            Piece::WhitePawn => 0,
            Piece::WhiteKnight => 1,
            Piece::WhiteBishop => 2,
            Piece::WhiteRook => 3,
            Piece::WhiteQueen => 4,
            Piece::WhiteKing => 5,
            Piece::BlackPawn => 6,
            Piece::BlackKnight => 7,
            Piece::BlackBishop => 8,
            Piece::BlackRook => 9,
            Piece::BlackQueen => 10,
            Piece::BlackKing => 11,
            Piece::Empty => 12,
        }
    }

    pub fn from_index(index: u8) -> Self {
        match index {
            0 => Piece::WhitePawn,
            1 => Piece::WhiteKnight,
            2 => Piece::WhiteBishop,
            3 => Piece::WhiteRook,
            4 => Piece::WhiteQueen,
            5 => Piece::WhiteKing,
            6 => Piece::BlackPawn,
            7 => Piece::BlackKnight,
            8 => Piece::BlackBishop,
            9 => Piece::BlackRook,
            10 => Piece::BlackQueen,
            11 => Piece::BlackKing,
            _ => Piece::Empty,
        }
    }

    pub fn get_second_last_rank_pawns(turn: Color) -> Board {
        Board {
            board: match turn {
                Color::White => 0x00FF_0000_0000_0000, // rank 7
                Color::Black => 0x0000_0000_0000_FF00, // rank 2
            },
        }
    }

    pub fn get_starting_rank_pawns(turn: Color) -> Board {
        Board {
            board: match turn {
                Color::Black => 0x00FF_0000_0000_0000, // rank 7
                Color::White => 0x0000_0000_0000_FF00, // rank 2
            },
        }
    }

    pub fn get_pieces_for_color(turn: Color) -> [Self; 6] {
        if turn == Color::White {
            [
                Piece::WhiteBishop,
                Piece::WhiteKing,
                Piece::WhiteKnight,
                Piece::WhitePawn,
                Piece::WhiteQueen,
                Piece::WhiteRook,
            ]
        } else {
            [
                Piece::BlackBishop,
                Piece::BlackKing,
                Piece::BlackKnight,
                Piece::BlackPawn,
                Piece::BlackQueen,
                Piece::BlackRook,
            ]
        }
    }

    /// Castling side: true -> OO, false -> OOO
    /// Return [[King square, Rook Square, King Final Square, Rook Final Square], [In between squares]]
    ///
    pub fn get_castling_squares(castling_side: bool, turn: Color) -> ([Square; 4], [Square; 3]) {
        if turn == Color::White {
            if castling_side {
                (
                    [Square::E1, Square::H1, Square::G1, Square::F1],
                    [Square::F1, Square::G1, Square::Empty],
                )
            } else {
                (
                    [Square::E1, Square::A1, Square::C1, Square::D1],
                    [Square::D1, Square::C1, Square::B1],
                )
            }
        } else {
            if castling_side {
                (
                    [Square::E8, Square::H8, Square::G8, Square::F8],
                    [Square::F8, Square::G8, Square::Empty],
                )
            } else {
                (
                    [Square::E8, Square::A8, Square::C8, Square::D8],
                    [Square::D8, Square::C8, Square::B8],
                )
            }
        }
    }
}
