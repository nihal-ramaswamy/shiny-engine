use crate::dto::color::Color;
use std::fmt;

use crate::dto::{
    board::Board, castling::CastlingRights, piece::Piece, square::SquareValue, zobrist::ZobristKeys,
};

mod attacks;
mod draw;
mod fen;
mod make_unmake;
mod move_gen;
mod validate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub b_pawns: Board,
    pub w_pawns: Board,
    pub w_king: Board,
    pub b_king: Board,
    pub w_queen: Board,
    pub b_queen: Board,
    pub w_bishop: Board,
    pub b_bishop: Board,
    pub w_rook: Board,
    pub b_rook: Board,
    pub w_knight: Board,
    pub b_knight: Board,

    pub turn: Color,                     // start = White
    pub castling_rights: CastlingRights, // start = all

    pub en_passant: Board, // start = 0
    pub fullmoves: u32,
    pub halfmoves: u32,

    pub history: Vec<u64>,
    pub hash: u64,

    pieces_on_board: [Piece; 64],

    plies_from_null: u32,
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
        let mut pos = Self {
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
            turn: Color::White,
            castling_rights: CastlingRights::all(),
            en_passant: Board::empty_board(),
            fullmoves: 1,
            halfmoves: 0,
            history: vec![],
            hash: 0,
            pieces_on_board: [Piece::Empty; 64],
            plies_from_null: 0,
        };
        pos.pieces_on_board = pos.read_pieces_on_board();
        pos.hash = ZobristKeys::generate_hash(&pos);
        pos.history.push(pos.hash);
        pos
    }
}

// piece lookup
impl Position {
    /// Returns the piece on `square` (0 = a1 … 63 = h8)
    pub fn piece_at(&self, square: u8) -> Piece {
        self.pieces_on_board[square as usize]
    }

    pub fn piece_count(&self) -> usize {
        self.pieces_on_board
            .iter()
            .filter(|&p| *p != Piece::Empty)
            .count()
    }

    pub fn get_board_for_piece(&mut self, piece: Piece) -> &mut Board {
        match piece {
            Piece::WhitePawn => &mut self.w_pawns,
            Piece::WhiteKnight => &mut self.w_knight,
            Piece::WhiteBishop => &mut self.w_bishop,
            Piece::WhiteRook => &mut self.w_rook,
            Piece::WhiteQueen => &mut self.w_queen,
            Piece::WhiteKing => &mut self.w_king,
            Piece::BlackPawn => &mut self.b_pawns,
            Piece::BlackKnight => &mut self.b_knight,
            Piece::BlackBishop => &mut self.b_bishop,
            Piece::BlackRook => &mut self.b_rook,
            Piece::BlackQueen => &mut self.b_queen,
            Piece::BlackKing => &mut self.b_king,
            Piece::Empty => panic!("No board found for empty square"),
        }
    }

    fn read_pieces_on_board(&self) -> [Piece; 64] {
        let mut pieces_on_board = [Piece::Empty; 64];

        let mut set_piece = |b: Board, piece_type: Piece| {
            let mut temp = b;
            while temp.board > 0 {
                let sq_value = SquareValue::new(Board::get_square_set(temp));
                temp = temp.clear_index(sq_value);
                pieces_on_board[sq_value.value as usize] = piece_type;
            }
        };

        set_piece(self.w_pawns, Piece::WhitePawn);
        set_piece(self.w_bishop, Piece::WhiteBishop);
        set_piece(self.w_rook, Piece::WhiteRook);
        set_piece(self.w_knight, Piece::WhiteKnight);
        set_piece(self.w_queen, Piece::WhiteQueen);
        set_piece(self.w_king, Piece::WhiteKing);
        set_piece(self.b_pawns, Piece::BlackPawn);
        set_piece(self.b_bishop, Piece::BlackBishop);
        set_piece(self.b_rook, Piece::BlackRook);
        set_piece(self.b_knight, Piece::BlackKnight);
        set_piece(self.b_queen, Piece::BlackQueen);
        set_piece(self.b_king, Piece::BlackKing);

        pieces_on_board
    }

    pub fn get_occupancy(&self, turn: Color) -> Board {
        match turn {
            Color::White => Board {
                board: self.w_bishop.board
                    | self.w_king.board
                    | self.w_knight.board
                    | self.w_pawns.board
                    | self.w_queen.board
                    | self.w_rook.board,
            },
            Color::Black => Board {
                board: self.b_bishop.board
                    | self.b_king.board
                    | self.b_knight.board
                    | self.b_pawns.board
                    | self.b_queen.board
                    | self.b_rook.board,
            },
        }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  +-----------------+")?;
        for rank in (0..8u8).rev() {
            write!(f, "{} | ", rank + 1)?;
            for file in 0..8u8 {
                let symbol = match self.piece_at(rank * 8 + file) {
                    Piece::Empty => '.',
                    piece => piece.to_char(),
                };
                write!(f, "{symbol} ")?;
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
