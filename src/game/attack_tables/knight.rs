use crate::{
    dto::{board::Board, color::Color, direction::Direction, square::SquareValue},
    game::attack_tables::PieceAttacks,
};

#[derive(Default)]
pub struct KnightAttacks;

const KNIGHT_ATTACKS: [Board; 64] = KnightAttacks::generate_attack_table();

impl KnightAttacks {
    const fn generate_attack_table() -> [Board; 64] {
        let mut table = [Board::empty_board(); 64];

        let mut sq = 0;

        while sq < 64 {
            let sq_value = SquareValue::to_square(sq).get_square();
            let board = Board::empty_board().set_index(sq_value);

            // Directions: N + NE, N + NW, S + SE, S + SW, E + NE, E + SE, W + NW, W + SW
            let attack_board = Board {
                board: board
                    .shift(Direction::North)
                    .shift(Direction::NorthEast)
                    .board
                    | board
                        .shift(Direction::North)
                        .shift(Direction::NorthWest)
                        .board
                    | board
                        .shift(Direction::South)
                        .shift(Direction::SouthEast)
                        .board
                    | board
                        .shift(Direction::South)
                        .shift(Direction::SouthWest)
                        .board
                    | board
                        .shift(Direction::East)
                        .shift(Direction::NorthEast)
                        .board
                    | board
                        .shift(Direction::East)
                        .shift(Direction::SouthEast)
                        .board
                    | board
                        .shift(Direction::West)
                        .shift(Direction::NorthWest)
                        .board
                    | board
                        .shift(Direction::West)
                        .shift(Direction::SouthWest)
                        .board,
            };

            table[sq as usize] = attack_board;
            sq += 1;
        }

        table
    }
}

impl PieceAttacks for KnightAttacks {
    fn attacks(sq: SquareValue, _occupancy: Board, _turn: Color) -> Board {
        KNIGHT_ATTACKS[sq.value as usize]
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

    fn knight(s: Square) -> u64 {
        KnightAttacks::attacks(sq(s), Board::empty_board(), Color::White).board
    }

    #[test]
    fn total_attacks() {
        let total: u32 = KNIGHT_ATTACKS.iter().map(|b| b.board.count_ones()).sum();
        assert_eq!(total, 336);
    }

    #[test]
    fn centre_square_has_eight() {
        assert_eq!(
            knight(Square::D4),
            squares(&[
                Square::C6,
                Square::E6,
                Square::F5,
                Square::F3,
                Square::E2,
                Square::C2,
                Square::B3,
                Square::B5,
            ])
        );
    }

    #[test]
    fn corners() {
        assert_eq!(knight(Square::A1), squares(&[Square::B3, Square::C2]));
        assert_eq!(knight(Square::H1), squares(&[Square::G3, Square::F2]));
        assert_eq!(knight(Square::A8), squares(&[Square::B6, Square::C7]));
        assert_eq!(knight(Square::H8), squares(&[Square::G6, Square::F7]));
    }

    #[test]
    fn edges_do_not_wrap() {
        // b-file and g-file: the two-file jump towards the edge must not wrap around
        assert_eq!(
            knight(Square::B1),
            squares(&[Square::A3, Square::C3, Square::D2])
        );
        assert_eq!(
            knight(Square::G1),
            squares(&[Square::E2, Square::F3, Square::H3])
        );
        assert_eq!(
            knight(Square::H4),
            squares(&[Square::G6, Square::F5, Square::F3, Square::G2])
        );
        assert_eq!(
            knight(Square::A5),
            squares(&[Square::B7, Square::C6, Square::C4, Square::B3])
        );
        assert_eq!(
            knight(Square::G7),
            squares(&[Square::E8, Square::E6, Square::F5, Square::H5])
        );
    }

    #[test]
    fn attack_counts_by_square() {
        // number of targets: 2 in corners, up to 8 in the centre
        let cases = [
            (Square::A1, 2),
            (Square::B1, 3),
            (Square::C1, 4),
            (Square::B2, 4),
            (Square::C2, 6),
            (Square::C3, 8),
            (Square::E5, 8),
            (Square::H6, 4),
        ];
        for (s, n) in cases {
            assert_eq!(knight(s).count_ones(), n, "{s:?}");
        }
    }

    #[test]
    fn symmetric() {
        // if a knight on X attacks Y, a knight on Y attacks X
        for a in 0..64u8 {
            for b in 0..64u8 {
                let ab = KNIGHT_ATTACKS[a as usize].board & (1 << b) != 0;
                let ba = KNIGHT_ATTACKS[b as usize].board & (1 << a) != 0;
                assert_eq!(ab, ba, "{a} / {b}");
            }
        }
    }

    #[test]
    fn every_square_matches_jump_rule() {
        let jumps = [
            (2, 1),
            (2, -1),
            (-2, 1),
            (-2, -1),
            (1, 2),
            (1, -2),
            (-1, 2),
            (-1, -2),
        ];
        for index in 0..64u8 {
            let (rank, file) = ((index / 8) as i32, (index % 8) as i32);
            let mut expected = 0u64;
            for (dr, df) in jumps {
                let (r, f) = (rank + dr, file + df);
                if (0..8).contains(&r) && (0..8).contains(&f) {
                    expected |= 1 << (r * 8 + f);
                }
            }
            let s = SquareValue::to_square(index);
            assert_eq!(knight(s), expected, "{s:?}");
        }
    }

    #[test]
    fn occupancy_and_colour_are_ignored() {
        let full = Board { board: u64::MAX };
        assert_eq!(
            KnightAttacks::attacks(sq(Square::E4), full, Color::Black).board,
            knight(Square::E4)
        );
    }
}
