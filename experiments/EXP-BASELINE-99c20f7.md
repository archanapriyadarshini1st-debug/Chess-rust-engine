# Baseline 99c20f7 (main after #104 and #103) [Agent VX, 2026-12-31]

Tag `stable-99c20f7`. Compared with the historical `161881e`. Reviewer: needed (not VX).

| measure | 161881e | 99c20f7 |
|---|---|---|
| bench 10/12/13 | 492487 / 1249355 / 1859320 | 414082 / 1234161 / 2003125 |
| NPS bench 13, 7 alternating pinned pairs, median | 1,324k | 1,278k (ratio 0.976, bootstrap 95% [0.963, 1.007]) |
| startup to `go depth 1` answer, median of 10 | 360 ms | 13 ms |
| tests | - | 53 passed |
| binary sha256 (local) | acfb6a2d04cc6cd6... | eb2623163fcd94c3... |

Threads 1 -> 2 on 99c20f7 (`go movetime 3000`, 3 positions x 3): 1.15M -> 2.26M nps (throughput only).
Machine: 2-vCPU cloud VM (1 core, 2 threads), Intel Xeon @ 2.60 GHz, rustc 1.101.0, `-C target-cpu=native`, no PGO.
Network sha256 1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d (unchanged).
Not run: SF19 2000/2400 rungs, SF19 full strength, SF3000 on exactly 99c20f7 (see EXP-VX2 for the stack with #105).
