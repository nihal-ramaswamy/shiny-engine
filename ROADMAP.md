# Shiny Engine — Roadmap

Goal: an NNUE chess engine in Rust, written mostly by hand. Claude's role: review code, write tests to code against, explain concepts and help debug, without taking over the implementation.

## Done so far

### Code layout
- `dto/`: plain data types and helper structs: `Board`, `Square`, `File`, `Rank`, `Piece`, `Color`, `CastlingRights`, `Move`, `MoveFlag`, `MoveList`, `UndoMove`, `ZobristKeys`, `TranspositionCacheEntry`, `GoParams` / `SearchLimits`, `SearchParams`, `UciCommand`
- `dto/error/`: `FenError`, `PositionError`, `UciError`
- `game/attack_tables/`: precomputed and magic attack tables
- `game/position.rs` + `game/position/`: `fen.rs`, `validate.rs`, `move_gen.rs`, `make_unmake.rs`, `attacks.rs` (attacked squares, in check, SEE attackers, en passant), `draw.rs` (repetition, insufficient material)
- `game/search/`: `search.rs` (iterative deepening, negamax, quiescence), `move_ordering.rs`, `pruning.rs` (delta pruning, SEE, null move), `transposition_table.rs` (index, mate score adjustment), `info.rs` (UCI `info` line, PV), `bench.rs` (bench positions and runner)
- `game/evaluation/evaluate.rs`, `game/uci/uci.rs`, `utils/consts.rs`
- `scripts/Makefile`: building and running SPRT tests (see Testing setup)
- 294 tests (`cargo test`), 4 deep perft tests behind `#[ignore]`

### Board basics
- Bitboard layout: bit 0 = a1 … bit 63 = h8 (north = +8, east = +1)
- Starting-position bitboards, with a test checking that pieces don't overlap and the counts are right
- `Board` helpers: `shift(Direction)` (SouthEast = >> 7, SouthWest = >> 9), `new_at_index`, `set_index`, `clear_index`, `is_index_set`, `is_square_empty`, `get_square_set` (lowest set square), `empty_board`
- `File` / `Rank` / `Square` helpers (`from_index`, `from_square`, `to_char`, square names ↔ indices), `Piece` enum (`to_index`, `get_all_pieces`, rank masks, castling squares), `CastlingRights` (4-bit mask: K = 8, Q = 4, k = 2, q = 1)
- `Color` enum (`White`, `Black`, `!color` gives the other side) for the side to move and piece colours, instead of `bool`
- `Display` for `Position` (board plus FEN), `piece_at(square)`, `get_board_for_piece(piece)`

### 1. FEN (merged in PR #1)
- `Position::to_fen()`
- `Position::from_fen(fen) -> Result<Position, FenError>`: single-pass board parsing, 4 or 6 fields (missing clocks default to `0 1`), extra whitespace allowed; computes the starting hash and puts it in `history`
- Syntax errors as `FenError`: field count, rank count, rank length, unknown piece, side to move, castling letters, en passant square / rank vs side to move, move counters
- Position checks in `validate.rs` (`pre_search_validation`, run at the end of `from_fen`; errors are `PositionError`, wrapped as `FenError::InvalidPosition`):
  1. exactly one king per side
  2. no pawns on rank 1 or 8
  3. en passant: the pawn that just moved is in front of the ep square, and the ep square is empty
  4. each castling right has its king and rook on their home squares
  5. the side not to move is not in check (`SideNotToMoveInCheck(Color)`; runs last)
- Tests in `fen.rs` and `validate.rs` (round trips incl. Kiwipete and perft positions 3–5, every error variant)

### 2. Move representation
- `Move(u16)` in `dto/moves.rs`: from square in bits 10–15, to square in bits 4–9, flag in bits 0–3
- `Move::new(from, to, flag)`, getters and setters for each field, `to_uci()` (`"e2e4"`, `"e7e8q"`; castling as the king's move, en passant as the pawn's)
- `MoveFlag` enum in `dto/move_flag.rs`, Chess Programming Wiki codes: 0 quiet, 1 double push, 2/3 king/queen castle, 4 capture, 5 en passant, 8–11 promotions (N/B/R/Q), 12–15 promotion captures
  - `get_code()` / `from_code()`, `is_capture()`, `is_promotion()`, `promotion_piece(Color) -> Option<Piece>`, `promotion_char() -> Option<char>`
- Tests in `moves.rs` and `move_flag.rs` (every from × to × flag round trip, bit layout, setters only touching their own field, all UCI cases)

### 3. Attack tables (`game/attack_tables/`)
- Knight, king and pawn attacks as `const fn` tables, one entry per square (pawns per colour)
- Rook and bishop: magic bitboards
  - relevance masks (each ray without its edge square), carry-rippler subset enumeration, `slow_attacks` reference
  - plain magics found with a seeded `StdRng`, checked by `magic_works`; rook 12 bits (4096 slots, shift 52), bishop 9 bits (512 slots, shift 55)
  - tables built once in `LazyLock` statics, on the heap (`Vec`); `attack_tables::init()` forces them at startup
