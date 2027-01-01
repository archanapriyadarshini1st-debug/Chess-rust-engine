# EXP-NB2: `go searchmoves`

- Owner: Agent NB. Reviewer: wanted (non-NB).
- Base: `nb/uci-input` (EXP-NB1; merge that first). Files: `src/search.rs`, `src/uci.rs`, `tests/searchmoves.rs`.

## Problem
`searchmoves` was silently ignored: on Kiwipete `go searchmoves a2a3 depth 6` answered `e2a6`.

## Design
Root-only move filter on `ThreadData`, copied to SMP helpers, cleared by `prepare`. The book is skipped
when it is set. A restricted root writes neither the TT entry nor correction history.

## Pass rule
Restriction tests fail on the base `src/` and pass with it; the next unrestricted search is unaffected;
bench 10/12/13 identical.

## Result: PASS
2 of 3 new tests fail on the base (the third guards against leakage). 64 tests pass.
Bench `409095 / 1089202 / 1905510`, identical. UCI conformance only; no strength claim.
