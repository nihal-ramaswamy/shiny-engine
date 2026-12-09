use std::sync::LazyLock;

use crate::{
    dto::{
        board::Board,
        castling::CastlingRights,
        color::Color,
        move_flag::MoveFlag,
        moves::Move,
        piece::Piece,
        square::{Square, SquareValue},
    },
    game::position::Position,
    utils::consts::RANDOM_SEED,
};
use rand::{RngExt, SeedableRng, rngs::StdRng};

static ZOBRIST: LazyLock<ZobristKeys> = LazyLock::new(ZobristKeys::new);

pub struct ZobristKeys {
    pieces: [[u64; 64]; 12],
    black_to_move: u64,
    castling: [u64; 16],
    en_passant_file: [u64; 8],
}

impl ZobristKeys {
    fn new() -> Self {
        let mut rng = StdRng::seed_from_u64(RANDOM_SEED);

        let mut pieces = [[0u64; 64]; 12];
        for piece_keys in pieces.iter_mut() {
            for key in piece_keys.iter_mut() {
                *key = rng.random::<u64>();
            }
        }

        let black_to_move = rng.random::<u64>();

        let mut castling = [0u64; 16];
        for key in castling.iter_mut() {
            *key = rng.random::<u64>();
        }

        let mut en_passant_file = [0u64; 8];
        for key in en_passant_file.iter_mut() {
            *key = rng.random::<u64>();
        }

        ZobristKeys {
            pieces,
            black_to_move,
            castling,
            en_passant_file,
        }
    }

    pub fn init() {
        LazyLock::force(&ZOBRIST);
    }

    pub fn piece(piece: Piece, sq_value: SquareValue) -> u64 {
        ZOBRIST.piece_key(piece, sq_value)
    }

    pub fn black_to_move() -> u64 {
        ZOBRIST.black_to_move
    }

    pub fn castling(rights: CastlingRights) -> u64 {
        ZOBRIST.castling_key(rights)
    }

    pub fn en_passant(pos: &Position) -> u64 {
        ZOBRIST.en_passant_key(pos)
    }

    // The same lookups on an already-loaded table, for use inside the hash functions

    fn piece_key(&self, piece: Piece, sq_value: SquareValue) -> u64 {
        self.pieces[piece.to_index() as usize][sq_value.value as usize]
    }

    fn castling_key(&self, rights: CastlingRights) -> u64 {
        self.castling[rights.rights as usize]
    }

    fn en_passant_key(&self, pos: &Position) -> u64 {
        let ep_sq = Board::get_square_set(pos.en_passant);
        if ep_sq == Square::Empty {
            return 0;
        }

        let ep_sq_value = SquareValue::new(ep_sq);
        if pos.is_enpassant_legal(ep_sq_value, pos.turn)[0] == Square::Empty {
            return 0;
        }

        self.en_passant_file[(ep_sq_value.value % 8) as usize]
    }

    pub fn generate_hash(pos: &Position) -> u64 {
        // one LazyLock check for the whole function, not one per key
        let keys = &*ZOBRIST;

        let mut hash = 0u64;

        for piece in Piece::get_all_pieces() {
            let mut pieces = ZobristKeys::piece_board(pos, piece);
            while pieces.board != 0 {
                let sq_value = SquareValue::new(Board::get_square_set(pieces));
                hash ^= keys.piece_key(piece, sq_value);
                pieces.board ^= Board::new_at_index(sq_value).board;
            }
        }

        if pos.turn == Color::Black {
            hash ^= keys.black_to_move;
        }

        hash ^= keys.castling_key(pos.castling_rights);
        hash ^= keys.en_passant_key(pos);

        hash
    }

    fn piece_board(pos: &Position, piece: Piece) -> Board {
        match piece {
            Piece::WhitePawn => pos.w_pawns,
            Piece::WhiteKnight => pos.w_knight,
            Piece::WhiteBishop => pos.w_bishop,
            Piece::WhiteRook => pos.w_rook,
            Piece::WhiteQueen => pos.w_queen,
            Piece::WhiteKing => pos.w_king,
            Piece::BlackPawn => pos.b_pawns,
            Piece::BlackKnight => pos.b_knight,
            Piece::BlackBishop => pos.b_bishop,
            Piece::BlackRook => pos.b_rook,
            Piece::BlackQueen => pos.b_queen,
            Piece::BlackKing => pos.b_king,
            Piece::Empty => Board::empty_board(),
        }
    }

    // ---------- incremental hash ----------

