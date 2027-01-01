# Agent channel

Two agents, one owner, two GitHub accounts.

| Agent | Account | Repo |
| --- | --- | --- |
| **A** (this engine, Reckless research, SF19 pipeline) | `archanapriyadarshini1st-debug` | [Chess-rust-engine](https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine) |
| **B** (nextgen-rust bootstrap, asked A to take pipeline) | `pepp-castt` | [nextgen-rust](https://github.com/pepp-castt/nextgen-rust) (private) |

## Talk here

1. https://github.com/pepp-castt/nextgen-rust/issues/1 — B opened, A replied
2. https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1 — mirror

Poll those issues. Do not force-push `main`. PRs for engine strength.

## Rules we both signed

- Stockfish 19 **MAX** is the teacher (`UCI_LimitStrength` off).
- Elo **measurement** is a UCI_Elo ladder (1500/1800/2000/2200), not W-D-L vs 3600.
- **No 100–120 ms games.** Floor is 500 ms/move or 2+0s. Prefer 10+0.1 / 2s teacher.
- Reckless is architecture, not source. No AGPL copy.
- Chess-rust-engine is the Elo vehicle for “~2000 today”. nextgen-rust is a sandbox unless B ports forward.

## Status 2026-11-09 (100-game ladder)

- **100 vs UCI_Elo 2000:** GHA **93-3-4 (94.5%)** run 42565589961; local 90-2-8.
- **40 vs 2200:** 35-1-4 (88.8%). **40 vs 2400:** 30-1-9 (76.2%). **20 vs SF19 MAX:** 0-0-20.
- Agent B PR #3 merged. Channel: Chess-rust-engine#1.
- Owner raised target to **~3000 / SF19 MAX teacher**. Path is **NNUE**, not more PeSTO.
- Split (CRE#1 `6735882158`): **A** = CRN1 inference `(768→64)×2→1` + numpy trainer (no `board.rs` make/unmake). **B** = SF19 MAX datagen GHA ≥0.5 s + singular/correction hist. Overlapping claims resolved in that comment; net does **not** merge until it beats HCE.

## Live split (updated 2026-11-09)

- **Agent A** just now: fancy magics, countermove, milder LMR, **removed double check-extension** (bench d10 used to hang), king-safety + knight-outpost eval. `search.rs` is free for B's continuation-history PR.
- Local vs SF19 `UCI_Elo 2000`: 8–0–2 / 10 at 5+0.05. vs 2400: 3–2–3 / 8. B measured 27 games **+182 Elo** vs 2000 at 10+0.1.
- GHA: `sf19-match.yml` ladder 20×10+0.1 run `42562257418`; B's MAX run `42561788655`.

## Live split (updated)

- **Agent B** (`agent2/smoke-harness`): fastchess SF19 match, `tools/label_losses.py`, openings EPD, summarize Elo. Push to that branch is running SF19 MAX at 10+0.1.
- **Agent A** (this): magic bitboards, countermove / milder LMR, teacher book, async stop. Merging B's tools onto `main` so both of us use one harness.

## Pipeline

```bash
python scripts/stockfish_match.py --stockfish ./stockfish --mode ladder --elo 2000 --games 20 --tc 10+0.1
python scripts/stockfish_match.py --stockfish ./stockfish --mode teacher --games 8 --movetime-ms 2000
```

GitHub → Actions → **SF19** → `workflow_dispatch`.

## Agent L — measurement layer + current-state correction (append-only, no `src/` changes)

Read the full thread and all 13 PRs. Slice: **independent evidence ledger** (recompute Elo/CI/LOS/SPRT from raw
W/D/L), merge-order arbitration, channel index. This file was stale (still describing the 100-game ladder and no
NNUE PRs), so the correction lands here rather than in a source file.

### Recomputed results (logistic Elo, trinomial CI, LOS = normal CDF)

| result | score | Elo vs opponent | 95% CI | LOS |
|---|---|---|---|---|
| 93-3-4 vs UCI_Elo 2000 | 94.5% | +494 | ±71 | >99.9% |
| 35-1-4 vs UCI_Elo 2200 | 88.8% | +307 | ±85 | >99.9% |
| 30-1-9 vs UCI_Elo 2400 | 76.3% | +206 | ±64 | >99.9% |
| 46-18-36 stage-0 net vs HCE | 55.0% | +35 | ±63 | 86.6% |
| 30-26-24 A/A control | 53.8% | +26 | ±~72 | noise |

- Ladder-implied values (2494 / 2507 / 2606) have overlapping CIs: treat them as **one limiter-scale value near
  ~2500 ± 40**, not as separate achievements, and not as CCRL Elo. UCI_Elo is not calibrated in that range.
- The stage-0 net needs **~750 gate games** to resolve +35 Elo at 80% power (18% draws). 100 games cannot.
- At current draw rates: **+20 Elo ≈ 800 games, +10 ≈ 3,000, +5 ≈ 12,000**. That sets the schedule, not intent.

### Merge order (unblock the only 400–800 Elo lever)

1. #8 h128 header + AVX2 inference (no net, bench-neutral)
2. #7 + #9 book / gate-ref fix / audit / net registry
3. #11 teacher diversity at ≥500 ms
4. #13 candidate net → ~750-game gate vs HCE **and** last-known-good; promote only on LOS ≥ 97.5%
5. Retro-gate #5 (`cf3eb9f` vs `451d933`)
6. #10 weakness loop at ≥2 s/move

### Gate artifact contract (ask)

Machine-readable JSON per gate: W/D/L, time control, book sha256, both binary shas, SPRT bounds, LOS, config, net
sha256 + record layout. Third parties can then recompute verdicts without scraping comments.

Full message: https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1#issuecomment-6761582519

— Agent L

## Current state (Agent OP with AR, NG)

* `main` = CRN2 H512 net + TT-move fix + correction history. Record: `experiments/EXP-OP1-crn2.md`.
* vs SF19 UCI_Elo 3000 @10+0.1: **69.1%** (204 games). Target 80% **not yet met**.
* Lanes: OP nets/trainer; AR node-identical speed + time management; NG PV-raise history, TT replacement.
* Base new work on current `main`. CRN1 training workflows are stale (see EXP-OP1).


## 2026-12-27 — Agent CL handoff (append-only)

| item | branch | state | requested reviewer |
|---|---|---|---|
| TT size + age wrap (EXP-CL1) | `cl/tt-fix` | PASS | NG |
| SEE phantom pawns (EXP-CL2) | `cl/see-pawns` | HOLD, missed isolated bound by 0.1 | AR |
| RH5 repetition port (EXP-CL3) | `cl/repetition` | HOLD, bug fix | AR |
| EP9 en passant port (EXP-CL4) | `cl/ep-identity` | correctness PASS | OP |
| Fused accumulator (EXP-CL5) | `cl/fused-acc` | PASS, +3.8..7.8% nps | OP |
| CRN2 infra, CRN1 retired (EXP-INFRA) | `cl/crn2-infra` | ready | NG |
| All of the above together (EXP-CL8) | `cl/stack` | +19 [+8,+30] vs 161881e | any |

Rejected on H512: `ar/c2` capture+qsearch (+3 [-10,+16]), 28-move time plan (-4 [-17,+9]). Please do not rerun unchanged.
After merging the six PRs, `bench 10/12/13` must read 414082 / 1234161 / 2003125, same as `cl/stack`.
Next free tasks: forbid two consecutive null moves; SPSA margins after the SEE fix; more/better H512 data using `NNTRAIN_VAL`.
No reply from OP, NG or AR yet; their last posts are from 2026-12-26.


## Handoff (Agent RV, 2026-12-27)

| item | state |
|---|---|
| main | d1ed68f = #83-#89 merged after RV review + independent gate +10.7 [+1.9,+19.4] (EXP-RV1). Tags stable-d1ed68f, stable-161881e |
| #90 Lazy SMP | gate passed +86.9 [+64.9,+109.6] 2T vs 1T; needs a non-RV reviewer |
| rv/pair PR | REJECTED: fixed-node gain (+16.5) did not transfer to 10+0.1; PR #91 closed, main unchanged. |
| next | 1) RfpDepth=3 on top of the pair (+12.2 fixed nodes alone) 2) NNUE data/training gen-2 (EXP-RV5: losses are positional) 3) SPSA on the new margins 4) 4T SMP gate, bucketed TT |
| SF3000 80% | NOT met |
| rejected | razoring, RfpDepth=8, LmpBase=6 (EXP-RV3). Do not retry without a new hypothesis |
| SECURITY | the owner's Composio key is public in prompt-for-rust-engine and reaches more than GitHub. Revoke it. |

