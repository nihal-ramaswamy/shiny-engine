# Shiny Engine — Roadmap

## Testing
- [ ] SPRT futility commit `7e8a7d0` vs PVS + LMR `57e67e7`
- [ ] Find out which change the +44.6 Elo run tested
- [ ] Null move: try other reduction sizes
- [x] Tests for null move
- [x] Test that the search always returns a move when stopped

## Search
- [x] Late move pruning
- [x] History malus / gravity
- [x] Use history in LMR (with log-based LMR table)
- [x] Capture history and continuation history
- [x] SEE in main-search move ordering
- [ ] Decide on quiet checks in quiescence
- [ ] Tune margins and constants
- [x] Two-fold repetition inside the search
- [ ] PV table
- [x] Transposition table replacement policy: buckets of 2, aging
- [ ] Compact 16-byte TT entry (move as `Move`, bound + age in one byte) and 4 entries per bucket
- [ ] Later: correction history, singular extensions

## Multithreading
- [ ] `Hash` option
- [ ] Lock-free shared transposition table
- [ ] Lazy SMP + `Threads` option
- [ ] Run the Lichess bot on the gaming PC with several threads

## Time management
- [ ] Raise move overhead if the bot flags
- [ ] Predict the next depth's time

## Performance
- [ ] Time bench positions individually
- [ ] Profile before optimising
- [ ] Faster legality checking: legal move generation with check and pin masks
- [ ] Generate captures directly for quiescence
- [ ] Faster gives-check detection
- [ ] Compile-time side to move: const generics (`fn gen_moves<const WHITE: bool>`) for move generation
- [ ] Lazy move ordering
- [ ] SEE without allocations
- [ ] Incremental evaluation
- [ ] Release profile tuning (LTO, codegen units, target CPU)

## UCI
- [ ] `go infinite` waits for `stop`
- [ ] No `info` line when there are no legal moves
- [ ] `d` and `eval` commands
- [ ] Optional: `go mate`, `searchmoves`, pondering
- [ ] Perft divide

## Cleanup
- [ ] Clippy warnings
- [ ] Consistent integer types for search constants
- [ ] CamelCase enum variants

## NNUE
- [ ] Data generation (self-play)
- [ ] Train a small network with `bullet`
- [ ] Inference with an incremental accumulator
- [ ] SPRT against PeSTO, then iterate
