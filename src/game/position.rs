use std::fmt;

use crate::dto::{board::Board, castling::CastlingRights, piece::Piece};

mod fen;
mod moves;
mod validate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    b_pawns: Board,
    w_pawns: Board,
    w_king: Board,
    b_king: Board,
    w_queen: Board,
    b_queen: Board,
    w_bishop: Board,
    b_bishop: Board,
    w_rook: Board,
    b_rook: Board,
    w_knight: Board,
    b_knight: Board,

    turn: bool,                      // true -> white, false -> black, start = true
    castling_rights: CastlingRights, // start = all

    en_passant: Board, // start = 0
    fullmoves: u32,
    halfmoves: u32,

    history: Vec<u64>,
}

// starting position of pieces
impl Position {
    fn w_pawns_starting_pos() -> Board {
        Board {
            board: 0x000000000000FF00,
        }
    }

    fn b_pawns_starting_pos() -> Board {
        Board {
            board: 0x00FF000000000000,
        }
    }

    fn w_king_starting_pos() -> Board {
        Board {
            board: 0x0000000000000010,
        }
    }

    fn b_king_starting_pos() -> Board {
        Board {
            board: 0x1000000000000000,
        }
    }

    fn w_queen_starting_pos() -> Board {
        Board {
            board: 0x0000000000000008,
        }
    }

    fn b_queen_starting_pos() -> Board {
        Board {
            board: 0x0800000000000000,
        }
    }

    fn w_bishop_starting_pos() -> Board {
        Board {
            board: 0x0000000000000024,
        }
    }

    fn b_bishop_starting_pos() -> Board {
        Board {
            board: 0x2400000000000000,
        }
    }

    fn w_rook_starting_pos() -> Board {
        Board {
            board: 0x0000000000000081,
        }
    }

    fn b_rook_starting_pos() -> Board {
        Board {
            board: 0x8100000000000000,
        }
    }

    fn w_knight_starting_pos() -> Board {
        Board {
            board: 0x0000000000000042,
        }
    }

    fn b_knight_starting_pos() -> Board {
        Board {
            board: 0x4200000000000000,
        }
    }
}

impl Default for Position {
    fn default() -> Self {
        Self {
            w_pawns: Position::w_pawns_starting_pos(),
            b_pawns: Position::b_pawns_starting_pos(),
            w_king: Position::w_king_starting_pos(),
            b_king: Position::b_king_starting_pos(),
            w_queen: Position::w_queen_starting_pos(),
            b_queen: Position::b_queen_starting_pos(),
            w_bishop: Position::w_bishop_starting_pos(),
            b_bishop: Position::b_bishop_starting_pos(),
            w_rook: Position::w_rook_starting_pos(),
            b_rook: Position::b_rook_starting_pos(),
            w_knight: Position::w_knight_starting_pos(),
            b_knight: Position::b_knight_starting_pos(),
            turn: true,
            castling_rights: CastlingRights::all(),
            en_passant: Board::empty_board(),
            fullmoves: 1,
            halfmoves: 0,
            history: vec![],
        }
    }
}

// piece lookup
impl Position {
    /// Returns the piece on `square` (0 = a1 … 63 = h8), or `None` if it is empty.
    fn piece_at(&self, square: u8) -> Option<Piece> {
        let mask = 1u64 << square;
        let pieces = [
            (&self.w_pawns, Piece::WhitePawn),
            (&self.w_knight, Piece::WhiteKnight),
            (&self.w_bishop, Piece::WhiteBishop),
            (&self.w_rook, Piece::WhiteRook),
            (&self.w_queen, Piece::WhiteQueen),
            (&self.w_king, Piece::WhiteKing),
            (&self.b_pawns, Piece::BlackPawn),
            (&self.b_knight, Piece::BlackKnight),
            (&self.b_bishop, Piece::BlackBishop),
            (&self.b_rook, Piece::BlackRook),
            (&self.b_queen, Piece::BlackQueen),
            (&self.b_king, Piece::BlackKing),
        ];
        pieces
            .iter()
            .find(|(board, _)| board.board & mask != 0)
            .map(|(_, piece)| *piece)
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  +-----------------+")?;
        for rank in (0..8u8).rev() {
            write!(f, "{} | ", rank + 1)?;
            for file in 0..8u8 {
                write!(
                    f,
                    "{} ",
                    self.piece_at(rank * 8 + file)
                        .map_or('.', |piece| piece.to_char())
                )?;
            }
            writeln!(f, "|")?;
        }
        writeln!(f, "  +-----------------+")?;
        writeln!(f, "    a b c d e f g h")?;
        writeln!(f)?;
        write!(f, "FEN: {}", self.to_fen())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_position_is_valid() {
        let p = Position::default();
        let boards = [
            p.w_pawns.board,
            p.w_knight.board,
            p.w_bishop.board,
            p.w_rook.board,
            p.w_queen.board,
            p.w_king.board,
            p.b_pawns.board,
            p.b_knight.board,
            p.b_bishop.board,
            p.b_rook.board,
            p.b_queen.board,
            p.b_king.board,
        ];

        // No two pieces share a square.
        let mut seen = 0u64;
        for b in boards {
            assert_eq!(seen & b, 0, "overlapping bitboards");
            seen |= b;
        }

        // Ranks 1, 2, 7 and 8 are full; everything else is empty.
        assert_eq!(seen, 0xFFFF00000000FFFF);

        // Piece counts.
        let counts: Vec<u32> = boards.iter().map(|b| b.count_ones()).collect();
        assert_eq!(counts, vec![8, 2, 2, 2, 1, 1, 8, 2, 2, 2, 1, 1]);

        // Kings on e1 / e8.
        assert_eq!(p.w_king.board, 1 << 4);
        assert_eq!(p.b_king.board, 1 << 60);
    }

    #[test]
    fn castling_fen() {
        assert_eq!(CastlingRights::all().to_fen(), "KQkq");
        assert_eq!(CastlingRights::none().to_fen(), "-");
        let rights = CastlingRights {
            rights: CastlingRights::WHITE_KINGSIDE | CastlingRights::BLACK_QUEENSIDE,
        };
        assert_eq!(rights.to_fen(), "Kq");
    }
}
