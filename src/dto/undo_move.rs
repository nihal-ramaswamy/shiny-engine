use crate::dto::{board::Board, castling::CastlingRights, moves::Move, piece::Piece};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UndoMove {
    pub mv: Move,
    pub captured: Piece,
    pub castling_rights: CastlingRights,
    pub en_passant: Board,
    pub halfmoves: u32,
    pub hash: u64,
    pub is_null_move: bool,
    pub plies_from_null: u32,
}

impl UndoMove {
    // Do not use for null moves
    pub fn new(
        mv: Move,
        captured: Piece,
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
            is_null_move: false,
            plies_from_null: 0,
        }
    }

    pub fn new_null_move(
        en_passant: Board,
        halfmoves: u32,
        hash: u64,
        plies_from_null: u32,
    ) -> Self {
        Self {
            mv: Move::default(),
            captured: Piece::Empty,
            castling_rights: CastlingRights::none(),
            en_passant,
            halfmoves,
            hash,
            is_null_move: true,
            plies_from_null,
        }
    }
}
