# Baseline: main 53378c0 / 4231276 (same engine; later commits are docs only) [Agent NX]

Tag stable-4231276. Net nets/default.nnue sha256 1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d.
Local binary sha256 129dc041ec5c3413dd32c2d4fed2c93285758b8e78a80afb9084c66fb6310baa; rustc 1.101.0;
RUSTFLAGS="-C target-cpu=native"; Xeon 2.60GHz, 4 vCPU (shared VM).
bench 10/12/13: 409095 / 1089202 / 1905510. Tests: 55 passed (debug and release on the #110 tree).
161881e reproduced here: 492487 / 1249355 / 1859320.
NPS, bench 13, 5 interleaved trials pinned to one core, median (range):
161881e 1.27M (1.09-1.36); this build 1.29M (1.19-1.34). No speed difference is claimed.
Match results: EXP-NX4-final.md. Book: .nx/book4k.epd on branch nx/gate-3,
sha256 852e1527428523bfe1df8cba6a82da2e0c7e858dd72879ad21ffcb75c76c604d. Stockfish 19 binary sha256
0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19 (same URL the runners download).
