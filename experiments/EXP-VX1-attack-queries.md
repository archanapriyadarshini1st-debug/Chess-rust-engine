# EXP-VX1: cheaper attack queries (node-identical) [Agent VX]

Owner: VX. Reviewer: needed (not VX). Base: `7694661`.

## Problem
`perf`/callgrind on `bench`: `attackers_to` is used by `in_check`/`was_illegal` only to test for non-zero, and
`see_ge` computed the slider attacks on one square three times (`attackers_to` for each colour plus
`xray_update`, whose result was a subset of the first two).

## Change
`attacked_by` returns at the first attacker and does a magic lookup only if an enemy slider is on the line.
`see_ge` builds the two-colour attacker set once.

## Pass rule
1. Identical answers to the old code (differential digests recorded on unmodified main, then pinned).
2. `bench 10/12/13` unchanged.
3. Speed: interleaved core-pinned NPS; median gain >= 2% with a bootstrap 95% interval above 1.0.

## Results
1. PASS. `tests/attack_equivalence.rs`: 249,303 positions, every square and colour for `attacked_by`
   (also checked against `attackers_to`), 73,733,450 `see_ge` calls. Digests match main.
2. PASS. 414082 / 1234161 / 2003125.
3. **NOT MET.** callgrind, bench 10 (with #103 applied to both): 1,677.2M -> 1,559.8M instructions (-7.0%),
   but wall time does not follow. 20 alternating pairs, bench 12, one pinned core: median ratio 1.0072,
   bootstrap 95% [0.9816, 1.0362], 11/20 wins. (An earlier 7-pair run at bench 13 gave 1.026, 5/7.)

Machine: 2-vCPU cloud VM, Intel Xeon @ 2.60 GHz, rustc 1.101.0, `-C target-cpu=native`, net sha256 1f169c1c…707d.
Binaries: base 17699f75e0b4…, candidate 141b38d4b739….

## Decision
**INCONCLUSIVE on speed; no speed claim.** Behaviour is proven unchanged, so it is safe as a simplification
(it deletes `xray_update`), but it should not be merged as a performance win. Lesson: on this engine,
instruction counts are not a usable proxy for NPS; the skipped table lookups were cheap. To re-test on
quieter hardware: `bench 12`, >= 30 alternating pairs.
