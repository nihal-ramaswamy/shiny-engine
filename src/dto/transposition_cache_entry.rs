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
}

#[derive(Debug, Default, Copy, Clone)]
pub struct TranspositionCacheEntry {
    pub key: u64,
    pub best_move: Option<Move>,
    pub score: i32,
    pub depth: u8,
    pub age: u8,
    pub bound: AlphaBetaBound,
}

impl TranspositionCacheEntry {
    pub fn new(
        key: u64,
        best_move: Option<Move>,
        score: i32,
        depth: u8,
        bound: AlphaBetaBound,
    ) -> Self {
        TranspositionCacheEntry {
            key,
            best_move,
            score,
            depth,
            bound,
            age: 0,
        }
    }

    pub fn bound_allowed(&self, alpha: i32, beta: i32) -> bool {
        self.bound == AlphaBetaBound::get_bound(self.score, alpha, beta)
    }
}
