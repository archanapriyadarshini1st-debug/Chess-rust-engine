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
The cache is cleared at the start of every `go`, so changing `UseNNUE` between searches cannot return
an eval from the other evaluator.

## Result: PASS
Machine: 4 vCPU Intel Xeon @ 2.60 GHz (cloud VM), rustc 1.101.0, default `cargo build --release` (x86-64-v2, LTO).
Net: embedded `nets/default.nnue`.

1. `bench 10/12/13` = 414082 / 1234161 / 2003125, equal to base. PASS
2. 200 positions from `tools/openings_book.epd`, `go depth 10`: 0 differences in best move, score or nodes
   (6,682,577 nodes on base). A `UseNNUE` true/false/true session also matched base line for line. PASS
3. `taskset -c 2 bench 12`, interleaved (nodes/s):

| trial | base | candidate |
|---|---|---|
| 1 | 1348809 | 1425128 |
| 2 | 1340022 | 1448545 |
| 3 | 1369768 | 1490532 |
| 4 | 1365222 | 1495952 |
| 5 | 1360706 | 1435070 |
| 6 | 1295027 | 1455378 |
| 7 | 1360706 | 1382039 |

Median 1360706 -> 1448545 (+6.5%), candidate faster in 7/7 pairs. PASS

Commands: `cargo build --release`, `<bin> bench 10|12|13`, `taskset -c 2 <bin> bench 12`.
Slot bits 16/17/18 showed no separable difference (5 trials each); 16 was kept.

## Limits
Measured on one virtual machine, one thread, short bench. No playing-strength claim.
Each thread owns 512 KiB; multi-thread NPS was not measured.

## Also tried: tiled accumulator update (EC2) — REJECTED
Base `c69d11a`. Apply every add/sub to a 128-element tile before writing it back, replacing the fused pair loop.
Tree identical (1234161 nodes), but `bench 12` was slower in 7/7 interleaved pinned pairs
(median 1342939 -> 1286924 nps, -4%). Not committed. Do not retry in this form; the copy in and out of the
temporary tile probably costs more than it saves when few pieces change (not verified in the assembly).

## Re-run after rebase onto `f6f2e79` (#93-#96 merged)
- Bench unchanged; 49 engine tests and the CRN2 trainer parity test pass.
- 300 book positions, depth 10: 0 differences (10,054,461 nodes).
- One thread, pinned, interleaved (knps, base/candidate): 1223/1438, 1267/1410, 1262/1432, 1305/1373, 1279/1406;
  second round 1178/1443, 1267/1498, 1364/1491, 1353/1496, 1368/1487, 1187/1228, 1359/1455. Candidate faster in 12/12.
- Four threads, `go nodes 6000000`, 3 positions x 5: median 4710 -> 4908 knps (+4%), faster in 10/15. Weak evidence.
- Across rounds the one-thread median gain was +6.5% to +11% on this noisy VM. Quote it as "about 6% or more here",
  and confirm on another machine before relying on the size.
- Binary sha256: base b9a5674d29916d68..., candidate bedd9e445bb53231...
