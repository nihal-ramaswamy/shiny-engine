use std::time::Duration;

use crate::dto::transposition_cache_entry::TranspositionCacheEntry;

pub const NAME: &str = "Shiny Engine";
pub const AUTHOR: &str = "Nihal Ramaswamy";
pub const RANDOM_SEED: u64 = 42;
pub const MATE_VALUE: i32 = 1_000_000;
pub const INF_MATE_VALUE: i32 = MATE_VALUE * 10;
pub const TRANSPOSITION_CACHE_SIZE: usize =
    ((16 * 1024 * 1024) / size_of::<TranspositionCacheEntry>()).next_power_of_two() / 2; // 16MB worth of data
pub const MAX_PLY: i32 = 256;
pub const OVERHEAD_MS: u64 = 50;
pub const NODES_CHECK_MASK: u64 = (1 << 12) - 1;
pub const ONE_YEAR: Duration = Duration::from_secs(60 * 60 * 24 * 365);
pub const MARGIN: i32 = 200;
pub const NULL_MOVE_PRUNING_DEPTH: usize = 3;
pub const LMR_MIN_MOVES: usize = 3;
pub const LMR_MIN_DEPTH: usize = 3;
pub const LMR_REDUCTION: usize = 1;
pub const HISTORY_MAX: i32 = 16384;
pub const CAPTURE_SCORE: i32 = 2_000_000; // + MVV-LVA
pub const KILLER_1_SCORE: i32 = 1_000_001;
pub const KILLER_2_SCORE: i32 = 1_000_000;
pub const RFP_MAX_DEPTH: usize = 6;
pub const RFP_MARGIN: usize = 80;
pub const FUTILITY_MAX_DEPTH: usize = 3;
pub const FUTILITY_MARGIN: usize = 100;
pub const ASPIRATION_DELTA: i32 = 25;
pub const ASPIRATION_MIN_DEPTH: usize = 4;
pub const LMP_DEPTH: usize = 3;
pub const LMP_BASE: usize = 3;
pub const CAPTURE_HISTORY_BIAS: i32 = 40_000;
pub const BAD_CAPTURE_SCORE: i32 = -10_000_000;
pub const TT_AGE_WEIGHT: i32 = 8;
pub const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
pub const MODEL_PATH: &str = "net.bin";
