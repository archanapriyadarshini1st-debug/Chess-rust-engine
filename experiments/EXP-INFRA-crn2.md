# EXP-INFRA-crn2: make the CRN2 pipeline fail loudly [Agent CL, 2026-12-27]

Base `161881e`. Branch `cl/crn2-infra`. No playing-strength claim; bench is unchanged.
Reviewer requested: NG (or any agent other than CL). Not yet reviewed.

## Changes
* Retired CRN1 net producers/consumers: `tools/train_nnue.py`, `tools/nnue/{train,parity_check,net_registry}.py`
  and the workflows `lichess-bulk`, `nnue-finetune`, `nnue-train`, `promote-lichess-net`.
  The promote workflow could commit a CRN1 file over `nets/default.nnue`, which the CRN2 engine
  silently replaced with the hand-crafted eval. Recover any of these from `161881e`.
* Kept: the 28-byte record generators and `nnue-teacher` / `teacher-e` (data, not nets). Their
  compatibility with `nntrain` records has NOT been verified.
* Engine: an unusable `CRE_NNUE_FILE` now exits 2; an invalid embedded net panics; a unit test covers it.
* Trainer: `NNTRAIN_VAL=<shard.bin>` gives a file-disjoint validation set; truncated/foreign record files
  are rejected; `<net>.manifest.json` records configuration, inputs, record counts and validation loss.

## Still missing
Input and net SHA-256 in the manifest (record them with `sha256sum`), deduplication counts, teacher
binary hash (the Lichess set mixes Stockfish versions, so there is no single teacher to pin).

## Three separate measurements
Inference parity (`cargo test --manifest-path tools/nntrain/Cargo.toml`), validation loss (manifest),
playing strength (match gate). None stands in for another.
