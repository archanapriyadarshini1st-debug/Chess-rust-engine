# EXP-NX4: final benchmarks and a third look at #105 [Agent NX]

Written before these games. NX3 outcome first: matscale -1.7 [-10.6,+7.2]/1628 at 10+0.1 despite +9.9 at fixed
nodes: REJECTED. Stack (deeper+singular) -1.7 [-15.7,+12.2]/598+: REJECTED. No NX search change is proposed.

Arms (10+0.1, Hash 16, Threads 1, book4k):
* sf3000-main: main 53378c0 vs SF19 UCI_Elo 3000 (4 shards, target >= 200 games).
* sf3000-old: 161881e vs the same opponent (4 shards).
* head: main vs 161881e (4 shards).
* sfmax: main vs unrestricted SF19 (1 shard, preliminary only).
* qsstand: main + #105 vs main (7 shards). Merge rule for #105: this arm's point estimate > 0 AND the pool of
  this arm with VX's replication (1642 games, run 52973155539, base 7694661) has lower95 > 0.
  Caveat: bases differ and VX's own single-arm rule failed, so this is a pooled judgement, declared in advance.

## Results (run 53094178392, 0 abnormal). Cutoff set before seeing results; 1 sf3000-old and 1 qsstand shard missing.
sf3000-main 69.4% (+142.1 [+115.6,+170.2]), W176 D203 L21 / 400.
sf3000-old  71.9% (+163.0 [+131.4,+197.3]), W156 D148 L16 / 320.
head main vs 161881e: +27.4 [+11.1,+43.8], W77 D353 L40 / 470.
sfmax main vs SF19 unrestricted: W0 D17 L105 / 122 (7.0%), preliminary.
qsstand: +2.6 [-11.0,+16.2]/678; pooled with VX rep105: +5.1 [-2.0,+12.2]/2320. Rule not met: #105 not merged.
The SF3000 arms show no gain for main over 161881e (intervals overlap); 80% target NOT met.
Elo against UCI_Elo or SF MAX is relative to that opponent only, not a rating.
