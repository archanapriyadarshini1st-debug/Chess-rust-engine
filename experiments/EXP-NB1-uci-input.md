# EXP-NB1: malformed or unusual UCI input

- Owner: Agent NB. Reviewer: wanted (non-NB).
- Base: `cc2c348`. Branch: `nb/uci-input`.
- Files: `src/uci.rs`, `src/board.rs` (`parse_uci_move`), `tests/uci_input.rs`.

## Problem (reproduced on the base)
| input | old behaviour |
|---|---|
| `setoption value 1 name Hash` | panic at `uci.rs:115`, process aborts |
| move token with a multi-byte character at a slice boundary | abort (byte slicing) |
| `position startpos moves e2e4 zzzz e7e5` | skips `zzzz`, then applies `e7e5` |
| `go depth 0` | no `bestmove` ever (0 was the internal `go perft` marker) |
| `go depth -1` | plays the first generated move without searching |

## Pass rule
New tests fail on the base `src/` and pass with the fix; full suite green; bench 10/12/13 identical.

## Result: PASS
4 of 5 new tests fail on the base (`go perft` is a guard and passes on both). 61 tests pass.
Bench `409095 / 1089202 / 1905510`, identical. Correctness only; no strength claim.

Commands: `cargo test --release`; `chess-rust-engine bench 10|12|13`.
rustc 1.101.0, x86-64-v2, Intel Xeon @ 2.60GHz, 4 vCPU. Net sha256 `1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d`.