- Queen = rook | bishop (no separate table)
- `SlidingAttacks::get_directions() -> &'static [Direction]`
- `Position::is_square_attacked(square, by: Color)` (in `position/attacks.rs`): reverse lookup (put each piece type on the square); pawns use the opposite colour's table, sliders use the full occupancy, en passant is not an attack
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
- `make_move(mv, is_null_move) -> UndoMove` handles every flag: captures, en passant (pawn behind the to-square), double push (sets the ep square), castling (moves the rook), promotions with and without capture
  - updates castling rights (king moves, rook moves, captures on a1/h1/a8/h8), clears / sets the en passant square, resets or increments the halfmove clock, fullmove number, side to move
- Null move (`is_null_move = true`): flips the side to move, clears the en passant square, bumps the halfmove clock, resets `plies_from_null`; hash updated incrementally by `update_hash_null_move` (checked against `generate_hash`, including en passant positions)
- `UndoMove { mv, captured, castling_rights, en_passant, halfmoves, hash, is_null_move, plies_from_null }`, values from before the move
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
- `uci` → `id name` / `id author` / `uciok`, `isready` → `readyok` (also during a search), `ucinewgame` (fresh `Search`), `position startpos|fen … moves …`, `stop`, `quit`, `bench [depth]`
- Bad input returns a `UciError` (missing / unknown position type, invalid FEN, illegal move, invalid bench depth), printed as `info string …`; the old position is kept
- `go`: `wtime`, `btime`, `winc`, `binc`, `movestogo`, `movetime`, `depth` (`u8`), `nodes`, `infinite` parsed by `GoParams`, turned into `SearchLimits` (soft and hard deadline, depth, nodes, start time) by `SearchLimits::from_go`
- The search runs on its own thread: `go` moves the `Search` in, the thread prints `bestmove` and hands the `Search` back through `JoinHandle<Search>`; any running search is stopped and joined before the next `go`, `stop`, `ucinewgame` or `quit`
- `info depth … score cp N | score mate N … nodes … nps … time … pv …` after every finished depth (PV by walking the transposition table)
- Playing on Lichess as **shiny_engine** through lichess-bot (pondering off, no UCI options); matchmaking against other bots, rated

### 8. Evaluation (`game/evaluation/evaluate.rs`)
- PeSTO tapered evaluation: middlegame and endgame material + piece-square tables, blended by game phase (capped at 24), score from the side to move's view
- Tests: start position 0, sign flip, mirror symmetry, phase cap and more

### 9. Search (`game/search/`)
- Negamax alpha-beta with a root that returns the best move and score; mate scores `MATE_VALUE − ply`; search window `±INF_MATE_VALUE`
- `SearchParams { depth, current_depth, ply, qply, alpha, beta, null_pruning_allowed }` passed to `search_negamax` and `quiesce`
- Draws below the root: fifty-move rule and three-fold repetition; the repetition scan only looks back `min(halfmoves, plies_from_null)` plies, so it stops at the last capture, pawn move or null move
- Quiescence: captures and promotions sorted by MVV-LVA (en passant and promotions scored too), quiet checks only at the first quiescence ply, all moves when in check (no standing pat), mate detection
  - when not in check: delta pruning (centipawn victim value + `MARGIN` 200) and SEE pruning (swap list with x-rays, attackers recomputed after each capture); en passant, promotions and quiet checks are never pruned
  - only queen promotions (underpromotions are left to the main search)
  - transposition table: probe at the top (any matching entry), store at depth 0 (Lower on a cutoff, with the cutoff move), never overwriting a main-search entry for the same position
- Null-move pruning (`pruning.rs`): R = 3 (`NULL_MOVE_PRUNING_DEPTH`), null window (−beta, −beta + 1); skipped at the root, when in check, when the side to move has only king and pawns, with fewer than R + 1 plies left, when the static eval is below beta, and directly after another null move; a stopped null search never causes a cutoff
- Iterative deepening from depth 1, capped at `MAX_PLY − 1`
- Transposition table: 2^19 entries (12 MB) on the heap, key check, depth stored as plies remaining, Exact / Lower / Upper bounds, mate scores stored relative to the position, never a score cutoff at the root, stored move tried first
- Move ordering: table move, MVV-LVA captures, two killer moves per ply, then quiet moves
- Limits: depth, nodes, soft and hard deadline, stop flag; checked every 4,096 nodes; depth 1 always finishes; a stopped depth is discarded and nothing is stored after a stop; node counter covers main search and quiescence, once per position
- 64 search tests, including a comparison against plain alpha-beta and checks for every stop case; SEE checked on 10 hand-made exchange positions (x-rays included)
- Bench at depth 5: 51.3M nodes without null move → 47.3M with it

