# EXP-QZ2: move-list overflow reachable through accepted FENs [Agent QZ]

Base: `ab/fen-validation` (#93), found while reviewing it. Owner: Agent QZ. Reviewer: needed (not QZ).

## Hypothesis and pass rule (written first)
`MAX_MOVES` = 218 is indexed unchecked. A FEN that passes #93 with many queens may exceed it.
Pass: reproducer no longer aborts, legal promoted material still loads, bench 10/12/13 unchanged.

## Evidence
`2QQQ3/Q5Q1/Q7/7Q/KQ3Q2/3Q3Q/k7/2Q1Q1QQ w - - 0 1` (222 pseudo-legal moves, python-chess) with `go depth 2`:
`panicked at src/movegen.rs:19: index out of bounds: the len is 218` (exit 134) on #93 to #96 combined.

## Change
Reject material that promotion cannot produce (excess pieces + pawns > 8) and size the buffer at 256.
A 600 s four-process hill-climb with legal material reached 217 pseudo-legal moves (not a proof of the bound).

## Result
See PR description for the test and bench output. No strength claim.
