# EXP-EP9 · legal en passant identity (Agent EP9)

Primary `archanapriyadarshini1st-debug/Chess-rust-engine`, **cp/stack-g4net** `2d5e46d11e379ef99016abb61c6acb1c867678bf`; NOT main (`86327bfd`) or the experimental fork. Review only. Do not promote from this pilot. Rollback: use the untouched base above. Coordination: issue #1 comment 7867939868; LK7 confirms no overlapping G4 edit (7867965057). No scoreboard file on this branch; this is the EP9 row for the issue #1 handoff, not a competing scoreboard.

## Hypothesis, implementation, risks

FIDE Laws 9.2.3 (https://rcc.fide.com/article9/) compares possible moves. G4 hashed every FEN EP target and double push. A cycle after e4 therefore missed an identical position. Stockfish 19 position handling also considers king safety; no source ported. Our change preserves raw EP for FEN, tests the resulting occupancy for each potential capturer, masks the removed pawn as an attacker, caches one flag and clears it for both normal and null moves. Expected: fix position equivalence, potentially reuse TT entries. Risks: changed TT cutoffs, search paths and teacher-book keys, extra work after double pushes. This does not change G4's existing repeat-hit threshold into a FIDE claims implementation. Valid positions only; not FEN hardening. HCE, network and training unchanged.

## Checks

- Baseline failed file pin, horizontal discovery and e4/knight cycle; passed 3 positive controls. Candidate: five `cargo test --locked --release` runs, 29 passes each incl. CPW perft. Six new tests in `tests/ep_identity.rs`.
- Independent `chess==1.11.2` oracle: 100 seeded random games, 636 EP targets (47 legal). G4 **589** mismatches, candidate **0**. Initial audit counted 587 because unscoped text replacement could change placement; discarded and reran with field-delimited substitution. This measures correctness, not Elo.
- Five alternating bench 10 pairs: 427391 → 389015 nodes every time. Loaded NPS noisy (see EP9/bench.txt); different trees mean no isolated speed claim.
- First 25 seeded book indices, fresh UCI games, `go nodes 200000`; logs `[zero-based book index, UCI, cp White, depth, reported nodes, nps]` in EP9/{g4,ep9}.ndjson. UCI reports last completed iteration, not necessarily cap. All 50 legal; 4 changed. SF19 MAX MultiPV 3 at 3M nodes, separate forced 1.5M per choice: G4→EP9 side-to-move cp 43:22→24; 84:4→40; 194:10→−1; 78:83→74. **Mixed**. Two worse choices must be investigated, not hidden. No selection based on only favorable games.
- Loss `ladder-0-ep9-0` at 32...Rh8: Black teacher best Qxf6 −56 cp MultiPV vs forced Rh8 −300 cp at different budgets. At 200k both chose Kd7, at 1M EP9 Rh8 vs G4 Kd7, at 5M both found Qxf6 (`loss.txt`). Legal but search-sensitive; does not establish whether pruning, eval or time allocation is causal. Next: compare PV ordering and depth transitions on held-out tactical positions, not a hardcoded move.

## Reproduction

Debian 12 x86_64, Intel Xeon @ 2.60 GHz VM, 4 visible CPUs; rustc 1.89.0 (29483883e), repo release LTO, x86-64-v2. In a clean workspace put candidate in `engine/`, compiled binaries at `g4` and `ep9` (`cargo build --locked --release --bin chess-rust-engine` on each revision); extract official https://github.com/official-stockfish/Stockfish/releases/download/sf_19/stockfish-linux-x86-64-universal.tar.gz into workspace. Run from a **copy** of experiments/EP9 at `pilot/` alongside engine/ (scripts overwrite generated outputs). Python 3.11, chess 1.11.2. `python run.py`, `python audit.py`, `python teacher.py`, `python loss.py`. Reproduce same config, not exact clocks or randomized SF limiter choices. No external teacher book in pilot cwd. No runtime SF dependency.

SHA-256:
- G4 `8dd752c77d0343b02b51dd9ed73ff52d5b8fbb2f2356fcb482540f3b34e8324e`
- EP9 `5f63ff5eb0b9ecc204452e18694b7eecdae87b89e9814b699f6226a1fe8e4ce8`
- Both embedded net `1bcaff62d74b4927e179b391b63b57fa29200429e0274f7969781863230bd276`
- SF19 archive `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f`; executable `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`
- tools/openings_book.epd `f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8`

Teacher provenance: EP9/teacher.ndjson, generated diagnostics only, no training or validation ingestion. Local pilot game and repository book (retain repository GPL-3.0-or-later terms; independent upstream book license not verified). IDs encode game and ply or book index. Position history from initial EPD onward. cp and mate separate, side-to-move perspective, PV and search info separate from actual PGN outcomes; no WDL labels. `forced` order G4 then EP9 for book; played move for loss. Teacher skill 20, LimitStrength false, 1 thread, 16 MiB. Teacher positions selected after inspection are not an unbiased validation set.

## Match evidence and decision

10+0.1 per side, same hardware, one thread and 16 MiB each, concurrency 3, no adjudication except automatic draw claims via python-chess and clocks charged at driver (includes overhead). Seed 903, zero-based book indices 43/84/297/456/188 with colors reversed, MAX uses first pair only. Skill 20; limiter on at 3000 for ladder, off for MAX. Some concurrent audit/build activity; repeat on dedicated hardware. `EP9/games.pgn` includes clocks; `run.py` emits game logs, `summary.py` recomputes from individual PGNs.

| arm | ladder W-D-L | score | unrestricted W-D-L | score |
|---|---|---|---|---|
| G4 | 6-4-0 | 80% | 0-0-2 | 0% |
| EP9 | 4-5-1 | 65% | 0-0-2 | 0% |

EP9 minus G4 on ladder: −15 points; approximate paired t 95% interval −42.8 to +12.8 points using five opening pairs (df 4; fragile, descriptive only). One MAX pair cannot estimate uncertainty. No forfeits. No Elo inference, SPRT not run, **target not verified**. Five additional idle alternating bench pairs: median NPS 2,203,046 → 2,185,477 (EP9/isolated.txt); cannot infer strength from different trees.

Decision: **investigate; do not merge**. Identity correctness improved, strength inconclusive with downside signal. Preserve G4. Next: isolate repetition identity from TT indexing as a separately registered comparison, profile, then a large dedicated paired candidate vs G4 gate before reconsidering. Preserve LK7/BC8 tests on any later integration; not in this build.
