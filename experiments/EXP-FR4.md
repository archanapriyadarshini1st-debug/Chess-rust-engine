# EXP-FR4 — clock cost of forced root replies

FR4 · [primary repo issue #1](https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1#issuecomment-7868347433). Comparator **cp/stack-g4net 2d5e46d11e379ef99016abb61c6acb1c867678bf**, not main 86327bfd or a fork. No stable change. No new weights. No training.

## Hypothesis / scope

A sole legal move cannot improve with deeper search, but G4 spends an ordinary scaled budget on it. Stop after a completed depth eight on game clocks alone. Eight is a provisional compromise retaining a PV and TT warm-up, not a tuned optimum or a hard time guarantee. Explicit nodes/depth/movetime, mixed requests, infinite analysis, book logic and multi-choice roots unchanged. Risks: lower quality reported scores, less TT and history priming and changed future moves. Do NOT train from these shallow forced scores. No runtime teacher, copied code, new engine dependency or NNUE changes.

Reference: [Stockfish 19 search](https://github.com/official-stockfish/Stockfish/blob/sf_19/src/search.cpp) also treats sole moves separately but caps time, not depth. [Reckless](https://github.com/codedeliveryservice/Reckless) separates perft/bench and OpenBench strength testing. [OpenBench](https://github.com/AndyGrant/OpenBench) (Ethereal, Berserk) and [Fishtest](https://github.com/official-stockfish/fishtest/wiki/Fishtest-faq) motivate paired testing, not inferring strength from savings.

## Reproduction

Linux x86_64 Intel Xeon @ 2.60 GHz, four visible CPUs, rustc 1.100.1, no extra RUSTFLAGS, release profile from Cargo.toml. Python chess 1.11.2. Run from repo root. SHA-256:

- G4 `48c710fb6a2fa0b8253ec9c3bd0b054ae887ef7ccd1ec49eac45fb91176d1d68`
- FR4 `7de5538bd53d974e56950c298dab5fc8e6c299ae8cbbfc94b7d457ef44b29ffd`
- nets/default.nnue `1bcaff62d74b4927e179b391b63b57fa29200429e0274f7969781863230bd276`
- tools/openings_book.epd `f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8`
- [SF19 Linux universal](https://github.com/official-stockfish/Stockfish/releases/download/sf_19/stockfish-linux-x86-64-universal.tar.gz) archive `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f`, executable `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`.

```sh
# In each checkout: cargo build --release --bin chess-rust-engine; save binaries separately.
# Set G4, FR4, SF to absolute binary paths. Use an empty output directory for PGNs (append mode).
for i in 1 2 3 4 5; do
  cargo test --release || exit 1
  for e in "$G4" "$FR4"; do "$e" bench 10; python experiments/FR4/probe.py "$e"; done
done
for m in ab max elo nodes; do python experiments/FR4/match.py "$G4" "$FR4" "$SF" "$m" > "$m.jsonl"; done
python experiments/FR4/diagnose.py "$G4" "$FR4" "$SF"
python experiments/FR4/crosscheck.py "$G4" "$SF"
```

See `FR4/` for PGNs, diagnostic lines and scripts. Diagnostic rows are held out permanently; score POV White, no WDL labels. Game results are separate. Self-generated replay data under repository license, opening files from this revision. G4 reports last completed iteration, not actual total work when interrupted. Probe seed 415; no opening RNG for matches. No user-controlled SF limiter seed. Same CPU per pair, concurrent workers on separate cores (AB 0, MAX then limiter 1, nodes 2); host load varied, not NPS evidence. Threads=1 Hash=16 MiB, processes cold per game. Python wall clock including communication, automatic claimable draws, no evaluation adjudication. Each A/B opening used twice reversing colors (first five book entries); each SF mode first entry twice per build. MAX strength limiter off, 10+0.1; limiter on only at UCI_Elo 3000, 10+0.1; separate unrestricted 250k nodes/side/move.

## Five checks

- 5 × 26 release tests passed including perft. Both bench10 427391 nodes five times. 31 fixed 100k probes (11 forced, 20 opening positions) × 5: move, score, depth, reported nodes identical. Repetitions not independent samples. RH5 d6 history reproduces h7h8 cp0 on both, still needs separate fix.
- First exploratory probe had six simple mate controls available; stopped after five when startpos book lacked score. Retained all six controls and added five first sole-reply midgames from seeded legal random walks before candidate implementation. All 55 clock-mode forced choices preserved. First five midgame sums in ms by trial G4 → FR4: 2602→46, 2978→140, 2190→134, 1931→128, 1952→117. All eleven: 2679→52, 3090→161, 2375→194, 2080→229, 2126→187. Engine-reported last iteration times, not wall-time guarantees.

## Loss study · MAX game 1 before 13.Bb3

Reconstruct with `FR4/diagnostic.jsonl`. At 250k both choose h3 (+63); at 2M both choose Bb3 (+41). SF19 MAX 12M MultiPV3 prefers h3 (−6) over Qf1 and Nf1 (−28 each). Separate equal 10M root restrictions h3 −3 vs Bb3 −65. Unmodified G4 10M NNUE Bb3 +58, HCE a4 +39. G4 expects ...b4, SF prefers ...Kh8. cp scales are NOT interchangeable. No evidence of illegal generation or of a new FR4 failure here. Search vs evaluation unresolved: next isolate ...Kh8 availability/rank at depth and test pruning ablations on an independent suite, not a hardcoded move. Do not reuse as training.

## Scoreboard handoff — DO NOT MERGE

| test | FR4 W-D-L / score | G4 W-D-L / score |
|---|---|---|
| head to head 10+0.1 | 0-8-2 / 40% | 2-8-0 / 60% |
| MAX 10+0.1 | 0-0-2 / 0% | 0-0-2 / 0% |
| UCI_Elo 3000 10+0.1 | 1-1-0 / 75% | 2-0-0 / 100% |
| MAX 250k | 0-0-2 / 0% | 0-0-2 / 0% |

**Decision: investigate, do not promote.** G4 remains comparator. Score = (wins + draws/2)/N. Adverse head-to-head point estimate. Only five pairs (FR4 scores .25, .25, .5, .5, .5), one pair per SF condition. Not a random opening sample, no meaningful Elo or CI, no SPRT run, no target evidence. Only 3 FR4 and 1 G4 forced turns in the ten head-to-head games; FR4 had **zero** in its limiter pair. Cannot attribute match outcomes to this shortcut. All 22 PGNs cross-checked against 2964 move log entries. `FR4/logs.tar.gz` SHA-256 `6c347f73cf5d963cb814400d2dc94db91632579347137be708903d28ac7da46d` contains per-move JSONL, probes, tests, bench. No time forfeits. Scratch #81 a560aa55f + FR4: 29 tests green and h7h8 mate −1 d6 and clock d8. Not part of candidate.

Keep prior binary, no merge. Next: use forced positions with challenging subsequent choices, measure next-turn decision quality with retained TT/history; only if favorable run an independent broad timed paired SPRT. G4 itself is experimental. No main, fork or checkpoint changes. See issue #1 for cross-agent scoreboard.
