use crate::{
    game::search::search::Search,
    utils::consts::{MATE_VALUE, MAX_PLY, TRANSPOSITION_CACHE_SIZE},
};

impl Search {
    pub(super) fn get_table_index(hash: u64) -> usize {
        (hash as usize & (TRANSPOSITION_CACHE_SIZE - 1)) as usize
    }

    pub(super) fn score_to_tt(&self, score: i32, ply: i32) -> i32 {
        if score > (MATE_VALUE - MAX_PLY) {
            return score + ply; // we're mating: remove the plies above this position
        }
        if score < -MATE_VALUE + MAX_PLY {
            return score - ply; // we're being mated
        }
        score // normal scores are unchanged
    }

    pub(super) fn score_from_tt(&self, stored: i32, ply: i32) -> i32 {
        if stored > MATE_VALUE - MAX_PLY {
            return stored - ply; // add back this position's distance from the root
        }
        if stored < -MATE_VALUE + MAX_PLY {
            return stored + ply;
        }
        stored
    }
}
