#[derive(Debug)]
pub enum FenError {
    WrongFieldCount(usize),
    WrongRankCount(usize),
    BadRank(u8),
    UnknownPiece(char),
    BadSideToMove,
    BadCastling,
    BadEnPassant,
    BadClock,
}
