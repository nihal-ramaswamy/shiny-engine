use std::fmt::Display;

use crate::dto::square::Square;

#[derive(Debug, PartialEq, Eq)]
pub enum PositionError {
    KingCount { white: u32, black: u32 }, // 1. exactly one king per side
    PawnOnBackRank,                       // 2. no pawns on rank 1 or 8
    EnPassantMismatch(Square),            // 3. no pawn that just moved, or ep square not empty
    EnPassantTurnMismatch,
    CastlingMismatch(char), // 4. 'K', 'Q', 'k' or 'q' right without king + rook in place
    SideNotToMoveInCheck(bool),
}

#[derive(Debug, PartialEq, Eq)]
pub enum FenError {
    WrongFieldCount(usize),
    WrongRankCount(usize),
    BadRank(u8),
    UnknownPiece(char),
    BadSideToMove,
    BadCastling,
    BadEnPassant,
    BadClock,
    InvalidPosition(PositionError),
}

impl From<PositionError> for FenError {
    fn from(e: PositionError) -> Self {
        FenError::InvalidPosition(e)
    }
}

impl Display for FenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FenError: {:?}", self)
    }
}
