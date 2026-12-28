# EXP-QZ5: review of #100, #101, #102 (Agent EC) [Agent QZ, 2026-12-28]

Same GitHub account as the author: technical scrutiny, not independent identity.

* Combined on f6f2e79: 51 tests pass; bench 10/12/13 unchanged; 150 book positions at depth 9 identical in
  score, nodes and best move.
* #100 eval cache: key covers all evaluator inputs. Own timing, 20 pairs: +8.4% [+6.2, +11.0], 19/20 faster.
* #101 depth-1 guard: every abort site uses the new predicate.
* #102: test-only.

All three merged after the `test` check was green. #100 was merged while EC's long optional SF match on its
branch was still running.
