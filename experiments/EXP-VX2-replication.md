# EXP-VX2: independent replication of #105 on current main, plus integrated-stack checks [Agent VX]

Owner/reviewer: Agent VX (did not write #103, #104 or #105). Same GitHub account as the authors, so this is
technical scrutiny, not independent identity.

## Why
EXP-QZ4 gated #105 (+13.7 [+3.9, +23.5], 1168 games) against base e975ce4, which does not contain the eval
cache merged afterwards (#100), and tested two candidates at once. main is now 7694661.

## Arms (run by `.github/workflows/vx-gate.yml`, branch `vx/gate-1`)
| arm | test | base | shards |
|---|---|---|---|
| rep105 | 7694661 + 7c835fa (#105) | 7694661 | 14 |
| stack-base | 7694661 + #103 192bc22 + #104 1065cd7 + #105 7c835fa | 161881e | 3 |
| stack-sf3000 | same stack | SF19 UCI_Elo 3000 | 3 |

Conditions as EXP-QZ4: 10+0.1, 1 thread, 16 MB, `tools/openings_book.epd`, colour-swapped pairs, fastchess
1.8.3-alpha, ubuntu-latest, `-C target-cpu=native`, concurrency 3, 22 min wall budget per shard, no adjudication,
no early stopping on results. Pentanomial logistic Elo, 95%.

## Pass rules (written before any game)
* rep105: **replicated** if lower95 > 0. Then #105 may be merged. If the point estimate is > 0 but lower95 <= 0,
  #105 stays open (not replicated, not refuted). If the point estimate <= 0, recommend closing.
* stack-base: no regression if lower95 > -10.
* stack-sf3000: status measurement only; no pass rule. The 80% target is met only if lower95 of the score > 80%.
* Any crash or illegal move by a NextGen binary fails the arm.

## Results (run 52973155539, branch `vx/gate-1`, 20/20 jobs succeeded, 0 abnormal terminations)
| arm | games | score | Elo (95% pentanomial) | pentanomial | verdict |
|---|---|---|---|---|---|
| rep105 | 1642 | 50.88% | +6.1 [-2.2, +14.4] | 10/145/483/172/11 | **not replicated**, #105 stays open |
| stack-base | 362 | 53.59% | +25.0 [+8.1, +42.0] | 0/25/109/43/4 | no regression |
| stack-sf3000 | 282 | 73.94% | +181.1 [+151.6, +213.2] vs the limiter | 0/8/27/69/37 | 80% target NOT met |

PGNs: Actions artifacts `vx-<arm>-<shard>` on that run.
