use crate::dto::{board::Board, castling::CastlingRights, moves::Move, piece::Piece};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UndoMove {
    pub mv: Move,
    pub captured: Option<Piece>,
    pub castling_rights: CastlingRights,
    pub en_passant: Board,
    pub halfmoves: u32,
    pub hash: u64,
}

impl UndoMove {
    pub fn new(
        mv: Move,
        captured: Option<Piece>,
        castling_rights: CastlingRights,
        en_passant: Board,
        halfmoves: u32,
        hash: u64,
    ) -> Self {
        UndoMove {
            mv,
            captured,
            castling_rights,
            en_passant,
            halfmoves,
            hash,
        }
    }
}
