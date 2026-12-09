#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum NullMovePruningState {
    #[default]
    ALLOWED,
    ONGOING,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SearchParams {
    pub depth: usize,
    pub current_depth: usize,
    pub ply: i32,
    pub qply: i32,
    pub alpha: i32,
    pub beta: i32,
    pub null_pruning_allowed: NullMovePruningState,
}
