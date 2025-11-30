use crate::dto::{
    castling::Castling, color::Color, direction::Direction, file::File, rank::Rank, square::Square,
};

pub mod board_metadata {
    pub struct BoardMetadata {
        pub wpawn_attacks: Vec<u64>,
        pub bpawn_attacks: Vec<u64>,
        pub knight_attacks: Vec<u64>,
        pub bishop_attacks: Vec<u64>,
        pub rook_attacks: Vec<u64>,
        pub queen_attacks: Vec<u64>,
        pub king_attacks: Vec<u64>,
    }
}

pub struct Board {
    pub board: u64,
    pub castling: Vec<Castling>,
    pub en_passant: Option<Square>,
    pub half_moves: u32,
    pub full_moves: u32,
    pub turn: Color,
}

impl Board {
    pub fn shift(board: u64, direction: Direction) -> u64 {
        match direction {
            Direction::North => board << 8,
            Direction::South => board >> 8,
            Direction::East => (board & !File::H.get_file_value()) << 1,
            Direction::West => (board & !File::A.get_file_value()) >> 1,
            Direction::NorthEast => (board & !File::H.get_file_value()) << 9,
            Direction::NorthWest => (board & !File::A.get_file_value()) << 7,
            Direction::SouthEast => (board & !File::H.get_file_value()) >> 9,
            Direction::SouthWest => (board & !File::A.get_file_value()) >> 7,

            Direction::NorthNorth => board << 16,
            Direction::SouthSouth => board >> 16,
        }
    }

    pub fn is_square_last_rank(square: Square) -> bool {
        matches!(
            square,
            Square::A8
                | Square::B8
                | Square::C8
                | Square::D8
                | Square::E8
                | Square::F8
                | Square::G8
                | Square::H8
        ) || matches!(
            square,
            Square::A1
                | Square::B1
                | Square::C1
                | Square::D1
                | Square::E1
                | Square::F1
                | Square::G1
                | Square::H1
        )
    }

    pub fn is_pawn_starting_rank(square: Square, color: Color) -> bool {
        match color {
            Color::White => matches!(
                square,
                Square::A2
                    | Square::B2
                    | Square::C2
                    | Square::D2
                    | Square::E2
                    | Square::F2
                    | Square::G2
                    | Square::H2
            ),
            Color::Black => matches!(
                square,
                Square::A7
                    | Square::B7
                    | Square::C7
                    | Square::D7
                    | Square::E7
                    | Square::F7
                    | Square::G7
                    | Square::H7
            ),
        }
    }

    pub fn get_rank_distance(square1: Square, square2: Square) -> i8 {
        let rank1: Rank = square1.get_rank();
        let rank2: Rank = square2.get_rank();

        assert!(rank1 != Rank::RankNone);
        assert!(rank2 != Rank::RankNone);

        rank1.get_rank_number() - rank2.get_rank_number()
    }

    pub fn get_file_distance(square1: Square, square2: Square) -> i8 {
        let file1: File = square1.get_file();
        let file2: File = square2.get_file();

        assert!(file1 != File::FileNone);
        assert!(file2 != File::FileNone);

        file1.get_file_number() - file2.get_file_number()
    }
}
