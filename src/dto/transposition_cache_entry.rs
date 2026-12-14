use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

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

const SCORE_SHIFT: usize = 16; // bits 0-15: best move, 16-47: score
const DEPTH_SHIFT: usize = 48; // 48-55: depth
const BOUND_SHIFT: usize = 56; // 56-57: bound
const AGE_SHIFT: usize = 58; // 58-63: age

/// A slot in the shared table. Only ever read or written as a whole, through
/// `From<&TranspositionCacheEntry>` and `store`.
#[derive(Debug, Default)]
pub struct TranspositionCacheEntry {
    key: AtomicU64, // key ^ data
    data: AtomicU64,
}

impl TranspositionCacheEntry {
    pub fn store(&self, entry: TranspositionCacheEntryReadOnly) {
        self.key.store(entry.key, Relaxed);
        self.data.store(entry.data, Relaxed);
    }
}

#[derive(Debug, Default, Copy, Clone)]
pub struct TranspositionCacheEntryReadOnly {
    pub key: u64, // key ^ data
    pub data: u64,
}

impl From<&TranspositionCacheEntry> for TranspositionCacheEntryReadOnly {
    fn from(value: &TranspositionCacheEntry) -> Self {
        TranspositionCacheEntryReadOnly {
            key: value.key.load(Relaxed),
            data: value.data.load(Relaxed),
        }
    }
}

impl TranspositionCacheEntryReadOnly {
    fn pack(mv: u16, score: i32, depth: u8, bound: u8, age: u8) -> u64 {
        (mv as u64)
            | ((score as u32 as u64) << SCORE_SHIFT) // via u32 so negative scores keep their bits
            | ((depth as u64) << DEPTH_SHIFT)
            | (((bound & 0b11) as u64) << BOUND_SHIFT)
            | (((age & 0b11_1111) as u64) << AGE_SHIFT)
    }

    pub fn new(key: u64, best_move: Move, score: i32, depth: u8, bound: AlphaBetaBound) -> Self {
        let data = Self::pack(best_move.into(), score, depth, bound.get_index(), 0);
        TranspositionCacheEntryReadOnly {
            key: key ^ data,
            data,
        }
    }

    pub fn key(&self) -> u64 {
        self.key ^ self.data
    }

    pub fn set_age(&mut self, age: u8) {
        let real_key = self.key();
        self.data &= !(0b11_1111 << AGE_SHIFT);
        self.data |= ((age & 0b11_1111) as u64) << AGE_SHIFT;
        self.key = real_key ^ self.data;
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
}
