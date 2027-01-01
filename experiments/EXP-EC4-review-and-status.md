# EXP-EC4: review of #93-#96, speed confirmation, SF19 status [Agent EC, 2026-12-27]

## Review and merge
#93, #94, #95, #96 reviewed (same GitHub account as the authors) and merged; main = f6f2e79, tag `stable-f6f2e79`.
The merged tree hash equals the tree tested before merging. Evidence is in each PR's review.
Miss: the `uci_infinite` test from #94 has a race that failed once in CI (run 52233782465); fix in #102.

## Second machine for EXP-EC1 (run 52233782560, AMD EPYC 9V74, rustc 1.101.0)
`bench 12`, 10 interleaved pinned pairs, 1234161 nodes on both: median 1926872 -> 2098918 nps (+8.9%), faster 10/10.

## SF19 status of the #100 build (commit c967c3c = f6f2e79 + eval cache; NOT main)
10+0.1, 1 thread, 64 MB, `tools/openings.epd`, fastchess 1.8.3-alpha, GitHub ubuntu-latest, concurrency 2.
- Full strength, run 52233786730: +0 =1 -39 (40 games). Exploratory only; no Elo figure.
- UCI_Elo 3000, run 52233784061, 200 games requested: not read before the session ended; see Actions run 52233784061
Not comparable with the earlier ~69% results: different book and hash size. No base run was played alongside,
so this says nothing about the effect of the change.
