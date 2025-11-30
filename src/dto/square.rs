use std::fmt::Display;

use crate::dto::{file::File, rank::Rank};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct SquareValue {
    pub square: Square,
    pub value: u8,
}

impl SquareValue {
    pub fn new(square: Square) -> Self {
        let value: u8 = match square {
            Square::A1 => 0,
            Square::B1 => 1,
            Square::C1 => 2,
            Square::D1 => 3,
            Square::E1 => 4,
            Square::F1 => 5,
            Square::G1 => 6,
            Square::H1 => 7,

            Square::A2 => 8,
            Square::B2 => 9,
            Square::C2 => 10,
            Square::D2 => 11,
            Square::E2 => 12,
            Square::F2 => 13,
            Square::G2 => 14,
            Square::H2 => 15,

            Square::A3 => 16,
            Square::B3 => 17,
            Square::C3 => 18,
            Square::D3 => 19,
            Square::E3 => 20,
            Square::F3 => 21,
            Square::G3 => 22,
            Square::H3 => 23,

            Square::A4 => 24,
            Square::B4 => 25,
            Square::C4 => 26,
            Square::D4 => 27,
            Square::E4 => 28,
            Square::F4 => 29,
            Square::G4 => 30,
            Square::H4 => 31,

            Square::A5 => 32,
            Square::B5 => 33,
            Square::C5 => 34,
            Square::D5 => 35,
            Square::E5 => 36,
            Square::F5 => 37,
            Square::G5 => 38,
            Square::H5 => 39,

            Square::A6 => 40,
            Square::B6 => 41,
            Square::C6 => 42,
            Square::D6 => 43,
            Square::E6 => 44,
            Square::F6 => 45,
            Square::G6 => 46,
            Square::H6 => 47,

            Square::A7 => 48,
            Square::B7 => 49,
            Square::C7 => 50,
            Square::D7 => 51,
            Square::E7 => 52,
            Square::F7 => 53,
            Square::G7 => 54,
            Square::H7 => 55,

            Square::A8 => 56,
            Square::B8 => 57,
            Square::C8 => 58,
            Square::D8 => 59,
            Square::E8 => 60,
            Square::F8 => 61,
            Square::G8 => 62,
            Square::H8 => 63,

            Square::Empty => u8::MAX,
            Square::SIZE => 64,
        };
        SquareValue { square, value }
    }
}

#[rustfmt::skip]
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum Square {
    A1, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8,

    #[default]
    Empty,
    SIZE,
}

impl Square {
    pub fn get_square_value(&self) -> SquareValue {
        SquareValue::new(*self)
    }

    pub fn get_square(value: u8) -> Square {
        match value {
            0 => Square::A1,
            1 => Square::B1,
            2 => Square::C1,
            3 => Square::D1,
            4 => Square::E1,
            5 => Square::F1,
            6 => Square::G1,
            7 => Square::H1,

            8 => Square::A2,
            9 => Square::B2,
            10 => Square::C2,
            11 => Square::D2,
            12 => Square::E2,
            13 => Square::F2,
            14 => Square::G2,
            15 => Square::H2,

            16 => Square::A3,
            17 => Square::B3,
            18 => Square::C3,
            19 => Square::D3,
            20 => Square::E3,
            21 => Square::F3,
            22 => Square::G3,
            23 => Square::H3,

            24 => Square::A4,
            25 => Square::B4,
            26 => Square::C4,
            27 => Square::D4,
            28 => Square::E4,
            29 => Square::F4,
            30 => Square::G4,
            31 => Square::H4,

            32 => Square::A5,
            33 => Square::B5,
            34 => Square::C5,
            35 => Square::D5,
            36 => Square::E5,
            37 => Square::F5,
            38 => Square::G5,
            39 => Square::H5,

            40 => Square::A6,
            41 => Square::B6,
            42 => Square::C6,
            43 => Square::D6,
            44 => Square::E6,
            45 => Square::F6,
            46 => Square::G6,
            47 => Square::H6,

            48 => Square::A7,
            49 => Square::B7,
            50 => Square::C7,
            51 => Square::D7,
            52 => Square::E7,
            53 => Square::F7,
            54 => Square::G7,
            55 => Square::H7,

            56 => Square::A8,
            57 => Square::B8,
            58 => Square::C8,
            59 => Square::D8,
            60 => Square::E8,
            61 => Square::F8,
            62 => Square::G8,
            63 => Square::H8,

            _ => Square::Empty,
        }
    }

