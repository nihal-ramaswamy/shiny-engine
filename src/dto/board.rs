use crate::dto::{direction::Direction, file::File, square::SquareValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    pub board: u64,
}

impl Board {
    pub fn shift(&mut self, direction: Direction) {
        self.board = match direction {
            Direction::North => self.board << 8,
            Direction::South => self.board >> 8,
            Direction::East => (self.board & !File::H.get_file_value()) << 1,
            Direction::West => (self.board & !File::A.get_file_value()) >> 1,
            Direction::NorthEast => (self.board & !File::H.get_file_value()) << 9,
            Direction::NorthWest => (self.board & !File::A.get_file_value()) << 7,
            Direction::SouthEast => (self.board & !File::H.get_file_value()) >> 7,
            Direction::SouthWest => (self.board & !File::A.get_file_value()) >> 9,
        };
    }

    pub fn new_at_index(square_value: SquareValue) -> Self {
        Board {
            board: 1 << square_value.value,
        }
    }

    pub fn set_index(&self, square_value: SquareValue) -> Self {
        Board {
            board: self.board | 1 << square_value.value,
        }
    }

    pub fn is_index_set(&self, square_value: SquareValue) -> bool {
        (self.board >> square_value.value) & 1 > 0
    }

    pub fn empty_board() -> Self {
        Self { board: 0 }
    }
}
