use std::sync::LazyLock;

use crate::{
    dto::{board::Board, direction::Direction, square::SquareValue},
    game::attack_tables::{PieceAttacks, SlidingAttacks},
};

const BISHOP_REQUIRED_BITS: usize = 9;
const BISHOP_MAGIC_SIZE: usize = 1 << BISHOP_REQUIRED_BITS;
const BISHOP_BIT_SHIFTS: usize = 64 - BISHOP_REQUIRED_BITS;

static BISHOP_ATTACKS: LazyLock<Vec<Vec<Board>>> = LazyLock::new(|| {
    BishopAttacks::generate_attack_table(
        &BISHOP_MASK,
        &BISHOP_MAGICS,
        BISHOP_MAGIC_SIZE,
        BISHOP_BIT_SHIFTS,
    )
});
static BISHOP_MAGICS: LazyLock<[u64; 64]> =
    LazyLock::new(|| BishopAttacks::generate_magics(&BISHOP_MASK, BISHOP_BIT_SHIFTS));
static BISHOP_MASK: LazyLock<[Board; 64]> = LazyLock::new(BishopAttacks::generate_masks);

pub struct BishopAttacks {}

impl BishopAttacks {
    pub fn init() {
        LazyLock::force(&BISHOP_ATTACKS);
    }
}

impl PieceAttacks for BishopAttacks {
    fn attacks(sq: SquareValue, occupancy: Board, _turn: bool) -> Board {
        let index = BishopAttacks::get_index(
            sq,
            occupancy,
            &BISHOP_MASK,
            &BISHOP_MAGICS,
            BISHOP_BIT_SHIFTS,
        );
        BISHOP_ATTACKS[sq.value as usize][index]
    }
}

impl SlidingAttacks for BishopAttacks {
    fn get_directions() -> &'static [Direction] {
        &[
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
        BISHOP_STEPS, reference_attacks, reference_mask, test_boards,
    };

    fn squares(list: &[Square]) -> u64 {
        list.iter()
            .fold(0, |acc, s| acc | (1u64 << s.get_square().value))
    }

    fn bishop(s: Square, occupancy: u64) -> u64 {
        BishopAttacks::attacks(s.get_square(), Board { board: occupancy }, true).board
    }

    const START_OCCUPANCY: u64 = 0xFFFF_0000_0000_FFFF;

    // ---------- masks ----------

    #[test]
    fn mask_examples() {
        assert_eq!(
            BISHOP_MASK[0].board,
            squares(&[
                Square::B2,
                Square::C3,
                Square::D4,
                Square::E5,
                Square::F6,
                Square::G7
            ])
        );
        assert_eq!(
            BISHOP_MASK[Square::D4.get_square().value as usize].board,
            squares(&[
                Square::C3,
                Square::B2,
                Square::E5,
                Square::F6,
                Square::G7,
                Square::C5,
                Square::B6,
                Square::E3,
                Square::F2,
            ])
        );
    }

    #[test]
    fn masks_match_reference() {
        for index in 0..64u8 {
            assert_eq!(
                BISHOP_MASK[index as usize].board,
                reference_mask(index, &BISHOP_STEPS),
                "{}",
                Square::index_to_name(index)
            );
        }
    }

    #[test]
    fn masks_never_touch_the_edge() {
        let edges = 0xFF00_0000_0000_00FFu64 | 0x8181_8181_8181_8181;
        assert!(BISHOP_MASK.iter().all(|m| m.board & edges == 0));
    }

    #[test]
    fn mask_sizes() {
        let sizes: Vec<u32> = BISHOP_MASK.iter().map(|m| m.board.count_ones()).collect();
        assert!(sizes.iter().all(|&n| (5..=9).contains(&n)));
        let total: usize = sizes.iter().map(|&n| 1usize << n).sum();
        assert_eq!(total, 5248); // the known total number of bishop blocker patterns
    }

    // ---------- slow_attacks ----------

