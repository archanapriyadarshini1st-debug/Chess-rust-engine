# EXP-CL7-time28: Plan the clock over 28 moves [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
Candidate `ar/tm` (+28 [+9,+48] on G4).

## Change
movestogo default 20 -> 28 (branch `cl/time28`).

## Pass rule (written before the games)
Strength: lower95 > 0.

## Correctness and bench
23/23 tests; bench unchanged.

## Result
74W 485D 81L (640, run 52054789963): -3.8 [-17.1, +9.4].

## Decision
REJECT. Second non-confirmation (AR final gate, this one).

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