    pub fn get_rank(&self) -> Rank {
        match self {
            Square::A1 => Rank::Rank1,
            Square::B1 => Rank::Rank1,
            Square::C1 => Rank::Rank1,
            Square::D1 => Rank::Rank1,
            Square::E1 => Rank::Rank1,
            Square::F1 => Rank::Rank1,
            Square::G1 => Rank::Rank1,
            Square::H1 => Rank::Rank1,

            Square::A2 => Rank::Rank2,
            Square::B2 => Rank::Rank2,
            Square::C2 => Rank::Rank2,
            Square::D2 => Rank::Rank2,
            Square::E2 => Rank::Rank2,
            Square::F2 => Rank::Rank2,
            Square::G2 => Rank::Rank2,
            Square::H2 => Rank::Rank2,

            Square::A3 => Rank::Rank3,
            Square::B3 => Rank::Rank3,
            Square::C3 => Rank::Rank3,
            Square::D3 => Rank::Rank3,
            Square::E3 => Rank::Rank3,
            Square::F3 => Rank::Rank3,
            Square::G3 => Rank::Rank3,
            Square::H3 => Rank::Rank3,

            Square::A4 => Rank::Rank4,
            Square::B4 => Rank::Rank4,
            Square::C4 => Rank::Rank4,
            Square::D4 => Rank::Rank4,
            Square::E4 => Rank::Rank4,
            Square::F4 => Rank::Rank4,
            Square::G4 => Rank::Rank4,
            Square::H4 => Rank::Rank4,

            Square::A5 => Rank::Rank5,
            Square::B5 => Rank::Rank5,
            Square::C5 => Rank::Rank5,
            Square::D5 => Rank::Rank5,
            Square::E5 => Rank::Rank5,
            Square::F5 => Rank::Rank5,
            Square::G5 => Rank::Rank5,
            Square::H5 => Rank::Rank5,

            Square::A6 => Rank::Rank6,
            Square::B6 => Rank::Rank6,
            Square::C6 => Rank::Rank6,
            Square::D6 => Rank::Rank6,
            Square::E6 => Rank::Rank6,
            Square::F6 => Rank::Rank6,
            Square::G6 => Rank::Rank6,
            Square::H6 => Rank::Rank6,

            Square::A7 => Rank::Rank7,
            Square::B7 => Rank::Rank7,
            Square::C7 => Rank::Rank7,
            Square::D7 => Rank::Rank7,
            Square::E7 => Rank::Rank7,
            Square::F7 => Rank::Rank7,
            Square::G7 => Rank::Rank7,
            Square::H7 => Rank::Rank7,

            Square::A8 => Rank::Rank8,
            Square::B8 => Rank::Rank8,
            Square::C8 => Rank::Rank8,
            Square::D8 => Rank::Rank8,
            Square::E8 => Rank::Rank8,
            Square::F8 => Rank::Rank8,
            Square::G8 => Rank::Rank8,
            Square::H8 => Rank::Rank8,

            _ => Rank::RankNone,
        }
    }

    pub fn get_file(&self) -> File {
        match self {
            Square::A1 => File::A,
            Square::B1 => File::B,
            Square::C1 => File::C,
            Square::D1 => File::D,
            Square::E1 => File::E,
            Square::F1 => File::F,
            Square::G1 => File::G,
            Square::H1 => File::H,

            Square::A2 => File::A,
            Square::B2 => File::B,
            Square::C2 => File::C,
            Square::D2 => File::D,
            Square::E2 => File::E,
            Square::F2 => File::F,
            Square::G2 => File::G,
            Square::H2 => File::H,

            Square::A3 => File::A,
            Square::B3 => File::B,
            Square::C3 => File::C,
            Square::D3 => File::D,
            Square::E3 => File::E,
            Square::F3 => File::F,
            Square::G3 => File::G,
            Square::H3 => File::H,

            Square::A4 => File::A,
            Square::B4 => File::B,
            Square::C4 => File::C,
            Square::D4 => File::D,
            Square::E4 => File::E,
            Square::F4 => File::F,
            Square::G4 => File::G,
            Square::H4 => File::H,

            Square::A5 => File::A,
            Square::B5 => File::B,
            Square::C5 => File::C,
            Square::D5 => File::D,
            Square::E5 => File::E,
            Square::F5 => File::F,
            Square::G5 => File::G,
            Square::H5 => File::H,

            Square::A6 => File::A,
            Square::B6 => File::B,
            Square::C6 => File::C,
            Square::D6 => File::D,
            Square::E6 => File::E,
            Square::F6 => File::F,
            Square::G6 => File::G,
            Square::H6 => File::H,

            Square::A7 => File::A,
            Square::B7 => File::B,
            Square::C7 => File::C,
            Square::D7 => File::D,
            Square::E7 => File::E,
            Square::F7 => File::F,
            Square::G7 => File::G,
            Square::H7 => File::H,

            Square::A8 => File::A,
            Square::B8 => File::B,
            Square::C8 => File::C,
            Square::D8 => File::D,
            Square::E8 => File::E,
            Square::F8 => File::F,
            Square::G8 => File::G,
            Square::H8 => File::H,

            _ => File::FileNone,
        }
    }

