use std::sync::LazyLock;

use crate::{
    dto::{board::Board, color::Color, direction::Direction, square::SquareValue},
    game::attack_tables::{MagicTable, PieceAttacks, SlidingAttacks},
};

const ROOK_REQUIRED_BITS: usize = 12;
const ROOK_MAGIC_SIZE: usize = 1 << ROOK_REQUIRED_BITS;
const ROOK_BIT_SHIFTS: usize = 64 - ROOK_REQUIRED_BITS;

static ROOK_ATTACKS: LazyLock<MagicTable> = LazyLock::new(|| {
    RookAttacks::generate_attack_table(&ROOK_MASK, &ROOK_MAGICS, ROOK_MAGIC_SIZE, ROOK_BIT_SHIFTS)
});
static ROOK_MAGICS: LazyLock<[u64; 64]> =
    LazyLock::new(|| RookAttacks::generate_magics(&ROOK_MASK, ROOK_BIT_SHIFTS));
static ROOK_MASK: LazyLock<[Board; 64]> = LazyLock::new(RookAttacks::generate_masks);

pub struct RookAttacks;

impl RookAttacks {
    pub fn init() {
        LazyLock::force(&ROOK_ATTACKS);
    }
}

impl PieceAttacks for RookAttacks {
    fn attacks(sq: SquareValue, occupancy: Board, _turn: Color) -> Board {
        ROOK_ATTACKS.lookup(sq.value as usize, occupancy)
    }
}

impl SlidingAttacks for RookAttacks {
    fn get_directions() -> &'static [Direction] {
        &[
            Direction::North,
            Direction::East,
            Direction::West,
            Direction::South,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dto::square::Square,
        game::attack_tables::test_support::{
            ROOK_STEPS, reference_attacks, reference_mask, test_boards,
        },
    };

    fn squares(list: &[Square]) -> u64 {
        list.iter()
            .fold(0, |acc, s| acc | (1u64 << s.get_square().value))
    }

    fn rook(s: Square, occupancy: u64) -> u64 {
        RookAttacks::attacks(s.get_square(), Board { board: occupancy }, Color::White).board
    }

    const START_OCCUPANCY: u64 = 0xFFFF_0000_0000_FFFF;

    // ---------- masks ----------

    #[test]
    fn mask_a1() {
        assert_eq!(ROOK_MASK[0].board, 0x0001_0101_0101_017E); // a2-a7, b1-g1
    }

    #[test]
    fn masks_match_reference() {
        for index in 0..64u8 {
            assert_eq!(
                ROOK_MASK[index as usize].board,
                reference_mask(index, &ROOK_STEPS),
                "{}",
                Square::index_to_name(index)
            );
        }
    }

    #[test]
    fn mask_sizes() {
        // 12 in corners, 11 on other edge squares, 10 inside
        for index in 0..64u8 {
            let (rank, file) = (index / 8, index % 8);
            let on_rank_edge = rank == 0 || rank == 7;
            let on_file_edge = file == 0 || file == 7;
            let expected = match (on_rank_edge, on_file_edge) {
                (true, true) => 12,
                (true, false) | (false, true) => 11,
                (false, false) => 10,
            };
            assert_eq!(
                ROOK_MASK[index as usize].board.count_ones(),
                expected,
                "{index}"
            );
        }
    }

    // ---------- slow_attacks ----------

    #[test]
    fn slow_attacks_examples() {
        let slow = |s: Square, occ: u64| RookAttacks::slow_attacks(s, Board { board: occ }).board;
        assert_eq!(
            slow(Square::A1, 0),
            squares(&[
                Square::B1,
                Square::C1,
                Square::D1,
                Square::E1,
                Square::F1,
                Square::G1,
                Square::H1,
                Square::A2,
                Square::A3,
                Square::A4,
                Square::A5,
                Square::A6,
                Square::A7,
                Square::A8,
            ])
        );
        assert_eq!(
            slow(Square::A1, START_OCCUPANCY),
            squares(&[Square::A2, Square::B1])
        );
        // d4 with pieces on d6 and b4: blockers included, nothing past them
        assert_eq!(
            slow(Square::D4, squares(&[Square::D6, Square::B4])),
            squares(&[
                Square::D5,
                Square::D6,
                Square::C4,
                Square::B4,
                Square::E4,
                Square::F4,
                Square::G4,
                Square::H4,
                Square::D3,
                Square::D2,
                Square::D1,
            ])
        );
    }

