# Shiny Engine — Roadmap

Goal: an NNUE chess engine in Rust, written mostly by hand. Claude's role: review code, write tests to code against, explain concepts and help debug, without taking over the implementation.

## Done so far

### Board basics
- Bitboard layout: bit 0 = a1 … bit 63 = h8 (north = +8, east = +1)
- Starting-position bitboards, with a test checking that pieces don't overlap and the counts are right
- `Board` helpers: `shift(Direction)` (SouthEast = >> 7, SouthWest = >> 9), `new_at_index`, `set_index`, `is_index_set`, `empty_board`
- `File` / `Rank` / `Square` helpers (`from_index`, `from_square`, `to_char`, square names ↔ indices), `Piece` enum, `CastlingRights` type
- `Display` for `Position` (board plus FEN)
- `history: Vec<u64>` field on `Position`, not used yet

### 1. FEN (merged in PR #1)
- `Position::to_fen()`
- `Position::from_fen(fen) -> Result<Position, FenError>`: single-pass board parsing, 4 or 6 fields (missing clocks default to `0 1`), extra whitespace allowed
- Syntax errors as `FenError`: field count, rank count, rank length, unknown piece, side to move, castling letters, en passant square / rank vs side to move, move counters
- Position checks in `validate.rs` (`pre_search_validation`, run at the end of `from_fen`; errors are `PositionError`, wrapped as `FenError::InvalidPosition`):
  - exactly one king per side
  - no pawns on rank 1 or 8
  - each castling right has its king and rook on their home squares
  - en passant: the pawn that just moved is in front of the ep square, and the ep square is empty
- Tests in `fen.rs` and `validate.rs` (round trips incl. Kiwipete and perft positions 3–5, every error variant)

### 2. Move representation (branch `featureMoves`)
- `Move(u16)` in `game/position/moves.rs`: from square in bits 10–15, to square in bits 4–9, flag in bits 0–3
- `Move::new(from, to, flag)`, getters and setters for each field, `to_uci()` (`"e2e4"`, `"e7e8q"`; castling as the king's move, en passant as the pawn's)
- `MoveFlag` enum in `dto/move_flag.rs`, Chess Programming Wiki codes: 0 quiet, 1 double push, 2/3 king/queen castle, 4 capture, 5 en passant, 8–11 promotions (N/B/R/Q), 12–15 promotion captures
  - `get_code()` / `from_code()`, `is_capture()`, `is_promotion()`, `promotion_piece(white) -> Option<Piece>`, `promotion_char() -> Option<char>`
- Tests in `moves.rs` and `move_flag.rs` (every from × to × flag round trip, bit layout, setters only touching their own field, all UCI cases)

### Open from earlier steps
- "Side not to move is not in check" validation: add once `is_square_attacked` exists (step 3).

## Next steps

3. **Attack tables**
   - Precomputed knight, king and pawn attacks for every square.
   - Sliding pieces (bishop, rook, queen): ray loops first, magic bitboards later.
   - `is_square_attacked(square, by_color)` for check detection and castling.
4. **Move generation**
   - Pseudo-legal moves first; legality by make → is king attacked? → unmake.
   - Special cases: castling (rights, empty squares, not castling out of, through or into check), en passant, promotions.
5. **Make/unmake + Zobrist + history**
   - Update the hash incrementally inside make/unmake.
   - `compute_hash_from_scratch()` plus a `debug_assert_eq!` against the incremental hash.
   - History: `Vec<u64>` used as a stack (push on make, pop on unmake).
   - Repetition check: scan back only `halfmoves` entries, comparing every second one.
   - Inside search, treat a single repeat as a draw; require a true three-fold only for positions from the game history.
   - Include side to move and castling rights in the hash. Add the en-passant key only when that capture is actually possible.
6. **Perft (the most important bug check)**
   - Start position, depths 1–5: 20 / 400 / 8,902 / 197,281 / 4,865,609.
   - Use the Chess Programming Wiki test positions (Kiwipete etc.).
   - Use perft divide (a count per root move) to find bugs.
7. **UCI protocol:** `uci`, `isready`, `position`, `go`, `stop`. Test in a GUI such as Cute Chess or Arena.
8. **Simple evaluation:** material + piece-square tables. Needed for building the search, and later for generating NNUE training data.
9. **Search**
   - Negamax with alpha-beta.
   - Quiescence search (keep searching captures so the engine doesn't stop mid-exchange).
   - Iterative deepening + time management.
   - Move ordering: captures by MVV-LVA, then killer moves, then history.
   - Transposition table keyed by the Zobrist hash.
   - Later: null-move pruning, late move reductions.
10. **Testing changes with SPRT:** engine-vs-engine matches with Cute Chess or fastchess.
11. **NNUE**
    - Generate training data by self-play with the step-8 engine (positions, search scores, game results).
    - Train a small network, e.g. 768 inputs → 128 hidden units → 1 output; `bullet` is a Rust trainer.
    - Write inference in Rust, with incremental updates to the first layer during make/unmake.
    - Iterate: new network → better data → retrain.
