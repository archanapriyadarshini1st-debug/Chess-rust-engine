# EXP-XR6 — phantom backward pawn recaptures (XR6)

**Investigate only; do not promote.** Primary archanapriyadarshini1st-debug/Chess-rust-engine
86327bfd9516be3cefbe6eb85a26bc0bb86c396f, not G4 or a fork. No stable change;
rollback by retaining that build. Coordination: issue #1 comments 7868194924,
7868239041 (RH5 threshold control), 7868242222 and 7868272761.

## Hypothesis and scope

The initial `attackers_to` masks pawn attacks by side. During SEE the additional
uncolored pawn mask can let a pawn recapture backwards. After Nxd4 Nxd4 the c5
white pawn cannot capture d4. The correct swap is -200, not a recovered knight.
Occupancy changes can expose sliders, not pawns. Drop just that redundant pawn
union. Expect correct pruning thresholds; risk: different ordering, pruning and
node allocation, including new tactical misses. Reference: [swap algorithm](https://www.chessprogramming.org/SEE_-_The_Swap_Algorithm), independent implementation.

## Reproduce

Debian 12 x86-64 shared 4 vCPU Intel Xeon @ 2.60GHz, rustc 1.100.1 (20ddd0171),
repo x86-64-v2 defaults, `cargo build --release --bin chess-rust-engine` per tree.
Copy to /tmp/base and /tmp/xr6. Default HCE (empty nets/default.nnue); no external
runtime evaluation. SHA256:

- base 324826e3d6aa587fa5aae64f71637e76c45b53015b0aa3b8440efb0705ad3357
- XR6 750538586fb850136000cac756dbf743e20ee900546d65834239ad72ad4860be
- [SF19 universal](https://github.com/official-stockfish/Stockfish/releases/download/sf_19/stockfish-linux-x86-64-universal.tar.gz) extracted binary 0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19
- tools/openings_book.epd f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8
- tools/openings.epd bfde7f2a01555c3010d13ca1b1d32a14a0338b570c8a1357467b4b23c0913575

`cargo test --release` and `bench 10` x5. In [EXP-XR6](EXP-XR6/) are raw PGNs,
probes and harnesses. From repo root with python-chess 1.999 (chess 1.11.2), SF
extracted under /tmp/sf, copy scripts into an empty output directory. Run
`python PATH/probe.py match`, `python PATH/max.py match`, `python PATH/probe.py probe`,
`python PATH/review.py` (last requires the recorded games.pgn for exact history).
Matches append. No random sampling, book lines 1 & 13 in both colors (MAX line 1);
SF limiter randomness not seedable, shared concurrent jobs, no timing equivalence claim.
All 1 thread, 16 MiB each, 10+0.1 seconds, python-chess wall clock, claimable draws.

## Scoreboard snapshot

- Unpatched: both mirrored backward cases fail; genuine and absent controls pass.
  Patched: 5×27 release tests including perft and RH5 -150 controls pass.
  Bench10 base 553783 vs XR6 565760 (+2.16% nodes), stable counts. Timing noisy;
  overlapping repeats also retained. No speed claim.
- SF19 UCI_Elo 3000 **exploratory**: base 0-1-3 (12.5%), XR6 1-0-3 (25%).
  SF19 unrestricted skill 20 XR6 0-0-2 (0%). W-D-L. No SPRT, no reliable Elo/CI,
  no evidence for 80%. No training. This is not the shared stable rating.
- Opening lines 1–20 at 100k node cap (reported nodes are last completed iteration),
  vs unrestricted SF19 MultiPV 3 at 1M, main 11/20 vs XR6 9/20 top matches.
  Two extra synthetic probes excluded from that count. All scores side to move,
  signed cp or #mate. Raw FEN roots have no earlier history. Validation only;
  no outcome labels inferred. No data licenses assumed beyond project sources.
- **Downside:** all 3 changed moves favor main on restricted 3M-node teacher
  comparisons: #12 Qd1 -63 vs Qh4 -134, #15 h4 +20 vs Nf3 -21,
  #20 d4 +41 vs Nc3 +20. At 1M NextGen nodes only #15 still differs. Not proof
  of causation. In game 2 the largest late eval drop, 26.Nb1, allows mate in 3;
  full-history unrestricted 3M MultiPV already sees forced mate before that move.
  Investigate earlier decisions, not a training target for saving the game.

**Next:** gate ordering-only and pruning-only ablations separately on held-out
positions then paired SPRT; keep HCE and main. RH5's distinct early repetition
bug reproduced on both binaries (rh5.txt); no search changes in this experiment.
