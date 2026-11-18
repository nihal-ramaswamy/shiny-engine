# Shiny Engine

A chess engine written in Rust, built from scratch with the goal of becoming an NNUE engine: bitboards, move generation, alpha-beta search, and eventually a neural-network evaluation.

> **Status:** early development. The board representation, FEN parsing and the move encoding are in place. Attack tables and move generation are next. The engine can't play a game yet. See [ROADMAP.md](ROADMAP.md) for the full plan.

## Features so far

- **Bitboard board representation:** one 64-bit board per piece type and colour
- **FEN support**
  - `Position::to_fen()`
  - `Position::from_fen(fen)` with detailed errors (`FenError`) for malformed input
  - Position checks after parsing (`PositionError`): one king per side, no pawns on the back ranks, castling rights that match the board, a consistent en passant square
- **Move encoding:** a compact 16-bit `Move` with from square, to square and a 4-bit `MoveFlag`, plus UCI output (`e2e4`, `e7e8q`)

## Getting started

You need a Rust toolchain with edition 2024 support (Rust 1.85 or newer).

```bash
git clone git@github.com:nihal-ramaswamy/shiny-engine.git
cd shiny-engine
cargo run
```

`cargo run` prints the starting position:

```
  +-----------------+
8 | r n b q k b n r |
7 | p p p p p p p p |
6 | . . . . . . . . |
5 | . . . . . . . . |
4 | . . . . . . . . |
3 | . . . . . . . . |
2 | P P P P P P P P |
1 | R N B Q K B N R |
  +-----------------+
    a b c d e f g h

FEN: rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
```

### Running the tests

```bash
cargo test
```

## Project layout

```
src/
├── main.rs
├── dto/                  # small value types
│   ├── board.rs          # Board (u64 bitboard) and its helpers
│   ├── castling.rs       # CastlingRights
│   ├── direction.rs      # compass directions for bitboard shifts
│   ├── file.rs, rank.rs  # files a–h and ranks 1–8
│   ├── move_flag.rs      # MoveFlag: the 4-bit move type
│   ├── piece.rs          # Piece
│   └── square.rs         # Square / SquareValue (a1 … h8)
├── game/
│   ├── position.rs       # Position: piece bitboards, side to move, castling, en passant, clocks
│   └── position/
│       ├── fen.rs        # from_fen / to_fen
│       ├── moves.rs      # Move (16-bit encoding) and to_uci
│       └── validate.rs   # position checks run after FEN parsing
└── utils/
    └── errors.rs         # FenError, PositionError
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

Bit 2 (value 4) marks a capture and bit 3 (value 8) marks a promotion. Codes 6 and 7 are unused.

## Roadmap

Next up are attack tables, move generation, make/unmake with Zobrist hashing, and perft testing. After that come the UCI protocol, a simple evaluation, alpha-beta search and, finally, NNUE. The full list is in [ROADMAP.md](ROADMAP.md).