    #[test]
    fn slow_attacks_examples() {
        let slow = |s: Square, occ: u64| BishopAttacks::slow_attacks(s, Board { board: occ }).board;
        assert_eq!(
            slow(Square::C1, 0),
            squares(&[
                Square::B2,
                Square::A3,
                Square::D2,
                Square::E3,
                Square::F4,
                Square::G5,
                Square::H6
            ])
        );
        assert_eq!(
            slow(Square::C1, START_OCCUPANCY),
            squares(&[Square::B2, Square::D2])
        );
        assert_eq!(
            slow(Square::C1, squares(&[Square::E3])),
            squares(&[Square::B2, Square::A3, Square::D2, Square::E3])
        );
    }

    #[test]
    fn slow_attacks_match_reference() {
        for occupancy in test_boards(300) {
            for index in 0..64u8 {
                let got = BishopAttacks::slow_attacks(
                    SquareValue::to_square(index),
                    Board { board: occupancy },
                );
                assert_eq!(
                    got.board,
                    reference_attacks(index, occupancy, &BISHOP_STEPS),
                    "{index} {occupancy:#x}"
                );
            }
        }
    }

    // ---------- magic lookup ----------

    #[test]
    fn table_shape() {
        assert_eq!(BISHOP_ATTACKS.len(), 64);
        assert!(
            BISHOP_ATTACKS
                .iter()
                .all(|row| row.len() == BISHOP_MAGIC_SIZE)
        );
    }

    #[test]
    fn every_magic_is_valid() {
        for index in 0..64usize {
            let blockers = BishopAttacks::generate_subsets(BISHOP_MASK[index]);
            let square = SquareValue::to_square(index as u8);
            let attacks: Vec<Board> = blockers
                .iter()
                .map(|&b| BishopAttacks::slow_attacks(square, b))
                .collect();
            assert!(
                BishopAttacks::magic_works(
                    BISHOP_MAGICS[index],
                    &blockers,
                    &attacks,
                    BISHOP_BIT_SHIFTS
                ),
                "{}",
                Square::index_to_name(index as u8)
            );
        }
    }

    #[test]
    fn magic_search_is_reproducible() {
        assert_eq!(
            BishopAttacks::generate_magics(&BISHOP_MASK, BISHOP_BIT_SHIFTS),
            *BISHOP_MAGICS
        );
    }

    #[test]
    fn lookup_matches_reference() {
        for occupancy in test_boards(1000) {
            for index in 0..64u8 {
                let got = bishop(SquareValue::to_square(index), occupancy);
                assert_eq!(
                    got,
                    reference_attacks(index, occupancy, &BISHOP_STEPS),
                    "{index} {occupancy:#x}"
                );
            }
        }
    }

    #[test]
    fn lookup_examples() {
        assert_eq!(
            bishop(Square::C1, START_OCCUPANCY),
            squares(&[Square::B2, Square::D2])
        );
        assert_eq!(
            bishop(Square::F8, START_OCCUPANCY),
            squares(&[Square::E7, Square::G7])
        );
        assert_eq!(bishop(Square::D4, 0).count_ones(), 13);
        assert_eq!(bishop(Square::A1, 0).count_ones(), 7);
    }

    #[test]
    fn empty_board_total() {
        let total: u32 = (0..64u8)
            .map(|i| bishop(SquareValue::to_square(i), 0).count_ones())
            .sum();
        assert_eq!(total, 560);
    }

    #[test]
    fn full_board_attacks_only_neighbours() {
        for index in 0..64u8 {
            let got = bishop(SquareValue::to_square(index), u64::MAX);
            assert_eq!(
                got,
                reference_attacks(index, u64::MAX, &BISHOP_STEPS),
                "{index}"
            );
            assert!((1..=4).contains(&got.count_ones()), "{index}");
        }
    }

    #[test]
    fn pieces_off_the_diagonals_are_ignored() {
        let d4 = Square::D4.get_square().value;
        let diagonals = reference_attacks(d4, 0, &BISHOP_STEPS);
        let off = !diagonals & !(1u64 << d4);
        assert_eq!(bishop(Square::D4, off), bishop(Square::D4, 0));
    }
}
