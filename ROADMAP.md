# Shiny Engine — Roadmap

Goal: an NNUE chess engine in Rust, written mostly by hand. Claude's role: review code, write tests to code against, explain concepts and help debug, without taking over the implementation.

## Done so far
- Bitboard layout: bit 0 = a1 … bit 63 = h8 (north = +8, east = +1)
- Starting-position bitboards, with a test checking that pieces don't overlap and the counts are right
- `Board::shift` directions (SouthEast = >> 7, SouthWest = >> 9)
- `to_fen()` and `Display` for `Position` (board plus FEN)
- `File` / `Rank` helpers (`from_index`, `from_square`, `to_char`), `Piece` enum, `CastlingRights` type
- `history: Vec<u64>` field added to `Position`, not used yet

## Next steps

1. **FEN parsing:** `Position::from_fen`, so you can load any position for testing.
2. **Move representation:** 16 bits (from 6 bits, to 6 bits, flags 4 bits: promotion / capture / castling / en passant / double push), plus `to_uci()` (e.g. "e2e4", "e7e8q").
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
