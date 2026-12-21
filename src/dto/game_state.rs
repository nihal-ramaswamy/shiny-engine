#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    ONGOING,
    CHECKMATE,
    FIFTYMOVERULE,
    STALEMATE,
    THREEFOLDREPITITION,
    INSUFFICIENTMATERIAL,
}
