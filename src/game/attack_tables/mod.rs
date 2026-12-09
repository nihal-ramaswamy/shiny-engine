use crate::{
    dto::{
        board::Board,
        color::Color,
        direction::Direction,
        square::{Square, SquareValue},
    },
    utils::consts::RANDOM_SEED,
};
use rand::{RngExt, SeedableRng, rngs::StdRng};

pub mod bishop;
pub mod king;
pub mod knight;
pub mod pawn;
pub mod queen;
pub mod rook;

/// Build every attack table that isn't computed at compile time.
pub fn init() {
    rook::RookAttacks::init();
    bishop::BishopAttacks::init();
}

/// Everything a magic lookup needs, kept together so a lookup reads one static
/// (one LazyLock check) and one flat array (one pointer to follow).
pub struct MagicTable {
    masks: [Board; 64],
    magics: [u64; 64],
    shift: usize,
    /// Entries per square (2^relevant bits)
    size: usize,
    /// 64 * size entries; square `sq` uses `attacks[sq * size..(sq + 1) * size]`
    attacks: Box<[Board]>,
}

impl MagicTable {
    #[inline]
    pub fn lookup(&self, sq: usize, occupancy: Board) -> Board {
        let index = ((occupancy.board & self.masks[sq].board).wrapping_mul(self.magics[sq])
            >> self.shift) as usize;
        self.attacks[sq * self.size + index]
    }
}

pub trait PieceAttacks {
    fn attacks(sq: SquareValue, occupancy: Board, turn: Color) -> Board;
}

pub trait SlidingAttacks {
    fn get_directions() -> &'static [Direction];

    fn slow_attacks(square: Square, blocker: Board) -> Board {
        let mut attack_board = Board::empty_board();

        let sq = square.get_square().value;
        let directions = Self::get_directions();

        let mut d = 0;
        while d < directions.len() {
            let mut temp_sq = sq;
            let direction = directions[d];
            let mut temp_square = SquareValue::to_square(temp_sq);

            loop {
                if Board::is_next_square_out_of_bounds(temp_square, direction) {
                    break;
                }

                temp_sq = SquareValue::get_shift(temp_sq, direction);
                temp_square = SquareValue::to_square(temp_sq);
                attack_board = attack_board.set_index(temp_square.get_square());

                if blocker.is_index_set(temp_square.get_square()) {
                    break;
                }
            }

            d += 1;
        }

        attack_board
    }

    fn ray_check(current_sq: u8, direction: Direction) -> bool {
        let mut count = 0;
        let mut temp_sq = current_sq;

        while !Board::is_next_square_out_of_bounds(SquareValue::to_square(temp_sq), direction) {
            count += 1;
            temp_sq = SquareValue::get_shift(temp_sq, direction);
        }

        count == 0
    }

    fn get_index(
        sq: SquareValue,
        occupancy: Board,
        mask: &[Board; 64],
        magic: &[u64; 64],
        shift: usize,
    ) -> usize {
        ((occupancy.board & mask[sq.value as usize].board).wrapping_mul(magic[sq.value as usize])
            >> shift) as usize
    }

    fn magic_works(
        candidate: u64,
        blockers: &[Board],
        attacks: &[Board],
        bit_shifts: usize,
    ) -> bool {
        let mut i = 0;
        // 2^12 slots: enough for a rook (12 relevant bits); a bishop uses at most 2^9 of them
        let mut magic_table: [Board; 4096] = [Board::empty_board(); 4096];

        while i < blockers.len() {
            let blocker = blockers[i];

            let index = ((blocker.board).wrapping_mul(candidate) >> bit_shifts) as usize;
            if magic_table[index] == Board::empty_board() {
                magic_table[index] = attacks[i];
            } else if attacks[i] != magic_table[index] {
                return false;
            }
            i += 1;
        }

        true
    }

    /// Carry Rippler Algorithm to generate subsets
    fn generate_subsets(mask: Board) -> Vec<Board> {
        let mut subsets = Vec::with_capacity(1 << mask.board.count_ones());
        let mut subset = 0u64;
        loop {
            subsets.push(Board { board: subset });
            subset = subset.wrapping_sub(mask.board) & mask.board;
            if subset == 0 {
                break;
            }
        }
        subsets
    }

