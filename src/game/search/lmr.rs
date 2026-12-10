use std::sync::LazyLock;

use crate::{
    dto::move_list::MAX_MOVES,
    utils::consts::{HISTORY_MAX, MAX_PLY},
};

const DEPTHS: usize = MAX_PLY as usize + 1;

pub(super) static LMR_TABLE: LazyLock<Box<[[u8; MAX_MOVES]; DEPTHS]>> = LazyLock::new(|| {
    let mut table = Box::new([[0u8; MAX_MOVES]; DEPTHS]);
    for depth in 2..DEPTHS {
        for index in 1..MAX_MOVES {
            table[depth][index] =
                (0.75 + (depth.min(DEPTHS - 1) as f32).ln() * (index as f32).ln() / 2.25) as u8;
        }
    }
    table
});

pub(super) struct LMR;

impl LMR {
    pub(super) fn lmr(history_entry: i32, remaining: usize, index: usize) -> usize {
        (LMR_TABLE[remaining][index] as i32 - history_entry / (3 * HISTORY_MAX / 8))
            .clamp(1, remaining as i32 - 1) as usize
    }
}
