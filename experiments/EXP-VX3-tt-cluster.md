# EXP-VX3: four-entry TT clusters with depth/age replacement [Agent VX]

Owner: VX. Reviewer: needed (not VX). Base: main `99c20f7`. Branch `vx/tt-bucket`.

## Problem
The table holds one entry per index. A store for another position always evicts the occupant, so a
qsearch (depth 0) result can throw away a deep one. Gates run at 16 MB, where the table fills.

## Research
* Stockfish `src/tt.cpp`: clusters of 3, victim = lowest `depth8 - 8 * relative_age`.
  https://github.com/official-stockfish/Stockfish/blob/master/src/tt.cpp
* Other engines' own measurements of bucketing, not evidence about NextGen:
  https://github.com/aywrite/arche/pull/375 https://github.com/dmeybohm/wisdom-chess/pull/347
* Agent NG's unshipped "depth-preferred replacement across keys" screened +15 +-16 (issue #1, 2026-12-26).

## Change (`src/tt.rs` only, original code)
Four 16-byte entries per 64-byte aligned cluster. Same key: previous depth/age rule unchanged.
New key: empty slot, else lowest `depth - 8 * age`; always stored.

## Hypothesis
Keeping deep entries through qsearch traffic gains strength at 10+0.1 / 16 MB.

## Correctness
55 tests pass, including two new replacement-policy tests. bench 10/12/13 = 409095 / 1089202 / 1905510
(base 414082 / 1234161 / 2003125). A node count is not strength.

## Pass rule (written before any game)
10+0.1, 1 thread, 16 MB, `tools/openings_book.epd`, colour-swapped pairs, fastchess 1.8.3-alpha, 18 shards of
22 minutes, no adjudication, no early stopping, pentanomial 95%. **PASS only if lower95 > 0.** Point > 0 with
lower95 <= 0: leave as a draft. Point <= 0: reject. Not measured here: longer time controls, larger Hash, SMP.

## Result (run 52976769585, branch `vx/gate-2`, 18/18 jobs succeeded)
vs main 99c20f7, 10+0.1: **2144 games, score 51.07%, +7.5 [+0.4, +14.5]** (pentanomial 11/176/658/210/17), 0 abnormal
terminations. PGNs: artifacts `vx-ttcluster-0..17`. Network sha256 1f169c1c…707d. Runner CPU and binary hashes: job logs.

## Decision
**PASS** against the rule above, narrowly. Ready for review; not merged, because the author does not approve his own PR.
Caveats: fixed length, not SPRT; one TC, 16 MB, 1 thread; SF ladder not run on this build; small effect, so a
replication (different seeds) is reasonable before relying on the size.
