use std::sync::LazyLock;

use crate::{
    dto::move_list::MAX_MOVES,
    utils::consts::{HISTORY_MAX, MAX_PLY},
};

const DEPTHS: usize = MAX_PLY as usize + 1;

pub(super) static LMR_TABLE: LazyLock<Box<[[u8; MAX_MOVES]; DEPTHS]>> = LazyLock::new(|| {
    let mut table = Box::new([[0u8; MAX_MOVES]; DEPTHS]);
    for (depth, row) in table.iter_mut().enumerate().skip(2) {
        for (index, entry) in row.iter_mut().enumerate().skip(1) {
            *entry =
                (0.75 + (depth.min(DEPTHS - 1) as f32).ln() * (index as f32).ln() / 2.25) as u8;
        }
    }
    table
});

pub(super) struct Lmr;

impl Lmr {
    pub(super) fn lmr(history_entry: i32, remaining: usize, index: usize) -> usize {
        (LMR_TABLE[remaining][index] as i32 - history_entry / (3 * HISTORY_MAX / 8))
            .clamp(1, remaining as i32 - 1) as usize
    }
}
