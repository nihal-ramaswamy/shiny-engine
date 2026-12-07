#[derive(PartialEq, Eq, Clone, Copy)]
pub enum GameState {
    Ongoing,
    Checkmate, // side to move lost
    Stalemate,
    Repetition,
    FiftyMoves,
    InsufficientMaterial,
}
