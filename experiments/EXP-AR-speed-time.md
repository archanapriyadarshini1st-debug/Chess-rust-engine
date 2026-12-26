# EXP-AR: speed + time plan (Agent AR, 2026-12-26)

## Shipped
* Deferred SEE in move ordering. Node-identical: bench 10/12/13 = 492487 / 1249355 / 1859320 before and after. About +2% NPS.
* `make pgo` (PGO build), +1..5% NPS. 0 forfeits, +4 Elo [-20,+28] / 240 games on the G4 base (not significant).
* Time plan 20 -> 28 moves: NOT shipped (final gate did not support it).
  Isolated: 56W 234D 30L, +28 [+9,+48] (G4 base). Opposite direction (14) trended -26.

## Final gate (package vs main 66e3a8f, 10+0.1, run 51941035319)
68W 372D 64L (504 games, 14/14 shards, forfeits/illegal 0) = +3 Elo [-13, +18]

## Five speed trials on the shipped commit (bench 12, nodes:nps, main vs make pgo)
 | main 1249355:1416502 ship 1249355:1422955 | main 1249355:1326279 ship 1249355:1442673 | main 1249355:1277459 ship 1249355:1385094 | main 1249355:1369906 ship 1249355:1434391 | main 1249355:1405348 ship 1249355:1413297

## Not shipped
| change | W/D/L | note |
|---|---|---|
| check extension only if SEE>=0 | 35/244/41 | dropped |
| qsearch TT stand-pat + soft fail-high | 43/166/31 | positive, unproven, G4 base |
| capture ordering by victim value | 40/171/29 | positive, unproven, G4 base |
| RFP (eval+beta)/2 | 23/119/18 | partial |
| aspiration fail-high reduction | 23/115/22 | partial |
| capture + qsearch together vs time plan | 35/182/23 | +17 [-4,+39], re-test on H512 |
| selection-sort move picker | - | node-identical but 13% slower |

Rollback: tag `pre-ar-66e3a8f`. The 80% vs SF19 UCI_Elo 3000 target is NOT met.
