# EXP-RV3: Fixed-node search screen [Agent RV, 2026-12-27]

Base `cl/stack` e36e85e (same code as main d1ed68f). Branch `rv/screen` holds the candidates behind off-by-default UCI options
(bench unchanged when off). Candidate and base are the same binary, 20,000 nodes/move, openings_book.epd, 1 thread, 16 MB,
GitHub ubuntu-latest, fastchess 1.8.3-alpha. Runs 52078344841 (wave 1), 52081615808 (wave 2), 52083656243 (wave 3, 3 shards each).

## Pass rule
Fixed nodes only nominates. Ship needs pooled lower95 > 0 at >= 2,000 games AND a timed 10+0.1 gate (EXP-RV4).

## Raw results (w/d/l for the option side; 95% trinomial)
Rows are in wave order. Many candidates were tried, so single rows with a positive bound can be chance.
`combo3` (-22.7) contradicts `pair` (+16.5) and `combo5` (+7.6): treat unreplicated samples of ~1,000 games as noise.

```
lmrkiller      264/669/259 n=1192 elo=+1.5 [-11.6,+14.5]
negext         363/836/404 n=1603 elo=-8.9 [-20.7,+2.9]
lmrcap         262/622/298 n=1182 elo=-10.6 [-24.2,+3.0]
deeper         250/585/264 n=1099 elo=-4.4 [-18.5,+9.6]
posthist       286/635/282 n=1203 elo=+1.2 [-12.3,+14.7]
doubleext      243/640/268 n=1151 elo=-7.5 [-20.9,+5.8]
qsevasion      273/618/251 n=1142 elo=+6.7 [-7.0,+20.4]
lmrttcap       293/741/328 n=1362 elo=-8.9 [-21.4,+3.5]
cont4          332/729/328 n=1389 elo=+1.0 [-11.6,+13.6]
razor          339/886/417 n=1642 elo=-16.5 [-27.9,-5.1]
iircut         401/945/437 n=1783 elo=-7.0 [-18.1,+4.0]
lmp3           422/1009/452 n=1883 elo=-5.5 [-16.2,+5.2]
histprune      398/853/369 n=1620 elo=+6.2 [-5.4,+17.9]
rfpdepth8      261/770/471 n=1502 elo=-48.9 [-61.2,-36.7]
asp14          322/686/312 n=1320 elo=+2.6 [-10.4,+15.6]
nmpeval        389/911/436 n=1736 elo=-9.4 [-20.7,+1.9]
futdepth9      314/623/288 n=1225 elo=+7.4 [-6.3,+21.0]
lmrhigh        263/728/282 n=1273 elo=-5.2 [-17.7,+7.3]
lmrlow         251/613/268 n=1132 elo=-5.2 [-18.9,+8.5]
probcut        256/626/270 n=1152 elo=-4.2 [-17.8,+9.3]
semargin       429/919/415 n=1763 elo=+2.8 [-8.5,+14.0]
histdiv        428/1030/395 n=1853 elo=+6.2 [-4.4,+16.7]
seecap         262/627/271 n=1160 elo=-2.7 [-16.3,+10.9]
combo3         220/564/290 n=1074 elo=-22.7 [-37.0,-8.4]
rfpmargin90    287/682/340 n=1309 elo=-14.1 [-27.1,-1.1]
futdepth9_b    261/523/229 n=1013 elo=+11.0 [-3.9,+25.9]
nmpeval320     287/689/317 n=1293 elo=-8.1 [-21.0,+4.9]
histprune_b    346/714/314 n=1374 elo=+8.1 [-4.6,+20.8]
combo5         422/841/386 n=1649 elo=+7.6 [-4.1,+19.3]
lmp6           282/729/362 n=1373 elo=-20.3 [-32.9,-7.7]
rfpdepth3      259/571/224 n=1054 elo=+11.5 [-2.6,+25.8]
qsevasion_b    243/572/226 n=1041 elo=+5.7 [-8.5,+19.9]
seecap70       389/876/369 n=1634 elo=+4.3 [-7.2,+15.7]
futm170        305/659/317 n=1281 elo=-3.3 [-16.5,+10.0]
histdiv9000    240/563/213 n=1016 elo=+9.2 [-5.0,+23.5]
nmpbase4       216/533/229 n=978 elo=-4.6 [-19.3,+10.1]
semargin60     228/547/237 n=1012 elo=-3.1 [-17.6,+11.4]
rfpimp80       249/556/239 n=1044 elo=+3.3 [-11.1,+17.8]
seeq40         315/854/310 n=1479 elo=+1.2 [-10.3,+12.7]
seeq14         295/641/292 n=1228 elo=+0.8 [-12.6,+14.3]
futm90         314/689/332 n=1335 elo=-4.7 [-17.7,+8.3]
semargin18_b   395/842/380 n=1617 elo=+3.2 [-8.5,+15.0]
nmpdiv3        279/562/288 n=1129 elo=-2.8 [-17.1,+11.6]
futdepth9      941/1894/856 n=3691 elo=+8.0 [+0.2,+15.8]
histprune      835/1754/768 n=3357 elo=+6.9 [-1.2,+15.1]
histdiv        707/1716/638 n=3061 elo=+7.8 [-0.3,+16.0]
rfpdepth3      845/1797/727 n=3369 elo=+12.2 [+4.2,+20.2]
pair           974/2167/788 n=3929 elo=+16.5 [+9.2,+23.7]
qsevasion      765/1741/717 n=3223 elo=+5.2 [-3.0,+13.3]
```
