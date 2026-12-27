# EXP-CL3-repetition: Twofold before root, duplicated root (RH5, PR #81) [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
One earlier occurrence before the root scored as a draw, and the root hash was stored twice.

## Change
Port of Agent RH5: twofold only strictly inside the search, threefold otherwise; no matches across a null move.

## Pass rule (written before the games)
Fix: lower95 > -10 Elo at 10+0.1.

## Correctness and bench
26/26 tests incl. RH5 regressions. bench 491037 / 1314862 / 2004071.

## Result
94W 452D 94L (640): 0.0 [-14.6, +14.6]. In the integrated stack `cl/stack` (00792a5): +19.2 [+8.5, +29.9] vs 161881e, 1161 games (run 52058802804).

Added after the isolated gate: fixed 20k nodes, 1000 games: 228W 516D 256L, -9.7 +-13.0. Not significant, but it leans negative.

Added after the isolated gate: fixed 20k nodes, 1000 games: 228W 516D 256L, -9.7 +-13.0. Not significant, but it leans negative.

## Decision
HOLD on the isolated rule (640 games cannot resolve a -10 bound at Elo 0). Accept as a correctness fix after review.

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
