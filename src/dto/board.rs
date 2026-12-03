use crate::dto::{
    direction::Direction,
    file::File,
    square::{Square, SquareValue},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Board {
    pub board: u64,
}

impl Board {
    pub const fn shift(&self, direction: Direction) -> Board {
        let board = match direction {
            Direction::North => self.board << 8,
            Direction::South => self.board >> 8,
            Direction::East => (self.board & !File::H.get_file_value()) << 1,
            Direction::West => (self.board & !File::A.get_file_value()) >> 1,
            Direction::NorthEast => (self.board & !File::H.get_file_value()) << 9,
            Direction::NorthWest => (self.board & !File::A.get_file_value()) << 7,
            Direction::SouthEast => (self.board & !File::H.get_file_value()) >> 7,
            Direction::SouthWest => (self.board & !File::A.get_file_value()) >> 9,
        };
        Board { board }
    }

    pub fn new_at_index(square_value: SquareValue) -> Self {
        Board {
            board: 1 << square_value.value,
        }
    }

    pub const fn set_index(&self, square_value: SquareValue) -> Self {
        Board {
            board: self.board | 1 << square_value.value,
        }
    }

    pub const fn clear_index(&self, square_value: SquareValue) -> Self {
        Board {
            board: self.board & !(1 << square_value.value),
        }
    }

    pub const fn is_index_set(&self, square_value: SquareValue) -> bool {
        (self.board >> square_value.value) & 1 > 0
    }

    pub const fn empty_board() -> Self {
        Self { board: 0 }
    }

    /// Returns lowest bit count set
    pub const fn get_square_set(board: Self) -> Square {
        if board.board == 0 {
            return Square::Empty;
        }
        SquareValue::to_square(board.board.trailing_zeros() as u8)
    }

    pub fn is_square_empty(board: Self, sq: Square) -> bool {
        board.board & Board::empty_board().set_index(SquareValue::new(sq)).board == 0
    }

    pub const fn is_next_square_out_of_bounds(sq: Square, direction: Direction) -> bool {
        let temp_sq = sq.get_square().value;

        match direction {
            Direction::East => temp_sq % 8 == 7,
            Direction::West => temp_sq.is_multiple_of(8),
            Direction::North => temp_sq >= SquareValue::new(Square::A8).value,
            Direction::South => temp_sq <= SquareValue::new(Square::H1).value,
            Direction::NorthEast => {
                temp_sq % 8 == 7 || temp_sq >= SquareValue::new(Square::A8).value
            }
            Direction::NorthWest => {
                temp_sq.is_multiple_of(8) || temp_sq >= SquareValue::new(Square::A8).value
            }
            Direction::SouthEast => {
                temp_sq % 8 == 7 || temp_sq <= SquareValue::new(Square::H1).value
            }
            Direction::SouthWest => {
                temp_sq.is_multiple_of(8) || temp_sq <= SquareValue::new(Square::H1).value
            }
        }
    }
}

#[cfg(test)]
mod tests {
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

    fn bit(sq: Square) -> u64 {
        1u64 << sq.get_square().value
    }

    /// The square one step from `index` in a (rank, file) direction, or None off the board.
    fn step(index: u8, dr: i32, df: i32) -> Option<u8> {
        let (r, f) = ((index / 8) as i32 + dr, (index % 8) as i32 + df);
        ((0..8).contains(&r) && (0..8).contains(&f)).then(|| (r * 8 + f) as u8)
    }

    #[test]
    fn shift_from_centre() {
        let e4 = Board {
            board: bit(Square::E4),
        };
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
            assert_eq!(e4.shift(direction).board, bit(expected), "{direction:?}");
        }
    }

    #[test]
    fn shift_every_square_and_direction() {
        // one step, or an empty board when the step would leave the board (no wrap-around)
        for index in 0..64u8 {
            let board = Board {
                board: 1u64 << index,
            };
            for (direction, dr, df) in ALL_DIRECTIONS {
                let expected = step(index, dr, df).map_or(0, |s| 1u64 << s);
                assert_eq!(
                    board.shift(direction).board,
                    expected,
                    "{index} {direction:?}"
                );
            }
        }
    }

    #[test]
    fn shift_whole_files() {
        let file_a = Board {
            board: File::A.get_file_value(),
        };
        let file_h = Board {
            board: File::H.get_file_value(),
        };
        assert_eq!(
            file_a.shift(Direction::East).board,
            File::B.get_file_value()
        );
        assert_eq!(
            file_h.shift(Direction::West).board,
            File::G.get_file_value()
        );
        assert_eq!(file_h.shift(Direction::East).board, 0);
        assert_eq!(file_a.shift(Direction::West).board, 0);
        assert_eq!(file_h.shift(Direction::NorthEast).board, 0);
        assert_eq!(file_a.shift(Direction::SouthWest).board, 0);
    }

    #[test]
    fn set_and_check_index() {
        let empty = Board::empty_board();
        assert_eq!(empty.board, 0);

        let board = empty
            .set_index(Square::A1.get_square())
            .set_index(Square::H8.get_square())
            .set_index(Square::E4.get_square());
        assert_eq!(
            board.board,
            bit(Square::A1) | bit(Square::H8) | bit(Square::E4)
        );
        assert!(board.is_index_set(Square::A1.get_square()));
        assert!(board.is_index_set(Square::E4.get_square()));
        assert!(board.is_index_set(Square::H8.get_square()));
        assert!(!board.is_index_set(Square::E5.get_square()));

        // set_index returns a new board and leaves the original unchanged
        assert_eq!(empty.board, 0);
        // setting a square twice changes nothing
        assert_eq!(board.set_index(Square::E4.get_square()), board);
    }

    #[test]
    fn new_at_index() {
        for index in 0..64u8 {
            let sq = SquareValue::to_square(index).get_square();
            assert_eq!(Board::new_at_index(sq).board, 1u64 << index);
        }
    }

    #[test]
    fn next_square_out_of_bounds_every_square_and_direction() {
        for index in 0..64u8 {
            for (direction, dr, df) in ALL_DIRECTIONS {
                let expected = step(index, dr, df).is_none();
                let got =
                    Board::is_next_square_out_of_bounds(SquareValue::to_square(index), direction);
                assert_eq!(
                    got,
                    expected,
                    "{} {direction:?}",
                    Square::index_to_name(index)
                );
            }
        }
    }

    #[test]
    fn next_square_out_of_bounds_examples() {
        use Direction::*;
        // corners
        assert!(Board::is_next_square_out_of_bounds(Square::H8, NorthEast));
        assert!(Board::is_next_square_out_of_bounds(Square::A1, SouthWest));
        // edges in one direction only
        assert!(Board::is_next_square_out_of_bounds(Square::H4, NorthEast));
        assert!(Board::is_next_square_out_of_bounds(Square::E8, NorthWest));
        assert!(!Board::is_next_square_out_of_bounds(Square::H4, NorthWest));
        assert!(!Board::is_next_square_out_of_bounds(Square::E1, North));
        assert!(Board::is_next_square_out_of_bounds(Square::E1, South));
    }
}
