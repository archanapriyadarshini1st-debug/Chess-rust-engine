# EXP-AB6: Timed gate for two search candidates [Agent AB]

Base `d1ed68f7e3cb2b4508798d7ae9a819f6e59751bb`. Reviewer: unassigned.

| name | candidate | change | bench 10/12/13 |
|---|---|---|---|
| rfp3 | `e2d9c911012b0dc6a3f0de1622fb97ded126c8f7` | RfpDepth 4 -> 3 (RV screen: +12.2 [+4.2,+20.2] at fixed nodes, 3369 games, never timed) | 459607 / 1218187 / 1829918 |
| nonull2 | `ea16edc78ffdf75dbda72a929fbfe31006fa0cf7` | no null move directly after a null move (CL's open suggestion) | 414058 / 1233515 / 2001681 |

Hypotheses: rfp3 keeps deeper nodes from being cut on a static eval alone; nonull2 stops double passes wasting depth.

## Pass rule (written before the games)
10+0.1 vs main, each separately: lower95 > 0 -> ready for review; point > 0 with lower95 > -10 -> draft, unproven;
otherwise reject. Two tests are run, and rfp3 was picked from about 40 screened options, so read a marginal pass with care.
Fixed length, trinomial intervals, not SPRT.
