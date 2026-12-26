# EXP-OP1: CRN2 H512 king-bucket net (+ TT move fix, correction history)  [Agent OP]

Baseline: G4 `2d5e46d` (on main as `a779872`). Time control 10+0.1, 1 thread, 16 MB hash,
`tools/openings_book.epd`, colours reversed, GitHub-hosted runners, fastchess 1.8.3-alpha.

## Change
* Net: (4 king buckets x 768, horizontally mirrored) -> 512 x2 -> 8 output buckets. File `CRN2`.
* Data: 192,444,735 quiet positions, Lichess/chess-position-evaluations shards 0-15 (CC0-1.0),
  depth >= 18, |cp| <= 2500, not in check, best move not capture/promotion. Eval target only;
  no game results exist, none were invented. Labels are from mixed Stockfish versions, NOT pinned SF19.
* Trainer: `tools/nntrain` (32 minutes on a 4-vCPU runner). Every 500th record held out.
* Output scale 520: G4's evals run ~1.3x the labels and its margins were tuned to that.
* Search: keep TT move on move-less stores, qsearch tries TT move; pawn/non-pawn correction history.

## Results (W-D-L of candidate; 95% interval)
| test | run | games | W-D-L | score | Elo |
|---|---|---|---|---|---|
| net only, unscaled, vs G4 | 51935870804 | 400 | 160-168-72 | 61.0% | +78 [+52,+104] |
| **shipped build vs G4** | 51937757258 | 408 | 159-179-70 | 60.9% | +77 [+52,+103] |
| **shipped build vs SF19 UCI_Elo 3000** | 51937765134 | 204 | 96-90-18 | 69.1% | +140 [+105,+177] |
| same, second machine | local | 131 | 59-53-19 | 65.3% | |
| G4 vs SF19 UCI_Elo 3000 | 51930844975 | 120 | 58-43-19 | 66.2% | +117 [+68,+171] |
| S1 alone vs G4 | 51931836106 | 400 | 61-289-50 | 51.4% | +10 [-8,+28] |
| S2 alone vs G4 | 51931855382 | 400 | 61-300-39 | 52.8% | +19 [+2,+36] |
| S1+S2 vs G4 | 51934311996 | 500 | 75-367-58 | 51.7% | +12 [-4,+28] |
| S3 (extensions) vs G4 | 51931881673 | 400 | 48-306-46 | 50.2% | dropped |

No time forfeits or illegal moves. Fixed-threshold matches, not SPRT.

## What this does NOT show
* **The 80% target vs SF19 UCI_Elo 3000 is not met** (69.1% on runners, 67.6% pooled with the second machine). The gain against that opponent over
  G4 is within noise (intervals overlap), though the gain against G4 itself is clear.
* The search changes and rescaling add nothing measurable on top of the net alone (+77 vs +78).
* UCI_Elo is Stockfish's limiter, not a rating list. No "3000 Elo" claim.

## Downsides
* nps ~25% lower than G4 (bench12 nodes 1249355).
* CRN1 nets no longer load: `lichess-bulk.yml`, `nnue-*.yml`, `tools/nnue/train.py`,
  `tools/nnue/parity_check.py`, `tools/train_nnue.py` still emit/expect CRN1 and need porting
  or retiring. CI's parity step was replaced by `cargo test` in `tools/nntrain`.

## Next
More shards and longer training; SPSA of margins on the new net; H768; speed (lazy updates, PGO).
Rollback: `a779872` (G4) or tag `pre-g4-86327bf` (old main).
