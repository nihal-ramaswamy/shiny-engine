use crate::{
    dto::{
        board::Board,
        color::Color,
        piece::Piece,
        square::{Square, SquareValue},
    },
    game::{
        attack_tables::{
            PieceAttacks, bishop::BishopAttacks, king::KingAttacks, knight::KnightAttacks,
            pawn::PawnAttacks, queen::QueenAttacks, rook::RookAttacks,
        },
        position::Position,
    },
};

impl Position {
    pub fn get_all_attackers_or_defenders_current_pos(
        &mut self,
        to_sq: SquareValue,
        turn: Color,
        occupancy: Board,
    ) -> Board {
        let mut attackers: Board = Board::empty_board();

        let mut attack_pieces = Piece::get_pieces_for_color(turn);
        attack_pieces.sort();

        for p in attack_pieces {
            let board = self.get_board_for_piece(p);
            let attack_board = match p {
                Piece::BlackBishop | Piece::WhiteBishop => {
                    BishopAttacks::attacks(to_sq, occupancy, turn)
                }
                Piece::BlackKnight | Piece::WhiteKnight => {
                    KnightAttacks::attacks(to_sq, occupancy, turn)
                }
                Piece::BlackRook | Piece::WhiteRook => RookAttacks::attacks(to_sq, occupancy, turn),
                Piece::BlackQueen | Piece::WhiteQueen => {
                    QueenAttacks::attacks(to_sq, occupancy, turn)
                }
                Piece::BlackKing | Piece::WhiteKing => KingAttacks::attacks(to_sq, occupancy, turn),
                Piece::BlackPawn | Piece::WhitePawn => {
                    PawnAttacks::attacks(to_sq, occupancy, !turn)
                }
                _ => Board::empty_board(),
            };

            let live = board.board & attack_board.board & occupancy.board;
            attackers.board |= live;
        }

        attackers
    }

    pub fn in_check(&self) -> bool {
        let king = if self.turn == Color::White {
            self.w_king
        } else {
            self.b_king
        };
        self.is_square_attacked(Board::get_square_set(king), !self.turn)
    }

    /// Returns all possible en passant moves. eg: if en passant square e3 is set, can return d4 or f4
    pub fn is_enpassant_legal(&self, sq_value: SquareValue, turn: Color) -> [Square; 2] {
        let mut en_passants: [Square; 2] = [Square::Empty; 2];
        let mut temp = Board {
            board: PawnAttacks::attacks(sq_value, Board::empty_board(), !turn).board
                & match turn {
                    Color::White => self.w_pawns,
                    Color::Black => self.b_pawns,
                }
                .board,
        };
        let mut i = 0;
        while temp.board > 0 {
            let sq = Board::get_square_set(temp);
            en_passants[i] = sq;
            i += 1;
            temp.board ^= Board::new_at_index(SquareValue::new(sq)).board;
        }

        en_passants
    }

