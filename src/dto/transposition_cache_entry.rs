use crate::dto::moves::Move;

#[derive(Debug, PartialEq, Eq, Default, Copy, Clone)]
pub enum AlphaBetaBound {
    #[default]
    Exact,
    Upper,
    Lower,
}

impl AlphaBetaBound {
    pub fn get_bound(score: i32, alpha: i32, beta: i32) -> Self {
        if score >= beta {
            AlphaBetaBound::Lower
        } else if score <= alpha {
            AlphaBetaBound::Upper
        } else {
            AlphaBetaBound::Exact
        }
    }

    pub fn get_index(&self) -> u8 {
        match self {
            AlphaBetaBound::Exact => 0,
            AlphaBetaBound::Upper => 1,
            AlphaBetaBound::Lower => 2,
        }
    }

    pub fn from_index(value: u8) -> Self {
        if value == 0 {
            AlphaBetaBound::Exact
        } else if value == 1 {
            AlphaBetaBound::Upper
        } else {
            AlphaBetaBound::Lower
        }
    }
}

const MOVE_BITS: usize = 15; // 0 - 15 stores best moves
const SCORE_SHIFT: usize = 16;
const SCORE_BITS: usize = 47; // 16 - 47 stores scores
const DEPTH_SHIFT: usize = 48;
const DEPTH_BITS: usize = 55; // 48 - 55 stores depth
const BOUND_SHIFT: usize = 56;
const BOUND_BITS: usize = 57; // 56 57 stores bound
const AGE_SHIFT: usize = 58;

#[derive(Debug, Default, Copy, Clone)]
pub struct TranspositionCacheEntry {
    // pub key: u64,
    // pub best_move: Option<Move>,
    // pub score: i32,
    // pub depth: u8,
    // pub age: u8,
    // pub bound: AlphaBetaBound,
    //
    key: u64,
    data: u64,
}

impl TranspositionCacheEntry {
    fn pack(mv: u16, score: i32, depth: u8, bound: u8, age: u8) -> u64 {
        (mv as u64)
            | ((score as u32 as u64) << (MOVE_BITS + 1))       // via u32 so negative scores keep their bits
            | ((depth as u64) << (SCORE_BITS + 1))
            | (((bound & 0b11) as u64) << (DEPTH_BITS + 1))
            | (((age & 0b11_1111) as u64) << (BOUND_BITS + 1))
    }

    pub fn unpack(&self) -> (u16, i32, u8, u8, u8) {
        let d = self.data;
        (
            d as u16,                                    // move
            (d >> (MOVE_BITS + 1)) as u32 as i32,        // score
            (d >> (SCORE_BITS + 1)) as u8,               // depth
            ((d >> (DEPTH_BITS + 1)) & 0b11) as u8,      // bound
            ((d >> (BOUND_BITS + 1)) & 0b11_1111) as u8, // age
        )
    }

    pub fn set_age(&mut self, age: u8) {
        let key = self.key(); // real key, before data changes
        self.data &= !(0b11_1111 << AGE_SHIFT);
        self.data |= ((age & 0b11_1111) as u64) << AGE_SHIFT;
        self.key = key ^ self.data; // keep key ^ data consistent
    }

    pub fn key(&self) -> u64 {
        self.key ^ self.data
    }
    pub fn best_move(&self) -> Option<Move> {
        let m = self.data as u16;
        if m == 0 { None } else { Some(Move::from(m)) }
    }
    pub fn score(&self) -> i32 {
        (self.data >> SCORE_SHIFT) as u32 as i32
    }
    pub fn depth(&self) -> u8 {
        (self.data >> DEPTH_SHIFT) as u8
    }
    pub fn bound(&self) -> AlphaBetaBound {
        AlphaBetaBound::from_index(((self.data >> BOUND_SHIFT) & 0b11) as u8)
    }
    pub fn age(&self) -> u8 {
        ((self.data >> AGE_SHIFT) & 0b11_1111) as u8
    }

    pub fn new(key: u64, best_move: Move, score: i32, depth: u8, bound: AlphaBetaBound) -> Self {
        let data = Self::pack(best_move.into(), score, depth, bound.get_index(), 0);
        TranspositionCacheEntry {
            key: key ^ data,
            data: data,
        }
    }

    pub fn bound_allowed(&self, alpha: i32, beta: i32) -> bool {
        let val = self.unpack();
        let bound = val.3;
        let score = val.1;
        AlphaBetaBound::from_index(bound) == AlphaBetaBound::get_bound(score, alpha, beta)
    }
}
