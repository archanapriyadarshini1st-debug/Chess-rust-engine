# EXP-EC1: per-thread raw-eval cache [Agent EC, 2026-12-27]

Owner: EC. Reviewer: unassigned. Base: `c69d11a` (tag `stable-c69d11a`).

## Problem
The net is the largest cost in search, and many calls are on a position already evaluated.
Temporary counters on `bench 12` (800k evals): 40% of wall time inside `evaluate`, 33% of calls on a hash
already evaluated, only 9.6% of calls with a TT entry for that hash.

## Research
- Stockfish (`search.cpp`, `ttData.eval`) and Reckless (`search.rs`, `entry.raw_eval`) reuse a static eval
  stored in the TT. https://github.com/official-stockfish/Stockfish https://github.com/codedeliveryservice/Reckless
- An evaluation hash table is the separate-table form: https://www.chessprogramming.org/Evaluation_Hash_Table
- TT storage was not chosen: with the current store policy it covers at most the 9.6% above, and writing
  eval-only entries (as those engines do) would change replacement and the search tree.

## Hypothesis
A direct-mapped per-thread cache of raw eval, keyed by the Zobrist hash, raises NPS with an identical tree.
`evaluate()` depends only on pieces and side to move, both in the hash. Correction history is applied after
the lookup, so it is never cached.

## Pass rule (written before measuring the implementation)
1. `bench 10/12/13` equals base exactly: 414082 / 1234161 / 2003125.
2. Fixed-depth best move, score and node count equal to base on a set of >= 100 book positions.
3. Five interleaved core-pinned trials: the candidate wins every pair and the median gain is >= 3%.
No Elo claim is made from this record.

## Invalidation
The cache is cleared at the start of every `go`, so changing `Use NNUE` between searches cannot return
an eval from the other evaluator.