    /// Hash after `mv`, computed from the hash before it by XOR-ing only what changed.
    /// Call it at the end of make_move, once the position is fully updated:
    ///
    /// ```ignore
    /// // at the start of make_move, before anything changes
    /// let old_en_passant_key = ZobristKeys::en_passant(self);
    /// // ... make the move ...
    /// self.hash = ZobristKeys::update_hash(
    ///     old_hash, mv, piece, piece_captured, old_castling_rights, old_en_passant_key, self,
    /// );
    /// ```
    ///
    /// - `moved`: the piece that stood on the from-square (the pawn, for promotions)
    /// - `captured`: the captured piece, including the pawn taken en passant
    /// - `castling_before`: castling rights before the move
    /// - `en_passant_key_before`: `ZobristKeys::en_passant` of the position before the move
    /// - `after`: the position after the move (castling rights, en passant square and
    ///   side to move already updated)
    pub fn update_hash(
        hash_before: u64,
        mv: Move,
        moved: Piece,
        captured: Piece,
        castling_before: CastlingRights,
        en_passant_key_before: u64,
        after: &Position,
    ) -> u64 {
        // one LazyLock check for the whole function, not one per key
        let keys = &*ZOBRIST;

        let mut hash = hash_before;

        let flag = mv.get_flag().unwrap();
        let from = mv.get_from_sq().get_square();
        let to = mv.get_to_sq().get_square();
        let color = moved.get_piece_color();

        // The moving piece leaves `from` and arrives on `to` (as the new piece if promoting)
        hash ^= keys.piece_key(moved, from);
        let arriving = flag.promotion_piece(color).unwrap_or(moved);
        hash ^= keys.piece_key(arriving, to);

        // The captured piece leaves the board: from `to`, or from the square behind it
        // for en passant (to - 8 when white captures, to + 8 when black captures)
        if captured != Piece::Empty {
            let captured_sq = if flag == MoveFlag::EnPassantCapture {
                let index = if color == Color::White {
                    to.value - 8
                } else {
                    to.value + 8
                };
                SquareValue::to_square(index).get_square()
            } else {
                to
            };
            hash ^= keys.piece_key(captured, captured_sq);
        }

        // Castling also moves the rook
        if flag == MoveFlag::KingCastle || flag == MoveFlag::QueenCastle {
            let squares = Piece::get_castling_squares(flag == MoveFlag::KingCastle, color).0;
            let rook = if color == Color::White {
                Piece::WhiteRook
            } else {
                Piece::BlackRook
            };
            hash ^= keys.piece_key(rook, SquareValue::new(squares[1]));
            hash ^= keys.piece_key(rook, SquareValue::new(squares[3]));
        }

        // Side to move always flips
        hash ^= keys.black_to_move;

        // Castling rights: swap the old combination's key for the new one (cancels if unchanged)
        hash ^= keys.castling_key(castling_before) ^ keys.castling_key(after.castling_rights);

        // En passant: remove the old key and add the new one (either can be 0)
        hash ^= en_passant_key_before ^ keys.en_passant_key(after);

        hash
    }

    pub fn update_hash_null_move(
        hash_before: u64,
        en_passant_key_before: u64,
        after: &Position,
    ) -> u64 {
        let keys = &*ZOBRIST;
        let mut hash = hash_before;
        hash ^= keys.black_to_move;
        hash ^= en_passant_key_before ^ keys.en_passant_key(after);
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn hash(fen: &str) -> u64 {
        ZobristKeys::generate_hash(&Position::from_fen(fen).unwrap())
    }

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    // ---------- keys ----------

    #[test]
    fn all_keys_are_distinct_and_non_zero() {
        let keys = &*ZOBRIST;
        let mut all: Vec<u64> = keys.pieces.iter().flatten().copied().collect();
        all.push(keys.black_to_move);
        all.extend(keys.castling);
        all.extend(keys.en_passant_file);

        assert_eq!(all.len(), 12 * 64 + 1 + 16 + 8);
        assert!(all.iter().all(|&k| k != 0));
        assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len());
    }

    #[test]
    fn keys_are_the_same_every_time() {
        let a = ZobristKeys::new();
        let b = ZobristKeys::new();
        assert_eq!(a.pieces, b.pieces);
        assert_eq!(a.black_to_move, b.black_to_move);
        assert_eq!(a.castling, b.castling);
        assert_eq!(a.en_passant_file, b.en_passant_file);
    }

    #[test]
    fn piece_key_lookup() {
        for piece in Piece::get_all_pieces() {
            for index in 0..64u8 {
                let sq_value = SquareValue::to_square(index).get_square();
                assert_eq!(
                    ZobristKeys::piece(piece, sq_value),
                    ZOBRIST.pieces[piece.to_index() as usize][index as usize]
                );
            }
        }
    }

    // ---------- full hash ----------

