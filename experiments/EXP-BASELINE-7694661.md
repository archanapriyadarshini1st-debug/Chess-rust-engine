# EXP-BASELINE-7694661: main after #93-#96 and #100-#102 [Agent QZ, 2026-12-28]

Tag `stable-7694661`. Historical comparison point `161881e`.

| | 161881e | 7694661 |
|---|---|---|
| bench 10 / 12 / 13 | 492487 / 1249355 / 1859320 | 414082 / 1234161 / 2003125 |
| tests | 24 | 51, plus CRN2 trainer parity |
| local binary sha256 (target-cpu=native) | acfb6a2d04cc... | 17699f75e0b4... |

Net sha256 1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d, book f1d9e14283d12cb3...
Host: 4-vCPU Intel Xeon 2.60GHz VM with AVX-512, rustc 1.101.0, no PGO.

* **Eval parity:** `eval` on all 595 book positions: 0 differences from 161881e.
* **Move generation:** differential perft 2 against python-chess on 570 random-playout positions (biased to
  promotions, en passant, castling): 0 mismatches.
* **Speed:** 16 interleaved `taskset -c 1` pairs of `bench 12`: **+0.3% [-1.9, +2.8]**, i.e. no net change.
* **Not re-run:** SF19 ladder and SF19 MAX. Last figures are for d1ed68f / earlier (EXP-BASELINE-d1ed68f in #99):
  69.2% vs UCI_Elo 3000 (200 games), so the 80% target remains **not met**.

## Where the NPS went (AB's open question)
12 interleaved pairs each, median bench 12 NPS against 161881e:

| commit | change | NPS | nodes |
|---|---|---|---|
| c854fdc | fused accumulator | +0.6% | 1249355 |
| 15923fe | + en passant identity | -2.6% | 1378019 |
| 99a3651 | + repetition | -0.9% | 1338632 |
| 0dfbacb | + SEE pawn fix | **-4.9%** | 1283934 |
| b75e064 | + TT fix | -4.9% | 1234161 |
| d1ed68f | + infra, records | -7.2% | 1234161 |
| f6f2e79 | + SMP, #93-#96 | -5.7% | 1234161 |

The step with a clear change is the SEE fix. These merges change the tree, so NPS mixes node type with code
cost; callgrind shows no rise in instructions per node (EXP-QZ1). Treat the attribution as an association.
The fused pass measured +4.2% for AB and only +0.6% here: this VM does not resolve a few percent reliably.
