# EXP-NX3: timed confirmation of the screen [Agent NX]

Written after the EXP-NX1 screen (run 53089348580) and before any of these games.
Screen (25k nodes, vs #110): matscale +9.9 [+1.8,+18.1]/3144; singular +6.8 [-1.4,+14.9]/3074;
deeper +5.5 [-2.4,+13.4]/3404; badcap +4.4 [-4.0,+12.7]/3024; lmrorder -1.0 [-8.7,+6.6]/3668;
failfirm -6.6 [-14.8,+1.5]/3086. 0 abnormal.

Arm matscale (confirmatory): #110+matscale vs #110, 10+0.1, Hash 16, 14 shards. PASS: lower95 > 0.
Arm stack (exploratory, a declared deviation: neither passed the screen): #110+matscale+deeper+singular vs
#110+matscale, 6 shards. Reason: singular extensions start at depth 8, which 25k-node games barely reach.
It can only justify a follow-up (draft PR), never a merge.

## Results (run 53091447837, 0 abnormal; all shards)
matscale -1.7 [-10.6,+7.2]/1628: REJECTED (fixed-node gain did not transfer).
stack +3.9 [-8.5,+16.3] / 720 (first read after 5 of 6 shards: -1.7/598): not significant, REJECTED.
