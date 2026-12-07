use crate::dto::transposition_cache_entry::TranspositionCacheEntry;

pub const NAME: &str = "Shiny Engine";
pub const AUTHOR: &str = "Nihal Ramaswamy";
pub const RANDOM_SEED: u64 = 42;
pub const MATE_VALUE: i32 = 1_000_000;
pub const INF_MATE_VALUE: i32 = MATE_VALUE * 10;
pub const TRANSPOSITION_CACHE_SIZE: usize =
    ((16 * 1024 * 1024) / size_of::<TranspositionCacheEntry>()).next_power_of_two() / 2; // 16MB worth of data
pub const MAX_PLY: i32 = 256;
