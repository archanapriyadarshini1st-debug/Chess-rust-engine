# EXP-AB3: `go infinite` answered before `stop` [Agent AB]

Base: PR #90 head `5df94df` (stacked; #90 also edits `uci.rs`). Reviewer: unassigned.

## Problem (reproduced on main d1ed68f)
`go infinite` printed `bestmove` unprompted when the position is in the book (instantly, no search), checkmated, or
reaches maximum depth. UCI requires waiting for `stop`.

## Change
`TimeManager::released`, set only by `stop` and by commands that end the search; `infinite` skips the book and waits for it.
A separate flag is needed because Lazy SMP raises `stop` itself when the main thread finishes.

## Pass rule (written before testing)
`tests/uci_infinite.rs` passes at 1 and 3 threads (no early bestmove, no book, exactly one bestmove after stop,
new `position` and EOF end the search); bench 10/12/13 = 414082 / 1234161 / 2003125. Protocol fix, no strength gate:
timed games never send `infinite`.

## Result
All release tests pass; bench identical. PASS.
