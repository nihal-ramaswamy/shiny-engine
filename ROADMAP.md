# Shiny Engine — Roadmap

Goal: an NNUE chess engine in Rust, written mostly by hand. Claude's role: review code, write tests to code against, explain concepts and help debug, without taking over the implementation.

## Done so far

### Board basics
- Bitboard layout: bit 0 = a1 … bit 63 = h8 (north = +8, east = +1)
- Starting-position bitboards, with a test checking that pieces don't overlap and the counts are right
- `Board` helpers: `shift(Direction)` (SouthEast = >> 7, SouthWest = >> 9), `new_at_index`, `set_index`, `clear_index`, `is_index_set`, `is_square_empty`, `get_square_set` (lowest set square), `empty_board`
- `File` / `Rank` / `Square` helpers (`from_index`, `from_square`, `to_char`, square names ↔ indices), `Piece` enum (`to_index`, `get_all_pieces`, rank masks, castling squares), `CastlingRights` (4-bit mask: K = 8, Q = 4, k = 2, q = 1)
- `Display` for `Position` (board plus FEN), `piece_at(square)`

### 1. FEN (merged in PR #1)
- `Position::to_fen()`
- `Position::from_fen(fen) -> Result<Position, FenError>`: single-pass board parsing, 4 or 6 fields (missing clocks default to `0 1`), extra whitespace allowed; computes the starting hash and puts it in `history`
- Syntax errors as `FenError`: field count, rank count, rank length, unknown piece, side to move, castling letters, en passant square / rank vs side to move, move counters
- Position checks in `validate.rs` (`pre_search_validation`, run at the end of `from_fen`; errors are `PositionError`, wrapped as `FenError::InvalidPosition`):
  1. exactly one king per side
  2. no pawns on rank 1 or 8
  3. en passant: the pawn that just moved is in front of the ep square, and the ep square is empty
  4. each castling right has its king and rook on their home squares
  5. the side not to move is not in check (`SideNotToMoveInCheck(colour)`; runs last)
- Tests in `fen.rs` and `validate.rs` (round trips incl. Kiwipete and perft positions 3–5, every error variant)

### 2. Move representation
- `Move(u16)` in `dto/moves.rs`: from square in bits 10–15, to square in bits 4–9, flag in bits 0–3
- `Move::new(from, to, flag)`, getters and setters for each field, `to_uci()` (`"e2e4"`, `"e7e8q"`; castling as the king's move, en passant as the pawn's)
- `MoveFlag` enum in `dto/move_flag.rs`, Chess Programming Wiki codes: 0 quiet, 1 double push, 2/3 king/queen castle, 4 capture, 5 en passant, 8–11 promotions (N/B/R/Q), 12–15 promotion captures
  - `get_code()` / `from_code()`, `is_capture()`, `is_promotion()`, `promotion_piece(white) -> Option<Piece>`, `promotion_char() -> Option<char>`
- Tests in `moves.rs` and `move_flag.rs` (every from × to × flag round trip, bit layout, setters only touching their own field, all UCI cases)

### 3. Attack tables (`game/attack_tables/`)
- Knight, king and pawn attacks as `const fn` tables, one entry per square (pawns per colour)
- Rook and bishop: magic bitboards
  - relevance masks (each ray without its edge square), carry-rippler subset enumeration, `slow_attacks` reference
  - plain magics found with a seeded `StdRng`, checked by `magic_works`; rook 12 bits (4096 slots, shift 52), bishop 9 bits (512 slots, shift 55)
  - tables built once in `LazyLock` statics, on the heap (`Vec`); `attack_tables::init()` forces them at startup
- Queen = rook | bishop (no separate table)
- `SlidingAttacks::get_directions() -> &'static [Direction]`
- `Position::is_square_attacked(square, turn)`: `turn = true` means attacked by white. Reverse lookup (put each piece type on the square); pawns use the opposite colour's table, sliders use the full occupancy, en passant is not an attack
- Tests for every table against independent references, and `is_square_attacked` against a brute-force version on every square

