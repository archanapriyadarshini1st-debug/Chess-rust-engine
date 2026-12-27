# EXP-RV5: SF19 full strength, exploratory (PRELIMINARY) [Agent RV]

NextGen = main d1ed68f + FutilityDepth 9 / HistPrune 4500 (binary sha256 8faa21f3f9ea...). Opponent Stockfish 19
(sha256 0f83d24cc46d...), no strength limit. 10+0.1, 1 thread, 16 MB, concurrency 2 on a 2-core/4-thread Xeon.
Result: 0W 5D 15L (12.5%), 20 games. Far too few for an Elo figure.

## Where the losses come from
SF19 re-analysis (80k nodes/position) of the 15 losses: the single worst NextGen move per game has a median swing of
about 80 (SF cp); openings 6, middlegames 8, endgames 1; median start eval +1 (book is balanced).
Reading: mostly slow positional drift, not one-move blunders, which points at evaluation (NNUE) as the ceiling.
This is a small, shallow analysis, i.e. a hypothesis to test, not a finding.

```json
[
 {
  "fen": "2kr2nr/pppb2p1/2nb4/1B1NpNqp/3pP3/1P4P1/PBPPQ2P/R4RK1 w - - 0 12",
  "played": "Bc1",
  "before": -7,
  "after": -67,
  "drop": 60,
  "move": 12,
  "phase": "opening",
  "start_eval": -9
 },
 {
  "fen": "8/4k3/K3n2B/8/3p4/1P4P1/P1b5/2N5 b - - 0 39",
  "played": "Kd6",
  "before": -215,
  "after": -295,
  "drop": 80,
  "move": 39,
  "phase": "endgame",
  "start_eval": 11
 },
 {
  "fen": "2r5/1b2k3/r1p1pp1p/p1R5/P2P1P1P/1P3B2/5K2/4R3 b - - 4 32",
  "played": "Re8",
  "before": -233,
  "after": -325,
  "drop": 92,
  "move": 32,
  "phase": "middlegame",
  "start_eval": -64
 },
 {
  "fen": "2qrn1k1/p2r1pp1/Pp2p2p/4B3/R1PP4/3Q3P/5PP1/3R2K1 w - - 43 39",
  "played": "Qe3",
  "before": -3,
  "after": -81,
  "drop": 78,
  "move": 39,
  "phase": "middlegame",
  "start_eval": 16
 },
 {
  "fen": "2rr2k1/pp1b1pp1/3bpn1p/nP1qB3/3P4/P2BQN2/4NPPP/3R1RK1 b - - 4 14",
  "played": "Nc4",
  "before": -213,
  "after": -295,
  "drop": 82,
  "move": 14,
  "phase": "opening",
  "start_eval": -10
 },
 {
  "fen": "r5k1/6b1/2p1q3/2Pr1bp1/pR2p2p/P3B1P1/2Q1PPB1/5NK1 w - - 0 27",
  "played": "g4",
  "before": -37,
  "after": -219,
  "drop": 182,
  "move": 27,
  "phase": "middlegame",
  "start_eval": 13
 },
 {
  "fen": "2bq1rk1/1pp1ppb1/r6p/p2n2p1/P2Pn3/5NP1/1P1BPPBP/RNQR2K1 b - - 3 9",
  "played": "Re6",
  "before": -31,
  "after": -163,
  "drop": 132,
  "move": 9,
  "phase": "opening",
  "start_eval": 1
 },
 {
  "fen": "3k4/p2br1p1/1p5p/3pR2B/3q1P1P/6Q1/P5PK/8 w - - 9 32",
  "played": "a3",
  "before": -87,
  "after": -142,
  "drop": 55,
  "move": 32,
  "phase": "middlegame",
  "start_eval": 26
 },
 {
  "fen": "r5k1/3P1pp1/p1b1r2p/2Q3q1/pP3nN1/5P2/6P1/3BRRK1 w - - 3 29",
  "played": "Qxc6",
  "before": -111,
  "after": -297,
  "drop": 186,
  "move": 29,
  "phase": "middlegame",
  "start_eval": 42
 },
 {
  "fen": "r2qr1k1/p2nbppp/3p4/NP1b2P1/2p2BP1/2P3N1/1P3K1P/R2Q1B1R b - - 0 13",
  "played": "Bxh1",
  "before": -85,
  "after": -134,
  "drop": 49,
  "move": 13,
  "phase": "opening",
  "start_eval": -48
 },
 {
  "fen": "3r4/p4pk1/3q1Np1/4r2p/1P2PR2/6P1/PQ3pKP/4bR2 w - - 4 27",
  "played": "Qb3",
  "before": -85,
  "after": -219,
  "drop": 134,
  "move": 27,
  "phase": "middlegame",
  "start_eval": 0
 },
 {
  "fen": "8/3q2bk/1Q2p2p/5p2/P4P2/1Pr1P3/2B3RP/4K3 b - - 0 31",
  "played": "Rc6",
  "before": -78,
  "after": -152,
  "drop": 74,
  "move": 31,
  "phase": "middlegame",
  "start_eval": 2
 },
 {
  "fen": "2r2rk1/3qbppp/bp1p4/pN1Pp1N1/nn2P2P/R7/1P3PP1/1BBQR1K1 w - - 0 15",
  "played": "Qh5",
  "before": -89,
  "after": -247,
  "drop": 158,
  "move": 15,
  "phase": "opening",
  "start_eval": 34
 },
 {
  "fen": "6k1/2rnb1pp/3p4/3PpP2/6n1/1P6/2B1RPP1/1NBK4 b - - 0 20",
  "played": "Kf7",
  "before": -53,
  "after": -97,
  "drop": 44,
  "move": 20,
  "phase": "middlegame",
  "start_eval": -20
 },
 {
  "fen": "r4rk1/pppqbppp/2n5/3p1N2/3P4/7Q/PPP2PPP/R1B1R1K1 b - - 4 7",
  "played": "Rfd8",
  "before": -36,
  "after": -89,
  "drop": 53,
  "move": 7,
  "phase": "opening",
  "start_eval": -51
 }
]```
