# EXP-EC3: an early stop must not return the first legal move [Agent EC, 2026-12-27]

Base `f6f2e79`. Reviewer: unassigned.

## Problem
If `stop` (or a node limit) lands before depth 1 finishes, the root keeps `root_moves[0]`. From startpos the engine
answered `a2a3` with no `info depth` line. Found while reviewing #94: `stop` was already queued when the search began.
Ordinary time-controlled games are unlikely to reach this; no strength claim is made.

## Change
The main thread ignores stop, hard-time and node limits until depth 1 is complete. Helper threads are unchanged.

## Pass rule
`tests/early_stop.rs` fails before and passes after; `bench 10/12/13` unchanged; fixed-depth results unchanged.

## Result: PASS
- Both tests returned `d1a1` on base (the queen capture is `d1d5`) and pass now.
- `bench 10/12/13` = 414082 / 1234161 / 2003125. 200 positions at depth 10: 0 differences.
- `go nodes 1` from startpos: `d2d4` after 47 nodes (1, 2 and 4 threads).

## Behaviour change
`go nodes N` with N smaller than a depth-1 search now overshoots N slightly (47 nodes from startpos).
