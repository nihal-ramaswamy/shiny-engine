use crate::{
    dto::{board::Board, color::Color, direction::Direction, square::SquareValue},
    game::attack_tables::PieceAttacks,
};

#[derive(Default)]
pub struct KingAttacks;

const KING_ATTACKS: [Board; 64] = KingAttacks::generate_attack_table();

impl KingAttacks {
    const fn generate_attack_table() -> [Board; 64] {
        let mut table = [Board::empty_board(); 64];

        let mut sq = 0;

        while sq < 64 {
            // Directions = N, S, E, W, NW, NE, SE, SW

            let sq_value = SquareValue::to_square(sq).get_square();
            let board = Board::empty_board().set_index(sq_value);

            let attack_board = Board {
                board: board.shift(Direction::North).board
                    | board.shift(Direction::South).board
                    | board.shift(Direction::East).board
                    | board.shift(Direction::West).board
                    | board.shift(Direction::NorthEast).board
                    | board.shift(Direction::NorthWest).board
                    | board.shift(Direction::SouthEast).board
                    | board.shift(Direction::SouthWest).board,
            };

            table[sq as usize] = attack_board;

            sq += 1;
        }

        table
    }
}

impl PieceAttacks for KingAttacks {
    fn attacks(sq: SquareValue, _occupancy: Board, _turn: Color) -> Board {
        KING_ATTACKS[sq.value as usize]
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

    fn king(s: Square) -> u64 {
        KingAttacks::attacks(sq(s), Board::empty_board(), Color::White).board
    }

    #[test]
    fn total_attacks() {
        // 4 corners × 3 + 24 edge squares × 5 + 36 inner squares × 8
        let total: u32 = KING_ATTACKS.iter().map(|b| b.board.count_ones()).sum();
        assert_eq!(total, 420);
    }

    #[test]
    fn centre_square_has_eight() {
        assert_eq!(
            king(Square::D4),
            squares(&[
                Square::C3,
                Square::D3,
                Square::E3,
                Square::C4,
                Square::E4,
                Square::C5,
                Square::D5,
                Square::E5,
            ])
        );
    }

    #[test]
    fn corners() {
        assert_eq!(
            king(Square::A1),
            squares(&[Square::A2, Square::B1, Square::B2])
        );
        assert_eq!(
            king(Square::H1),
            squares(&[Square::H2, Square::G1, Square::G2])
        );
        assert_eq!(
            king(Square::A8),
            squares(&[Square::A7, Square::B8, Square::B7])
        );
        assert_eq!(
            king(Square::H8),
            squares(&[Square::H7, Square::G8, Square::G7])
        );
    }

    #[test]
    fn edges_do_not_wrap() {
        assert_eq!(
            king(Square::A4),
            squares(&[Square::A3, Square::A5, Square::B3, Square::B4, Square::B5])
        );
        assert_eq!(
            king(Square::H5),
            squares(&[Square::H4, Square::H6, Square::G4, Square::G5, Square::G6])
        );
        assert_eq!(
            king(Square::D1),
            squares(&[Square::C1, Square::E1, Square::C2, Square::D2, Square::E2])
        );
        assert_eq!(
            king(Square::E8),
            squares(&[Square::D8, Square::F8, Square::D7, Square::E7, Square::F7])
        );
    }

    #[test]
    fn no_castling_squares() {
        // castling is generated in move generation, not stored in the attack table
        for (from, castle) in [
            (Square::E1, Square::G1),
            (Square::E1, Square::C1),
            (Square::E8, Square::G8),
            (Square::E8, Square::C8),
        ] {
            assert_eq!(king(from) & squares(&[castle]), 0, "{from:?} -> {castle:?}");
        }
    }

    #[test]
    fn symmetric() {
        // if a king on X attacks Y, a king on Y attacks X
        for a in 0..64u8 {
            for b in 0..64u8 {
                let ab = KING_ATTACKS[a as usize].board & (1 << b) != 0;
                let ba = KING_ATTACKS[b as usize].board & (1 << a) != 0;
                assert_eq!(ab, ba, "{a} / {b}");
            }
        }
    }

    #[test]
    fn every_square_matches_one_step_rule() {
        for index in 0..64u8 {
            let (rank, file) = ((index / 8) as i32, (index % 8) as i32);
            let mut expected = 0u64;
            for dr in -1..=1 {
                for df in -1..=1 {
                    if (dr, df) == (0, 0) {
                        continue;
                    }
                    let (r, f) = (rank + dr, file + df);
                    if (0..8).contains(&r) && (0..8).contains(&f) {
                        expected |= 1 << (r * 8 + f);
                    }
                }
            }
            let s = SquareValue::to_square(index);
            assert_eq!(king(s), expected, "{s:?}");
        }
    }

    #[test]
    fn occupancy_and_colour_are_ignored() {
        let full = Board { board: u64::MAX };
        assert_eq!(
            KingAttacks::attacks(sq(Square::E4), full, Color::Black).board,
            king(Square::E4)
        );
    }
}
