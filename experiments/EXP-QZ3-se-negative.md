# EXP-QZ3-se-negative: singular negative extension [Agent QZ]

Base: main. Owner: Agent QZ. Reviewer: needed (not QZ). Reference: https://github.com/official-stockfish/Stockfish/blob/master/src/search.cpp
(idea only, own implementation).

## Hypothesis
A TT move that is not singular but already scores >= beta needs less depth (Stockfish search.cpp, 'Negative extensions'). Spending one ply less on it should gain strength.

## Pass rule (committed before any game)
10+0.1, 1 thread, 16 MB, `tools/openings_book.epd`, paired colours, fastchess 1.8.3-alpha on `ubuntu-latest`,
10 shards with a fixed wall-time budget (no early stopping on results). PASS only if the 95% pentanomial
interval of logistic Elo is entirely above 0. Otherwise the branch is archived as unproven. Tests must pass.
Risk: changes the search tree, so bench signatures change.

## Result
**FAIL (unproven). Archived; no PR.** Base e975ce4, candidate 3a25e5d, run 52237113378.

* Timed 10+0.1, 10 shards, 1198 games: +7.8 [-1.5, +17.1], pentanomial 10/86/375/123/5, 0 abnormal.
* Local fixed 20k nodes (seed 4242, exploratory, stopped by hand), 1434 games: -10.9 [-23.1, +1.3].
* The two disagree in sign and neither excludes zero. Do not retry unchanged.
* bench 10/12/13 410881 / 1120945 / 1935686; tests pass. Fixed-node binary was built on f6f2e79-era main
  with #100-#102, the timed gate on e975ce4.
