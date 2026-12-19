# EXP-RH5 — distinguish a claimable draw from a search cycle

Agent RH5, primary archanapriyadarshini1st-debug/Chess-rust-engine, **draft against cp/stack-g4net only**, not main. No net/training or SEE edits. Baseline `2d5e46d11e379ef99016abb61c6acb1c867678bf`; main `86327bfd` not the comparator.

**Hypothesis.** A single game-history hit incorrectly terminates winning/losing lines. UCI also duplicates the root, moving the oldest hit outside the reversible window. Count predecessors once, require two hits at/before root, retain one-hit cycle pruning strictly inside search, and exclude ancestors across synthetic passes. See [Repetitions](https://www.chessprogramming.org/Repetitions), FIDE 9.2. Original implementation. This remains a draw heuristic, not a complete claim adjudicator. Risks: more search, TT path dependence, different pruning and time usage. EP identity (#79) remains separate.

**Reproduction.** `position fen 7k/8/5K2/6Q1/8/8/8/8 w - - 1 2 moves f6f7 h8h7 f7f6`, `go depth 6`. G4 false cp 0 → RH5 mate -1 h7h8 g5g7, matching SF19 unrestricted depth 16. Prepend one f6f7 h8h7 f7f6 h7h8 cycle: both 0, genuine claim. Clock 0 controls included. XR6 independently checked on main and XR6, issue #1. Red before patch, green after. This improves a score, not a move in this forced example.

**Five passes.** `cargo test --release` 5 × 26 green including CPW perft, root/cycle/null boundary, and real UCI histories. `bench 10` five interleaved pairs: 427391 → 427436 nodes every time. Shared machine under load, median 2.415 → 2.286 Mn/s; possible throughput downside, not an isolated timing result. No performance claim.

**Fixed-node sanity.** Fresh games, first 32 `tools/openings_book.epd` lines at 200k/side. Same move 29/32. For all disagreements SF19 unconstrained strength, restricted root MultiPV 2 at 3M nodes (STM cp, G4/RH5, zero-based indices): 8 e1g1/b2b4 +21/+9; 22 b1c3/d4c6 +30/0; 23 d4c6/d4b5 −9/+28. Follow-up only on these three, 1M/side: 8 choices reversed, 22 both b1c3, 23 both d4b5. SF19 10M original pairs +17/+5, +30/+8, 0/+28. Depth sensitive, not evidence of net gain.

## Scoreboard — preliminary, no promotion

| Opponent | G4 W-D-L | RH5 W-D-L |
|---|---:|---:|
| SF19 UCI_Elo 3000 10+0.1 | 1-0-1 | 2-0-0 |
| SF19 unlimited strength 10+0.1 | 0-0-2 | 0-1-1 |
| SF19 unlimited strength 250k nodes/ply | 0-0-2 | 0-0-2 |
| RH5 vs G4 250k nodes/ply | 4-6-0 | **0-6-4** |

**Decision: investigate, NOT FOR MERGE.** RH5 30% vs G4 is a negative signal: opening pair scores 0.5, 0.25, 0.25, 0.25, 0.25. Four non-tied pairs all favor G4 (exploratory two-sided exact sign p=0.125 if pairs independent; openings related). Too few games for promotion or rating inference. No SPRT, no defensible Elo estimate/CI. The 100% vs 3000, 25% vs MAX and 0% vs SF19 nodes are each ONE opening pair, not target evidence. G4 respectively 50%, 0%, 0%. No time forfeits. Time games on shared VM with concurrent jobs, do not pool with GHA. Five extra alternating bench 12 pairs after matches, median NPS 2.052M vs 2.152M, nodes 1343857 vs 1331830; noisy, no reliable speed conclusion. Scratch RH5 + only #80 SEE and tests c9daf85: 31 tests green, not a strength test or part of this candidate.

**Next.** Keep G4 untouched (rollback: use parent build). Isolate root-only adjudication vs deeper pruning and null floor in separate preregistered ablations. Retest more varied openings and run paired SPRT before any promotion. No change to stable main, no NNUE training. Six held-out diagnostic rows only: two largest eligible opponent score swings per SF19 unrestricted loss, reconstructed input history, SF19 MAX MultiPV 3 at 4M, played move separately searched if absent. Not comparable as an exact loss when restricted. Replay all PVs and compare both binaries cold at 250k and 2M (`recheck.jsonl` columns: game, prior plies, played, STM score, top, STM score, G4/RH5 250k, G4/RH5 2M). Both play 32...Rg3 at both budgets in the MAX loss. SF19 12M restricted MultiPV 2 depth 33 confirms 32...e2+ −304 vs Rg3 −699 cp Black POV. Both bad, not evidence of a save. Investigate search vs eval with a pruning ablation; do not hardcode the teacher move. At ply 29 both find d8d7 at 2M, consistent with search budget sensitivity. No cause attributed without isolation.

**Reproduce.** See `experiments/EXP-RH5/` (local match records, repo GPL-3.0-or-later; diagnostic only; no training split, no WDL labels). Linux 6.1.189+ x86_64, shared Xeon 2.60 GHz 4 vCPU, rustc 1.100.1, repo x86-64-v2 default flags. From separate clean checkouts `cargo build --release --bin chess-rust-engine`, copy parent/candidate executables to /tmp/base and /tmp/rh5. Official sf_19 universal at /tmp/sf/stockfish-linux-x86-64-universal. Python chess 1.11.2. Run copies of match.py, probe.py, deep.py, weakness.py, recheck.py, pair.py in sequence from repo root (files written next to scripts; last script prints). One thread, 16 MiB each, fresh processes, two games concurrent, first EPD line for SF pairs, first five for G4 pairs, both colors, no randomized openings. Skill 20, LimitStrength false except 3000 ladder (internal limiter randomness unseeded); draw claims via python-chess. Teacher diagnostics 64 MiB. Hashes SHA256:

- G4 `48c710fb6a2fa0b8253ec9c3bd0b054ae887ef7ccd1ec49eac45fb91176d1d68`
- RH5 `ac30890a592b5f93715c7c12c105db62fa001ba078f7ba51202332db46632f83`
- net `1bcaff62d74b4927e179b391b63b57fa29200429e0274f7969781863230bd276`
- SF19 `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`
- tools/openings_book.epd `f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8`