    fn generate_magics(mask: &[Board; 64], bit_shifts: usize) -> [u64; 64] {
        let mut magics = [0u64; 64];
        let mut rng = StdRng::seed_from_u64(RANDOM_SEED);

        for sq in 0..64usize {
            let mask = mask[sq];

            // 1. every blocker pattern for this square
            let blockers = Self::generate_subsets(mask);

            // 2. the correct answer for each pattern
            let square = SquareValue::to_square(sq as u8);
            let attacks: Vec<Board> = blockers
                .iter()
                .map(|&b| Self::slow_attacks(square, b))
                .collect();

            // 3. try candidates until one works for every pattern
            loop {
                let candidate = rng.random::<u64>() & rng.random::<u64>() & rng.random::<u64>();
                if Self::magic_works(candidate, &blockers, &attacks, bit_shifts) {
                    magics[sq] = candidate;
                    break;
                }
            }
        }

        magics
    }

    fn generate_masks() -> [Board; 64] {
        let mut masks: [Board; 64] = [Board::empty_board(); 64];

        let mut sq = 0;

        let directions = Self::get_directions();

        while sq < 64 {
            let mut board: Board = Board::empty_board();

            let mut d = 0;

            while d < directions.len() {
                let direction = directions[d];
                let mut temp_sq = sq;

                loop {
                    if Board::is_next_square_out_of_bounds(
                        SquareValue::to_square(temp_sq),
                        direction,
                    ) {
                        break;
                    }

                    temp_sq = SquareValue::get_shift(temp_sq, direction);
                    if Self::ray_check(temp_sq, direction) {
                        break;
                    }
                    board = board.set_index(SquareValue::to_square(temp_sq).get_square());
                }

                d += 1;
            }

            masks[sq as usize] = board;

            sq += 1;
        }

        masks
    }

