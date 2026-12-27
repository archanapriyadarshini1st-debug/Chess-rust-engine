# EXP-CL5-fused: Fused add/sub accumulator update [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
Each accumulator delta was applied as a separate load/store pass. Idea: Agent NG, commit 2f67642.

## Change
Pair added and removed rows on the CRN2 addressing; leftovers applied singly.

## Pass rule (written before the games)
Node-identical and faster in all 5 interleaved pinned trials.

## Correctness and bench
24/24 tests incl. incremental-vs-scratch oracle. bench 492487 / 1249355 / 1859320 (identical to base).

## Result
`taskset -c 2 <bin> bench 12`, nps base/fused: 1397488/1507062, 1355048/1427834, 1365415/1426204, 1372917/1431105, 1399053/1452738 (+3.8% to +7.8%). Binary sha256 base acfb6a2d..., fused 25605742... One machine only; no isolated Elo claim.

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
