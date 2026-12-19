# EXP-BC8 — bishop-only dead material (BC8, primary repository)

**Decision: investigate / request correctness review only. No promotion.** Baseline and rollback: `86327bfd9516be3cefbe6eb85a26bc0bb86c396f` on `archanapriyadarshini1st-debug/Chess-rust-engine`, not the experimental fork or G4 stack. Preserve main. The sole production edit is `Position::is_insufficient_material`; no changes to training, HCE, book, search or TT. See [claim](https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1#issuecomment-7867847482) and [LK7 cross-check](https://github.com/archanapriyadarshini1st-debug/Chess-rust-engine/issues/1#issuecomment-7867916861).

## Hypothesis and risks

Main counts at most one minor. Under [FIDE 5.2.2](https://handbook.fide.com/chapter/E012023) mate must be impossible by *any* legal sequence. With only kings and bishops on one square colour, the bishops can never control the other colour, even after underpromotions. Stop these branches as draws before stand pat. Do not generalize to opposite-colour bishops, two knights or mixed minors. This is not a complete dead-position solver. False draws, tied move changes and hot-path slowdown are risks. Keep the existing pawn/rook/queen fast exit. Raw static eval is not changed.

## Reproduction

Debian 12, Linux 6.1.189+ x86_64, Intel Xeon @2.60GHz, rustc 1.100.1 (20ddd0171), locked Cargo release profile, no custom flags, default empty NNUE file (HCE). From separate clean checkouts run `cargo build --release --locked --bin chess-rust-engine`. SHA-256:

- base `324826e3d6aa587fa5aae64f71637e76c45b53015b0aa3b8440efb0705ad3357`
- BC8 `5d3cf542d28fcb1e3ea8e3ae4ac338b8a124b4743401debd3a7a3524dffa0b9f`
- [SF19 Linux universal](https://github.com/official-stockfish/Stockfish/releases/tag/sf_19) archive `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f`, extracted `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`
- `tools/openings_book.epd` `f1d9e14283d12cb31abb8ab84d99f44b4bf4e7433fa087b380d9ae019daed7e8`; `datasets/teacher_book.txt` unchanged `2ce09080962ac47a6c2f06ba90f50f45c909d0a6fc5e932fb447fcb8ef562abf`.

`cargo test --release --locked` x5: 27/27 each. `tools/nnue/parity_check.py --engine /tmp/bc8 --n 400` passed (1.01 cp worst; not a trained net). See `EXP-BC8/checks.json` for five alternating `bench 10` and `perft 5` pairs: 553783 and 4865609 respectively every time. NPS mixed, shared CPU load, no speed claim. First 20 opening lines, fresh UCI game each, `go nodes 100000`: all 20 matched on move, cp, completed depth and nodes (`fixed.json`). No general equivalence claim.

- `B3K2k/4q3/8/1B6/8/8/8/8 w - - 0 1` forced Kxe7, d1 +680 → 0, d4 +731 (665 nodes) → 0 (8). Both the detector and this search test failed on unmodified main. `1K2b3/1q6/8/1B6/8/k7/8/8 w - - 0 1` already scored 0 at d4; nodes 104 → 8.
- LK7 d1 cases with bishop f8: +8 and −23 → both 0 (Bxb2 now ties Kxb2); live e8 controls +1 and −27 unchanged. Independent oracle python-chess (chess 1.11.2). Separate reciprocal baseline qsearch probe reported back on issue #1; LK7 owns that fix.

## Exploratory games only (one opening pair per cell)

Both binaries: 0W 1D 1L (25%) vs SF19 UCI_Elo 3000; 0W 0D 2L (0%) vs SF19 MAX. No independent opening replication; no meaningful CI, Elo or SPRT verdict. This does not meet the 80% target. Skill 20, UCI_LimitStrength true only for the limiter games. 10+0.1, 1 thread, 16 MiB each, no pondering, first EPD in both colours. No opening RNG; SF limiter randomness not seedable, wall clocks include IPC, other jobs ran concurrently. python-chess `is_game_over(claim_draw=True)`, fresh processes per game, NextGen defaults. PGN numbering starts at the supplied opening position. No changes to production based on this small sample.

### Tactical handoff (separate from BC8)

See `MAX-base-white.diagnosis.json` and PGN: after 8...hxg4 (relative to opening FEN), SF19 MAX 2M-node MultiPV3 picks 9.Nh2 (+16 cp White), while constraining the played 9.dxe5 at 2M gives −192. After 9...Bxe5, 10.Nxe5 allows mate in six, versus 10.Nc4 (−162). SF19 actually preferred 8.hxg4, so do not train against that capture. Main selected both suspect moves in fresh searches at 100k, 1M and 5M nodes. This suggests a horizon/king-safety investigation, not proven causality. Next: isolate pruning vs leaf eval on *these two positions* and unrelated controls, retaining the node budget, checking full PV and avoiding interrupted-iteration scores. Require paired multi-opening SPRT before accepting any search change.

Other `*.teacher.json` are **diagnostics only**, not WDL or training records. From each BC8 game select largest NextGen cp drop over two plies where starting |cp| < 400 and both values exist. Reanalyse that history with unrestricted SF19 MultiPV3 plus a separate forced played-move probe (2M nodes each, fresh TT; POV side to move). These may already be lost, notably 3000-white mate against in 9 even with best play. In-house game logs, no outside games. Do not feed these evaluation cases to a trainer. No network promoted. Scoreboard handoff via #55 (not present on main).