    pub fn get_index(&self) -> u64 {
        match self {
            Square::A1 => 0,
            Square::B1 => 1,
            Square::C1 => 2,
            Square::D1 => 3,
            Square::E1 => 4,
            Square::F1 => 5,
            Square::G1 => 6,
            Square::H1 => 7,

            Square::A2 => 8,
            Square::B2 => 9,
            Square::C2 => 10,
            Square::D2 => 11,
            Square::E2 => 12,
            Square::F2 => 13,
            Square::G2 => 14,
            Square::H2 => 15,

            Square::A3 => 16,
            Square::B3 => 17,
            Square::C3 => 18,
            Square::D3 => 19,
            Square::E3 => 20,
            Square::F3 => 21,
            Square::G3 => 22,
            Square::H3 => 23,

            Square::A4 => 24,
            Square::B4 => 25,
            Square::C4 => 26,
            Square::D4 => 27,
            Square::E4 => 28,
            Square::F4 => 29,
            Square::G4 => 30,
            Square::H4 => 31,

            Square::A5 => 32,
            Square::B5 => 33,
            Square::C5 => 34,
            Square::D5 => 35,
            Square::E5 => 36,
            Square::F5 => 37,
            Square::G5 => 38,
            Square::H5 => 39,

            Square::A6 => 40,
            Square::B6 => 41,
            Square::C6 => 42,
            Square::D6 => 43,
            Square::E6 => 44,
            Square::F6 => 45,
            Square::G6 => 46,
            Square::H6 => 47,

            Square::A7 => 48,
            Square::B7 => 49,
            Square::C7 => 50,
            Square::D7 => 51,
            Square::E7 => 52,
            Square::F7 => 53,
            Square::G7 => 54,
            Square::H7 => 55,

            Square::A8 => 56,
            Square::B8 => 57,
            Square::C8 => 58,
            Square::D8 => 59,
            Square::E8 => 60,
            Square::F8 => 61,
            Square::G8 => 62,
            Square::H8 => 63,

            _ => 0,
        }
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Square::A1 => write!(f, "A1"),
            Square::B1 => write!(f, "B1"),
            Square::C1 => write!(f, "C1"),
            Square::D1 => write!(f, "D1"),
            Square::E1 => write!(f, "E1"),
            Square::F1 => write!(f, "F1"),
            Square::G1 => write!(f, "G1"),
            Square::H1 => write!(f, "H1"),

            Square::A2 => write!(f, "A2"),
            Square::B2 => write!(f, "B2"),
            Square::C2 => write!(f, "C2"),
            Square::D2 => write!(f, "D2"),
            Square::E2 => write!(f, "E2"),
            Square::F2 => write!(f, "F2"),
            Square::G2 => write!(f, "G2"),
            Square::H2 => write!(f, "H2"),

            Square::A3 => write!(f, "A3"),
            Square::B3 => write!(f, "B3"),
            Square::C3 => write!(f, "C3"),
            Square::D3 => write!(f, "D3"),
            Square::E3 => write!(f, "E3"),
            Square::F3 => write!(f, "F3"),
            Square::G3 => write!(f, "G3"),
            Square::H3 => write!(f, "H3"),

            Square::A4 => write!(f, "A4"),
            Square::B4 => write!(f, "B4"),
            Square::C4 => write!(f, "C4"),
            Square::D4 => write!(f, "D4"),
            Square::E4 => write!(f, "E4"),
            Square::F4 => write!(f, "F4"),
            Square::G4 => write!(f, "G4"),
            Square::H4 => write!(f, "H4"),

            Square::A5 => write!(f, "A5"),
            Square::B5 => write!(f, "B5"),
            Square::C5 => write!(f, "C5"),
            Square::D5 => write!(f, "D5"),
            Square::E5 => write!(f, "E5"),
            Square::F5 => write!(f, "F5"),
            Square::G5 => write!(f, "G5"),
            Square::H5 => write!(f, "H5"),

            Square::A6 => write!(f, "A6"),
            Square::B6 => write!(f, "B6"),
            Square::C6 => write!(f, "C6"),
            Square::D6 => write!(f, "D6"),
            Square::E6 => write!(f, "E6"),
            Square::F6 => write!(f, "F6"),
            Square::G6 => write!(f, "G6"),
            Square::H6 => write!(f, "H6"),

            Square::A7 => write!(f, "A7"),
            Square::B7 => write!(f, "B7"),
            Square::C7 => write!(f, "C7"),
            Square::D7 => write!(f, "D7"),
            Square::E7 => write!(f, "E7"),
            Square::F7 => write!(f, "F7"),
            Square::G7 => write!(f, "G7"),
            Square::H7 => write!(f, "H7"),

            Square::A8 => write!(f, "A8"),
            Square::B8 => write!(f, "B8"),
            Square::C8 => write!(f, "C8"),
            Square::D8 => write!(f, "D8"),
            Square::E8 => write!(f, "E8"),
            Square::F8 => write!(f, "F8"),
            Square::G8 => write!(f, "G8"),
            Square::H8 => write!(f, "H8"),

            _ => write!(f, "None"),
        }
    }
}