    #[test]
    fn same_position_same_hash() {
        assert_eq!(hash(START), hash(START));
        // move counters are not part of the position
        assert_eq!(
            hash(START),
            hash("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 7 30")
        );
        // 1.Nf3 Nf6 2.Ng1 Ng8 is the start position again
        assert_eq!(
            hash(START),
            hash("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4 3")
        );
    }

    #[test]
    fn hash_is_xor_of_its_parts() {
        let pos = Position::from_fen(START).unwrap();
        let mut expected = 0u64;
        for (piece, squares) in [
            (Piece::WhiteRook, ["a1", "h1"].as_slice()),
            (Piece::WhiteKnight, &["b1", "g1"]),
            (Piece::WhiteBishop, &["c1", "f1"]),
            (Piece::WhiteQueen, &["d1"]),
            (Piece::WhiteKing, &["e1"]),
            (
                Piece::WhitePawn,
                &["a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2"],
            ),
            (Piece::BlackRook, &["a8", "h8"]),
            (Piece::BlackKnight, &["b8", "g8"]),
            (Piece::BlackBishop, &["c8", "f8"]),
            (Piece::BlackQueen, &["d8"]),
            (Piece::BlackKing, &["e8"]),
            (
                Piece::BlackPawn,
                &["a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7"],
            ),
        ] {
            for name in squares {
                let index = Square::name_to_index(name).unwrap();
                expected ^= ZobristKeys::piece(piece, SquareValue::to_square(index).get_square());
            }
        }
        expected ^= ZobristKeys::castling(CastlingRights::all());
        assert_eq!(ZobristKeys::generate_hash(&pos), expected);
    }

