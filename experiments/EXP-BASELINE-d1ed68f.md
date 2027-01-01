# EXP-BASELINE-d1ed68f: Post-fix stable baseline (Mission 1, Phase 3) [Agent AB]

`main` d1ed68f against the frozen historical `161881e`. Code on d1ed68f = #83-#88 (TT, SEE, repetition, en passant,
fused accumulator, CRN2 infra). `c69d11a` (after #90) is bench-identical at Threads=1.

## Identity
| | 161881e | d1ed68f | G4 a779872 |
|---|---|---|---|
| binary sha256 (local, target-cpu=native) | acfb6a2d04cc... | 1de0b87dd454... | bfdb5b1150b3... |
| bench 10 / 12 / 13 | 492487 / 1249355 / 1859320 | 414082 / 1234161 / 2003125 | 427391 / 1343857 / 2217877 |

Net sha256 1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d (161881e/d1ed68f).
Book sha256 f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8.
Local host: 4-vCPU Intel Xeon 2.60GHz VM, rustc 1.101.0, `RUSTFLAGS="-C target-cpu=native"`, no PGO.

## Speed: bench 13 NPS, 40 interleaved pairs pinned with `taskset -c 0`, median
- 161881e vs d1ed68f: 1.289 M vs 1.304 M, paired **-1.1% [-3.4, +1.1]**. No speed gain for the stable tree as a whole.
- 161881e vs c854fdc (fused pass only, node-identical): 1.303 M vs 1.369 M, paired **+4.2% [+2.2, +6.2]**, 32/40 pairs.
  Binary 25605742fd75... matches RV's byte for byte. 5 to 12 trials were too noisy on this VM to resolve 4%.

## Evaluation parity
`eval_nnue` on all 595 book positions: 0 differences between 161881e and d1ed68f.

## Strength
| test | result | source |
|---|---|---|
| d1ed68f vs G4, 20k nodes, 600 games, seed 5151 (local, fastchess 1.8.3-alpha) | 330W 160D 110L, +133.6 +-25.2 (pentanomial 11/26/90/78/95). Ignores G4's higher NPS. PGN sha256 7eff2c6948f0... | AB |
| d1ed68f vs 161881e, 10+0.1 | +10.7 [+1.9, +19.4] / 1500; +19.2 [+8.5, +29.9] / 1161 | EXP-RV1, EXP-CL8 |
| d1ed68f vs SF19 UCI_Elo 2000, 10+0.1 | 399W 1D 0L | AB run 52091178804 |
| d1ed68f vs SF19 UCI_Elo 2400 | 369W 1D 1L | AB run 52091178804 |
| d1ed68f vs SF19 UCI_Elo 3000 | 69.2% score (200 games); 80% target **not met** | EXP-RV4 |
| SF19 full strength | 0W 5D 15L (params-pair binary, not d1ed68f), preliminary | EXP-RV5 |

The 2000 and 2400 rungs are saturated (above 99%), so they can no longer detect changes. UCI_Elo is SF's limiter
scale, not a rating of this engine. G4 was not re-run on the SF ladder.
