use std::fmt::Display;

use crate::dto::error::fen_error::FenError;

#[derive(Debug, PartialEq, Eq)]
pub enum UciError {
    MissingPositionType,
    UnknownPositionType(String),
    InvalidFen(FenError),
    IllegalMove(String),
    InvalidDepth(String),
    UnknownOption(String),
    InvalidOptionValue(String, String), // (option name, value)
}

impl From<FenError> for UciError {
    fn from(e: FenError) -> Self {
        UciError::InvalidFen(e)
    }
}

impl Display for UciError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UciError::MissingPositionType => write!(f, "position needs startpos or fen"),
            UciError::UnknownPositionType(word) => {
                write!(f, "position needs startpos or fen, got {word}")
            }
            UciError::InvalidFen(e) => write!(f, "invalid fen: {e:?}"),
            UciError::IllegalMove(mv) => write!(f, "illegal move {mv}"),
            UciError::InvalidDepth(depth) => write!(f, "invalid depth {depth}"),
            UciError::UnknownOption(name) => write!(f, "unknown option {name}"),
            UciError::InvalidOptionValue(name, value) => {
                write!(f, "invalid value {value} for option {name}")
            }
        }
    }
}
