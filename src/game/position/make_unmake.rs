use crate::{
    dto::{
        board::Board,
        castling::CastlingRights,
        direction::Direction,
        move_flag::MoveFlag,
        moves::Move,
        piece::Piece,
        square::{Square, SquareValue},
        undo_move::UndoMove,
        zobrist::ZobristKeys,
    },
    game::position::Position,
};

impl Position {
    fn clear_and_set(&mut self, from: SquareValue, to: SquareValue, piece_type: Piece) {
        let board = self.get_board_for_piece(piece_type);
        *board = board.clear_index(from).set_index(to);
        self.pieces_on_board[from.value as usize] = Piece::Empty;
        self.pieces_on_board[to.value as usize] = piece_type;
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

    fn promote_piece(
        &mut self,
        from_sq_value: SquareValue,
        to_sq_value: SquareValue,
        is_capture: bool,
        promoted_piece: Piece,
    ) -> Piece {
        let mut captured = Piece::Empty;
        if is_capture {
            captured = self.piece_at(to_sq_value.value);
            let captured_board = self.get_board_for_square(to_sq_value);
            *captured_board = captured_board.clear_index(to_sq_value);
        }

        let pawns = self.get_board_for_square(from_sq_value);
        *pawns = pawns.clear_index(from_sq_value);
        self.pieces_on_board[from_sq_value.value as usize] = Piece::Empty;

        let promoted_board = self.get_board_for_piece(promoted_piece);
        *promoted_board = promoted_board.set_index(to_sq_value);
        self.pieces_on_board[to_sq_value.value as usize] = promoted_piece;

        captured
    }

    fn get_board_for_square(&mut self, sq_value: SquareValue) -> &mut Board {
        let piece = self.piece_at(sq_value.value);
        self.get_board_for_piece(piece)
    }

    // Null move: Clear en passant, flip side, update hash
    pub fn make_move(&mut self, mv: Move, is_null_move: bool) -> UndoMove {
        let old_hash = self.hash;
        let old_castling_rights = self.castling_rights;
        let old_en_passant = self.en_passant;
        let old_halfmoves = self.halfmoves;
        let old_en_passant_key = ZobristKeys::en_passant(self);
        let old_plies_from_null = self.plies_from_null;

        if is_null_move {
            self.en_passant = Board::empty_board();
            self.turn = !self.turn;
            self.halfmoves += 1;
            self.hash = ZobristKeys::update_hash_null_move(old_hash, old_en_passant_key, self);
            self.history.push(self.hash);
            self.plies_from_null = 0;
            return UndoMove::new_null_move(
                old_en_passant,
                old_halfmoves,
                old_hash,
                old_plies_from_null,
            );
        }
        self.plies_from_null += 1;

        let move_flag: MoveFlag = mv.get_flag().unwrap();

        let from = mv.get_from_sq();
        let from_sq_value = SquareValue::new(from);

        let to = mv.get_to_sq();
        let to_sq_value = SquareValue::new(to);

        let piece = self.piece_at(from_sq_value.value);

        let mut piece_captured = Piece::Empty;

        match move_flag {
            MoveFlag::QuietMove => match piece {
                Piece::WhitePawn => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::WhitePawn)
                }
                Piece::WhiteBishop => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::WhiteBishop)
                }
                Piece::WhiteKing => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::WhiteKing)
                }
                Piece::WhiteKnight => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::WhiteKnight)
                }
                Piece::WhiteQueen => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::WhiteQueen)
                }
                Piece::WhiteRook => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::WhiteRook)
                }

                Piece::BlackPawn => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackPawn)
                }
                Piece::BlackBishop => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackBishop)
                }
                Piece::BlackKing => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackKing)
                }
                Piece::BlackKnight => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackKnight)
                }
                Piece::BlackQueen => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackQueen)
                }
                Piece::BlackRook => {
                    self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackRook)
                }
                _ => {}
            },
            MoveFlag::DoublePawnPush => {
                self.en_passant = Board::new_at_index(
                    SquareValue::to_square((from_sq_value.value + to_sq_value.value) >> 1)
                        .get_square(),
                );
                self.clear_and_set(
                    from_sq_value,
                    to_sq_value,
                    self.piece_at(from_sq_value.value),
                );
            }
            MoveFlag::KingCastle => match piece {
                Piece::WhiteKing => {
                    let castling_squares = Piece::get_castling_squares(true, true).0;
                    self.clear_and_set(
                        SquareValue::new(castling_squares[0]),
                        SquareValue::new(castling_squares[2]),
                        Piece::WhiteKing,
                    );
                    self.clear_and_set(
                        SquareValue::new(castling_squares[1]),
                        SquareValue::new(castling_squares[3]),
                        Piece::WhiteRook,
                    );
                }
                Piece::BlackKing => {
                    let castling_squares = Piece::get_castling_squares(true, false).0;
                    self.clear_and_set(
                        SquareValue::new(castling_squares[0]),
                        SquareValue::new(castling_squares[2]),
                        Piece::BlackKing,
                    );
                    self.clear_and_set(
                        SquareValue::new(castling_squares[1]),
                        SquareValue::new(castling_squares[3]),
                        Piece::BlackRook,
                    );
                }
                _ => {}
            },
            MoveFlag::QueenCastle => match piece {
                Piece::WhiteKing => {
                    let castling_squares = Piece::get_castling_squares(false, true).0;
                    self.clear_and_set(
                        SquareValue::new(castling_squares[0]),
                        SquareValue::new(castling_squares[2]),
                        Piece::WhiteKing,
                    );
                    self.clear_and_set(
                        SquareValue::new(castling_squares[1]),
                        SquareValue::new(castling_squares[3]),
                        Piece::WhiteRook,
                    );
                }
                Piece::BlackKing => {
                    let castling_squares = Piece::get_castling_squares(false, false).0;
                    self.clear_and_set(
                        SquareValue::new(castling_squares[0]),
                        SquareValue::new(castling_squares[2]),
                        Piece::BlackKing,
                    );
                    self.clear_and_set(
                        SquareValue::new(castling_squares[1]),
                        SquareValue::new(castling_squares[3]),
                        Piece::BlackRook,
                    );
                }
                _ => {}
            },
            MoveFlag::Capture => {
                piece_captured = self.piece_at(to_sq_value.value);
                let captured_board = self.get_board_for_square(to_sq_value);
                *captured_board = captured_board.clear_index(to_sq_value);
                self.pieces_on_board[to_sq_value.value as usize] = Piece::Empty;

                self.clear_and_set(
                    from_sq_value,
                    to_sq_value,
                    self.piece_at(from_sq_value.value),
                );
            }
            MoveFlag::EnPassantCapture => {
                let en_passant_sq = Board::get_square_set(self.en_passant);
                piece_captured = if self.turn {
                    Piece::BlackPawn
                } else {
                    Piece::WhitePawn
                };

                let direction = if piece == Piece::WhitePawn {
                    Direction::South
                } else {
                    Direction::North
                };
                let sq_to_clear = Board::get_square_set(
                    Board::new_at_index(SquareValue::new(en_passant_sq)).shift(direction),
                );
                match self.turn {
                    true => {
                        self.clear_and_set(from_sq_value, to_sq_value, Piece::WhitePawn);
                        self.b_pawns = self.b_pawns.clear_index(SquareValue::new(sq_to_clear));
                        self.pieces_on_board[SquareValue::new(sq_to_clear).value as usize] =
                            Piece::Empty;
                    }
                    false => {
                        self.clear_and_set(from_sq_value, to_sq_value, Piece::BlackPawn);
                        self.w_pawns = self.w_pawns.clear_index(SquareValue::new(sq_to_clear));
                        self.pieces_on_board[SquareValue::new(sq_to_clear).value as usize] =
                            Piece::Empty;
                    }
                }
            }
            MoveFlag::KnightPromotion => {
                self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    false,
                    if self.turn {
                        Piece::WhiteKnight
                    } else {
                        Piece::BlackKnight
                    },
                );
            }
            MoveFlag::BishopPromotion => {
                self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    false,
                    if self.turn {
                        Piece::WhiteBishop
                    } else {
                        Piece::BlackBishop
                    },
                );
            }
            MoveFlag::RookPromotion => {
                self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    false,
                    if self.turn {
                        Piece::WhiteRook
                    } else {
                        Piece::BlackRook
                    },
                );
            }
            MoveFlag::QueenPromotion => {
                self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    false,
                    if self.turn {
                        Piece::WhiteQueen
                    } else {
                        Piece::BlackQueen
                    },
                );
            }
            MoveFlag::KnightPromotionCapture => {
                piece_captured = self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    true,
                    if self.turn {
                        Piece::WhiteKnight
                    } else {
                        Piece::BlackKnight
                    },
                );
            }
            MoveFlag::BishopPromotionCapture => {
                piece_captured = self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    true,
                    if self.turn {
                        Piece::WhiteBishop
                    } else {
                        Piece::BlackBishop
                    },
                );
            }
            MoveFlag::RookPromotionCapture => {
                piece_captured = self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    true,
                    if self.turn {
                        Piece::WhiteRook
                    } else {
                        Piece::BlackRook
                    },
                );
            }
            MoveFlag::QueenPromotionCapture => {
                piece_captured = self.promote_piece(
                    from_sq_value,
                    to_sq_value,
                    true,
                    if self.turn {
                        Piece::WhiteQueen
                    } else {
                        Piece::BlackQueen
                    },
                );
            }
        }

        if !self.turn {
            self.fullmoves += 1;
        }
        self.turn = !self.turn;
        if move_flag != MoveFlag::DoublePawnPush {
            self.en_passant = Board::empty_board();
        }

        match piece {
            Piece::WhiteKing => {
                self.castling_rights.rights &=
                    CastlingRights::BLACK_QUEENSIDE | CastlingRights::BLACK_KINGSIDE;
            }
            Piece::BlackKing => {
                self.castling_rights.rights &=
                    CastlingRights::WHITE_QUEENSIDE | CastlingRights::WHITE_KINGSIDE;
            }
            Piece::WhiteRook => {
                if from_sq_value.square == Square::A1 {
                    self.castling_rights.rights &= !CastlingRights::WHITE_QUEENSIDE;
                } else if from_sq_value.square == Square::H1 {
                    self.castling_rights.rights &= !CastlingRights::WHITE_KINGSIDE;
                }
            }
            Piece::BlackRook => {
                if from_sq_value.square == Square::A8 {
                    self.castling_rights.rights &= !CastlingRights::BLACK_QUEENSIDE;
                } else if from_sq_value.square == Square::H8 {
                    self.castling_rights.rights &= !CastlingRights::BLACK_KINGSIDE;
                }
            }
            _ => {}
        };

        if move_flag.is_capture() {
            if piece_captured == Piece::WhiteRook {
                if to_sq_value.square == Square::H1 {
                    self.castling_rights.rights &= !CastlingRights::WHITE_KINGSIDE;
                } else if to_sq_value.square == Square::A1 {
                    self.castling_rights.rights &= !CastlingRights::WHITE_QUEENSIDE;
                }
            } else if piece_captured == Piece::BlackRook {
                if to_sq_value.square == Square::H8 {
                    self.castling_rights.rights &= !CastlingRights::BLACK_KINGSIDE;
                } else if to_sq_value.square == Square::A8 {
                    self.castling_rights.rights &= !CastlingRights::BLACK_QUEENSIDE;
                }
            }
        }

        if matches!(piece, Piece::WhitePawn | Piece::BlackPawn) || move_flag.is_capture() {
            self.halfmoves = 0;
        } else {
            self.halfmoves += 1;
        }

        self.hash = ZobristKeys::update_hash(
            old_hash,
            mv,
            piece,
            piece_captured,
            old_castling_rights,
            old_en_passant_key,
            self,
        );
        self.history.push(self.hash);
        debug_assert_eq!(self.hash, ZobristKeys::generate_hash(self));

        UndoMove::new(
            mv,
            piece_captured,
            old_castling_rights,
            old_en_passant,
            old_halfmoves,
            old_hash,
        )
    }

    pub fn unmake_move(&mut self, undo_move: UndoMove) {
        self.hash = undo_move.hash;
        self.en_passant = undo_move.en_passant;
        self.history.pop();
        self.halfmoves = undo_move.halfmoves;

        if undo_move.is_null_move {
            self.turn = !self.turn;
            self.plies_from_null = undo_move.plies_from_null;
            return;
        }
        self.plies_from_null -= 1;

        let move_flag: MoveFlag = undo_move.mv.get_flag().unwrap();

        let from = undo_move.mv.get_from_sq();
        let from_sq_value = SquareValue::new(from);

        let to = undo_move.mv.get_to_sq();
        let to_sq_value = SquareValue::new(to);

        if move_flag.is_promotion() {
            let promoted = self.get_board_for_square(to_sq_value);
            *promoted = promoted.clear_index(to_sq_value);
            self.pieces_on_board[to_sq_value.value as usize] = Piece::Empty;

            let pawn = if self.turn {
                Piece::BlackPawn
            } else {
                Piece::WhitePawn
            };
            let pawns = self.get_board_for_piece(pawn);
            *pawns = pawns.set_index(from_sq_value);
            self.pieces_on_board[from_sq_value.value as usize] = pawn;
        } else {
            self.clear_and_set(to_sq_value, from_sq_value, self.piece_at(to_sq_value.value));
        }

        let piece_captured: Piece = undo_move.captured;
        if piece_captured != Piece::Empty {
            let captured_sq = if move_flag == MoveFlag::EnPassantCapture {
                let index = if self.turn {
                    to_sq_value.value + 8
                } else {
                    to_sq_value.value - 8
                };
                SquareValue::to_square(index).get_square()
            } else {
                to_sq_value
            };
            let board_for_piece = self.get_board_for_piece(piece_captured);
            *board_for_piece = board_for_piece.set_index(captured_sq);
            self.pieces_on_board[captured_sq.value as usize] = piece_captured;
        }

        if move_flag == MoveFlag::KingCastle || move_flag == MoveFlag::QueenCastle {
            let white_moved = !self.turn;
            let castling_squares =
                Piece::get_castling_squares(move_flag == MoveFlag::KingCastle, white_moved).0;
            let rook = if white_moved {
                Piece::WhiteRook
            } else {
                Piece::BlackRook
            };

            self.clear_and_set(
                SquareValue::new(castling_squares[3]),
                SquareValue::new(castling_squares[1]),
                rook,
            );
        }

        self.turn = !self.turn;
        self.castling_rights = undo_move.castling_rights;
        if !self.turn {
            self.fullmoves -= 1;
        }
    }
}
