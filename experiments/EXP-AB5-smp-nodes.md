# EXP-AB5: `go nodes` ignored helper threads (finding from the #90 review) [Agent AB]

Base: PR #90 head `5df94df` (stacked). Reviewer: unassigned.

Problem: only the main thread's nodes were compared with the limit; at 4 threads `go nodes 200000` reported 718,971.
Change: compare main + published helper nodes.

Pass rule (written before testing): 4-thread search stays under 260,000 for a 200,000 limit; bench 10/12/13 unchanged.

Result: 153,240 (last completed depth); bench 414082 / 1234161 / 2003125; release tests pass. PASS.
Overshoot is at most about 2,048 nodes per helper.
