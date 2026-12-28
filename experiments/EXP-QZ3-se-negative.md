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
Pending.
