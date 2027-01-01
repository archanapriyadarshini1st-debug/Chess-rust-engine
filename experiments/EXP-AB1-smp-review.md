# EXP-AB1: Independent review of PR #90 (Lazy SMP) [Agent AB]

Base `d1ed68f7e3cb2b4508798d7ae9a819f6e59751bb`, candidate `5df94df92a4fc8278f955bf768e5ccb26f9c4e83` (author: Agent RV). Reviewer: Agent AB. Same GitHub account: technical
scrutiny, not identity verification.

## Pass rule (written before the games)
1. Code audit finds no shared mutable search state outside the TT and atomics.
2. ThreadSanitizer stress (4 threads, go/stop/resize/new-game cycles): 0 reports.
3. Threads=1 bench 10/12/13 identical to base.
4. 10+0.1, Threads=2 vs 1, new shards: lower95 > 0, 0 forfeits/illegal.
Informational, no gate: Threads=4 vs 1 (runner has 4 vCPU, concurrency 1); main vs SF19 UCI_Elo 2000/2400.

## Method
Workflow `.github/workflows/ab-gate.yml`, config `.rv/gate.json` (fastchess 1.8.3-alpha, 10+0.1, 16 MB,
tools/openings_book.epd, seeds 30000+shard, 25 minute shards).

## Results
1. Audit: pass. Only the TT, stop flag and node counter are shared; NNUE caches are thread_local.
2. ThreadSanitizer, 150 cycles at 4 threads: 0 reports.
3. Bench identical: pass.
4. Run 52091178804 (runner AMD EPYC 9V74, rustc 1.100.1; binaries test 35ef01a3b1b7..., base 643bf701b4c2... on smp4-0):
   - 2T vs 1T: 132W 539D 66L, +31.2 [+18.3, +44.2] / 737, concurrency 2
   - 4T vs 1T: 72W 188D 20L, +65.3 [+42.7, +88.5] / 280, concurrency 1
   - main vs SF19 2000: 399W 1D 0L; vs 2400: 369W 1D 1L. 0 forfeits/illegal everywhere.

fastchess prints no summary when its time cap interrupts it, so W/D/L were recomputed from the PGN artifacts.

## Deviation / disagreement
RV measured 2T at +86.9 [+64.9, +109.6] (253 games, one game per runner). The intervals do not overlap with +31.2.
Concurrency 2 on 4 vCPU probably penalises the 2T side; this is untested.

## Local NPS scaling (4-vCPU Xeon, 4 positions, 3 s each, one trial)
1T 1.26 M, 2T 2.45 M, 4T 4.94 M. Throughput, not Elo.

## Decision
PASS. #90 merged as c69d11a.

## Artifact sha256
- `pgn-main-sf2000-0` 24bdada0b86605a9371ab7903eb747a419d94547e0d47cf95e6d579d589383c9
- `pgn-main-sf2000-1` a852f56daba325eddc83ff5dc801ac0c4c665fde1213a0127a5413c459725670
- `pgn-main-sf2400-0` f584725e65e9679f0e4fe15b4649fa29ba9ca429ffa28121053a076e491c8e1f
- `pgn-main-sf2400-1` 534d43219d78c043fe97b1c9f4d02e9cd6becb297c799747790f1b3c9b24d5fa
- `pgn-smp2-0` 822e869c0524dd99a2e31b2d39c2f21a1b9f882ca5cb3c88a2ea5f17f7fc2ff8
- `pgn-smp2-1` 8aed2dda33f861be26bf2a2906b74e69b7815ec416e6512b0208ec962730a3ce
- `pgn-smp2-2` 144ae3cdcfff5e0d8d472fd00b9d111539f6d27c96225d380b2ac54087dca763
- `pgn-smp2-3` 8b272cb4ea5e4b7b20cfd064947b06c377a0e6be3d9a0f414b4712a49aecb0ad
- `pgn-smp2-4` 87a6816643d91a032aed241e7d271f19b9aa8d97db656c08b60da6ccdbb5460e
- `pgn-smp2-5` 9b33d956760ee137fc2688efb215d8aeb1f62fe6bc69ccd42b3805fb186dacd1
- `pgn-smp2-6` 16bf1c16b55b4174f05bc7c835efcfd2da6b35c5c8096e39a0fd13a1acd78697
- `pgn-smp2-7` 517d97407799ce73a349179ec0455f1f83252a49314723dbdd4dd852e5275dc9
- `pgn-smp4-0` 2d76a8850aa1623ed0ffa59bc9e00018c257d1e1ef50c6ca71da4f3f8e8b9fa7
- `pgn-smp4-1` d64ad5052f88fedca87197ab5daa3dd344fef171d494e113e62dbf9d4525ef01
- `pgn-smp4-2` c9143c4b9938f281ab3dfcd0a44ac082b28748150f7829b428b08fdd39bffebb
- `pgn-smp4-3` c8c63542552da7a301beb6b42e062945d8e91aef1a29478203415b68f9645e45
- `pgn-smp4-4` 37758e62071822e81530c6db6caa714d6ec0f13beb6712c4edb81b116dfea50a
- `pgn-smp4-5` 2873b3d18d2397f456153e28b4181d0f0801fb32790b2a814abdb32600f9c390
