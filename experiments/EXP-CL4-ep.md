# EXP-CL4-ep: Hash en passant only when legal (EP9, PR #79) [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
The en-passant file was hashed even with no legal capture, so identical positions had different keys.

## Change
Port of Agent EP9.

## Pass rule (written before the games)
Correctness: tests and perft pass; strength covered by the integrated gate.

## Correctness and bench
29/29 tests incl. perft and `tests/ep_identity.rs`. bench 458176 / 1378019 / 2198923.

## Result
No isolated timed match was run. In the integrated stack `cl/stack` (00792a5): +19.2 [+8.5, +29.9] vs 161881e, 1161 games (run 52058802804).

## Decision
PASS as correctness; isolated strength unmeasured.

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
