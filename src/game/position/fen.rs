use crate::dto::square::Square;
use crate::game::position::Position;

// FEN
impl Position {
    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        // 1. piece placement, rank 8 down to rank 1
        for rank in (0..8u8).rev() {
            let mut empty = 0;
            for file in 0..8u8 {
                match self.piece_at(rank * 8 + file) {
                    Some(piece) => {
                        if empty > 0 {
                            fen.push_str(&empty.to_string());
                            empty = 0;
                        }
                        fen.push(piece.to_char());
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 {
                fen.push_str(&empty.to_string());
            }
            if rank > 0 {
                fen.push('/');
            }
        }

        // 2. side to move
        fen.push_str(if self.turn { " w " } else { " b " });

        // 3. castling rights
        fen.push_str(&self.castling_rights.to_fen());

        // 4. en passant target square
        fen.push(' ');
        if self.en_passant.board == 0 {
            fen.push('-');
        } else {
            fen.push_str(&Square::index_to_name(
                self.en_passant.board.trailing_zeros() as u8,
            ));
        }

        // 5. halfmove clock and 6. fullmove number
        fen.push_str(&format!(" {} {}", self.halfmoves, self.fullmoves));

        fen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_position_fen() {
        let p = Position::default();
        assert_eq!(
            p.to_fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn fen_after_e4() {
        // 1. e4: pawn e2 -> e4, black to move, en passant square e3
        let mut p = Position::default();
        p.w_pawns.board ^= (1 << 12) | (1 << 28);
        p.turn = false;
        p.en_passant.board = 1 << 20;
        assert_eq!(
            p.to_fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        );
        println!("{p}");
    }
}
