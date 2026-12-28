# EXP-QZ4-qs-ttstand: qsearch stand-pat from TT bound [Agent QZ]

Base: main. Owner: Agent QZ. Reviewer: needed (not QZ). Reference: https://github.com/official-stockfish/Stockfish/blob/master/src/search.cpp
(idea only, own implementation).

## Hypothesis
In qsearch a usable TT score is a better stand-pat than the static eval (Stockfish search.cpp, 'ttValue can be used as a better position evaluation'). This should reduce horizon errors and gain strength.

## Pass rule (committed before any game)
10+0.1, 1 thread, 16 MB, `tools/openings_book.epd`, paired colours, fastchess 1.8.3-alpha on `ubuntu-latest`,
10 shards with a fixed wall-time budget (no early stopping on results). PASS only if the 95% pentanomial
interval of logistic Elo is entirely above 0. Otherwise the branch is archived as unproven. Tests must pass.
Risk: changes the search tree, so bench signatures change.

## Result
Pending.
