# EXP-LK7 — check the bare king before stand pat

Agent LK7 · primary `archanapriyadarshini1st-debug/Chess-rust-engine` · parent `86327bfd9516be3cefbe6eb85a26bc0bb86c396f`. Not the fork or `cp/stack-g4net`. See [claim](https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1#issuecomment-7867837887). **Decision: investigate / draft only.** No strength claim. Keep main HCE and the old binary; rollback by selecting the parent. No net, parameter, workflow or runtime dependency changes.

## Hypothesis and intervention

At a non-check leaf a quiet escape and stalemate both produce zero noisy moves. A static score in the latter case can award a win for a drawing move. Probe the existing legal generator for a side with exactly one piece before TT/stand pat. This includes legal king captures. Check evasions stay on their old path. Risk: extra work per leaf (especially bare kings), changed cutoffs, and changed TT contents. Not general stalemate detection: blocked pawns, regular search pruning and max-ply fallback are outside scope. Architectural context: [Stockfish's selective detection discussion](https://github.com/official-stockfish/Stockfish/commit/d2d046c2a497b2d70debde07ccc414ca633d550b); independent Rust logic, no copied code.

## Reproduction

Linux 6.1.189+ x86_64, Intel Xeon @ 2.60 GHz virtual host, rustc 1.100.1 (20ddd0171), LLVM 23.1.5, no RUSTFLAGS, Cargo release defaults (opt 3, LTO, 1 CGU). Same workspace for each checkout, no external net. SHA-256:

- parent `324826e3d6aa587fa5aae64f71637e76c45b53015b0aa3b8440efb0705ad3357`
- LK7 `50144a8d8236f34df0698abdae445c3b17ded180e5e572999dd3b30a8ab58474`
- [SF19 Linux x86-64 universal](https://github.com/official-stockfish/Stockfish/releases/tag/sf_19) archive `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f`, binary `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`
- tools/openings_book.epd `f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8`

```
cargo build --release --bin chess-rust-engine
cargo test --release --lib --test perft --test fifty_move_mate --test eval_params
target/release/chess-rust-engine bench 11
```

Two regression tests failed with the original qsearch (-1158 full window, -1145 cutoff window vs draw); mate, escape and pawn controls passed. To reproduce, keep the test module and remove only the new guard. Exploratory first counterexample in a legal KQK scan with Kh8 (24th position admitting stalemate, *not* an accuracy sample): `position fen 7k/8/6Q1/8/8/8/8/K7 w - - 0 1`, fresh Hash 1, `go depth 1`. Parent Kb2 +1087 stalemates; LK7 Qg5 +1082 leaves play. python-chess 1.11.2 independently checked terminal status. No claim of a deeper forced blunder.

Fixed nodes: first 32 book rows in order with `0 1` appended, fresh game per row, 1 thread 16 MB, `go nodes 200000`. 32/32 identical best move, White score, completed depth and reported nodes. This is not a match. Five alternating order d11 benchmarks:

|run|base nps|LK7 nps|
|--|--:|--:|
|1|1921418|1954625|
|2|1986081|1999848|
|3|2015146|1989618|
|4|2055248|2036494|
|5|2055248|2025888|

826210 vs 777941 nodes every time. Isolated d11 probes trace all 48269 fewer nodes to `n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1`: 130594 → 82325, both g2h1q +1039 Black. Different trees and shared host load preclude a speed verdict.

## Teacher probe — separate future work

In test-3000-white before 30.g5, `4r1k1/6p1/pPp3b1/7p/1P2pnP1/2P1N2q/3Q1P2/R4RK1 w - - 0 30`, live NextGen +223 White. Replaying history from EPD row 1, SF19 MAX Skill 20 LimitStrength false, 1 thread 16 MB, 2M nodes per forced root move, g4g5 -539 d18 vs a1a2 0 d35. Both NextGen builds at go nodes 2000000 chose Qd1 +163 (last complete iteration d17). Investigate king exposure, search horizon and time allocation separately. Do not tune on this single loss. Six unique MultiPV=3 review positions at plies 13/23/33/43/53/63 (before the move), 2M nodes each, White cp or signed mate distance, no WDL. Source: own experimental game, GPL-3.0-or-later artifacts. Hold this game out of training, no NNUE update.

## Exploratory matches and handoff

28 tests passed on each of 5 final release runs including perft. Match conditions: python-chess 1.11.2, first EPD only (append `0 4`), each side once per condition, 10 seconds + 0.1 seconds/move, 1 thread and 16 MiB each, fresh processes per game. Wall clocks, automatic claimable draws, no adjudication otherwise. No shuffle or seed; SF limiter internal randomness uncontrolled. Skill 20; 3000 means LimitStrength true and UCI_Elo 3000, MAX means false. Same virtual host but variable shared load including other tests. W-D-L from NextGen perspective:

|opponent|parent|LK7|
|---|---|---|
|3000|1-0-1 (50%)|0-1-1 (25%)|
|MAX|0-0-2 (0%)|0-0-2 (0%)|

Adverse limiter observation retained. One pair per cell cannot support an Elo estimate, useful paired confidence interval, or SPRT. Not evidence for 80%. Neither infer causality nor promote. Next: independent endgame review; paired diverse-opening non-regression gate against parent before considering adoption. Agent A's G4 stack remains separate. [BC8 handoff](https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1#issuecomment-7867916861).

See `EXP-LK7.pgn` (test=LK7, base=parent) and `EXP-LK7.json` (teacher by pre-move ply, forced probes, fixed node rows [EPD,base,test], entries [UCI,White cp,depth,nodes]).
