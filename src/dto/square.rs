use crate::dto::direction::Direction;

/// Square names indexed by bit index (0 = a1 … 63 = h8).
#[rustfmt::skip]
const SQUARE_NAMES: [&str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3",
    "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5",
    "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7",
    "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct SquareValue {
    pub square: Square,
    pub value: u8,
}

/*
     a   b   c   d   e   f   g   h
8 | 56  57  58  59  60  61  62  63
7 | 48  49  50  51  52  53  54  55
6 | 40  41  42  43  44  45  46  47
5 | 32  33  34  35  36  37  38  39
4 | 24  25  26  27  28  29  30  31
3 | 16  17  18  19  20  21  22  23
2 |  8   9  10  11  12  13  14  15
1 |  0   1   2   3   4   5   6   7
 */
impl SquareValue {
    pub const fn new(square: Square) -> SquareValue {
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
            Square::Empty => 64,
            Square::OutOfBoard => 65,
        };
        SquareValue { square, value }
    }

    pub const fn to_square(square: u8) -> Square {
        match square {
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
            64 => Square::Empty,
            _ => Square::OutOfBoard,
        }
    }

    pub fn from_file_and_rank(file: u8, rank: u8) -> SquareValue {
        let value: u8 = rank * 8 + file;
        let square = SquareValue::to_square(value);
        SquareValue { square, value }
    }

    /// It is the callers responsibility to ensure that the shifts result in valid squares
    pub const fn get_shift(sq: u8, direction: Direction) -> u8 {
        match direction {
            Direction::East => sq + 1,
            Direction::West => sq - 1,
            Direction::North => sq + 8,
            Direction::South => sq - 8,
            Direction::NorthEast => sq + 9,
            Direction::NorthWest => sq + 7,
            Direction::SouthEast => sq - 7,
            Direction::SouthWest => sq - 9,
        }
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
    OutOfBoard,
}

impl Square {
    pub const fn get_square(&self) -> SquareValue {
        SquareValue::new(*self)
    }

    /// Square name from a bit index (0 = a1 … 63 = h8), e.g. 28 -> "e4".
    /// Panics if `index` is greater than 63.
    pub fn index_to_name(index: u8) -> &'static str {
        assert!(index < 64, "square index out of range: {index}");
        SQUARE_NAMES[index as usize]
    }

    /// Bit index (0 = a1 … 63 = h8) from a square name, e.g. "e4" -> Some(28).
    /// Returns `None` if `name` is not a valid square such as "a1" … "h8".
    pub fn name_to_index(name: &str) -> Option<u8> {
        SQUARE_NAMES
            .iter()
            .position(|&square_name| square_name == name)
            .map(|index| index as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_to_name_examples() {
        assert_eq!(Square::index_to_name(0), "a1");
        assert_eq!(Square::index_to_name(7), "h1");
        assert_eq!(Square::index_to_name(28), "e4");
        assert_eq!(Square::index_to_name(56), "a8");
        assert_eq!(Square::index_to_name(63), "h8");
    }

    #[test]
    fn name_to_index_examples() {
        assert_eq!(Square::name_to_index("a1"), Some(0));
        assert_eq!(Square::name_to_index("h1"), Some(7));
        assert_eq!(Square::name_to_index("e4"), Some(28));
        assert_eq!(Square::name_to_index("a8"), Some(56));
        assert_eq!(Square::name_to_index("h8"), Some(63));
    }

    #[test]
    fn round_trip_all_squares() {
        for index in 0..64u8 {
            let name = Square::index_to_name(index);
            assert_eq!(Square::name_to_index(name), Some(index), "{name}");
        }
    }

    #[test]
    fn invalid_names() {
        for name in ["", "e", "e44", "i1", "a0", "a9", "E4", "4e", "-"] {
            assert_eq!(Square::name_to_index(name), None, "{name:?}");
        }
    }

    #[test]
    fn square_values() {
        assert_eq!(Square::A1.get_square().value, 0);
        assert_eq!(Square::H1.get_square().value, 7);
        assert_eq!(Square::E4.get_square().value, 28);
        assert_eq!(Square::A8.get_square().value, 56);
        assert_eq!(Square::H8.get_square().value, 63);
        assert_eq!(Square::Empty.get_square().value, 64);
        assert_eq!(Square::OutOfBoard.get_square().value, 65);
    }

    #[test]
    #[should_panic]
    fn index_out_of_range_panics() {
        Square::index_to_name(64);
    }
}

#[cfg(test)]
mod shift_tests {
    use super::*;

    const ALL_DIRECTIONS: [(Direction, i32, i32); 8] = [
        (Direction::North, 1, 0),
        (Direction::South, -1, 0),
        (Direction::East, 0, 1),
        (Direction::West, 0, -1),
        (Direction::NorthEast, 1, 1),
        (Direction::NorthWest, 1, -1),
        (Direction::SouthEast, -1, 1),
        (Direction::SouthWest, -1, -1),
    ];

    #[test]
    fn get_shift_examples() {
        let e4 = Square::E4.get_square().value;
        let cases = [
            (Direction::North, Square::E5),
            (Direction::South, Square::E3),
            (Direction::East, Square::F4),
            (Direction::West, Square::D4),
            (Direction::NorthEast, Square::F5),
            (Direction::NorthWest, Square::D5),
            (Direction::SouthEast, Square::F3),
            (Direction::SouthWest, Square::D3),
        ];
        for (direction, expected) in cases {
            assert_eq!(
                SquareValue::get_shift(e4, direction),
                expected.get_square().value,
                "{direction:?}"
            );
        }
    }

    #[test]
    fn get_shift_matches_rank_and_file_for_every_valid_step() {
        for index in 0..64u8 {
            let (rank, file) = ((index / 8) as i32, (index % 8) as i32);
            for (direction, dr, df) in ALL_DIRECTIONS {
                let (r, f) = (rank + dr, file + df);
                if (0..8).contains(&r) && (0..8).contains(&f) {
                    let expected = (r * 8 + f) as u8;
                    assert_eq!(
                        SquareValue::get_shift(index, direction),
                        expected,
                        "{index} {direction:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn opposite_shifts_cancel_out() {
        let pairs = [
            (Direction::North, Direction::South),
            (Direction::East, Direction::West),
            (Direction::NorthEast, Direction::SouthWest),
            (Direction::NorthWest, Direction::SouthEast),
        ];
        let d4 = Square::D4.get_square().value;
        for (a, b) in pairs {
            assert_eq!(
                SquareValue::get_shift(SquareValue::get_shift(d4, a), b),
                d4,
                "{a:?} / {b:?}"
            );
            assert_eq!(
                SquareValue::get_shift(SquareValue::get_shift(d4, b), a),
                d4,
                "{b:?} / {a:?}"
            );
        }
    }

    #[test]
    fn from_file_and_rank_every_square() {
        for rank in 0..8u8 {
            for file in 0..8u8 {
                let sv = SquareValue::from_file_and_rank(file, rank);
                assert_eq!(sv.value, rank * 8 + file);
                assert_eq!(sv.square, SquareValue::to_square(rank * 8 + file));
            }
        }
        assert_eq!(SquareValue::from_file_and_rank(4, 3).square, Square::E4);
    }
}
