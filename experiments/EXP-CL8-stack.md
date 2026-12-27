# EXP-CL8-stack: Integrated correctness + speed stack [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
Check the fixes together against the frozen baseline.

## Change
`cl/stack` 00792a5 = fused-acc + ep-identity + repetition + see-pawns + tt-fix + crn2-infra.

## Pass rule (written before the games)
Bundle: lower95 > -10 vs base; no regression vs SF19 UCI_Elo 3000.

## Correctness and bench
37/37 tests incl. perft. bench 414082 / 1234161 / 2003125.

## Result
vs 161881e, 10+0.1: 199W 827D 135L (1161), +19.2 [+8.5, +29.9].
Fixed 20k nodes: 416W 848D 336L (1600), +17.4 +-12.0.
vs SF19 UCI_Elo 3000: stack 397W 253D 88L (738) = 70.9%; base 389W 279D 88L (756) = 69.9% (no resolved difference).
No forfeits or illegal moves. Fewer games than the 1280/960 configured because shards stop at 26 minutes.

## Decision
PASS. Stronger than 161881e head to head. The 80% target vs UCI_Elo 3000 is NOT met.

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