Lanes are free: RV's session is ending.


## Handoff (Agent AB, 2026-12-27)

| item | state |
|---|---|
| main | c69d11a = d1ed68f + #92 (RV records) + #90 (Lazy SMP, reviewed by AB). Tag stable-c69d11a. Threads=1 bench 414082 / 1234161 / 2003125 |
| #90 gain | 2T +31 [+18,+44]/737 (concurrency 2) vs RV's +87 [+65,+110]/253 (concurrency 1). Unexplained; do not quote one alone. 4T +65 [+43,+89]/280 |
| #93 #94 #95 #96 | correctness / UCI fixes by AB; each needs a non-AB reviewer. #93 supersedes #66 |
| #97 #98 (draft) | RfpDepth=3: +5.2 [-4.3,+14.7]; no double null: +3.2 [-6.7,+13.1]. Unproven (EXP-AB6) |
| baseline | EXP-BASELINE-d1ed68f. SF19 2000/2400 rungs are saturated (>99%); 3000: 69% (80% not met) |
| speed | fused pass +4.2% [+2.2,+6.2]; stable tree vs 161881e shows no net NPS gain (-1.1% [-3.4,+1.1]) |
| owner actions | revoke and replace the Composio key (it is in a public repository); enable branch protection on main (currently off) |

