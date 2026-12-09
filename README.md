# Shiny Engine

A UCI chess engine written in Rust, built from scratch with the goal of becoming an NNUE engine.

> **Status:** plays full games over UCI and plays rated games on Lichess as **shiny_engine**. Evaluation is PeSTO for now; NNUE comes later. See [ROADMAP.md](ROADMAP.md) for what's next.

## Features

**Board and move generation**
- Bitboards with magic bitboards for sliding pieces
- Legal move generation, verified with perft against published counts
- Make/unmake with incremental Zobrist hashing
- FEN parsing with detailed errors and position validation

**Search**
- Iterative deepening with aspiration windows
- Negamax alpha-beta with principal variation search
- Transposition table
- Quiescence search with delta pruning and static exchange evaluation (SEE)
- Null-move pruning, reverse futility pruning, futility pruning
- Late move reductions, check extensions
- Move ordering: hash move, MVV-LVA, killer moves, history heuristic
- Draw detection: fifty-move rule, threefold repetition, insufficient material

**Evaluation**
- PeSTO tapered evaluation (material and piece-square tables)

**UCI and time management**
- `uci`, `isready`, `ucinewgame`, `position`, `go`, `stop`, `quit`, `bench`
- `go` with `wtime` / `btime` / `winc` / `binc` / `movestogo` / `movetime` / `depth` / `nodes` / `infinite`
- Search runs on its own thread; soft and hard time limits

## Getting started

You need a Rust toolchain with edition 2024 support (Rust 1.85 or newer).

```bash
git clone git@github.com:nihal-ramaswamy/shiny-engine.git
cd shiny-engine
cargo build --release
```

Run the engine and talk UCI to it, or load `target/release/shiny_engine` in any UCI GUI:

```bash
cargo run --release
```

Bench (fixed set of positions, prints nodes and nps):

```bash
cargo run --release -- bench        # depth 5
cargo run --release -- bench 7
```

### Tests

```bash
cargo test                              # fast tests
cargo test --release -- --ignored       # deep perft runs (~2 min)
```

### SPRT

`scripts/Makefile` builds a baseline from a commit and runs SPRT matches with [fastchess](https://github.com/Disservin/fastchess):

```bash
cd scripts
make base BASE=<commit>    # build the baseline
make sprt                  # working tree vs baseline
make sanity                # baseline vs itself
```

Paths to fastchess and the opening book are set at the top of the Makefile.

## Project layout

```
src/
├── main.rs
├── dto/                  # value types: Board, Square, Piece, Color, Move, MoveFlag, MoveList, ...
│   └── error/            # FenError, PositionError, UciError
├── game/
│   ├── attack_tables/    # knight, king, pawn and magic sliding-piece attacks
│   ├── position.rs       # Position
│   ├── position/         # FEN, validation, move generation, make/unmake, attacks, draws
│   ├── evaluation/       # PeSTO evaluation
│   ├── search/           # search, move ordering, pruning, transposition table, info output, bench
│   └── uci/              # UCI loop
└── utils/
    └── consts.rs         # search and evaluation constants
```

## Conventions

### Square indices

Bit 0 is a1 and bit 63 is h8. Moving north adds 8 and moving east adds 1.

```
     a   b   c   d   e   f   g   h
8 | 56  57  58  59  60  61  62  63
7 | 48  49  50  51  52  53  54  55
6 | 40  41  42  43  44  45  46  47
5 | 32  33  34  35  36  37  38  39
4 | 24  25  26  27  28  29  30  31
3 | 16  17  18  19  20  21  22  23
2 |  8   9  10  11  12  13  14  15
1 |  0   1   2   3   4   5   6   7
```

### Move encoding

A `Move` is a `u16`:

| Bits | Field |
|---|---|
| 15–10 | from square (0–63) |
| 9–4 | to square (0–63) |
| 3–0 | flag |

The flag codes follow the [Chess Programming Wiki](https://www.chessprogramming.org/Encoding_Moves) layout:

| Code | Move |
|---|---|
| 0 | quiet move |
| 1 | double pawn push |
| 2 / 3 | kingside / queenside castle |
| 4 | capture |
| 5 | en passant capture |
| 8–11 | promotion to knight / bishop / rook / queen |
| 12–15 | promotion with capture (same order) |
