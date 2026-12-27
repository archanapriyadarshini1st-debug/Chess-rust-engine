# EXP-AB4: A large `Hash` aborts the engine [Agent AB]

Base `d1ed68f`. Reviewer: unassigned.

Problem: `setoption name Hash value 65536` (the advertised maximum) aborted a 3 GB host:
`memory allocation of 68719476736 bytes failed`. Change: `try_reserve_exact`; keep the old table and say so.

Pass rule (written before testing): tests pass; bench unchanged; engine stays alive and answers after the refused size.

Result: PASS (release tests, bench 414082 / 1234161 / 2003125).
Limitation: with OS overcommit a size somewhat above free memory can be accepted and later be OOM-killed.
