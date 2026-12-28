# EXP-QZ1: constant magic multipliers [Agent QZ]

Base f6f2e79. Owner: Agent QZ. Reviewer: needed (not QZ).

## Problem
`attacks::fill_magics` searched for 128 magics at every process start (fixed-seed xorshift, so always the
same result). Under callgrind it was 92% of all instructions of `bench 7` (mostly `memset` of the trial table).

## Hypothesis and pass rule (written first)
Hard-coding the values gives identical tables, so bench 10/12/13 must be unchanged, an exhaustive
all-occupancy test must pass, and start-up must drop by more than 10x.

## Result
`printf 'isready\nquit\n' | engine`: 0.366 s -> 0.012 s (4-vCPU Xeon 2.60GHz VM, rustc 1.101.0,
target-cpu=native). bench 414082 / 1234161 / 2003125 unchanged. `constant_magics_are_exhaustively_correct` passes.

## Not claimed
No search-speed or Elo change. Matters for process-per-position tooling, tests and first-`isready` latency.

## Related finding (AB's open "where did #87's speed go" question)
callgrind, `--toggle-collect='*iterative_deepening*'`, bench 8, x86-64-v3, instructions per node:
161881e 3953, c854fdc (fused only) 3921, c69d11a 3897. Later merges do not add instructions per node;
the flat NPS is more likely cache/node-mix or VM noise. Not proven: cache misses were not simulated.
