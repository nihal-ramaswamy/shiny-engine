use crate::{
    dto::{
        board::Board,
        castling::CastlingRights,
        color::Color,
        error::{fen_error::FenError, position_error::PositionError},
        square::{Square, SquareValue},
    },
    game::position::Position,
};

impl Position {
    /// 1. Exactly one king per side
    /// 2. No pawns on rank 1 or rank 8
    /// 3. En passant: enemy pawn on the square in front of it (e3 -> white pawn on e4,
    ///    e6 -> black pawn on e5), and the ep square is empty
    /// 4. Castling rights match the board: K -> king e1 + rook h1, Q -> king e1 + rook a1,
    ///    k -> king e8 + rook h8, q -> king e8 + rook a8
    /// 5. The side not to move is not in check
    pub fn pre_search_validation(&self) -> Result<(), FenError> {
        // Exactly one king per side
        if self.w_king.board.count_ones() != 1 || self.b_king.board.count_ones() != 1 {
            return Err(PositionError::KingCount {
                white: self.w_king.board.count_ones(),
                black: self.b_king.board.count_ones(),
            }
            .into());
        }

        // No pawns on rank 1 or rank 8
        let invalid_pawns: u64 = 0xFF000000000000FF;
        if (self.w_pawns.board & invalid_pawns) > 0 || (self.b_pawns.board & invalid_pawns) > 0 {
            return Err(PositionError::PawnOnBackRank.into());
        }

        // Castling rights match the board
        let castling_checks = [
            (
                CastlingRights::WHITE_KINGSIDE,
                'K',
                &self.w_king,
                &self.w_rook,
                Square::E1,
                Square::H1,
            ),
            (
                CastlingRights::WHITE_QUEENSIDE,
                'Q',
                &self.w_king,
                &self.w_rook,
                Square::E1,
                Square::A1,
            ),
            (
                CastlingRights::BLACK_KINGSIDE,
                'k',
                &self.b_king,
                &self.b_rook,
                Square::E8,
                Square::H8,
            ),
            (
                CastlingRights::BLACK_QUEENSIDE,
                'q',
                &self.b_king,
                &self.b_rook,
                Square::E8,
                Square::A8,
            ),
        ];

        for (rights, c, king, rook, king_sq, rook_sq) in castling_checks {
            if (self.castling_rights.rights & rights) > 0
                && (!king.is_index_set(king_sq.get_square())
                    || !rook.is_index_set(rook_sq.get_square()))
            {
                return Err(PositionError::CastlingMismatch(c).into());
            }
        }

        // En passant: enemy pawn on the square in front of it
        // En passant: the enemy pawn that just moved is in front of the ep square,
        // and the ep square itself is empty
        if self.en_passant.board != 0 {
            let ep = self.en_passant.board.trailing_zeros() as u8;

            // White to move -> ep on rank 6 (index 5), black pawn one square south on rank 5.
            // Black to move -> ep on rank 3 (index 2), white pawn one square north on rank 4.
            let expected_rank = if self.turn == Color::White { 5 } else { 2 };
            if ep / 8 != expected_rank {
                return Err(PositionError::EnPassantTurnMismatch.into());
            }

            let (pawn_sq, pawns) = if self.turn == Color::White {
                (ep - 8, &self.b_pawns)
            } else {
                (ep + 8, &self.w_pawns)
            };

            let occupied = self.w_pawns.board
                | self.w_knight.board
                | self.w_bishop.board
                | self.w_rook.board
                | self.w_queen.board
                | self.w_king.board
                | self.b_pawns.board
                | self.b_knight.board
                | self.b_bishop.board
                | self.b_rook.board
                | self.b_queen.board
                | self.b_king.board;

            if pawns.board & (1u64 << pawn_sq) == 0 || occupied & self.en_passant.board != 0 {
                return Err(PositionError::EnPassantMismatch(SquareValue::to_square(ep)).into());
            }
        }

        // Side not to move is not in check
        let king_sq = match !self.turn {
            Color::White => Board::get_square_set(self.w_king),
            Color::Black => Board::get_square_set(self.b_king),
        };

        if self.is_square_attacked(king_sq, self.turn) {
            return Err(PositionError::SideNotToMoveInCheck(!self.turn).into());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses and validates through from_fen (the validation runs at its end).
    fn parse(fen: &str) -> Result<Position, FenError> {
        Position::from_fen(fen)
    }

    fn parse_ok(fen: &str) -> Position {
        match parse(fen) {
            Ok(p) => p,
            Err(e) => panic!("expected {fen:?} to be valid, got {e:?}"),
        }
    }

    /// The PositionError a FEN is rejected with. Panics if it parses, or fails for another reason.
    fn invalid(fen: &str) -> PositionError {
        match parse(fen) {
            Err(FenError::InvalidPosition(e)) => e,
            Err(e) => panic!("expected {fen:?} to fail validation, got {e:?}"),
            Ok(_) => panic!("expected {fen:?} to fail validation, but it was accepted"),
        }
    }

    /// Runs only the validation, for positions changed after parsing.
    fn validate(p: &Position) -> Result<(), PositionError> {
        match p.pre_search_validation() {
            Ok(()) => Ok(()),
            Err(FenError::InvalidPosition(e)) => Err(e),
            Err(e) => panic!("validation returned a non-position error: {e:?}"),
        }
    }

    // ---------- valid positions ----------

    #[test]
    fn default_position_is_valid() {
        assert_eq!(validate(&Position::default()), Ok(()));
    }

    #[test]
    fn known_positions_are_valid() {
        for fen in [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
        ] {
            parse_ok(fen);
        }
    }

    // ---------- 1. exactly one king per side ----------

    #[test]
    fn king_count() {
        let cases = [
            ("8/8/8/8/8/8/8/8 w - - 0 1", 0, 0),
            ("8/8/8/8/8/8/8/4K3 w - - 0 1", 1, 0),
            ("4k3/8/8/8/8/8/8/8 w - - 0 1", 0, 1),
            ("4k3/8/8/8/8/8/8/3KK3 w - - 0 1", 2, 1),
            ("3kk3/8/8/8/8/8/8/4K3 w - - 0 1", 1, 2),
            ("3kk3/8/8/8/8/8/8/3KK3 w - - 0 1", 2, 2),
        ];
        for (fen, white, black) in cases {
            assert_eq!(
                invalid(fen),
                PositionError::KingCount { white, black },
                "{fen}"
            );
        }
    }

    // ---------- 2. no pawns on rank 1 or rank 8 ----------

    #[test]
    fn pawns_on_back_rank() {
        for fen in [
            "4k3/8/8/8/8/8/8/P3K3 w - - 0 1", // white pawn a1
            "4k2P/8/8/8/8/8/8/4K3 w - - 0 1", // white pawn h8
            "4k3/8/8/8/8/8/8/4K2p w - - 0 1", // black pawn h1
            "p3k3/8/8/8/8/8/8/4K3 w - - 0 1", // black pawn a8
        ] {
            assert_eq!(invalid(fen), PositionError::PawnOnBackRank, "{fen}");
        }
    }

    #[test]
    fn pawns_on_ranks_2_to_7_are_fine() {
        parse_ok("4k3/pppppppp/P7/8/8/p7/PPPPPPPP/4K3 w - - 0 1");
    }

    // ---------- 3. en passant ----------

    #[test]
    fn en_passant_valid() {
        for fen in [
            "4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1", // white pawn e4, black to move
            "4k3/8/8/3p4/8/8/8/4K3 w - d6 0 1", // black pawn d5, white to move
            "4k3/8/8/8/P7/8/8/4K3 b - a3 0 1",  // a-file edge
            "4k3/8/8/7p/8/8/8/4K3 w - h6 0 1",  // h-file edge
            "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", // with a black pawn able to capture
        ] {
            parse_ok(fen);
        }
    }

    #[test]
    fn en_passant_missing_pawn() {
        // no pawn at all in front of the ep square
        assert_eq!(
            invalid("4k3/8/8/8/8/8/8/4K3 b - e3 0 1"),
            PositionError::EnPassantMismatch(Square::E3)
        );
        assert_eq!(
            invalid("4k3/8/8/8/8/8/8/4K3 w - a6 0 1"),
            PositionError::EnPassantMismatch(Square::A6)
        );
        // pawn on the neighbouring file only
        assert_eq!(
            invalid("4k3/8/8/8/3P4/8/8/4K3 b - e3 0 1"),
            PositionError::EnPassantMismatch(Square::E3)
        );
    }

    #[test]
    fn en_passant_wrong_piece_in_front() {
        // pawn of the wrong colour on e4 (black pawn, but white just moved)
        assert_eq!(
            invalid("4k3/8/8/8/4p3/8/8/4K3 b - e3 0 1"),
            PositionError::EnPassantMismatch(Square::E3)
        );
        // a knight on e4 instead of a pawn
        assert_eq!(
            invalid("4k3/8/8/8/4N3/8/8/4K3 b - e3 0 1"),
            PositionError::EnPassantMismatch(Square::E3)
        );
    }

    #[test]
    fn en_passant_square_occupied() {
        // white knight on e3, the square the pawn just passed through
        assert_eq!(
            invalid("4k3/8/8/8/4P3/4N3/8/4K3 b - e3 0 1"),
            PositionError::EnPassantMismatch(Square::E3)
        );
        // doubled white pawns e3 + e4
        assert_eq!(
            invalid("4k3/8/8/8/4P3/4P3/8/4K3 b - e3 0 1"),
            PositionError::EnPassantMismatch(Square::E3)
        );
        // black piece on e6
        assert_eq!(
            invalid("4k3/8/4q3/4p3/8/8/8/4K3 w - e6 0 1"),
            PositionError::EnPassantMismatch(Square::E6)
        );
    }

    #[test]
    fn en_passant_turn_mismatch() {
        // from_fen rejects these before validation runs, so change the turn after parsing
        let mut p = parse_ok("4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1");
        p.turn = Color::White; // ep on rank 3 with white to move
        assert_eq!(validate(&p), Err(PositionError::EnPassantTurnMismatch));

        let mut p = parse_ok("4k3/8/8/3p4/8/8/8/4K3 w - d6 0 1");
        p.turn = Color::Black; // ep on rank 6 with black to move
        assert_eq!(validate(&p), Err(PositionError::EnPassantTurnMismatch));

        let mut p = parse_ok("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
        p.en_passant.board = 1 << 28; // e4: never a legal ep square
        assert_eq!(validate(&p), Err(PositionError::EnPassantTurnMismatch));
    }

    #[test]
    fn en_passant_on_rank_1_does_not_panic() {
        // ep - 8 would underflow if the rank check did not run first
        let mut p = parse_ok("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
        p.en_passant.board = 1 << 3; // d1
        assert_eq!(validate(&p), Err(PositionError::EnPassantTurnMismatch));
    }

    // ---------- 4. castling rights match the board ----------

    #[test]
    fn castling_valid() {
        for fen in [
            "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
            "4k3/8/8/8/8/8/8/4K2R w K - 0 1", // only the pieces K needs
            "4k3/8/8/8/8/8/8/R3K3 w Q - 0 1",
            "4k2r/8/8/8/8/8/8/4K3 w k - 0 1",
            "r3k3/8/8/8/8/8/8/4K3 w q - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - - 0 1", // no rights, no rooks needed
        ] {
            parse_ok(fen);
        }
    }

    #[test]
    fn castling_missing_rook() {
        let cases = [
            ("r3k2r/8/8/8/8/8/8/R3K3 w KQkq - 0 1", 'K'), // no rook h1
            ("r3k2r/8/8/8/8/8/8/4K2R w KQkq - 0 1", 'Q'), // no rook a1
            ("r3k3/8/8/8/8/8/8/R3K2R w KQkq - 0 1", 'k'), // no rook h8
            ("4k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", 'q'), // no rook a8
        ];
        for (fen, right) in cases {
            assert_eq!(
                invalid(fen),
                PositionError::CastlingMismatch(right),
                "{fen}"
            );
        }
    }

    #[test]
    fn castling_king_not_on_home_square() {
        assert_eq!(
            invalid("r3k2r/8/8/8/8/8/8/R4K1R w K - 0 1"), // white king f1
            PositionError::CastlingMismatch('K')
        );
        assert_eq!(
            invalid("r2k3r/8/8/8/8/8/8/R3K2R w q - 0 1"), // black king d8
            PositionError::CastlingMismatch('q')
        );
    }

    #[test]
    fn castling_rook_of_wrong_colour() {
        // black rook on h1 does not give white kingside castling
        assert_eq!(
            invalid("4k3/8/8/8/8/8/8/4K2r w K - 0 1"),
            PositionError::CastlingMismatch('K')
        );
        // white rook on a8 does not give black queenside castling
        assert_eq!(
            invalid("R3k3/8/8/8/8/8/8/4K3 w q - 0 1"),
            PositionError::CastlingMismatch('q')
        );
    }

    // ---------- side not to move is not in check ----------

    #[test]
    fn side_not_to_move_in_check_is_rejected() {
        // white to move, but black's king on e8 is already in check from the rook
        assert_eq!(
            invalid("4k3/8/8/8/8/8/8/4RK2 w - - 0 1"),
            PositionError::SideNotToMoveInCheck(Color::Black)
        );
        // black to move, but white's king on e1 is already in check from the knight
        assert_eq!(
            invalid("4k3/8/8/8/8/5n2/8/4K3 b - - 0 1"),
            PositionError::SideNotToMoveInCheck(Color::White)
        );
    }

    #[test]
    fn side_to_move_in_check_is_fine() {
        // same positions, other side to move: being in check on your own turn is legal
        parse_ok("4k3/8/8/8/8/8/8/4RK2 b - - 0 1");
        parse_ok("4k3/8/8/8/8/5n2/8/4K3 w - - 0 1");
    }

    #[test]
    fn side_not_to_move_in_check_by_each_piece() {
        let cases = [
            ("4k3/3P4/8/8/8/8/8/4K3 w - - 0 1", Color::Black), // pawn
            ("4k3/8/8/8/8/8/3p4/4K3 b - - 0 1", Color::White), // pawn
            ("4k3/8/5N2/8/8/8/8/4K3 w - - 0 1", Color::Black), // knight
            ("4k3/8/8/b7/8/8/8/4K3 b - - 0 1", Color::White),  // bishop
            ("4k3/8/8/8/8/8/8/r3K3 b - - 0 1", Color::White),  // rook
            ("4k3/8/8/7Q/8/8/8/4K3 w - - 0 1", Color::Black),  // queen
            ("8/8/8/3kK3/8/8/8/8 w - - 0 1", Color::Black),    // king next to king
            ("8/8/8/3kK3/8/8/8/8 b - - 0 1", Color::White),    // king next to king
        ];
        for (fen, colour_in_check) in cases {
            assert_eq!(
                invalid(fen),
                PositionError::SideNotToMoveInCheck(colour_in_check),
                "{fen}"
            );
        }
    }

    #[test]
    fn blocked_check_is_not_check() {
        // the e7 pawn stands between the rook and black's king
        parse_ok("4k3/4p3/8/8/8/8/8/4RK2 w - - 0 1");
        // the c3 pawn stands between the bishop and white's king
        parse_ok("4k3/8/8/b7/8/2P5/8/4K3 b - - 0 1");
        // black's own pieces around its king do not count as check
        parse_ok("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        parse_ok("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
    }

    // ---------- order of checks ----------

    #[test]
    fn first_failing_check_is_reported() {
        // no white king and a stale castling right: the king check runs first
        assert_eq!(
            invalid("4k3/8/8/8/8/8/8/7R w K - 0 1"),
            PositionError::KingCount { white: 0, black: 1 }
        );
        // all four rights stale: 'K' is checked first
        assert_eq!(
            invalid("4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1"),
            PositionError::CastlingMismatch('K')
        );
        // the a8 rook also gives check, but the castling check runs first
        assert_eq!(
            invalid("R3k3/8/8/8/8/8/8/4K3 w q - 0 1"),
            PositionError::CastlingMismatch('q')
        );
    }
}
