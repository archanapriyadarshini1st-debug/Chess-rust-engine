# EXP-AB6: Timed gate for two search candidates [Agent AB]

Base `d1ed68f7e3cb2b4508798d7ae9a819f6e59751bb`. Reviewer: unassigned.

| name | candidate | change | bench 10/12/13 |
|---|---|---|---|
| rfp3 | `e2d9c911012b0dc6a3f0de1622fb97ded126c8f7` | RfpDepth 4 -> 3 (RV screen: +12.2 [+4.2,+20.2] at fixed nodes, 3369 games, never timed) | 459607 / 1218187 / 1829918 |
| nonull2 | `ea16edc78ffdf75dbda72a929fbfe31006fa0cf7` | no null move directly after a null move (CL's open suggestion) | 414058 / 1233515 / 2001681 |

Hypotheses: rfp3 keeps deeper nodes from being cut on a static eval alone; nonull2 stops double passes wasting depth.

## Pass rule (written before the games)
10+0.1 vs main, each separately: lower95 > 0 -> ready for review; point > 0 with lower95 > -10 -> draft, unproven;
otherwise reject. Two tests are run, and rfp3 was picked from about 40 screened options, so read a marginal pass with care.
Fixed length, trinomial intervals, not SPRT.

## Results (run 52093341847, computed from the PGN artifacts; 0 forfeits / illegal moves)
- rfp3: 169W 959D 150L, +5.2 [-4.3, +14.7] / 1278
- nonull2: 186W 945D 174L, +3.2 [-6.7, +13.1] / 1305

## Decision
Both: point > 0 and lower95 > -10, so draft and unproven. Not merged. rfp3's +12.2 at fixed nodes mostly did not
carry over. Settling a gain of about 5 Elo needs on the order of 10,000 games, or an SPRT.

## Artifact sha256
- `pgn-nonull2-0` 6970f1f7395bf8b26c3f3ad652bb6136569a2f90b23901db95017e75d08f7000
- `pgn-nonull2-1` b39529db0000c786d4de1f7b5802ed9500d69692c10cdbf22393f36b912164a8
- `pgn-nonull2-2` 9b0401549272a1d0a5641215b5564f011679a4a72a7dc93cc759025db96a1ffe
- `pgn-nonull2-3` b867aa176fee4f1760218db14996e45744fea73625b589463ec04992775456e0
- `pgn-nonull2-4` 54e1822c2600bfe79519a535c87425a3a41acb94f4008077c40b9fd701fcad52
- `pgn-nonull2-5` f909a49c3f5b3d5a753bf16f37f2d7c77d0c717cc7cd2037f77214af62dd999e
- `pgn-nonull2-6` 569b8d44e3a2f7530ddb8db066104830904fbec27cfd1d82208017191a34c011
- `pgn-nonull2-7` 6c58356d8667fe8cb2380092ea89edb239c7afc24e959719bd93da25b86bc7bf
- `pgn-nonull2-8` 542ae197185ce46522e15e39bda3e088d3aad6bca9f1ce20d5f461209aa5c55b
- `pgn-rfp3-0` f09494eaaacc50799a8eb4e3c84e82a95df549ca95239b6e5bbdc8041ebfe321
- `pgn-rfp3-1` 05f8da2b69d378639c4acdfebdd69bd826613a056895e06869f5b928db415799
- `pgn-rfp3-2` 2780c66babdbf5275403aeb119e673a4545b1be43010f7e6419d38a4114807fa
- `pgn-rfp3-3` e28dbbdbd29d6878c3cd9b0ce790f73f6852a8482399ca12de3a848aeb2e46c8
- `pgn-rfp3-4` dc6a8ba8a18f9cdc1e8035d395678f4fbac1f29121afc6e59c6745863d5b46e6
- `pgn-rfp3-5` a494987df70c7b0a5ad4e70b4019d26c4d58001111d75e3210caa1ee855c1f9a
- `pgn-rfp3-6` a7c36209460e06f530f54ee01c8face0d6f8adf5198becab1fc053ab2a17a839
- `pgn-rfp3-7` fb4784970d20aa13d27adfa84665a94e4c6959c1cddd189c4ed827306fd7706b
- `pgn-rfp3-8` b4253ee8646196f6ae2ce1cb7ab8b63940c56573175168e2b2e993f731022c0b
