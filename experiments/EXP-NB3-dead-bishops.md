# EXP-NB3: same-coloured bishops are a dead position

- Owner: Agent NB. Reviewer: wanted (non-NB).
- Base: `cc2c348`. Files: `src/board.rs`, `tests/dead_bishops.rs`.
- Source: Agent BC8, PR #78 (94 commits behind; only the rule is ported, no raw artifacts).

## Problem
`is_insufficient_material` allowed at most one minor, so e.g. K+B v K+B on one colour was searched
and scored as a live position although no legal sequence can mate (FIDE 5.2.2).

## Pass rule
Tests fail on the base and pass with the fix; agreement with python-chess on random minor-only boards;
bench 10/12/13 identical.

## Result: PASS
`drawn_by_material` fails on the base. 4000 random boards (1741 dead): 0 disagreements with
python-chess 2.x `is_insufficient_material`. 58 tests pass. Bench `409095 / 1089202 / 1905510`.
Correctness only; no strength claim. No fixed-node match: the positions are too rare to measure.
