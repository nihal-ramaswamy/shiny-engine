use crate::{
    dto::{board::Board, color::Color, direction::Direction, square::SquareValue},
    game::attack_tables::PieceAttacks,
};

#[derive(Default)]
pub struct PawnAttacks;

const PAWN_ATTACKS: [[Board; 64]; 2] = PawnAttacks::generate_attack_table();

impl PawnAttacks {
    pub const fn generate_attack_table() -> [[Board; 64]; 2] {
        let mut table = [[Board::empty_board(); 64]; 2];

        let mut sq = 0;

        while sq < 64 {
            let sq_value = SquareValue::to_square(sq).get_square();
            let board = Board::empty_board().set_index(sq_value);

            // white -> North East or North West
            let attack_board = Board {
                board: board.shift(Direction::NorthEast).board
                    | board.shift(Direction::NorthWest).board,
            };

            table[0][sq as usize] = attack_board;

            // black
            let attack_board = Board {
                board: board.shift(Direction::SouthEast).board
                    | board.shift(Direction::SouthWest).board,
            };

            table[1][sq as usize] = attack_board;

            sq += 1;
        }

        table
    }
}

impl PieceAttacks for PawnAttacks {
    fn attacks(sq: SquareValue, _occupancy: Board, turn: Color) -> Board {
        PAWN_ATTACKS[if turn == Color::White { 0 } else { 1 }][sq.value as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::square::Square;

    fn sq(s: Square) -> SquareValue {
        s.get_square()
    }

    /// Bitboard with the given squares set.
    fn squares(list: &[Square]) -> u64 {
        list.iter()
            .fold(0, |acc, s| acc | (1u64 << s.get_square().value))
    }

    fn white(s: Square) -> u64 {
        PawnAttacks::attacks(sq(s), Board::empty_board(), Color::White).board
    }

    fn black(s: Square) -> u64 {
        PawnAttacks::attacks(sq(s), Board::empty_board(), Color::Black).board
    }

    #[test]
    fn total_attacks_per_colour() {
        // ranks 1-7 (white) or 2-8 (black): 6 squares with 2 attacks + 2 edge squares with 1, per rank
        let total = |table: &[Board; 64]| table.iter().map(|b| b.board.count_ones()).sum::<u32>();
        assert_eq!(total(&PAWN_ATTACKS[0]), 98);
        assert_eq!(total(&PAWN_ATTACKS[1]), 98);
    }

    #[test]
    fn centre_squares() {
        assert_eq!(white(Square::E4), squares(&[Square::D5, Square::F5]));
        assert_eq!(black(Square::E4), squares(&[Square::D3, Square::F3]));
        assert_eq!(white(Square::D2), squares(&[Square::C3, Square::E3]));
        assert_eq!(black(Square::D7), squares(&[Square::C6, Square::E6]));
    }

    #[test]
    fn edge_files_do_not_wrap() {
        assert_eq!(white(Square::A2), squares(&[Square::B3]));
        assert_eq!(white(Square::H2), squares(&[Square::G3]));
        assert_eq!(black(Square::A7), squares(&[Square::B6]));
        assert_eq!(black(Square::H7), squares(&[Square::G6]));
        assert_eq!(white(Square::H5), squares(&[Square::G6]));
        assert_eq!(black(Square::A4), squares(&[Square::B3]));
    }

    #[test]
    fn no_attacks_off_the_board() {
        for s in [Square::A8, Square::E8, Square::H8] {
            assert_eq!(white(s), 0, "white {s:?}");
        }
        for s in [Square::A1, Square::E1, Square::H1] {
            assert_eq!(black(s), 0, "black {s:?}");
        }
    }

    #[test]
    fn back_rank_entries_for_reverse_lookup() {
        // used by is_square_attacked: "is e1 attacked by a black pawn?" looks up white[e1]
        assert_eq!(white(Square::E1), squares(&[Square::D2, Square::F2]));
        assert_eq!(white(Square::A1), squares(&[Square::B2]));
        assert_eq!(black(Square::E8), squares(&[Square::D7, Square::F7]));
        assert_eq!(black(Square::H8), squares(&[Square::G7]));
    }

    #[test]
    fn every_square_matches_rank_and_file_rule() {
        for index in 0..64u8 {
            let (rank, file) = ((index / 8) as i32, (index % 8) as i32);
            let mut expected_white = 0u64;
            let mut expected_black = 0u64;
            for df in [-1, 1] {
                let f = file + df;
                if !(0..8).contains(&f) {
                    continue;
                }
                if rank + 1 < 8 {
                    expected_white |= 1 << ((rank + 1) * 8 + f);
                }
                if rank > 0 {
                    expected_black |= 1 << ((rank - 1) * 8 + f);
                }
            }
            let s = SquareValue::to_square(index);
            assert_eq!(white(s), expected_white, "white {s:?}");
            assert_eq!(black(s), expected_black, "black {s:?}");
        }
    }

    #[test]
    fn occupancy_is_ignored() {
        let full = Board { board: u64::MAX };
        assert_eq!(
            PawnAttacks::attacks(sq(Square::E4), full, Color::White).board,
            white(Square::E4)
        );
    }
}
