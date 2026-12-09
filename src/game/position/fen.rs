use crate::dto::board::Board;
use crate::dto::castling::CastlingRights;
use crate::dto::color::Color;
use crate::dto::error::fen_error::FenError;
use crate::dto::piece::Piece;
use crate::dto::rank::Rank;
use crate::dto::square::{Square, SquareValue};
use crate::dto::zobrist::ZobristKeys;
use crate::game::position::Position;

// FEN
impl Position {
    pub fn from_fen(fen: &str) -> Result<Position, FenError> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() != 6 && parts.len() != 4 {
            return Err(FenError::WrongFieldCount(parts.len()));
        }

        let board_state = parts[0];

        let mut w_king = Board::empty_board();
        let mut w_queen = Board::empty_board();
        let mut w_bishop = Board::empty_board();
        let mut w_knight = Board::empty_board();
        let mut w_rook = Board::empty_board();
        let mut w_pawns = Board::empty_board();
        let mut b_king = Board::empty_board();
        let mut b_queen = Board::empty_board();
        let mut b_bishop = Board::empty_board();
        let mut b_knight = Board::empty_board();
        let mut b_rook = Board::empty_board();
        let mut b_pawns = Board::empty_board();

        let rank_count = board_state.split('/').count();
        if rank_count != 8 {
            return Err(FenError::WrongRankCount(rank_count));
        }

        for (i, val) in board_state.split('/').enumerate() {
            let rank = 7 - i as u8;
            let mut file: u8 = 0;
            for b in val.bytes() {
                if let b'1'..=b'8' = b {
                    file += b - b'0';
                    continue;
                }
                let target = match b {
                    b'K' => &mut w_king,
                    b'Q' => &mut w_queen,
                    b'B' => &mut w_bishop,
                    b'N' => &mut w_knight,
                    b'R' => &mut w_rook,
                    b'P' => &mut w_pawns,
                    b'k' => &mut b_king,
                    b'q' => &mut b_queen,
                    b'b' => &mut b_bishop,
                    b'n' => &mut b_knight,
                    b'r' => &mut b_rook,
                    b'p' => &mut b_pawns,
                    _ => return Err(FenError::UnknownPiece(b as char)),
                };
                if file > 7 {
                    return Err(FenError::BadRank(rank + 1));
                }
                *target = target.set_index(SquareValue::from_file_and_rank(file, rank));
                file += 1;
            }
            if file != 8 {
                return Err(FenError::BadRank(rank + 1));
            }
        }

