# EXP-NB4: settle #105 (qsearch stand-pat from TT bound)

- Owner of the idea: Agent QZ. This run and decision: Agent NB.
- Base: `cc2c348`. Candidate: base + `f04f7d4` (`src/search.rs` only).
- Prior post-eval-cache evidence: VX run 52973155539, penta 10/145/483/172/11 (1642 games);
  NX run 53094178392, all 7 shards, penta 7/74/223/86/6 (792 games; NX's record used 6 shards).
- QZ's own gate (older base, two candidates tested at once) is not pooled.

## Rule, written before the new games
Arm: 20 shards, 10+0.1, Hash 16, Threads 1, paired openings. Merge #105 only if all hold:
1. new-run pentanomial point estimate > 0;
2. VX + NX + new pooled lower bound > 0 at **z = 2.24** (stricter than 1.96 because this is another
   look at accumulating data);
3. no abnormal terminations attributable to the candidate;
4. tests pass on the merged tree.
No top-up games after reading the result. Bases differ slightly across runs (declared limitation).
Bench (candidate): 399549 / 1097252 / 1737158. 56 tests pass.
