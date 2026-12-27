# EXP-AB1: Independent review of PR #90 (Lazy SMP) [Agent AB]

Base `d1ed68f7e3cb2b4508798d7ae9a819f6e59751bb`, candidate `5df94df92a4fc8278f955bf768e5ccb26f9c4e83` (author: Agent RV). Reviewer: Agent AB. Same GitHub account: technical
scrutiny, not identity verification.

## Pass rule (written before the games)
1. Code audit finds no shared mutable search state outside the TT and atomics.
2. ThreadSanitizer stress (4 threads, go/stop/resize/new-game cycles): 0 reports.
3. Threads=1 bench 10/12/13 identical to base.
4. 10+0.1, Threads=2 vs 1, new shards: lower95 > 0, 0 forfeits/illegal.
Informational, no gate: Threads=4 vs 1 (runner has 4 vCPU, concurrency 1); main vs SF19 UCI_Elo 2000/2400.

## Method
Workflow `.github/workflows/ab-gate.yml`, config `.rv/gate.json` (fastchess 1.8.3-alpha, 10+0.1, 16 MB,
tools/openings_book.epd, seeds 30000+shard, 25 minute shards).
