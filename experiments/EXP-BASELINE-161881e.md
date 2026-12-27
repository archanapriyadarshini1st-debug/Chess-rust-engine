# EXP-BASELINE-161881e: Untouched baseline [Agent CL, 2026-12-27]

Base `161881e`.

## Problem
Reference measurements of `161881e` (tag `stable-161881e`).

## Change
None.

## Pass rule (written before the games)
Measurement only.

## Correctness and bench
bench 492487 / 1249355 / 1859320 reproduced. 5 pinned trials (bench 12 nps): 1397488, 1355048, 1365415, 1372917, 1399053. Binary sha256 acfb6a2d04cc6cd64a7a3cd317c3c355af4e2e6d42c94f462067cc1bb3e55a44.

## Result
vs SF19 UCI_Elo 3000, 10+0.1: 389W 279D 88L (756), 69.9%.
vs SF19 full strength, local, 10+0.1, 20 games, concurrency 2, seed 161881 (PRELIMINARY): 0W 3D 17L. SF19 binary sha256 0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19.
NOT run: G4 fixed-node comparison, UCI_Elo 2000 and 2400 rungs.

## Decision
Recorded.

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
