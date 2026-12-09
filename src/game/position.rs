use std::fmt;

use crate::{
    dto::{
        board::Board,
        castling::CastlingRights,
        game_state::GameState,
        piece::Piece,
        square::{Square, SquareValue},
        zobrist::ZobristKeys,
    },
    game::{
        attack_tables::{
            PieceAttacks, bishop::BishopAttacks, king::KingAttacks, knight::KnightAttacks,
            pawn::PawnAttacks, queen::QueenAttacks, rook::RookAttacks,
        },
        evaluation::evaulate::Evaluate,
    },
    utils::consts::MATE_VALUE,
};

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

    pub turn: bool,                      // true -> white, false -> black, start = true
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
            turn: true,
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

    pub fn get_all_attackers_or_defenders(
        &mut self,
        to_sq: SquareValue,
        turn: bool,
        occ: Board,
    ) -> Board {
        let mut attackers: Board = Board::empty_board();
        let mut occupancy = occ;

        let mut attack_pieces = Piece::get_pieces_for_color(turn);
        attack_pieces.sort();

        loop {
            let mut flag = false;

            for p in attack_pieces {
                let board = self.get_board_for_piece(p);
                let attack_board = match p {
                    Piece::BlackBishop | Piece::WhiteBishop => {
                        BishopAttacks::attacks(to_sq, occupancy, turn)
                    }
                    Piece::BlackKnight | Piece::WhiteKnight => {
                        KnightAttacks::attacks(to_sq, occupancy, turn)
                    }
                    Piece::BlackRook | Piece::WhiteRook => {
                        RookAttacks::attacks(to_sq, occupancy, turn)
                    }
                    Piece::BlackQueen | Piece::WhiteQueen => {
                        QueenAttacks::attacks(to_sq, occupancy, turn)
                    }
                    Piece::BlackKing | Piece::WhiteKing => {
                        KingAttacks::attacks(to_sq, occupancy, turn)
                    }
                    Piece::BlackPawn | Piece::WhitePawn => {
                        PawnAttacks::attacks(to_sq, occupancy, !turn)
                    }
                    _ => Board::empty_board(),
                };

                let live = board.board & attack_board.board & occupancy.board;
                if live != 0 {
                    flag = true;
                }
                occupancy.board &= !live;
                attackers.board |= live;
            }

            if !flag {
                break;
            }
        }

        attackers
    }

    pub fn get_all_attackers_or_defenders_current_pos(
        &mut self,
        to_sq: SquareValue,
        turn: bool,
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

    pub fn get_occupancy(&self, turn: bool) -> Board {
        match turn {
            true => Board {
                board: self.w_bishop.board
                    | self.w_king.board
                    | self.w_knight.board
                    | self.w_pawns.board
                    | self.w_queen.board
                    | self.w_rook.board,
            },
            false => Board {
                board: self.b_bishop.board
                    | self.b_king.board
                    | self.b_knight.board
                    | self.b_pawns.board
                    | self.b_queen.board
                    | self.b_rook.board,
            },
        }
    }

    pub fn in_check(&self) -> bool {
        let king = if self.turn { self.w_king } else { self.b_king };
        self.is_square_attacked(Board::get_square_set(king), !self.turn)
    }

    /// Returns all possible en passant moves. eg: if en passant square e3 is set, can return d4 or f4
    pub fn is_enpassant_legal(&self, sq_value: SquareValue, turn: bool) -> [Square; 2] {
        let mut en_passants: [Square; 2] = [Square::Empty; 2];
        let mut temp = Board {
            board: PawnAttacks::attacks(sq_value, Board::empty_board(), !turn).board
                & match turn {
                    true => self.w_pawns,
                    false => self.b_pawns,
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
    pub fn is_square_attacked(&self, square: Square, turn: bool) -> bool {
        let sq_value = SquareValue::new(square);

        let occupancy = Board {
            board: self.get_occupancy(turn).board | self.get_occupancy(!turn).board,
        };

        let knights = match turn {
            true => self.w_knight,
            false => self.b_knight,
        };
        let kings = match turn {
            true => self.w_king,
            false => self.b_king,
        };
        let queens = match turn {
            true => self.w_queen,
            false => self.b_queen,
        };
        let bishops = match turn {
            true => self.w_bishop,
            false => self.b_bishop,
        };
        let rooks = match turn {
            true => self.w_rook,
            false => self.b_rook,
        };
        let pawns = match turn {
            true => self.w_pawns,
            false => self.b_pawns,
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

    pub fn eval(&mut self) -> i32 {
        let game_state = self.get_game_state();
        match game_state {
            GameState::Ongoing => Evaluate::evaluate_pos(self),
            GameState::Checkmate => -MATE_VALUE,
            GameState::FiftyMoves
            | GameState::InsufficientMaterial
            | GameState::Stalemate
            | GameState::Repetition => 0i32,
        }
    }

    pub fn is_threefold_repitition(&self) -> bool {
        let window = self.halfmoves.min(self.plies_from_null) as usize + 1;
        let start = self.history.len().saturating_sub(window);
        self.history[start..]
            .iter()
            .filter(|h| **h == self.hash)
            .count()
            >= 3
    }

    pub fn is_insufficient_material(&self) -> bool {
        let heavy = self.w_pawns.board
            | self.b_pawns.board
            | self.w_rook.board
            | self.b_rook.board
            | self.w_queen.board
            | self.b_queen.board;
        if heavy != 0 {
            return false;
        }

        let knights = (self.w_knight.board | self.b_knight.board).count_ones();
        let bishops = self.w_bishop.board | self.b_bishop.board;

        // K vs K, or K + one minor piece vs K
        if knights + bishops.count_ones() <= 1 {
            return true;
        }

        // only bishops, all on the same colour square
        const LIGHT_SQUARES: u64 = 0x55AA_55AA_55AA_55AA;
        knights == 0 && (bishops & LIGHT_SQUARES == 0 || bishops & !LIGHT_SQUARES == 0)
    }

    // turn -> side in check
    pub fn is_check(&mut self, turn: bool) -> bool {
        let king_sq = Board::get_square_set(Board {
            board: self
                .get_board_for_piece(if turn {
                    Piece::WhiteKing
                } else {
                    Piece::BlackKing
                })
                .board,
        });

        self.is_square_attacked(king_sq, !turn)
    }

    pub fn get_game_state(&mut self) -> GameState {
        let moves = self.get_legal_moves();

        if moves.is_empty() && self.is_check(self.turn) {
            return GameState::Checkmate;
        }
        if moves.is_empty() {
            return GameState::Stalemate;
        }

        if self.halfmoves >= 100 {
            return GameState::FiftyMoves;
        }

        if self.is_threefold_repitition() {
            return GameState::Repetition;
        }

        if self.is_insufficient_material() {
            return GameState::InsufficientMaterial;
        }

        GameState::Ongoing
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

    // ---------- is_square_attacked ----------

    /// Squares attacked by one side, computed the slow way: walk every attacker
    /// one step (or one ray) at a time. Independent of the attack tables.
    fn reference_attacks(p: &Position, by_white: bool) -> u64 {
        let occupancy = p.get_occupancy(true).board | p.get_occupancy(false).board;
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
        let pawn = if by_white {
            [(1, 1), (1, -1)]
        } else {
            [(-1, 1), (-1, -1)]
        };

        let (pawns, knights, bishops, rooks, queens, kings) = if by_white {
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

    fn attacked(fen: &str, square: &str, by_white: bool) -> bool {
        let p = Position::from_fen(fen).unwrap();
        let index = Square::name_to_index(square).unwrap();
        p.is_square_attacked(SquareValue::to_square(index), by_white)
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
            for by_white in [true, false] {
                let expected = reference_attacks(&p, by_white);
                for sq in 0..64u8 {
                    assert_eq!(
                        p.is_square_attacked(SquareValue::to_square(sq), by_white),
                        expected & (1 << sq) != 0,
                        "{} attacked by {} in {fen}",
                        Square::index_to_name(sq),
                        if by_white { "white" } else { "black" },
                    );
                }
            }
        }
    }

    #[test]
    fn is_square_attacked_start_position() {
        let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        // pawns and knights cover rank 3 / rank 6
        assert!(attacked(start, "e3", true));
        assert!(attacked(start, "a3", true));
        assert!(attacked(start, "f6", false));
        // nothing reaches the middle of the board
        assert!(!attacked(start, "e4", true));
        assert!(!attacked(start, "e5", false));
        // each side only attacks its own half
        assert!(!attacked(start, "e6", true));
        assert!(!attacked(start, "e3", false));
    }

    #[test]
    fn is_square_attacked_pawns_capture_forward_only() {
        let fen = "4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1";
        assert!(attacked(fen, "d5", true));
        assert!(attacked(fen, "f5", true));
        assert!(!attacked(fen, "e5", true)); // straight ahead is a push, not an attack
        assert!(!attacked(fen, "d3", true)); // white pawns don't attack backwards
        assert!(attacked(fen, "e4", false));
        assert!(attacked(fen, "c4", false));
        assert!(!attacked(fen, "d6", false)); // black pawns don't attack backwards
    }

    #[test]
    fn is_square_attacked_sliders_are_blocked() {
        // rook on e1 behind a pawn on e2, bishop on a1 behind a pawn on c3
        let fen = "4k3/8/8/8/8/2P5/4P3/B3R1K1 w - - 0 1";
        assert!(attacked(fen, "e2", true)); // the blocker itself is attacked
        assert!(!attacked(fen, "e4", true)); // but nothing behind it
        assert!(attacked(fen, "b2", true));
        assert!(attacked(fen, "c3", true));
        assert!(!attacked(fen, "e5", true)); // (d4 is still hit by the c3 pawn)
        // a blocker of either colour stops the ray
        let fen = "4k3/8/8/8/4p3/8/8/4R1K1 w - - 0 1";
        assert!(attacked(fen, "e4", true));
        assert!(!attacked(fen, "e5", true));
    }

    #[test]
    fn is_square_attacked_ignores_en_passant() {
        // only a white pawn sits next to e3, so black does not attack it
        assert!(!attacked("4k3/8/8/8/4P3/8/3P4/4K3 b - e3 0 1", "e3", false));
        // only a black pawn sits next to d6, so white does not attack it
        assert!(!attacked("4k3/2p5/8/3p4/8/8/8/4K3 w - d6 0 1", "d6", true));
        // a real attacker still counts
        assert!(attacked("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", "e3", false));
    }
}
