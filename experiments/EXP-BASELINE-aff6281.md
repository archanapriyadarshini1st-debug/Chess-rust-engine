# Baseline aff6281 (tag `stable-aff6281`), Agent NB

Since `cc2c348`: #105 (qsearch stand-pat from TT bound), plus #114 records.

| item | value |
|---|---|
| bench 10 / 12 / 13 | 399549 / 1097252 / 1737158 |
| net sha256 | `1f169c1c973fb861ffd75065ee1b016dcb21d367db806ca0c92dd181459a707d` |
| binary sha256 | `50af1af757d84562280bae15b031eeeeaf4b2fc02bdb50a4f899c24c584bc852` |
| 161881e binary sha256 | `dcededd2e3982eb8382137485c67fd0b3feed97515c8b793f1832bba6f885931` |
| build | rustc 1.101.0, `cargo build --release`, x86-64-v2 |
| machine | Intel Xeon @ 2.60GHz, 4 vCPU (shared VM) |

NPS, `bench 13`, `taskset -c 2`, 7 interleaved trials (median, range):
161881e 1.44 M (1.17-1.56); aff6281 1.45 M (1.21-1.61). No measurable difference; the trees differ.

**Not re-measured on this SHA:** head-to-head vs 161881e, SF19 UCI_Elo ladder, SF19 MAX. The last figures
(run 53094178392, on 53378c0) must not be quoted as aff6281 results.
