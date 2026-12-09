use std::fmt::Display;

use crate::dto::error::position_error::PositionError;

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