        let turn = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(FenError::BadSideToMove),
        };

        let castling_str = parts[2];
        if castling_str != "-" {
            for c in castling_str.chars() {
                if !CastlingRights::ALLOWED_FEN.contains(c) {
                    return Err(FenError::BadCastling);
                }
            }
            if castling_str.contains("-") {
                return Err(FenError::BadCastling);
            }
            if castling_str.matches("K").count() > 1
                || castling_str.matches("Q").count() > 1
                || castling_str.matches("k").count() > 1
                || castling_str.matches("q").count() > 1
            {
                return Err(FenError::BadCastling);
            }
        }
        let castling_rights = CastlingRights::from_fen(castling_str);

        let en_passant: Board = match parts[3] {
            "-" => Board::empty_board(),
            s => {
                let index = Square::name_to_index(s).ok_or(FenError::BadEnPassant)?;
                let allowed = if turn == Color::White {
                    Rank::Rank6
                } else {
                    Rank::Rank3
                };
                if Rank::from_square(index) != allowed {
                    return Err(FenError::BadEnPassant);
                }
                Board::new_at_index(SquareValue::to_square(index).get_square())
            }
        };

        let halfmoves: u32 = match parts.get(4) {
            Some(s) => s.parse().map_err(|_| FenError::BadClock)?,
            None => 0,
        };

        let fullmoves: u32 = match parts.get(5) {
            Some(s) => s.parse().map_err(|_| FenError::BadClock)?,
            None => 1,
        };

        let mut pos = Position {
            b_pawns,
            w_pawns,
            w_king,
            b_king,
            w_queen,
            b_queen,
            w_bishop,
            b_bishop,
            w_rook,
            b_rook,
            w_knight,
            b_knight,
            turn,
            castling_rights,
            en_passant,
            fullmoves,
            halfmoves,
            history: vec![],
            hash: 0,
            pieces_on_board: [Piece::Empty; 64],
            plies_from_null: 0,
        };

        pos.hash = ZobristKeys::generate_hash(&pos);
        pos.history.push(pos.hash);
        pos.pieces_on_board = pos.read_pieces_on_board();

        pos.pre_search_validation()?;

        Ok(pos)
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        // 1. piece placement, rank 8 down to rank 1
        for rank in (0..8u8).rev() {
            let mut empty = 0;
            for file in 0..8u8 {
                let piece = self.piece_at(rank * 8 + file);
                match piece {
                    Piece::Empty => empty += 1,
                    _ => {
                        if empty > 0 {
                            fen.push_str(&empty.to_string());
                            empty = 0;
                        }
                        fen.push(piece.to_char());
                    }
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
        fen.push_str(if self.turn == Color::White {
            " w "
        } else {
            " b "
        });

        // 3. castling rights
        fen.push_str(&self.castling_rights.to_fen());

        // 4. en passant target square
        fen.push(' ');
        if self.en_passant.board == 0 {
            fen.push('-');
        } else {
            fen.push_str(Square::index_to_name(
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
    use crate::dto::error::fen_error::FenError;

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
        p.turn = Color::Black;
        p.en_passant.board = 1 << 20;
        p.pieces_on_board = p.read_pieces_on_board();
        assert_eq!(
            p.to_fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        );
        println!("{p}");
    }

    // ---------- from_fen helpers ----------

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    /// Single place to change once from_fen becomes an associated function.
    fn parse(fen: &str) -> Result<Position, FenError> {
        Position::from_fen(fen)
    }

    fn parse_ok(fen: &str) -> Position {
        match parse(fen) {
            Ok(p) => p,
            Err(e) => panic!("expected {fen:?} to parse, got {e:?}"),
        }
    }

    fn parse_err(fen: &str) -> FenError {
        match parse(fen) {
            Ok(_) => panic!("expected {fen:?} to be rejected"),
            Err(e) => e,
        }
    }

    // ---------- from_fen: round trips ----------

    #[test]
    fn round_trip_known_positions() {
        for fen in [
            START,
            // after 1. e4 (black to move, ep e3)
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
            // after 1. e4 c5 (white to move, ep c6)
            "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 2",
            // Kiwipete
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            // perft position 3
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            // perft position 4
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            // perft position 5
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            // partial castling rights, black to move, non-trivial clocks
            "r3k2r/8/8/8/8/8/8/R3K2R b Kq - 17 42",
        ] {
            assert_eq!(parse_ok(fen).to_fen(), fen);
        }
    }

    // ---------- from_fen: field contents ----------

    #[test]
    fn start_position_matches_default() {
        let p = parse_ok(START);
        let d = Position::default();
        let pairs = [
            (&p.w_pawns, &d.w_pawns),
            (&p.w_knight, &d.w_knight),
            (&p.w_bishop, &d.w_bishop),
            (&p.w_rook, &d.w_rook),
            (&p.w_queen, &d.w_queen),
            (&p.w_king, &d.w_king),
            (&p.b_pawns, &d.b_pawns),
            (&p.b_knight, &d.b_knight),
            (&p.b_bishop, &d.b_bishop),
            (&p.b_rook, &d.b_rook),
            (&p.b_queen, &d.b_queen),
            (&p.b_king, &d.b_king),
        ];
        for (i, (a, b)) in pairs.iter().enumerate() {
            assert_eq!(a.board, b.board, "bitboard #{i} differs");
        }
        assert_eq!(p.turn, Color::White);
        assert_eq!(p.castling_rights, CastlingRights::all());
        assert_eq!(p.en_passant.board, 0);
        assert_eq!((p.halfmoves, p.fullmoves), (0, 1));
    }

    #[test]
    fn pieces_land_on_correct_squares() {
        let p = parse_ok("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1");
        assert_eq!(p.w_rook.board, (1 << 0) | (1 << 7)); // a1, h1
        assert_eq!(p.w_king.board, 1 << 4); // e1
        assert_eq!(p.b_king.board, 1 << 60); // e8

        let p = parse_ok("7k/8/8/3q4/8/8/8/K7 w - - 0 1");
        assert_eq!(p.b_queen.board, 1 << 35); // d5
        assert_eq!(p.w_king.board, 1 << 0); // a1
        assert_eq!(p.b_king.board, 1 << 63); // h8
    }

    #[test]
    fn side_to_move() {
        assert_eq!(parse_ok("4k3/8/8/8/8/8/8/4K3 w - - 0 1").turn, Color::White);
        assert_eq!(parse_ok("4k3/8/8/8/8/8/8/4K3 b - - 0 1").turn, Color::Black);
    }

    #[test]
    fn castling_rights_parsed() {
        let rights = |c: &str| {
            parse_ok(&format!("r3k2r/8/8/8/8/8/8/R3K2R w {c} - 0 1"))
                .castling_rights
                .rights
        };
        assert_eq!(rights("KQkq"), 0b1111);
        assert_eq!(rights("qkQK"), 0b1111); // order does not matter
        assert_eq!(
            rights("Kq"),
            CastlingRights::WHITE_KINGSIDE | CastlingRights::BLACK_QUEENSIDE
        );
        assert_eq!(rights("k"), CastlingRights::BLACK_KINGSIDE);
        assert_eq!(rights("-"), 0);
    }

    #[test]
    fn en_passant_parsed() {
        let ep = |fen: &str| parse_ok(fen).en_passant.board;
        assert_eq!(ep(START), 0);
        assert_eq!(ep("4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1"), 1 << 20);
        assert_eq!(ep("4k3/8/8/2p5/8/8/8/4K3 w - c6 0 1"), 1 << 42);
        assert_eq!(ep("4k3/8/8/8/P7/8/8/4K3 b - a3 0 1"), 1 << 16);
        assert_eq!(ep("4k3/8/8/7p/8/8/8/4K3 w - h6 0 1"), 1 << 47);
    }

    #[test]
    fn clocks_parsed() {
        let p = parse_ok("4k3/8/8/8/8/8/8/4K3 w - - 12 34");
        assert_eq!((p.halfmoves, p.fullmoves), (12, 34));
    }

    #[test]
    fn missing_clocks_default_to_0_and_1() {
        let p = parse_ok("4k3/8/8/8/8/8/8/4K3 w - -");
        assert_eq!((p.halfmoves, p.fullmoves), (0, 1));
    }

    #[test]
    fn extra_whitespace_is_accepted() {
        for fen in [
            "  rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR  w   KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1\n",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR\tw KQkq - 0 1",
        ] {
            assert_eq!(parse_ok(fen).to_fen(), START, "{fen:?}");
        }
    }

    // ---------- from_fen: errors ----------

    #[test]
    fn wrong_field_count() {
        let board = "4k3/8/8/8/8/8/8/4K3";
        assert!(matches!(parse_err(""), FenError::WrongFieldCount(0)));
        assert!(matches!(parse_err(board), FenError::WrongFieldCount(1)));
        assert!(matches!(
            parse_err(&format!("{board} w -")),
            FenError::WrongFieldCount(3)
        ));
        assert!(matches!(
            parse_err(&format!("{board} w - - 0")),
            FenError::WrongFieldCount(5)
        ));
        assert!(matches!(
            parse_err(&format!("{board} w - - 0 1 extra")),
            FenError::WrongFieldCount(7)
        ));
    }

    #[test]
    fn wrong_rank_count() {
        assert!(matches!(
            parse_err("8/8/8/8/8/8/4K2k w - - 0 1"),
            FenError::WrongRankCount(7)
        ));
        assert!(matches!(
            parse_err("8/8/8/8/8/8/8/8/4K2k w - - 0 1"),
            FenError::WrongRankCount(9)
        ));
    }

    #[test]
    fn bad_rank_length() {
        // too many squares
        assert!(matches!(
            parse_err("ppppppppp/8/8/8/8/8/8/4K2k w - - 0 1"),
            FenError::BadRank(8)
        ));
        assert!(matches!(
            parse_err("4k3/8/8/8/8/8/8/4K2k1 w - - 0 1"),
            FenError::BadRank(1)
        ));
        assert!(matches!(
            parse_err("4k3/8/8/8/8/8/8/54 w - - 0 1"),
            FenError::BadRank(1)
        ));
        // too few squares
        assert!(matches!(
            parse_err("4k3/7/8/8/8/8/8/4K3 w - - 0 1"),
            FenError::BadRank(7)
        ));
        assert!(matches!(
            parse_err("4k3/8/8/8/8/8/8/4K w - - 0 1"),
            FenError::BadRank(1)
        ));
        // empty rank between slashes
        assert!(matches!(
            parse_err("4k3/8/8/8//8/8/4K3 w - - 0 1"),
            FenError::BadRank(4)
        ));
    }

    #[test]
    fn unknown_board_characters() {
        assert!(matches!(
            parse_err("4k3/8/8/8/8/8/8/4K2X w - - 0 1"),
            FenError::UnknownPiece('X')
        ));
        assert!(matches!(
            parse_err("4k3/8/8/8/8/8/8/9 w - - 0 1"),
            FenError::UnknownPiece('9')
        ));
        assert!(matches!(
            parse_err("4k3/8/8/8/8/8/8/0K7 w - - 0 1"),
            FenError::UnknownPiece('0')
        ));
    }

    #[test]
    fn bad_side_to_move() {
        for side in ["x", "W", "B", "white", "wb"] {
            let fen = format!("4k3/8/8/8/8/8/8/4K3 {side} - - 0 1");
            assert!(matches!(parse_err(&fen), FenError::BadSideToMove), "{side}");
        }
    }

    #[test]
    fn bad_castling() {
        for castling in ["K-", "-K", "--", "KK", "KQkqK", "kk", "A", "KQkx"] {
            let fen = format!("r3k2r/8/8/8/8/8/8/R3K2R w {castling} - 0 1");
            assert!(
                matches!(parse_err(&fen), FenError::BadCastling),
                "{castling}"
            );
        }
    }

    #[test]
    fn bad_en_passant() {
        let cases = [
            ("w", "zz"), // not a square
            ("w", "E6"), // uppercase
            ("w", "e9"), // off the board
            ("b", "e4"), // wrong rank
            ("w", "e3"), // rank 3 but white to move
            ("b", "e6"), // rank 6 but black to move
        ];
        for (side, ep) in cases {
            let fen = format!("4k3/8/8/8/8/8/8/4K3 {side} - {ep} 0 1");
            assert!(
                matches!(parse_err(&fen), FenError::BadEnPassant),
                "{side} {ep}"
            );
        }
    }

    #[test]
    fn bad_clocks() {
        for (half, full) in [
            ("a", "1"),
            ("0", "b"),
            ("-1", "1"),
            ("1.5", "1"),
            ("0", "x9"),
        ] {
            let fen = format!("4k3/8/8/8/8/8/8/4K3 w - - {half} {full}");
            assert!(
                matches!(parse_err(&fen), FenError::BadClock),
                "{half} {full}"
            );
        }
    }
}