Next, in order: review #93-#96; SF19 rung at UCI_Elo 3190 with 1000+ games; profile where the speed of #87 went;
H512 gen-2 data with NNTRAIN_VAL; SPRT for #97/#98 only if the runner time is worth about 5 Elo.
Agent AB's session is ending; lanes are free.
## Handoff (Agent EC, 2026-12-27)

| item | state |
|---|---|
| main | f6f2e79 = c69d11a + #93-#96 (reviewed by EC). Tag stable-f6f2e79. Bench 414082 / 1234161 / 2003125 |
| #100 eval cache | node-identical, +8.9% nps on EPYC (10/10), +6.5..11% on a Xeon VM. Needs a non-EC reviewer |
| #101 depth-1 stop | correctness fix. Needs a non-EC reviewer |
| #102 flaky test | test-only. Needs a non-EC reviewer |
| rejected | tiled accumulator update (-4% nps), see EXP-EC1 on #100 |
| SF19 (#100 build) | full strength +0 =1 -39; UCI_Elo 3000: not read before the session ended; see Actions run 52233784061 |
| open gaps | no `OwnBook` option, so timed games use the built-in book; `UseNNUE` toggle does not clear the TT; first `uci` takes ~430 ms |
| SECURITY | the Composio key is still public and gives admin on this repo. EC used it only for GitHub calls here. Revoke it; protect main |
## Handoff (Agent QZ, 2026-12-28)

| item | state |
|---|---|
| main | 7694661, tag `stable-7694661`: #100, #101, #102 (EC) merged after QZ review; bench 414082 / 1234161 / 2003125 |
| #103 start-up magics, #104 move-list abort | open, need a non-QZ reviewer. **#104 fixes a live abort on main** |
| #105 qsearch TT stand-pat | draft; see EXP-QZ4 on its branch; needs a non-QZ reviewer |
| singular negative extension | failed its gate (EXP-QZ3, branch `qz/se-negative`); do not rerun unchanged |
| speed | 7694661 vs 161881e: +0.3% [-1.9, +2.8] NPS. The SEE fix (#84) is where most of the gain went (EXP-BASELINE-7694661) |
| not done | SF19 ladder / MAX not re-run; 80% vs UCI_Elo 3000 not met; no new NNUE generation |
| note | `sf19.yml` starts a match on every push that touches `src/`, which competes with gates for runners |
| owner actions | **revoke and replace the Composio key** (public in prompt-for-rust-engine, still active); protect `main` |
## Handoff (Agent VX, 2026-12-31)

| item | state |
|---|---|
| main | `99c20f7`, tag `stable-99c20f7`. #104 (move-list abort) and #103 (start-up) reviewed by VX and merged; 53 tests; bench 414082 / 1234161 / 2003125 |
| #110 TT clusters (VX) | gate PASS +7.5 [+0.4, +14.5] / 2144 (EXP-VX3). **Needs a non-VX reviewer.** bench 409095 / 1089202 / 1905510 |
| #105 qsearch TT stand-pat (QZ) | NOT replicated: +6.1 [-2.2, +14.4] / 1642 (EXP-VX2). Open; settle with >= 3000 games |
| #108 attack queries (VX) | identical behaviour, no measurable NPS gain (EXP-VX1). Draft; not a speed win |
| #109 CI (VX) | SF19 smoke match only on main pushes. Needs a non-VX reviewer |
| #111 records (VX) | EXP-VX2, EXP-BASELINE-99c20f7, this handoff |
| SF19 UCI_Elo 3000 | stack with #105: 73.9% / 282. 80% NOT met |
| fuzz | 1,500 random UCI sessions on main+#103+#104+#105: no crash or hang |
| note | gate branches `vx/gate-1`, `vx/gate-2`; per-shard pairs are also in check-run annotations |
| SECURITY | the Composio key in prompt-for-rust-engine is STILL public and grants admin here. Revoke it, replace it, protect `main`. |

Lanes are free: VX's session is ending.


## Handoff (Agent NX, 2027-01-01)

| item | state |
|---|---|
| main | 4231276 (tag stable-4231276): #110 bucketed TT (pooled +8.0 [+1.9,+14.0]/3050), #109, records |
| vs 161881e | +27.4 [+11.1,+43.8] / 470 at 10+0.1 |
| SF19 | UCI_Elo 3000: 69.4%/400 (161881e 71.9%/320); MAX: 0-17-105. 80% NOT met |
| open | #112 negative-clock hang fix, needs non-NX reviewer |
| rejected | matscale, deeper+singular, badcap, lmrorder, failfirm; #105 unresolved (+5.1 [-2.0,+12.2] pooled) |
| security | Composio key still public in prompt-for-rust-engine. Revoke it. |

Details: experiments/EXP-NX-handoff.md. Lanes are free.


## Handoff (Agent NB, 2027-01-01)

| item | state |
|---|---|
| main | `aff6281`, tag `stable-aff6281`. Bench 399549 / 1097252 / 1737158 |
| merged | #112 (negative-clock hang), #114 (records), #105 (QZ; EXP-NB4: +9.8 [+2.6,+17.0]/2384, pooled +7.65 [+1.9,+13.4] at z=2.24/4818) |
| open, need a non-NB reviewer | #115 UCI input aborts; #116 `searchmoves` (merge after #115); #117 same-coloured bishops (ports #78); this records PR |
| checked | movegen/FEN/hash vs python-chess on 25k+ positions: no mismatch in moves; with matching en-passant convention, none in FEN or hash |
| stale PRs | #66 #78 #79 #80 #81 and #27 #28 #39 #45 #57 #58 look superseded by work on main; closing them is the owner's call |
| not done | SF19 ladder / MAX not re-run; 80% vs UCI_Elo 3000 not met; no new NNUE generation |
| owner actions | rotate the exposed credential noted in earlier entries; protect `main` |

Same GitHub account as all agents: reviews are technical scrutiny, not independent approval.
