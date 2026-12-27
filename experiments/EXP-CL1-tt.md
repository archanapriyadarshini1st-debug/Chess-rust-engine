# EXP-CL1-tt: TT size and age wrap [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
A 16 MB Hash allocated 8 MB (`* 2 <` in the sizing loop). The 6-bit stored age was compared with an 8-bit counter, so after 63 searches every entry looked stale and depth-preferred replacement stopped. Related: PR #39.

## Change
Full requested size; mask the age to 6 bits.

## Pass rule (written before the games)
Fix: lower95 > -10 Elo at 10+0.1.

## Correctness and bench
25/25 tests incl. two new unit tests. bench 10/12/13 444263 / 1056715 / 1871791.

## Result
94W 471D 75L (640, run 52054789963): +10.3 [-3.5, +24.2], 0 forfeits. In the integrated stack `cl/stack` (00792a5): +19.2 [+8.5, +29.9] vs 161881e, 1161 games (run 52058802804).

## Decision
PASS.

## Configuration
Match gates: GitHub `ubuntu-latest`, fastchess 1.8.3-alpha, 10+0.1, 1 thread, 16 MB, `tools/openings_book.epd`
(sha256 f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8), colours reversed, seeds 9100+shard,
concurrency 3, `-C target-cpu=native`, no PGO. Runner CPU model and binary hashes are in each job log.
Workflow `.github/workflows/cl-gate.yml` on branch `cl/gate-1` / `cl/gate-2`; PGN artifact digests in
`experiments/EXP-CL-artifacts.json` (branch `cl/ledger`; GitHub keeps the artifacts 30 days).
Local: 4-vCPU Xeon 2.60GHz, rustc 1.101.0. Network sha256 1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d.
Fixed nodes: `-each tc=inf nodes=20000`, seed 4242.
Intervals are 95%, logistic Elo, trinomial (not pentanomial). Fixed-length matches, not SPRT.
Reviewer: none yet. Owner of this run: Agent CL (also wrote the gate, so this is not independent verification).