    #[test]
    fn slow_attacks_match_reference() {
        for occupancy in test_boards(300) {
            for index in 0..64u8 {
                let got = RookAttacks::slow_attacks(
                    SquareValue::to_square(index),
                    Board { board: occupancy },
                );
                assert_eq!(
                    got.board,
                    reference_attacks(index, occupancy, &ROOK_STEPS),
                    "{index} {occupancy:#x}"
                );
            }
        }
    }

    // ---------- magic lookup ----------

    #[test]
    fn table_shape() {
        assert_eq!(ROOK_ATTACKS.size, ROOK_MAGIC_SIZE);
        assert_eq!(ROOK_ATTACKS.attacks.len(), 64 * ROOK_MAGIC_SIZE);
        assert_eq!(ROOK_ATTACKS.masks, *ROOK_MASK);
        assert_eq!(ROOK_ATTACKS.magics, *ROOK_MAGICS);
    }

    #[test]
    fn every_magic_is_valid() {
        for index in 0..64usize {
            let blockers = RookAttacks::generate_subsets(ROOK_MASK[index]);
            let square = SquareValue::to_square(index as u8);
            let attacks: Vec<Board> = blockers
                .iter()
                .map(|&b| RookAttacks::slow_attacks(square, b))
                .collect();
            assert!(
                RookAttacks::magic_works(ROOK_MAGICS[index], &blockers, &attacks, ROOK_BIT_SHIFTS),
                "{}",
                Square::index_to_name(index as u8)
            );
        }
    }

    #[test]
    fn magic_search_is_reproducible() {
        assert_eq!(
            RookAttacks::generate_magics(&ROOK_MASK, ROOK_BIT_SHIFTS),
            *ROOK_MAGICS
        );
    }

    #[test]
    fn lookup_matches_reference() {
        for occupancy in test_boards(1000) {
            for index in 0..64u8 {
                let got = rook(SquareValue::to_square(index), occupancy);
                assert_eq!(
                    got,
                    reference_attacks(index, occupancy, &ROOK_STEPS),
                    "{index} {occupancy:#x}"
                );
            }
        }
    }

    #[test]
    fn lookup_examples() {
        assert_eq!(
            rook(Square::A1, START_OCCUPANCY),
            squares(&[Square::A2, Square::B1])
        );
        assert_eq!(
            rook(Square::H8, START_OCCUPANCY),
            squares(&[Square::H7, Square::G8])
        );
        assert_eq!(rook(Square::E4, 0).count_ones(), 14);
    }

    #[test]
    fn empty_board_total() {
        let total: u32 = (0..64u8)
            .map(|i| rook(SquareValue::to_square(i), 0).count_ones())
            .sum();
        assert_eq!(total, 896);
    }

    #[test]
    fn full_board_attacks_only_neighbours() {
        for index in 0..64u8 {
            let got = rook(SquareValue::to_square(index), u64::MAX);
            assert_eq!(
                got,
                reference_attacks(index, u64::MAX, &ROOK_STEPS),
                "{index}"
            );
            assert!((2..=4).contains(&got.count_ones()), "{index}");
        }
    }

    #[test]
    fn pieces_off_the_rook_lines_are_ignored() {
        // everything except the d-file and the 4th rank
        let off_lines = !(0x0808_0808_0808_0808u64 | 0x0000_0000_FF00_0000);
        assert_eq!(rook(Square::D4, off_lines), rook(Square::D4, 0));
    }

    #[test]
    fn colour_is_ignored() {
        let occ = START_OCCUPANCY;
        let a1 = Square::A1.get_square();
        assert_eq!(
            RookAttacks::attacks(a1, Board { board: occ }, Color::White),
            RookAttacks::attacks(a1, Board { board: occ }, Color::Black)
        );
    }
}
