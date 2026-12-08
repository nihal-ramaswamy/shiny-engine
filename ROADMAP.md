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
- `get_legal_captures()` (captures + promotions) and `get_legal_captures_and_checks()` for quiescence; `in_check()`
- `MoveList`: fixed array of 256 moves on the stack (derefs to a slice), with `push`, `retain`, `insert`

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

### Speed work so far
- `MoveList` instead of `Vec` (+9%), flat magic tables in one `LazyLock` each (−7% instructions), mailbox `pieces_on_board: [Piece; 64]` so `piece_at` is a lookup (−29% instructions)

### 7. UCI (`game/uci/uci.rs`, `dto/go_params.rs`, `dto/uci_flags.rs`)
- `uci` → `id name` / `id author` / `uciok`, `isready` → `readyok` (also during a search), `ucinewgame` (fresh `Search`), `position startpos|fen … moves …` (invalid input rejected), `stop`, `quit`
- `go`: `wtime`, `btime`, `winc`, `binc`, `movestogo`, `movetime`, `depth` (`u8`), `nodes`, `infinite` parsed by `GoParams`, turned into `SearchLimits` (soft and hard deadline, depth, nodes, start time) by `SearchLimits::from_go`
- The search runs on its own thread: `go` moves the `Search` in, the thread prints `bestmove` and hands the `Search` back through `JoinHandle<Search>`; any running search is stopped and joined before the next `go`, `stop`, `ucinewgame` or `quit`
- `info depth … score cp N | score mate N … nodes … nps … time … pv …` after every finished depth (PV by walking the transposition table)
- Playing on Lichess as **shiny_engine** through lichess-bot (pondering off, no UCI options)

### 8. Evaluation (`game/evaluation/evaulate.rs`)
- PeSTO tapered evaluation: middlegame and endgame material + piece-square tables, blended by game phase (capped at 24), score from the side to move's view
- Tests: start position 0, sign flip, mirror symmetry, phase cap and more

### 9. Search (`game/search/search.rs`)
- Negamax alpha-beta with a root that returns the best move and score; mate scores `MATE_VALUE − ply`; search window `±INF_MATE_VALUE`
- Draws below the root: fifty-move rule and three-fold repetition
- Quiescence: captures and promotions sorted by MVV-LVA (en passant and promotions scored too), quiet checks only at the first quiescence ply, all moves when in check (no standing pat), mate detection
- Iterative deepening from depth 1, capped at `MAX_PLY − 1`
- Transposition table: 2^19 entries (12 MB) on the heap, key check, depth stored as plies remaining, Exact / Lower / Upper bounds, mate scores stored relative to the position, never a score cutoff at the root, stored move tried first
- Move ordering: table move, MVV-LVA captures, two killer moves per ply, then quiet moves
- Limits: depth, nodes, soft and hard deadline, stop flag; checked every 4,096 nodes; depth 1 always finishes; a stopped depth is discarded and nothing is stored after a stop; node counter covers main search and quiescence, once per position
- 64 search tests, including a comparison against plain alpha-beta and checks for every stop case

## To do

### Time management
- [ ] Don't start a new depth after half of the soft limit (tested: first move in 3+2 went from 23 s to 7.7 s)
- [ ] Tighter hard limit: `min(2 × base, time / 5, available)`
- [ ] Raise `OVERHEAD_MS` (or rely on lichess-bot's `move_overhead`) if the bot ever flags
- [ ] Later: predict the next depth's time from the last two depths

### Performance (measure first)
- [ ] `bench` command: fixed positions to a fixed depth, printing total nodes and nps
- [ ] Profile with `cargo instruments` or `cargo flamegraph` before optimising
- [ ] Don't make every move twice: legal move generation with pins and a check mask, or search pseudo-legal moves and skip a move once it turns out illegal after `make_move`
- [ ] Generate captures directly for quiescence instead of filtering the full move list
- [ ] Detect "this move gives check" from attack tables instead of make/unmake (quiet checks at the first quiescence ply)
- [ ] Lazy move ordering: pick the best remaining move each time instead of `sort_by_cached_key` (no allocation per node, no sorting after an early cutoff)
- [ ] Incremental evaluation: update the PeSTO mg/eg sums in `make_move` / `unmake_move` (the same structure NNUE needs)
- [ ] Release profile: `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `target-cpu=native`
- [ ] Smaller transposition table entries (24 → 16 bytes)

### Search
- [ ] Two-fold repetition inside the search (`is_repetition()`), scanning only back to the last irreversible move
- [ ] Swap the table move to the front first, then sort `moves[1..]`
- [ ] History heuristic for quiet moves
- [ ] Static exchange evaluation (SEE): bad captures after the killer moves
- [ ] PVS, null-move pruning, late move reductions, check extensions, aspiration windows
- [ ] PV table for exact principal variations

### UCI
- [ ] `option name Hash` + `setoption name Hash value N`
- [ ] `go infinite`: don't send `bestmove` before `stop` even when the depth limit is reached
- [ ] Skip the `info` line when the root has no legal moves
- [ ] `d`, `eval` and `bench` commands (already in `UciCommand`)
- [ ] Optional: `go mate N`, `searchmoves`, pondering (`ponderhit`)
- [ ] Perft divide / `go perft N`

### Testing
- [ ] SPRT matches with fastchess or Cute Chess for every search and eval change

### NNUE
- [ ] Data generation: self-play at a fixed node count from randomised openings (positions, scores, results)
- [ ] Train a small network (768 → 128×2 → 1) with `bullet`
- [ ] Inference in Rust: accumulator updated incrementally in make/unmake, quantised weights
- [ ] SPRT against PeSTO, then iterate: new data → retrain → test