    /// Returns true if `square` is attacked by white (turn = true) or black (turn = false).
    pub fn is_square_attacked(&self, square: Square, turn: Color) -> bool {
        let sq_value = SquareValue::new(square);

        let occupancy = Board {
            board: self.get_occupancy(turn).board | self.get_occupancy(!turn).board,
        };

        let knights = match turn {
            Color::White => self.w_knight,
            Color::Black => self.b_knight,
        };
        let kings = match turn {
            Color::White => self.w_king,
            Color::Black => self.b_king,
        };
        let queens = match turn {
            Color::White => self.w_queen,
            Color::Black => self.b_queen,
        };
        let bishops = match turn {
            Color::White => self.w_bishop,
            Color::Black => self.b_bishop,
        };
        let rooks = match turn {
            Color::White => self.w_rook,
            Color::Black => self.b_rook,
        };
        let pawns = match turn {
            Color::White => self.w_pawns,
            Color::Black => self.b_pawns,
        };

        if KnightAttacks::attacks(sq_value, Board::empty_board(), turn).board & knights.board > 0 {
            return true;
        }
        if KingAttacks::attacks(sq_value, Board::empty_board(), turn).board & kings.board > 0 {
            return true;
        }
        if QueenAttacks::attacks(sq_value, occupancy, turn).board & queens.board > 0 {
            return true;
        }
        if BishopAttacks::attacks(sq_value, occupancy, turn).board & bishops.board > 0 {
            return true;
        }
        if RookAttacks::attacks(sq_value, occupancy, turn).board & rooks.board > 0 {
            return true;
        }
        if PawnAttacks::attacks(sq_value, Board::empty_board(), !turn).board & pawns.board > 0 {
            return true;
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- is_square_attacked ----------

    /// Squares attacked by one side, computed the slow way: walk every attacker
    /// one step (or one ray) at a time. Independent of the attack tables.
    fn reference_attacks(p: &Position, by: Color) -> u64 {
        let occupancy = p.get_occupancy(Color::White).board | p.get_occupancy(Color::Black).board;
        let on_board = |r: i32, f: i32| (0..8).contains(&r) && (0..8).contains(&f);

        let jumps = |sq: i32, steps: &[(i32, i32)]| -> u64 {
            let mut attacks = 0;
            for &(dr, df) in steps {
                let (r, f) = (sq / 8 + dr, sq % 8 + df);
                if on_board(r, f) {
                    attacks |= 1u64 << (r * 8 + f);
                }
            }
            attacks
        };
        let rays = |sq: i32, steps: &[(i32, i32)]| -> u64 {
            let mut attacks = 0;
            for &(dr, df) in steps {
                let (mut r, mut f) = (sq / 8 + dr, sq % 8 + df);
                while on_board(r, f) {
                    let bit = 1u64 << (r * 8 + f);
                    attacks |= bit;
                    if occupancy & bit != 0 {
                        break;
                    }
                    r += dr;
                    f += df;
                }
            }
            attacks
        };

        let straight = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let diagonal = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
        let knight = [
            (2, 1),
            (2, -1),
            (-2, 1),
            (-2, -1),
            (1, 2),
            (1, -2),
            (-1, 2),
            (-1, -2),
        ];
        let king = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        let pawn = if by == Color::White {
            [(1, 1), (1, -1)]
        } else {
            [(-1, 1), (-1, -1)]
        };

        let (pawns, knights, bishops, rooks, queens, kings) = if by == Color::White {
            (
                p.w_pawns, p.w_knight, p.w_bishop, p.w_rook, p.w_queen, p.w_king,
            )
        } else {
            (
                p.b_pawns, p.b_knight, p.b_bishop, p.b_rook, p.b_queen, p.b_king,
            )
        };

        let mut attacks = 0;
        for sq in 0..64 {
            let bit = 1u64 << sq;
            if pawns.board & bit != 0 {
                attacks |= jumps(sq, &pawn);
            }
            if knights.board & bit != 0 {
                attacks |= jumps(sq, &knight);
            }
            if kings.board & bit != 0 {
                attacks |= jumps(sq, &king);
            }
            if (bishops.board | queens.board) & bit != 0 {
                attacks |= rays(sq, &diagonal);
            }
            if (rooks.board | queens.board) & bit != 0 {
                attacks |= rays(sq, &straight);
            }
        }
        attacks
    }

    fn attacked(fen: &str, square: &str, by: Color) -> bool {
        let p = Position::from_fen(fen).unwrap();
        let index = Square::name_to_index(square).unwrap();
        p.is_square_attacked(SquareValue::to_square(index), by)
    }

    #[test]
    fn is_square_attacked_matches_reference() {
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "4k3/8/8/8/8/8/4P3/4R1K1 w - - 0 1",
            "4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1",
            "4k3/8/8/8/3pPp2/8/3P1P2/4K3 b - e3 0 1",
            "4k3/2p1p3/8/2PpP3/8/8/8/4K3 w - d6 0 1",
            "4k3/8/8/8/4P3/8/3P4/4K3 b - e3 0 1",
            "4k3/2p5/8/3p4/8/8/8/4K3 w - d6 0 1",
        ];
        for fen in fens {
            let p = Position::from_fen(fen).unwrap();
            for by in [Color::White, Color::Black] {
                let expected = reference_attacks(&p, by);
                for sq in 0..64u8 {
                    assert_eq!(
                        p.is_square_attacked(SquareValue::to_square(sq), by),
                        expected & (1 << sq) != 0,
                        "{} attacked by {} in {fen}",
                        Square::index_to_name(sq),
                        if by == Color::White { "white" } else { "black" },
                    );
                }
            }
        }
    }

    #[test]
    fn is_square_attacked_start_position() {
        let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        // pawns and knights cover rank 3 / rank 6
        assert!(attacked(start, "e3", Color::White));
        assert!(attacked(start, "a3", Color::White));
        assert!(attacked(start, "f6", Color::Black));
        // nothing reaches the middle of the board
        assert!(!attacked(start, "e4", Color::White));
        assert!(!attacked(start, "e5", Color::Black));
        // each side only attacks its own half
        assert!(!attacked(start, "e6", Color::White));
        assert!(!attacked(start, "e3", Color::Black));
    }

    #[test]
    fn is_square_attacked_pawns_capture_forward_only() {
        let fen = "4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1";
        assert!(attacked(fen, "d5", Color::White));
        assert!(attacked(fen, "f5", Color::White));
        assert!(!attacked(fen, "e5", Color::White)); // straight ahead is a push, not an attack
        assert!(!attacked(fen, "d3", Color::White)); // white pawns don't attack backwards
        assert!(attacked(fen, "e4", Color::Black));
        assert!(attacked(fen, "c4", Color::Black));
        assert!(!attacked(fen, "d6", Color::Black)); // black pawns don't attack backwards
    }

    #[test]
    fn is_square_attacked_sliders_are_blocked() {
        // rook on e1 behind a pawn on e2, bishop on a1 behind a pawn on c3
        let fen = "4k3/8/8/8/8/2P5/4P3/B3R1K1 w - - 0 1";
        assert!(attacked(fen, "e2", Color::White)); // the blocker itself is attacked
        assert!(!attacked(fen, "e4", Color::White)); // but nothing behind it
        assert!(attacked(fen, "b2", Color::White));
        assert!(attacked(fen, "c3", Color::White));
        assert!(!attacked(fen, "e5", Color::White)); // (d4 is still hit by the c3 pawn)
        // a blocker of either colour stops the ray
        let fen = "4k3/8/8/8/4p3/8/8/4R1K1 w - - 0 1";
        assert!(attacked(fen, "e4", Color::White));
        assert!(!attacked(fen, "e5", Color::White));
    }

    #[test]
    fn is_square_attacked_ignores_en_passant() {
        // only a white pawn sits next to e3, so black does not attack it
        assert!(!attacked(
            "4k3/8/8/8/4P3/8/3P4/4K3 b - e3 0 1",
            "e3",
            Color::Black
        ));
        // only a black pawn sits next to d6, so white does not attack it
        assert!(!attacked(
            "4k3/2p5/8/3p4/8/8/8/4K3 w - d6 0 1",
            "d6",
            Color::White
        ));
        // a real attacker still counts
        assert!(attacked(
            "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1",
            "e3",
            Color::Black
        ));
    }
}
