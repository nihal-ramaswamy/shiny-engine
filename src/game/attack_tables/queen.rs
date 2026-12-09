use crate::{
    dto::{board::Board, color::Color, direction::Direction, square::SquareValue},
    game::attack_tables::{PieceAttacks, SlidingAttacks, bishop::BishopAttacks, rook::RookAttacks},
};

#[derive(Default)]
pub struct QueenAttacks {}

impl PieceAttacks for QueenAttacks {
    fn attacks(sq: SquareValue, occupancy: Board, turn: Color) -> Board {
        Board {
            board: RookAttacks::attacks(sq, occupancy, turn).board
                | BishopAttacks::attacks(sq, occupancy, turn).board,
        }
    }
}

impl SlidingAttacks for QueenAttacks {
    fn get_directions() -> &'static [Direction] {
        &[
            Direction::North,
            Direction::East,
            Direction::West,
            Direction::South,
            Direction::NorthEast,
            Direction::NorthWest,
            Direction::SouthEast,
            Direction::SouthWest,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::square::Square;
    use crate::game::attack_tables::test_support::{
        BISHOP_STEPS, ROOK_STEPS, reference_attacks, test_boards,
    };

    fn squares(list: &[Square]) -> u64 {
        list.iter()
            .fold(0, |acc, s| acc | (1u64 << s.get_square().value))
    }

    fn queen(s: Square, occupancy: u64) -> u64 {
        QueenAttacks::attacks(s.get_square(), Board { board: occupancy }, Color::White).board
    }

    #[test]
    fn equals_rook_plus_bishop() {
        for occupancy in test_boards(500) {
            for index in 0..64u8 {
                let sq = SquareValue::to_square(index).get_square();
                let board = Board { board: occupancy };
                let expected = RookAttacks::attacks(sq, board, Color::White).board
                    | BishopAttacks::attacks(sq, board, Color::White).board;
                assert_eq!(
                    QueenAttacks::attacks(sq, board, Color::White).board,
                    expected,
                    "{index} {occupancy:#x}"
                );
            }
        }
    }

    #[test]
    fn matches_reference() {
        let all_steps: Vec<(i32, i32)> = ROOK_STEPS.iter().chain(&BISHOP_STEPS).copied().collect();
        for occupancy in test_boards(500) {
            for index in 0..64u8 {
                let got = queen(SquareValue::to_square(index), occupancy);
                assert_eq!(
                    got,
                    reference_attacks(index, occupancy, &all_steps),
                    "{index} {occupancy:#x}"
                );
            }
        }
    }

    #[test]
    fn examples() {
        assert_eq!(queen(Square::D4, 0).count_ones(), 27);
        assert_eq!(queen(Square::A1, 0).count_ones(), 21);
        // queen on d1 in the starting position only reaches the neighbouring squares
        assert_eq!(
            queen(Square::D1, 0xFFFF_0000_0000_FFFF),
            squares(&[Square::C1, Square::E1, Square::C2, Square::D2, Square::E2])
        );
    }

    #[test]
    fn empty_board_total() {
        let total: u32 = (0..64u8)
            .map(|i| queen(SquareValue::to_square(i), 0).count_ones())
            .sum();
        assert_eq!(total, 1456); // 896 rook + 560 bishop
    }

    #[test]
    fn full_board_attacks_like_a_king() {
        for index in 0..64u8 {
            let (rank, file) = ((index / 8) as i32, (index % 8) as i32);
            let neighbours = (-1..=1)
                .flat_map(|dr| (-1..=1).map(move |df| (dr, df)))
                .filter(|&(dr, df)| (dr, df) != (0, 0))
                .filter(|&(dr, df)| (0..8).contains(&(rank + dr)) && (0..8).contains(&(file + df)))
                .count() as u32;
            assert_eq!(
                queen(SquareValue::to_square(index), u64::MAX).count_ones(),
                neighbours,
                "{index}"
            );
        }
    }
}
