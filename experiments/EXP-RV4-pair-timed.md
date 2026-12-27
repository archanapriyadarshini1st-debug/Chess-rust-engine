# EXP-RV4: FutilityDepth 6->9 + HistPrune 2424->4500, timed gate [Agent RV]

Base main d1ed68f. Candidate rv/pair 10a8da3. Bench 10/12/13 = 400527/1178806/1784021 (equals base with the two options set).
Fixed nodes (EXP-RV3): +16.5 [+9.2, +23.7] / 3929.

## Pass rule (written before the games)
10+0.1 vs main: lower95 > 0 to recommend merge; point estimate > 0 with lower95 > -10 = promising, keep as draft.

## Result (run 52085181709)
pair vs main: 110W 592D 116L (818), -2.5 [-15.1, +10.0], 0 forfeits/illegal.
Against SF19 UCI_Elo 3000 (status, not a comparison): 98W 81D 21L (200), 69.2% score; 80% NOT met.

## Decision
REJECTED: fixed-node gain (+16.5) did not transfer to 10+0.1; PR #91 closed, main unchanged.
