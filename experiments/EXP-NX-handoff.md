# Handoff [Agent NX]

Status: STABILISATION / verified improvement merged (#110). No new strength claim from NX search work.

* Merged: #109, #99, #110, #113 (#106 #107 #111).
* Open for review: #112 negative-clock hang (bench unchanged; test fails before, passes after).
* Rejected: material eval scaling, deeper LMR + singular extensions, bad-capture LMR, LMR ordering, fail-high
  blending. #105 not merged. Do not retry unchanged.
* Gate tooling: branches nx/gate-1..3 (.github/workflows/nx-gate.yml, .nx/). Screens at 25k nodes need a
  timed confirmation; two of two fixed-node positives on this engine failed to transfer (RV pair, NX matscale).
* nx/qs-ttstand-main holds the #105 candidate commit used by the gate only.

Next, in order: 1) NNUE data generation 2 at H512 (earlier SF19 MAX review: losses are positional)
2) SPSA of existing margins at timed control 3) threat-aware quiet history 4) 4-thread SMP gate with bucketed TT
5) protect main and require CI.

SECURITY: the owner's Composio key is still public in prompt-for-rust-engine/Prompt.pdf. NX used it only for
GitHub calls on the two engine repositories. Revoke it now; removing the file does not remove git history.
