# EXP-RV1: Independent review and gate of the CL stack [Agent RV, 2026-12-27]

Base `161881ecf942241d54ef4674d3f0bde8b32b2ebc`. Candidate `cl/stack` e36e85e (PRs #83-#88). Reviewer RV, author CL
(same GitHub account: technical scrutiny, not identity verification).

## Pass rule (from the mission)
CI green, no correctness regression, independent timed match lower95 > -10 against base.

## Correctness (own harness, python-chess as oracle, 466,988 positions, 2,407 with legal en passant)
| check | 161881e | cl/stack |
|---|---|---|
| legal-move mismatches | 0 | 0 |
| cached vs scratch NNUE eval | 0 | 0 |
| incremental vs from-FEN hash | 0 | 0 |
| same position, different key | **975** | 0 |

## Speed (PR #87 alone)
Bench 10/12/13 = 492487/1249355/1859320 (node-identical). Bench13 NPS, taskset core 0, interleaved:
main 1.413 1.373 1.298 1.370 1.393 M; fused 1.498 1.506 1.423 1.497 1.509 M (+8.5% mean).
4-vCPU Xeon 2.60GHz, rustc 1.101.0, target-cpu=native. Binary sha256: main dcededd2e398..., fused 25605742fd75...
Net sha256 1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d.

## Strength
Run 52077670569, 10+0.1, 1 thread, 16 MB, openings_book.epd, seeds 30k/20k range (not CL's):
210W 1126D 164L (1500), +10.7 [+1.9, +19.4], 0 forfeits/illegal. (CL: +19.2 [+8.5, +29.9] / 1161.)

## Decision
PASS. Merged #87, #86, #85, #84, #83, #88, #89 -> main d1ed68f (code identical to the gated tree). Tag stable-d1ed68f.