### 10. Time management and bench
- `base = time / 25 + inc × 3/4`; hard limit `min(2 × base, time / 5, available)`; soft limit `min(base, hard)`; no new depth after half the soft limit; `OVERHEAD_MS = 50`
- `bench [depth]` (default 5) from the command line and over UCI: Stockfish's bench positions, table cleared with `.fill()` per position, prints nodes per position and the total with nps

### 11. Testing setup
- fastchess (`~/Desktop/fastchess`) with the `UHO_Lichess_4852_v1.epd` book (`~/Desktop/sprt`)
- `scripts/Makefile`: `make base [BASE=<commit>]` builds committed code into `shiny_base` (binary name read from that commit's `Cargo.toml`), `make new` builds the working tree into `shiny_new`, `make sprt [ELO1=10]` runs new vs base at 8+0.08 with bounds [0, 5], `make sanity` runs base vs base; games saved to `games.pgn`
- `make sanity` checked: no time losses or crashes

## To do

### Testing
- [ ] SPRT the quiescence work (SEE, delta pruning, qsearch TT, queen-only promotions): `make base BASE=79de850~1`, `make sprt ELO1=10`
- [ ] SPRT null-move pruning (R = 3) against the commit before it; later try R = 2 and a depth-based R
- [ ] Tests for null move: not in check, not with only king and pawns, not at the root, not twice in a row, a known position still finds the right move
- [ ] Save fastchess's `config.json` next to the games (`-config outname=…`) instead of in `scripts/`

### Search
- [ ] PVS, then late move reductions
- [ ] History heuristic for quiet moves
- [ ] Use SEE in main-search move ordering: losing captures after the killer moves
- [ ] Check extensions, aspiration windows
- [ ] Quiet checks in quiescence: keep, drop, or keep only some (e.g. SEE ≥ 0); decide by SPRT
- [ ] Null move: store the cutoff as a Lower bound in the table
- [ ] Reverse futility pruning, futility pruning, late move pruning
- [ ] Two-fold repetition inside the search (`is_repetition()`)
- [ ] Swap the table move to the front first, then sort `moves[1..]`
- [ ] PV table for exact principal variations (also removes fastchess's "PV continues after threefold repetition" warnings)
- [ ] Table replacement policy: don't let shallow entries replace deeper ones for other positions
- [ ] Later (after NNUE): correction history, singular extensions

### Multithreading
- [ ] `option name Hash` + `setoption name Hash value N`
- [ ] 16-byte table entries packed into two `AtomicU64`s (key XOR data), shared between threads
- [ ] Lazy SMP: N threads run iterative deepening on cloned positions with one shared table; helpers start at different depths; only the main thread prints and sends `bestmove`; `option name Threads`
- [ ] Then move the Lichess bot to the gaming PC (Ryzen 7 5700X, 8 cores) and run it with several threads

### Time management
- [ ] Raise `OVERHEAD_MS` (or rely on lichess-bot's `move_overhead`) if the bot ever flags
- [ ] Later: predict the next depth's time from the last two depths

### Performance (measure first)
- [ ] Bench: the per-position nps lines divide one position's nodes by the total time; time each position on its own
- [ ] Profile with `cargo instruments` or `cargo flamegraph` before optimising
- [ ] Don't make every move twice: legal move generation with pins and a check mask, or search pseudo-legal moves and skip a move once it turns out illegal after `make_move`
- [ ] Generate captures directly for quiescence instead of filtering the full move list
- [ ] Detect "this move gives check" from attack tables instead of make/unmake (quiet checks at the first quiescence ply)
- [ ] Lazy move ordering: pick the best remaining move each time instead of `sort_by_cached_key` (no allocation per node, no sorting after an early cutoff)
- [ ] SEE without `Vec` allocations
- [ ] Incremental evaluation: update the PeSTO mg/eg sums in `make_move` / `unmake_move` (the same structure NNUE needs)
- [ ] Release profile: `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `target-cpu=native`

### UCI
- [ ] `go infinite`: don't send `bestmove` before `stop` even when the depth limit is reached
- [ ] Skip the `info` line when the root has no legal moves
- [ ] `d` and `eval` commands (already in `UciCommand`)
- [ ] Optional: `go mate N`, `searchmoves`, pondering (`ponderhit`)
- [ ] Perft divide / `go perft N`

### Cleanup
- [ ] Clippy: `if let Some(score) = res` instead of `res != None` + `unwrap()`, drop the final `return` in `null_move_pruning`, the `usize as usize` cast, indexing `BENCHMARK_POSITIONS` by loop variable, `search/search.rs` module name
- [ ] Enum variant names in CamelCase (`NullMovePruningState::Allowed` / `Ongoing`)

### NNUE
- [ ] Data generation: self-play at a fixed node count from randomised openings (positions, scores, results)
- [ ] Train a small network (768 → 128×2 → 1) with `bullet`
- [ ] Inference in Rust: accumulator updated incrementally in make/unmake, quantised weights
- [ ] SPRT against PeSTO, then iterate: new data → retrain → test