    /// Builds the lookup table for one slider: for every square and every blocker
    /// pattern on its mask, the attacks stored at that pattern's magic index.
    fn generate_attack_table(
        mask: &[Board; 64],
        magics: &[u64; 64],
        magic_size: usize,
        bit_shifts: usize,
    ) -> MagicTable {
        // one flat array: the entries for square `sq` start at `sq * magic_size`
        let mut attacks = vec![Board::empty_board(); 64 * magic_size];

        for sq in 0..64usize {
            // 1. every blocker pattern for this square
            let blockers: Vec<Board> = Self::generate_subsets(mask[sq]);

            // 2. the correct answer for each pattern, stored at its magic index
            let square = SquareValue::to_square(sq as u8);
            for blocker in blockers {
                let index = (blocker.board.wrapping_mul(magics[sq]) >> bit_shifts) as usize;
                attacks[sq * magic_size + index] = Self::slow_attacks(square, blocker);
            }
        }

        MagicTable {
            masks: *mask,
            magics: *magics,
            shift: bit_shifts,
            size: magic_size,
            attacks: attacks.into_boxed_slice(),
        }
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    //! Small helpers shared by the slider tests: an independent reference and a test board generator.

    /// Rook directions as (rank step, file step).
    pub const ROOK_STEPS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    /// Bishop directions as (rank step, file step).
    pub const BISHOP_STEPS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

    /// Attacks from `square`, walking each direction until the edge or the first occupied square (included).
    pub fn reference_attacks(square: u8, occupancy: u64, steps: &[(i32, i32)]) -> u64 {
        let (rank, file) = ((square / 8) as i32, (square % 8) as i32);
        let mut attacks = 0u64;
        for &(dr, df) in steps {
            let (mut r, mut f) = (rank + dr, file + df);
            while (0..8).contains(&r) && (0..8).contains(&f) {
                let bit = 1u64 << (r * 8 + f);
                attacks |= bit;
                if occupancy & bit != 0 {
                    break;
                }
                r += dr;
                f += df;
            }
        }
        attacks
    }

    /// Relevant-blocker mask: each ray without its last square.
    pub fn reference_mask(square: u8, steps: &[(i32, i32)]) -> u64 {
        let (rank, file) = ((square / 8) as i32, (square % 8) as i32);
        let mut mask = 0u64;
        for &(dr, df) in steps {
            let (mut r, mut f) = (rank + dr, file + df);
            while (0..8).contains(&(r + dr)) && (0..8).contains(&(f + df)) {
                mask |= 1u64 << (r * 8 + f);
                r += dr;
                f += df;
            }
        }
        mask
    }

    /// Deterministic test boards: sparse, medium and dense, plus empty and full.
    pub fn test_boards(count: usize) -> Vec<u64> {
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut boards = vec![0, u64::MAX];
        for _ in 0..count {
            let (a, b, c) = (next(), next(), next());
            boards.extend([a & b & c, a & b, a]);
        }
        boards
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::{bishop::BishopAttacks, rook::RookAttacks};

    #[test]
    fn subsets_of_a_small_mask_in_order() {
        // mask with bits 1 and 3: counts 00, 01, 10, 11 over those two bits
        let subsets: Vec<u64> = RookAttacks::generate_subsets(Board { board: 0b1010 })
            .iter()
            .map(|b| b.board)
            .collect();
        assert_eq!(subsets, vec![0b0000, 0b0010, 0b1000, 0b1010]);
    }

    #[test]
    fn subsets_of_an_empty_mask() {
        let subsets = RookAttacks::generate_subsets(Board::empty_board());
        assert_eq!(subsets, vec![Board::empty_board()]);
    }

    #[test]
    fn subsets_of_a_rook_mask_are_complete() {
        let mask = 0x0001_0101_0101_017Eu64; // rook on a1: a2-a7, b1-g1
        let subsets = RookAttacks::generate_subsets(Board { board: mask });
        assert_eq!(subsets.len(), 4096);
        assert_eq!(subsets[0], Board::empty_board());
        let unique: std::collections::HashSet<u64> = subsets.iter().map(|b| b.board).collect();
        assert_eq!(unique.len(), 4096);
        assert!(subsets.iter().all(|b| b.board & !mask == 0));
    }

    #[test]
    fn magic_works_accepts_harmless_collisions() {
        // candidate 0 sends every pattern to index 0; fine when all answers are the same
        let blockers = [Board { board: 1 }, Board { board: 2 }, Board { board: 4 }];
        let same = [Board { board: 7 }; 3];
        assert!(RookAttacks::magic_works(0, &blockers, &same, 52));
    }

    #[test]
    fn magic_works_rejects_harmful_collisions() {
        let blockers = [Board { board: 1 }, Board { board: 2 }];
        let different = [Board { board: 7 }, Board { board: 8 }];
        assert!(!RookAttacks::magic_works(0, &blockers, &different, 52));
    }

    #[test]
    fn magic_works_accepts_patterns_in_separate_slots() {
        // with a 1-bit index (shift 63) and magic 1: blocker 0 -> slot 0, blocker 1<<63 -> slot 1
        let blockers = [Board { board: 0 }, Board { board: 1 << 63 }];
        let different = [Board { board: 7 }, Board { board: 8 }];
        assert!(RookAttacks::magic_works(1, &blockers, &different, 63));
    }

    #[test]
    fn get_index_ignores_pieces_outside_the_mask() {
        let mut masks = [Board::empty_board(); 64];
        let mut magics = [0u64; 64];
        masks[0] = Board { board: 0b1010 };
        magics[0] = 0x0123_4567_89AB_CDEF;
        let a1 = Square::A1.get_square();
        let inside = Board { board: 0b1000 };
        let with_outside = Board {
            board: 0b1000 | 0xFF00_0000_0000_0000 | 0b0101,
        };
        assert_eq!(
            RookAttacks::get_index(a1, inside, &masks, &magics, 52),
            RookAttacks::get_index(a1, with_outside, &masks, &magics, 52)
        );
    }

    #[test]
    fn ray_check_is_true_only_on_the_last_square() {
        use Direction::*;
        let v = |s: Square| s.get_square().value;
        assert!(RookAttacks::ray_check(v(Square::E8), North));
        assert!(!RookAttacks::ray_check(v(Square::E7), North));
        assert!(RookAttacks::ray_check(v(Square::H4), East));
        assert!(!RookAttacks::ray_check(v(Square::G4), East));
        assert!(BishopAttacks::ray_check(v(Square::H3), NorthEast)); // ends on the h-file
        assert!(BishopAttacks::ray_check(v(Square::C8), NorthEast)); // ends on rank 8
        assert!(!BishopAttacks::ray_check(v(Square::G7), NorthEast));
        assert!(BishopAttacks::ray_check(v(Square::A1), SouthWest));
    }

    #[test]
    fn init_can_be_called_more_than_once() {
        init();
        init();
        let a1 = Square::A1.get_square();
        assert_ne!(
            RookAttacks::attacks(a1, Board::empty_board(), Color::White).board,
            0
        );
        assert_ne!(
            BishopAttacks::attacks(a1, Board::empty_board(), Color::White).board,
            0
        );
    }
}
