use crate::dto::{color::Color, square::Square};

#[derive(Debug, PartialEq, Eq)]
pub enum PositionError {
    KingCount { white: u32, black: u32 }, // 1. exactly one king per side
    PawnOnBackRank,                       // 2. no pawns on rank 1 or 8
    EnPassantMismatch(Square),            // 3. no pawn that just moved, or ep square not empty
    EnPassantTurnMismatch,
    CastlingMismatch(char), // 4. 'K', 'Q', 'k' or 'q' right without king + rook in place
    SideNotToMoveInCheck(Color),
}
