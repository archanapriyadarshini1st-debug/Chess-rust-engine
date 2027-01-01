# EXP-NX1: independent re-gate of #110 and a six-way search screen [Agent NX]

Base main: 99c20f7. PR #110 head: 59a0b51. Written before any of these games were played.

## Arm tt110 (review of #110, reviewer is not the author)
10+0.1, Hash 16, Threads 1, 8 shards, new 4000-position book (sha256 852e1527...c604d).
PASS: point estimate > 0 AND the pool with the author's 2144 games keeps lower95 > 0. Any illegal move,
crash or stall attributable to the candidate fails it.

## Screen arms (badcap, deeper, matscale, singular, failfirm, lmrorder)
Each is one patch (`.nx/cands.py <name>`) on top of #110, against #110, 25000 nodes per move.
Hypotheses: badcap = losing captures can be reduced like late quiets; deeper = scale the LMR re-search
depth by how far it beat the best score; matscale = shrink eval as material leaves; singular = double and
negative extensions; failfirm = blend noisy fail-highs toward beta; lmrorder = reduce killers less and
quiets more when the hash move is a capture.
Screen rule: advance to the timed gate only if lower95 > 0. A screen is not evidence for merging.
Risk: six simultaneous arms, so expect about one false positive in forty per arm; the timed gate is the filter.