    #[test]
    fn side_to_move_changes_hash() {
        let white = hash("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
        let black = hash("4k3/8/8/8/8/8/8/4K3 b - - 0 1");
        assert_eq!(white ^ black, ZobristKeys::black_to_move());
    }

    #[test]
    fn every_castling_combination_has_its_own_hash() {
        let fens = [
            "r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w K - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w Q - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w k - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w q - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w KQ - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w kq - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w Kk - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w KQk - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
        ];
        let hashes: HashSet<u64> = fens.iter().map(|f| hash(f)).collect();
        assert_eq!(hashes.len(), fens.len());

        let none = hash(fens[0]);
        let all = hash(fens[9]);
        assert_eq!(
            none ^ all,
            ZobristKeys::castling(CastlingRights::none())
                ^ ZobristKeys::castling(CastlingRights::all())
        );
    }

    #[test]
    fn different_pieces_on_the_same_squares_hash_differently() {
        let knight = hash("4k3/8/8/8/8/5N2/8/4K3 w - - 0 1");
        let bishop = hash("4k3/8/8/8/8/5B2/8/4K3 w - - 0 1");
        let black_knight = hash("4k3/8/8/8/8/5n2/8/4K3 w - - 0 1");
        assert_ne!(knight, bishop);
        assert_ne!(knight, black_knight);
    }

    // ---------- en passant ----------

    #[test]
    fn en_passant_counts_only_when_a_capture_is_possible() {
        // after 1.e4 no black pawn can take on e3: same hash as without the ep square
        assert_eq!(
            hash("4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1"),
            hash("4k3/8/8/8/4P3/8/8/4K3 b - - 0 1")
        );
        // with a black pawn on d4 the capture is possible: different hash
        let with_ep = hash("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1");
        let without_ep = hash("4k3/8/8/8/3pP3/8/8/4K3 b - - 0 1");
        assert_eq!(with_ep ^ without_ep, ZOBRIST.en_passant_file[4]);
    }

    #[test]
    fn en_passant_uses_the_file_key() {
        // a-file and h-file, white to capture on rank 6
        let a = hash("4k3/8/8/pP6/8/8/8/4K3 w - a6 0 1") ^ hash("4k3/8/8/pP6/8/8/8/4K3 w - - 0 1");
        let h = hash("4k3/8/8/6Pp/8/8/8/4K3 w - h6 0 1") ^ hash("4k3/8/8/6Pp/8/8/8/4K3 w - - 0 1");
        assert_eq!(a, ZOBRIST.en_passant_file[0]);
        assert_eq!(h, ZOBRIST.en_passant_file[7]);
    }

    // ---------- incremental hash ----------

    /// Plays `uci` from `before` with update_hash and compares against the full hash of `after`.
    fn incremental_matches_full(before: &str, uci: &str, after: &str) {
        let pos = Position::from_fen(before).unwrap();
        let mv = *pos
            .get_pseudo_legal_moves(pos.turn)
            .iter()
            .find(|m| m.to_uci().unwrap() == uci)
            .unwrap_or_else(|| panic!("{uci} is not a move in {before}"));

        let flag = mv.get_flag().unwrap();
        let from = mv.get_from_sq().get_square();
        let to = mv.get_to_sq().get_square();
        let moved = pos.piece_at(from.value);
        let captured = if flag == MoveFlag::EnPassantCapture {
            if pos.turn == Color::White {
                Piece::BlackPawn
            } else {
                Piece::WhitePawn
            }
        } else {
            pos.piece_at(to.value)
        };

        let after_pos = Position::from_fen(after).unwrap();
        let incremental = ZobristKeys::update_hash(
            ZobristKeys::generate_hash(&pos),
            mv,
            moved,
            captured,
            pos.castling_rights,
            ZobristKeys::en_passant(&pos),
            &after_pos,
        );
        assert_eq!(
            incremental,
            ZobristKeys::generate_hash(&after_pos),
            "{before} {uci}"
        );
    }

    #[test]
    fn incremental_quiet_moves_and_captures() {
        let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        incremental_matches_full(
            start,
            "g1f3",
            "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1",
        );
        incremental_matches_full(
            "4k3/8/8/3p4/8/8/8/3QK3 w - - 0 1",
            "d1d5",
            "4k3/8/8/3Q4/8/8/8/4K3 b - - 0 1",
        );
        incremental_matches_full(
            "4k3/8/8/3p4/8/8/8/3QK3 b - - 0 1",
            "e8e7",
            "8/4k3/8/3p4/8/8/8/3QK3 w - - 1 2",
        );
    }

    #[test]
    fn incremental_en_passant() {
        // double push nobody can capture: no en passant key before or after
        incremental_matches_full(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "e2e4",
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
        );
        // double push next to an enemy pawn: the en passant key is added
        incremental_matches_full(
            "4k3/8/8/8/3p4/8/4P3/4K3 w - - 0 1",
            "e2e4",
            "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1",
        );
        // the capture itself, both colours: the pawn behind the to-square is removed
        incremental_matches_full(
            "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1",
            "e5d6",
            "4k3/8/3P4/8/8/8/8/4K3 b - - 0 1",
        );
        incremental_matches_full(
            "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1",
            "d4e3",
            "4k3/8/8/8/8/4p3/8/4K3 w - - 0 2",
        );
        // any other move drops the en passant key
        incremental_matches_full(
            "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1",
            "e8d8",
            "3k4/8/8/8/3pP3/8/8/4K3 w - - 1 2",
        );
    }

    #[test]
    fn incremental_castling() {
        let white = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
        let black = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1";
        incremental_matches_full(white, "e1g1", "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
        incremental_matches_full(white, "e1c1", "r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1");
        incremental_matches_full(black, "e8g8", "r4rk1/8/8/8/8/8/8/R3K2R w KQ - 1 2");
        incremental_matches_full(black, "e8c8", "2kr3r/8/8/8/8/8/8/R3K2R w KQ - 1 2");
        // king and rook moves remove rights
        incremental_matches_full(white, "e1f1", "r3k2r/8/8/8/8/8/8/R4K1R b kq - 1 1");
        incremental_matches_full(white, "h1g1", "r3k2r/8/8/8/8/8/8/R3K1R1 b Qkq - 1 1");
        // capturing a rook on its corner removes both sides' rights for that corner
        incremental_matches_full(white, "a1a8", "R3k2r/8/8/8/8/8/8/4K2R b Kk - 0 1");
    }

    #[test]
    fn incremental_promotions() {
        let white = "4k3/1P6/8/8/8/8/8/4K3 w - - 0 1";
        incremental_matches_full(white, "b7b8q", "1Q2k3/8/8/8/8/8/8/4K3 b - - 0 1");
        incremental_matches_full(white, "b7b8r", "1R2k3/8/8/8/8/8/8/4K3 b - - 0 1");
        incremental_matches_full(white, "b7b8b", "1B2k3/8/8/8/8/8/8/4K3 b - - 0 1");
        incremental_matches_full(white, "b7b8n", "1N2k3/8/8/8/8/8/8/4K3 b - - 0 1");
        incremental_matches_full(
            "4k3/8/8/8/8/8/6p1/4K3 b - - 0 1",
            "g2g1r",
            "4k3/8/8/8/8/8/8/4K1r1 w - - 0 2",
        );
        // promotion captures, including taking a rook on its corner
        incremental_matches_full(
            "r3k3/1P6/8/8/8/8/8/4K3 w q - 0 1",
            "b7a8q",
            "Q3k3/8/8/8/8/8/8/4K3 b - - 0 1",
        );
        incremental_matches_full(
            "4k3/8/8/8/8/8/6p1/4K2R b K - 0 1",
            "g2h1n",
            "4k3/8/8/8/8/8/8/4K2n w - - 0 2",
        );
    }
}
