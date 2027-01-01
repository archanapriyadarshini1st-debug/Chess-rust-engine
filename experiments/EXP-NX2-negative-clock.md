# EXP-NX2: a negative clock made the engine search forever [Agent NX]

Found on main 99c20f7. `go wtime -50 btime 1000` and `go movetime -10` produced no `bestmove` (>6 s, in practice
until `stop`): the value failed the unsigned parse, which `TimeManager` reads as "no clock" = infinite.

Fix: parse wtime / btime / movetime as signed and clamp to 0. Input parsing only.

Pass rule: new test fails before and passes after; full suite green; bench 10/12/13 identical to main.
Result: PASS. Test failed before ("no bestmove"), answers in 0.01-0.02 s after; 54 tests; bench
414082 / 1234161 / 2003125 (same as main). No strength claim. Needs a non-NX reviewer.