### 4. Move generation (`game/position/move_gen.rs`)
- `get_pseudo_legal_moves(turn)`
  - pawns: single and double pushes (both squares empty), captures, 4 promotions per promoting push or capture, en passant only for the side to move
  - knights, bishops, rooks, queens, king: one generic helper over `PieceAttacks`, split into captures and quiet moves
  - castling: right present, squares between king and rook empty, king not on / through / onto an attacked square (b1 / b8 only need to be empty)
- `get_legal_moves()`: make the move → is the mover's king attacked? → unmake

### 5. Make/unmake + Zobrist (`game/position/make_unmake.rs`, `dto/zobrist.rs`)
- `make_move(mv) -> UndoMove` handles every flag: captures, en passant (pawn behind the to-square), double push (sets the ep square), castling (moves the rook), promotions with and without capture
  - updates castling rights (king moves, rook moves, captures on a1/h1/a8/h8), clears / sets the en passant square, resets or increments the halfmove clock, fullmove number, side to move
- `UndoMove { mv, captured, castling_rights, en_passant, halfmoves, hash }`, values from before the move
- `unmake_move(undo)` restores the position exactly (checked by 9,593 make+unmake round trips)
- `ZobristKeys`: one `LazyLock` table from a single seeded RNG
  - 768 piece-square keys, 1 black-to-move key, 16 castling keys (one per rights combination), 8 en passant file keys
  - en passant key only when a pawn of the side to move can actually capture
  - `generate_hash(&pos)` from scratch; `update_hash(...)` incremental in `make_move`, checked with `debug_assert_eq!` against `generate_hash`
- `history: Vec<u64>` of hashes: pushed in `make_move`, popped in `unmake_move`

### 6. Perft (tests in `move_gen.rs`)
- Matches every published count tested:
  - Chess Programming Wiki positions 1–6 at shallow depths, plus `1k6/1b6/...`
  - all 14 TalkChess tests by Martin Sedlak (illegal en passant, castling gives check, promote out of check, self stalemate, …)
  - deep runs: start position depth 6 = 119,060,324; Kiwipete depth 5 = 193,690,690; position 3 depth 7 = 178,633,661; position 4 depth 6 = 706,045,033
- Fast tests run with `cargo test` (about 20 s in debug); the four deep ones are `#[ignore]` (`cargo test --release -- --ignored`, about 2 min)
- Speed: about 15 million nodes per second in release (legality by make/unmake)

### Open from earlier steps
- `Position::default()` doesn't push its starting hash onto `history` yet (`from_fen` does).
- Perft divide (a count per root move): not needed while perft passes; add it (or `go perft N` in UCI) before optimising move generation.

## Next steps

7. **UCI protocol:** `uci`, `isready`, `position startpos/fen ... moves ...`, `go`, `stop`, `quit`. Test in a GUI such as Cute Chess or Arena; a random legal move is enough to start.
8. **Simple evaluation:** material + piece-square tables. Needed for building the search, and later for generating NNUE training data.
9. **Search**
   - Negamax with alpha-beta.
   - Quiescence search (keep searching captures so the engine doesn't stop mid-exchange).
   - Iterative deepening + time management.
   - Move ordering: captures by MVV-LVA, then killer moves, then history.
   - Transposition table keyed by the Zobrist hash.
   - Repetition detection with `history`: scan back only `halfmoves` entries, comparing every second one. Inside search, treat a single repeat as a draw; require a true three-fold only for positions from the game history.
   - Later: null-move pruning, late move reductions.
10. **Testing changes with SPRT:** engine-vs-engine matches with Cute Chess or fastchess.
11. **NNUE**
    - Generate training data by self-play with the step-8 engine (positions, search scores, game results).
    - Train a small network, e.g. 768 inputs → 128 hidden units → 1 output; `bullet` is a Rust trainer.
    - Write inference in Rust, with incremental updates to the first layer during make/unmake.
    - Iterate: new network → better data → retrain.
