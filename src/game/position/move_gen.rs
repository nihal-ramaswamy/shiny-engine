use crate::{
    dto::{
        board::Board,
        color::Color,
        direction::Direction,
        move_flag::MoveFlag,
        move_list::MoveList,
        moves::Move,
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
    /// Pushes the moves of every piece in `piece_placement` onto `moves`.
    fn get_pseudo_legal_moves_for_piece<T: PieceAttacks>(
        moves: &mut MoveList,
        mut piece_placement: Board,
        all_occupancy: Board,
        opp_occupancy: Board,
        turn: Color,
    ) {
        while piece_placement.board != 0 {
            let sq = Board::get_square_set(piece_placement);
            let sq_value = SquareValue::new(sq);

            let jumps = T::attacks(sq_value, all_occupancy, turn);

            let mut captures = Board {
                board: jumps.board & opp_occupancy.board,
            };
            let mut non_captures = Board {
                board: jumps.board & !all_occupancy.board,
            };

            while captures.board != 0 {
                let sq_jump = Board::get_square_set(captures);
                let sq_jump_value = SquareValue::new(sq_jump);
                moves.push(Move::new(sq_value, sq_jump_value, MoveFlag::Capture));
                captures.board ^= Board::new_at_index(sq_jump_value).board;
            }

            while non_captures.board != 0 {
                let sq_jump = Board::get_square_set(non_captures);
                let sq_jump_value = SquareValue::new(sq_jump);
                moves.push(Move::new(sq_value, sq_jump_value, MoveFlag::QuietMove));
                non_captures.board ^= Board::new_at_index(sq_jump_value).board;
            }

            piece_placement.board ^= Board::new_at_index(sq_value).board;
        }
    }

    pub fn get_pseudo_legal_moves(&self, turn: Color) -> MoveList {
        let mut pseudo_legal_moves = MoveList::new();
        let turn_occupancy = self.get_occupancy(turn);
        let opp_occupancy = self.get_occupancy(!turn);
        let all_occupancy = Board {
            board: turn_occupancy.board | opp_occupancy.board,
        };

        // Pawn captures/pushes, promotions
        let direction_shift = match turn {
            Color::White => Direction::North,
            Color::Black => Direction::South,
        };
        let turn_pawns = match turn {
            Color::White => self.w_pawns,
            Color::Black => self.b_pawns,
        };
        let pawns_except_last_rank = Board {
            board: turn_pawns.board & !Piece::get_second_last_rank_pawns(turn).board,
        };
        let pawns_starting_rank = Board {
            board: turn_pawns.board & Piece::get_starting_rank_pawns(turn).board,
        };
        let pawns_last_rank = Board {
            board: turn_pawns.board & Piece::get_second_last_rank_pawns(turn).board,
        };
        // Add en passant if legal
        let en_passant_square = Board::get_square_set(self.en_passant);
        if turn == self.turn && en_passant_square != Square::Empty {
            let en_passants = self.is_enpassant_legal(
                SquareValue::new(Board::get_square_set(self.en_passant)),
                turn,
            );
            for sq in en_passants {
                if sq == Square::Empty {
                    continue;
                }
                pseudo_legal_moves.push(Move::new(
                    SquareValue::new(sq),
                    SquareValue::new(en_passant_square),
                    MoveFlag::EnPassantCapture,
                ));
            }
        }

        // Pawn Captures except last rank
        let mut pawns = pawns_except_last_rank;

        while pawns.board != 0 {
            let sq = Board::get_square_set(pawns);
            let sq_value = SquareValue::new(sq);
            let mut possible_moves = Board {
                board: PawnAttacks::attacks(sq_value, opp_occupancy, turn).board
                    & opp_occupancy.board,
            };
            while possible_moves.board != 0 {
                let attack = SquareValue::new(Board::get_square_set(possible_moves));
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::Capture));
                possible_moves = Board {
                    board: possible_moves.board ^ Board::new_at_index(attack).board,
                };
            }

            pawns = Board {
                board: pawns.board ^ Board::new_at_index(sq_value).board,
            }
        }

        // Pawn pushes
        pawns = pawns_except_last_rank;

        // Single pushes
        while pawns.board != 0 {
            let sq = Board::get_square_set(pawns);
            let sq_value = SquareValue::new(sq);

            let temp_board = Board::new_at_index(sq_value).shift(direction_shift);
            if temp_board.board & all_occupancy.board == 0 {
                let attack = SquareValue::new(Board::get_square_set(temp_board));
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::QuietMove));
            }

            pawns = Board {
                board: pawns.board ^ Board::new_at_index(sq_value).board,
            }
        }

        // Double pushes
        pawns = pawns_starting_rank;
        while pawns.board != 0 {
            let sq = Board::get_square_set(pawns);
            let sq_value = SquareValue::new(sq);
            let mut temp_board = Board::new_at_index(sq_value).shift(direction_shift);

            let middle = SquareValue::new(Board::get_square_set(temp_board));
            temp_board = Board::new_at_index(middle).shift(direction_shift);
            let attack = SquareValue::new(Board::get_square_set(temp_board));

            if Board::new_at_index(middle).board & all_occupancy.board == 0
                && temp_board.board & all_occupancy.board == 0
            {
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::DoublePawnPush));
            }

            pawns = Board {
                board: pawns.board ^ Board::new_at_index(sq_value).board,
            }
        }

        // Promotions
        pawns = pawns_last_rank;
        // Promotion without capture
        while pawns.board != 0 {
            let sq = Board::get_square_set(pawns);
            let sq_value = SquareValue::new(sq);

            let temp_board = Board::new_at_index(sq_value).shift(direction_shift);
            if temp_board.board & all_occupancy.board == 0 {
                let attack = SquareValue::new(Board::get_square_set(temp_board));
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::RookPromotion));
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::KnightPromotion));
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::BishopPromotion));
                pseudo_legal_moves.push(Move::new(sq_value, attack, MoveFlag::QueenPromotion));
            }

            pawns = Board {
                board: pawns.board ^ Board::new_at_index(sq_value).board,
            }
        }
        // Promotion with capture
        pawns = pawns_last_rank;

        while pawns.board != 0 {
            let sq = Board::get_square_set(pawns);
            let sq_value = SquareValue::new(sq);
            let mut possible_moves = Board {
                board: PawnAttacks::attacks(sq_value, opp_occupancy, turn).board
                    & opp_occupancy.board,
            };
            while possible_moves.board != 0 {
                let attack = SquareValue::new(Board::get_square_set(possible_moves));
                pseudo_legal_moves.push(Move::new(
                    sq_value,
                    attack,
                    MoveFlag::RookPromotionCapture,
                ));
                pseudo_legal_moves.push(Move::new(
                    sq_value,
                    attack,
                    MoveFlag::KnightPromotionCapture,
                ));
                pseudo_legal_moves.push(Move::new(
                    sq_value,
                    attack,
                    MoveFlag::BishopPromotionCapture,
                ));
                pseudo_legal_moves.push(Move::new(
                    sq_value,
                    attack,
                    MoveFlag::QueenPromotionCapture,
                ));
                possible_moves = Board {
                    board: possible_moves.board ^ Board::new_at_index(attack).board,
                };
            }

            pawns = Board {
                board: pawns.board ^ Board::new_at_index(sq_value).board,
            }
        }

        // Knight moves
        Self::get_pseudo_legal_moves_for_piece::<KnightAttacks>(
            &mut pseudo_legal_moves,
            match turn {
                Color::White => self.w_knight,
                Color::Black => self.b_knight,
            },
            all_occupancy,
            opp_occupancy,
            turn,
        );

        // King moves
        Self::get_pseudo_legal_moves_for_piece::<KingAttacks>(
            &mut pseudo_legal_moves,
            match turn {
                Color::White => self.w_king,
                Color::Black => self.b_king,
            },
            all_occupancy,
            opp_occupancy,
            turn,
        );

        // Rook moves
        Self::get_pseudo_legal_moves_for_piece::<RookAttacks>(
            &mut pseudo_legal_moves,
            match turn {
                Color::White => self.w_rook,
                Color::Black => self.b_rook,
            },
            all_occupancy,
            opp_occupancy,
            turn,
        );

        // Bishop moves
        Self::get_pseudo_legal_moves_for_piece::<BishopAttacks>(
            &mut pseudo_legal_moves,
            match turn {
                Color::White => self.w_bishop,
                Color::Black => self.b_bishop,
            },
            all_occupancy,
            opp_occupancy,
            turn,
        );

        // Queen moves
        Self::get_pseudo_legal_moves_for_piece::<QueenAttacks>(
            &mut pseudo_legal_moves,
            match turn {
                Color::White => self.w_queen,
                Color::Black => self.b_queen,
            },
            all_occupancy,
            opp_occupancy,
            turn,
        );

        // Castling: flag indicates that the king and rook have not moved
        [(true, MoveFlag::KingCastle), (false, MoveFlag::QueenCastle)]
            .iter()
            .for_each(|f| {
                let castling_side = f.0;
                let move_flag = f.1;
                let castling_allowed = match castling_side {
                    true => self.castling_rights.is_king_side_castling_allowed(turn),
                    false => self.castling_rights.is_queen_side_castling_allowed(turn),
                };

                if !castling_allowed {
                    return;
                }

                let castling_squares = Piece::get_castling_squares(castling_side, turn);
                let king_rook_squares = castling_squares.0;
                let in_between_squares = castling_squares.1;

                if self.is_square_attacked(king_rook_squares[0], !turn) {
                    return;
                }

                let mut flag = true;
                for sq in in_between_squares {
                    if sq == Square::Empty {
                        continue;
                    }
                    // B1/B8 can be attacked
                    if (sq != in_between_squares[2] && self.is_square_attacked(sq, !turn))
                        || !Board::is_square_empty(all_occupancy, sq)
                    {
                        flag = false;
                        break;
                    }
                }
                if flag {
                    pseudo_legal_moves.push(Move::new(
                        SquareValue::new(king_rook_squares[0]),
                        SquareValue::new(king_rook_squares[2]),
                        move_flag,
                    ));
                }
            });

        pseudo_legal_moves
    }

    pub fn get_legal_moves(&mut self) -> MoveList {
        let turn = self.turn;
        let mut moves = self.get_pseudo_legal_moves(turn);

        moves.retain(|f| {
            let undo_move = self.make_move(f, false);
            let own_king_square = Board::get_square_set(if turn == Color::White {
                self.w_king
            } else {
                self.b_king
            });
            let flag = self.is_square_attacked(own_king_square, !turn);
            self.unmake_move(undo_move);
            !flag
        });
        moves
    }

    pub fn get_legal_captures(&mut self) -> MoveList {
        let turn = self.turn;
        let mut moves = self.get_pseudo_legal_moves(turn);

        moves.retain(|f| {
            let flag_kind = f.get_flag().unwrap();
            if !(flag_kind.is_capture() || flag_kind.is_promotion()) {
                return false;
            }

            let undo_move = self.make_move(f, false);

            let own_king_square = Board::get_square_set(if turn == Color::White {
                self.w_king
            } else {
                self.b_king
            });
            let flag = self.is_square_attacked(own_king_square, !turn);

            self.unmake_move(undo_move);

            let flag_kind = f.get_flag().unwrap();
            let tactical = flag_kind.is_capture() || flag_kind.is_promotion();
            !flag && tactical
        });
        moves
    }

    pub fn get_legal_captures_and_checks(&mut self) -> MoveList {
        let turn = self.turn;
        let mut moves = self.get_pseudo_legal_moves(turn);

        moves.retain(|f| {
            let undo_move = self.make_move(f, false);

            let own_king_square = Board::get_square_set(if turn == Color::White {
                self.w_king
            } else {
                self.b_king
            });
            let flag = self.is_square_attacked(own_king_square, !turn);

            let opp_king_square = Board::get_square_set(if turn == Color::Black {
                self.w_king
            } else {
                self.b_king
            });
            let opp_flag = self.is_square_attacked(opp_king_square, turn);

            self.unmake_move(undo_move);

            let flag_kind = f.get_flag().unwrap();
            let tactical = flag_kind.is_capture() || flag_kind.is_promotion() || opp_flag;
            !flag && tactical
        });
        moves
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perft(fen: &str, depth: u8) -> u64 {
        perft_recursive(&mut Position::from_fen(fen).unwrap(), depth)
    }

    fn perft_recursive(pos: &mut Position, depth: u8) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut count = 0;
        for mv in pos.get_legal_moves() {
            let undo_move = pos.make_move(mv, false);
            count += perft_recursive(pos, depth - 1);
            pos.unmake_move(undo_move);
        }
        count
    }

    fn assert_perft(fen: &str, depth: u8, expected: u64) {
        assert_eq!(perft(fen, depth), expected, "perft {depth} of {fen}");
    }

    // ---------- Chess Programming Wiki positions, shallow (run every time) ----------

    #[test]
    fn perft_start_position() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        assert_perft(fen, 1, 20);
        assert_perft(fen, 2, 400);
        assert_perft(fen, 3, 8902);
        assert_perft(fen, 4, 197281);
    }

    #[test]
    fn perft_kiwipete() {
        let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
        assert_perft(fen, 1, 48);
        assert_perft(fen, 2, 2039);
        assert_perft(fen, 3, 97862);
    }

    #[test]
    fn perft_position_3() {
        let fen = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -";
        assert_perft(fen, 1, 14);
        assert_perft(fen, 2, 191);
        assert_perft(fen, 3, 2812);
        assert_perft(fen, 4, 43238);
    }

    #[test]
    fn perft_position_4() {
        let fen = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
        assert_perft(fen, 1, 6);
        assert_perft(fen, 2, 264);
        assert_perft(fen, 3, 9467);
    }

    #[test]
    fn perft_position_5() {
        let fen = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
        assert_perft(fen, 1, 44);
        assert_perft(fen, 2, 1486);
        assert_perft(fen, 3, 62379);
    }

    #[test]
    fn perft_position_6() {
        let fen = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";
        assert_perft(fen, 1, 46);
        assert_perft(fen, 2, 2079);
        assert_perft(fen, 3, 89890);
    }

    #[test]
    fn perft_bishop_and_castling_rook() {
        assert_perft("1k6/1b6/8/8/7R/8/8/4K2R b K - 0 1", 5, 1063513);
    }

    // ---------- TalkChess perft tests by Martin Sedlak ----------

    #[test]
    fn perft_illegal_en_passant_1() {
        assert_perft("3k4/3p4/8/K1P4r/8/8/8/8 b - - 0 1", 6, 1134888);
    }

    #[test]
    fn perft_illegal_en_passant_2() {
        assert_perft("8/8/4k3/8/2p5/8/B2P2K1/8 w - - 0 1", 6, 1015133);
    }

    #[test]
    fn perft_en_passant_capture_checks_opponent() {
        assert_perft("8/8/1k6/2b5/2pP4/8/5K2/8 b - d3 0 1", 6, 1440467);
    }

    #[test]
    fn perft_short_castling_gives_check() {
        assert_perft("5k2/8/8/8/8/8/8/4K2R w K - 0 1", 6, 661072);
    }

    #[test]
    fn perft_long_castling_gives_check() {
        assert_perft("3k4/8/8/8/8/8/8/R3K3 w Q - 0 1", 6, 803711);
    }

    #[test]
    fn perft_castle_rights() {
        assert_perft("r3k2r/1b4bq/8/8/8/8/7B/R3K2R w KQkq - 0 1", 4, 1274206);
    }

    #[test]
    fn perft_castling_prevented() {
        assert_perft("r3k2r/8/3Q4/8/8/5q2/8/R3K2R b KQkq - 0 1", 4, 1720476);
    }

    #[test]
    fn perft_promote_out_of_check() {
        assert_perft("2K2r2/4P3/8/8/8/8/8/3k4 w - - 0 1", 6, 3821001);
    }

    #[test]
    fn perft_discovered_check() {
        assert_perft("8/8/1P2K3/8/2n5/1q6/8/5k2 b - - 0 1", 5, 1004658);
    }

    #[test]
    fn perft_promote_to_give_check() {
        assert_perft("4k3/1P6/8/8/8/8/K7/8 w - - 0 1", 6, 217342);
    }

    #[test]
    fn perft_under_promote_to_give_check() {
        assert_perft("8/P1k5/K7/8/8/8/8/8 w - - 0 1", 6, 92683);
    }

    #[test]
    fn perft_self_stalemate() {
        assert_perft("K1k5/8/P7/8/8/8/8/8 w - - 0 1", 6, 2217);
    }

    #[test]
    fn perft_stalemate_and_checkmate_1() {
        assert_perft("8/k1P5/8/1K6/8/8/8/8 w - - 0 1", 7, 567584);
    }

    #[test]
    fn perft_stalemate_and_checkmate_2() {
        assert_perft("8/8/2k5/5q2/5n2/8/5K2/8 b - - 0 1", 4, 23527);
    }

    // ---------- deep: 100M+ nodes each, run with `cargo test --release -- --ignored` ----------

    #[test]
    #[ignore = "slow: 119M nodes"]
    fn perft_start_position_deep() {
        assert_perft(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            6,
            119060324,
        );
    }

    #[test]
    #[ignore = "slow: 194M nodes"]
    fn perft_kiwipete_deep() {
        assert_perft(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -",
            5,
            193690690,
        );
    }

    #[test]
    #[ignore = "slow: 179M nodes"]
    fn perft_position_3_deep() {
        assert_perft("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -", 7, 178633661);
    }

    #[test]
    #[ignore = "slow: 706M nodes"]
    fn perft_position_4_deep() {
        assert_perft(
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            6,
            706045033,
        );
    }
}
