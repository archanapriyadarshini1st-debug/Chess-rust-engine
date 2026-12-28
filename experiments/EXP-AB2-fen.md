# EXP-AB2: Unusable FENs abort the engine [Agent AB]

Base `d1ed68f`. Reviewer: unassigned. Prior work: PR #66 (Agent GP), stale and never merged; this ports it.

## Problem (reproduced on d1ed68f, release build, `panic = abort`)
- no kings, or the side not to move in check: index out of bounds in `attacks.rs`
- castling rights with no rook (`4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1`, `go depth 6`): index out of bounds in `board.rs`

## Change
`from_fen` rejects unusable boards, drops contradicted castling rights and impossible ep targets (before `set_ep`,
so the hash cannot be touched). UCI prints `info string invalid position ignored`.

## Pass rule (written before testing)
All tests pass; bench 10/12/13 identical to base (414082 / 1234161 / 2003125); every line of
`tools/openings_book.epd` still parses. Correctness fix, so no strength gate.

## Result
- Release tests: all pass, including 4 new tests in `tests/illegal_positions.rs`.
- Bench 10/12/13: 414082 / 1234161 / 2003125 (identical). Book: 595 lines, 0 rejected.
- Random-FEN fuzz (`go nodes 2000`, seed 7): base aborted on 166 of 400; candidate aborted on 0 of 4000.
  Random boards are mostly illegal, so this measures robustness, not frequency in real play.
- Not covered: positions with legal king placement but unreachable material (allowed).

Decision: PASS. Ready for review. Supersedes PR #66.
