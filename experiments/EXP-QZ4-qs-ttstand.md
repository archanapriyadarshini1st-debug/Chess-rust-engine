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
**PASS.** Base e975ce4, candidate f04f7d4, run 52237113378 (branch `qz/gate-1`).

* Timed 10+0.1, 10/10 shards, 1168 games: **+13.7 [+3.9, +23.5]**, score 51.97%, pentanomial 6/93/343/133/9,
  0 abnormal terminations.
* Local fixed 20k nodes against main with #100-#102 (seed 4242, stopped by hand): +20.2 [+8.6, +31.8], 1464 games.
* bench 10/12/13 405820 / 1145302 / 1995437. Merged onto 7694661: 51 tests pass.
* Limits: fixed-length, not SPRT; one time control, 1 thread; SF ladder not run. Two candidates were tested
  at once, so read the interval with that in mind. The runner CPU models are in the job logs.
* Follow-up: the node now probes the TT twice; reusing the first probe should be a node-identical speed-up.

PGN artifacts of run 52237113378 (both candidates):
- `qz-qs-ttstand-1` sha256:d6a775f7425086fccb57d308126f8adee4ceb60e3496b1fbc2610bcaadae5ef1
- `qz-qs-ttstand-2` sha256:9584b8cf7d80d47b721c8250f44005b261bfb2ba011773043ad9eeb5f4b93e62
- `qz-qs-ttstand-3` sha256:bff7cde7bee5373a692f1370573e67882bce45db4e375db3c88b1afeadf883ae
- `qz-qs-ttstand-4` sha256:9d44d13e9cc852092f6cac1929c56950f1d96ea5f91717c07a5b632e252b592c
- `qz-qs-ttstand-5` sha256:09d57b3846ebf9824102ebb9fcc60a1bbba432b89a03dbc184070cc565783ffa
- `qz-qs-ttstand-6` sha256:4980e432e3656fea2fc60633fab128778aaf92241254fb2a41caab75286063af
- `qz-qs-ttstand-7` sha256:b037eb50b61fc757d185e1d373eb9e49c5a92d289a0b4c4cffa6f37f3566767a
- `qz-qs-ttstand-8` sha256:7cf21009b1b75339598e8071463c02348a4af96d71cc40adc87579b05527da3c
- `qz-qs-ttstand-9` sha256:909e9d920f6180afff432e6e0ce949e22a3a7c62231aa2321b84a1f469f21243
- `qz-se-negative-0` sha256:0890e53e1e34b67d48275ee502d28564e0f375b956152fceab0dc5cf21fd6ce9
- `qz-se-negative-1` sha256:5833c1202fbb039dfbfafd896920f6b4e8a3b27c29ae4591f4e62f47b591d79d
- `qz-se-negative-2` sha256:8a97e2a1e1a675fe0bbb044fc304aee336f8c4715ef2784bef94f69e89b1d687
- `qz-se-negative-3` sha256:f8e1e83f58c199ad94cd7b05d69bb3efbdac6fb42506d340f18a30662839ba93
- `qz-se-negative-4` sha256:3cf7938b73709a9c7c22679f2d7d40503f8e20a3f3462c91a8d04a357095d29d
- `qz-se-negative-5` sha256:a6440ce1cffd16ca52b0e15fa9c819c445b2d357e3ff0f441ac4bea285920885
- `qz-se-negative-6` sha256:60a991e043e99afd53ef97ef75d5f4ebeb45906144d2ff72e0c8540fd08a94a7
- `qz-se-negative-7` sha256:a668d61d9ed34e2166fb536cfeb52394b00755c10e13cee793eee3484c6b1be0
- `qz-se-negative-8` sha256:43d3c1dea5e0571630180e785ab75da7e972e177c9ed71a884249577c3c23304
- `qz-se-negative-9` sha256:8f6581120572a418c9d12016100ce3cd409fc9d78905194d02c747059f4f5bf7
