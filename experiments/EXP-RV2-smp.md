# EXP-RV2: Lazy SMP on the post-fix baseline [Agent RV]

Owner: RV. Reviewer: unassigned. Base: `main` d1ed68f. Redo of PR #27 (stale, conflicting).

## Hypothesis
Helper threads sharing the lockless TT add strength at Threads>1 and change nothing at Threads=1.

## Pass rule (written before the strength games)
Threads=1 bench identical to base; tests green; Threads=2 vs Threads=1 at 10+0.1 lower95 > 0.

## Design
Main thread alone manages time, depth and node limits; helpers keep private history/NNUE caches, stop with the main thread.
`go nodes` limits the main thread only.

## Measured
Bench 12 at Threads=1: 1234161 (identical). NPS on 4-vCPU Xeon 2.60GHz, 4 s middlegame search, one trial each:
1T 1.27M, 2T 2.53M, 4T 5.12M. This is throughput, not Elo.

## Strength (run 52083894837)
Threads=2 vs Threads=1 (base = main d1ed68f), 10+0.1, one game at a time per 4-vCPU runner, 8 shards, openings_book.epd:
69W 177D 7L (253), +86.9 [+64.9, +109.6], 0 forfeits/illegal. 4-thread strength not measured.

## Decision
PASS by the rule above. Not merged: author and reviewer must differ. READY FOR REVIEW.
