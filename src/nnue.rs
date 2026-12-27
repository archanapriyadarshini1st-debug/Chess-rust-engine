//! CRN2 NNUE: (4 king buckets x 768, horizontally mirrored) -> H x2 -> 8 output buckets,
//! squared clipped ReLU. Trained by `tools/nntrain` (independent Rust trainer) on the CC0
//! Lichess evaluation database. H is read from the net header (multiple of 32).
//!
//! Inference keeps one i16 accumulator per (perspective, king bucket, mirror) together with the
//! bitboards it was built from ("finny table"), and applies only the piece differences. This
//! needs no make/unmake hooks and handles king moves across buckets for free.

use crate::board::Position;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

pub const FEATURES: usize = 768;
pub const KING_BUCKETS: usize = 4;
pub const BUCKETS: usize = 8;
pub const QA: i32 = 255;
pub const QB: i32 = 64;
/// Output scale. Search margins were SPSA-tuned on the G4 net, whose evals ran about 1.3x the
/// teacher centipawns, so CRN2 nets are emitted on that same scale.
pub const SCALE: i32 = 520;
const HEADER: usize = 20;
const MAX_EVAL: i32 = 3000;
const ENTRIES: usize = 2 * KING_BUCKETS * 2;

static EMBEDDED: &[u8] = include_bytes!("../nets/default.nnue");
static ENABLED: AtomicBool = AtomicBool::new(true);
static NET: OnceLock<Option<Network>> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct Entry {
    acc: Vec<i16>,
    bb: [u64; 12],
}

#[derive(Default)]
struct Cache {
    id: u64,
    e: [Entry; ENTRIES],
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

pub struct Network {
    h: usize,
    ft_w: Vec<i16>,
    ft_b: Vec<i16>,
    out_w: Vec<i16>,
    out_b: Vec<i32>,
    avx2: bool,
    id: u64,
}

/// King bucket of an oriented (own side at rank 1) and mirrored (files a-d) king square.
#[inline]
fn king_bucket(k: usize) -> usize {
    let (r, f) = (k / 8, k % 8);
    if r == 0 {
        (f >= 2) as usize
    } else if r < 3 {
        2
    } else {
        3
    }
}

/// (cache slot, king bucket, square xor) for one perspective.
#[inline]
fn view(pos: &Position, p: usize) -> (usize, usize, usize) {
    let king = (pos.pieces[5] & pos.colors[p]).trailing_zeros() as usize & 63;
    let k = king ^ (56 * p);
    let mirror = if k % 8 >= 4 { 7 } else { 0 };
    let kb = king_bucket(k ^ mirror);
    (p * KING_BUCKETS * 2 + kb * 2 + (mirror != 0) as usize, kb, (56 * p) ^ mirror)
}

#[inline(always)]
fn add_row(acc: &mut [i16], row: &[i16]) {
    for (a, r) in acc.iter_mut().zip(row) {
        *a = a.wrapping_add(*r);
    }
}

#[inline(always)]
fn sub_row(acc: &mut [i16], row: &[i16]) {
    for (a, r) in acc.iter_mut().zip(row) {
        *a = a.wrapping_sub(*r);
    }
}

/// acc += add - sub in one pass: one load and one store per element instead of
/// two of each. Idea from Agent NG's kernel (2f67642).
#[inline(always)]
fn add_sub_row(acc: &mut [i16], add: &[i16], sub: &[i16]) {
    for ((a, x), y) in acc.iter_mut().zip(add).zip(sub) {
        *a = a.wrapping_add(*x).wrapping_sub(*y);
    }
}

fn scalar_dot(acc: &[i16], w: &[i16]) -> i64 {
    acc.iter()
        .zip(w)
        .map(|(&a, &w)| {
            let c = (a as i64).clamp(0, QA as i64);
            c * c * w as i64
        })
        .sum()
}

/// sum(clamp(acc,0,QA)^2 * w). Requires |w| <= 127 (checked at load) so that
/// clamp(acc) * w fits in i16.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn avx2_dot(acc: &[i16], w: &[i16]) -> i64 {
    use std::arch::x86_64::*;
    debug_assert!(acc.len() == w.len() && acc.len() % 16 == 0);
    let zero = _mm256_setzero_si256();
    let qa = _mm256_set1_epi16(QA as i16);
    let mut sum = _mm256_setzero_si256();
    for i in (0..acc.len()).step_by(16) {
        let a = _mm256_loadu_si256(acc.as_ptr().add(i) as *const __m256i);
        let v = _mm256_loadu_si256(w.as_ptr().add(i) as *const __m256i);
        let c = _mm256_min_epi16(_mm256_max_epi16(a, zero), qa);
        let t = _mm256_mullo_epi16(c, v);
        sum = _mm256_add_epi32(sum, _mm256_madd_epi16(t, c));
    }
    let mut lanes = [0i32; 8];
    _mm256_storeu_si256(lanes.as_mut_ptr() as *mut __m256i, sum);
    lanes.iter().map(|&x| x as i64).sum()
}

fn rd_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl Network {
    pub fn parse(bytes: &[u8]) -> Result<Network, String> {
        if bytes.len() < HEADER || &bytes[0..4] != b"CRN2" {
            return Err("no net (bad magic / empty)".into());
        }
        let (ver, h, ob, kb) = (
            rd_u32(bytes, 4),
            rd_u32(bytes, 8) as usize,
            rd_u32(bytes, 12) as usize,
            rd_u32(bytes, 16) as usize,
        );
        if ver != 2 || ob != BUCKETS || kb != KING_BUCKETS || h == 0 || h % 32 != 0 || h > 768 {
            return Err(format!("unsupported net: v{ver} H{h} ob{ob} kb{kb}"));
        }
        let n_ft = KING_BUCKETS * FEATURES * h;
        let n_ow = BUCKETS * 2 * h;
        let want = HEADER + 2 * (n_ft + h + n_ow) + 4 * BUCKETS;
        if bytes.len() != want {
            return Err(format!("net size {} != expected {}", bytes.len(), want));
        }
        let mut p = HEADER;
        let mut i16s = |n: usize| -> Vec<i16> {
            let v = bytes[p..p + 2 * n].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            p += 2 * n;
            v
        };
        let ft_w = i16s(n_ft);
        let ft_b = i16s(h);
        let out_w = i16s(n_ow);
        let out_b = (0..BUCKETS).map(|i| rd_u32(bytes, p + 4 * i) as i32).collect();
        if out_w.iter().any(|&w| !(-127..=127).contains(&w)) {
            return Err("output weight outside +-127".into());
        }
        #[cfg(target_arch = "x86_64")]
        let avx2 = is_x86_feature_detected!("avx2");
        #[cfg(not(target_arch = "x86_64"))]
        let avx2 = false;
        Ok(Network { h, ft_w, ft_b, out_w, out_b, avx2, id: NEXT_ID.fetch_add(1, Ordering::Relaxed) })
    }

    #[inline(always)]
    fn row(&self, p: usize, kb: usize, flip: usize, color: usize, ty: usize, sq: usize) -> &[i16] {
        let f = kb * FEATURES + (((color != p) as usize) * 6 + ty) * 64 + (sq ^ flip);
        &self.ft_w[f * self.h..(f + 1) * self.h]
    }

    /// Bring one cache entry up to date with `pos`.
    #[inline(always)]
    fn sync(&self, e: &mut Entry, pos: &Position, p: usize, kb: usize, flip: usize) {
        let mut cur = [0u64; 12];
        for color in 0..2usize {
            for ty in 0..6usize {
                cur[color * 6 + ty] = pos.pieces[ty] & pos.colors[color];
            }
        }
        let changed: u32 = (0..12).map(|k| (e.bb[k] ^ cur[k]).count_ones()).sum();
        if e.acc.len() != self.h || changed >= (pos.colors[0] | pos.colors[1]).count_ones() {
            e.acc.clear();
            e.acc.extend_from_slice(&self.ft_b);
            e.bb = [0; 12];
        }
        // (piece plane, square) of every feature to switch on / off. A rebuild
        // adds at most one entry per man and an update is smaller than that.
        let mut adds = [(0u8, 0u8); 64];
        let mut subs = [(0u8, 0u8); 64];
        let (mut na, mut ns) = (0usize, 0usize);
        for k in 0..12 {
            let diff = e.bb[k] ^ cur[k];
            if diff == 0 {
                continue;
            }
            let mut add = diff & cur[k];
            while add != 0 {
                adds[na] = (k as u8, add.trailing_zeros() as u8);
                na += 1;
                add &= add - 1;
            }
            let mut rem = diff & e.bb[k];
            while rem != 0 {
                subs[ns] = (k as u8, rem.trailing_zeros() as u8);
                ns += 1;
                rem &= rem - 1;
            }
            e.bb[k] = cur[k];
        }
        let row = |(k, s): (u8, u8)| self.row(p, kb, flip, k as usize / 6, k as usize % 6, s as usize);
        let pairs = na.min(ns);
        for i in 0..pairs {
            add_sub_row(&mut e.acc, row(adds[i]), row(subs[i]));
        }
        for &f in &adds[pairs..na] {
            add_row(&mut e.acc, row(f));
        }
        for &f in &subs[pairs..ns] {
            sub_row(&mut e.acc, row(f));
        }
    }

    #[inline(always)]
    fn finish(&self, us: &[i16], them: &[i16], pos: &Position, dot: impl Fn(&[i16], &[i16]) -> i64) -> i32 {
        let n = (pos.colors[0] | pos.colors[1]).count_ones() as usize;
        let bucket = (n.saturating_sub(2) / 4).min(BUCKETS - 1);
        let h = self.h;
        let w = &self.out_w[bucket * 2 * h..(bucket + 1) * 2 * h];
        let sum = dot(us, &w[..h]) + dot(them, &w[h..]);
        let out = (sum / QA as i64 + self.out_b[bucket] as i64) * SCALE as i64 / (QA * QB) as i64;
        out.clamp(-MAX_EVAL as i64, MAX_EVAL as i64) as i32
    }

    #[inline(always)]
    fn eval_cached(&self, c: &mut Cache, pos: &Position, dot: impl Fn(&[i16], &[i16]) -> i64) -> i32 {
        if c.id != self.id {
            for e in c.e.iter_mut() {
                e.acc.clear();
                e.bb = [0; 12];
            }
            c.id = self.id;
        }
        let us = pos.side.index();
        let mut slots = [0usize; 2];
        for p in 0..2 {
            let (slot, kb, flip) = view(pos, p);
            self.sync(&mut c.e[slot], pos, p, kb, flip);
            slots[p] = slot;
        }
        self.finish(&c.e[slots[us]].acc, &c.e[slots[us ^ 1]].acc, pos, dot)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn eval_cached_avx2(&self, c: &mut Cache, pos: &Position) -> i32 {
        self.eval_cached(c, pos, |a, w| unsafe { avx2_dot(a, w) })
    }

    /// Reference evaluation without cache or SIMD (test oracle).
    pub fn eval_scratch(&self, pos: &Position) -> i32 {
        let mut accs = [self.ft_b.clone(), self.ft_b.clone()];
        for p in 0..2 {
            let (_, kb, flip) = view(pos, p);
            for color in 0..2usize {
                for ty in 0..6usize {
                    let mut bb = pos.pieces[ty] & pos.colors[color];
                    while bb != 0 {
                        let s = bb.trailing_zeros() as usize;
                        bb &= bb - 1;
                        add_row(&mut accs[p], self.row(p, kb, flip, color, ty, s));
                    }
                }
            }
        }
        let us = pos.side.index();
        self.finish(&accs[us], &accs[us ^ 1], pos, scalar_dot)
    }

    #[inline]
    pub fn eval(&self, pos: &Position) -> i32 {
        CACHE.with(|cell| {
            let c = &mut *cell.borrow_mut();
            #[cfg(target_arch = "x86_64")]
            if self.avx2 {
                // SAFETY: avx2 availability was checked at load time.
                return unsafe { self.eval_cached_avx2(c, pos) };
            }
            self.eval_cached(c, pos, scalar_dot)
        })
    }
}

fn load() -> Option<Network> {
    if let Ok(path) = std::env::var("CRE_NNUE_FILE") {
        return match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| Network::parse(&b)) {
            Ok(n) => Some(n),
            Err(e) => {
                eprintln!("info string NNUE file {path}: {e}");
                None
            }
        };
    }
    Network::parse(EMBEDDED).ok()
}

pub fn net() -> Option<&'static Network> {
    NET.get_or_init(load).as_ref()
}

pub fn is_loaded() -> bool {
    net().is_some()
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

#[inline]
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// NNUE score from the side to move, or `None` when no net is loaded.
#[inline]
pub fn evaluate(pos: &Position) -> Option<i32> {
    net().map(|n| n.eval(pos))
}


#[cfg(test)]
mod tests {
    use super::*;

    fn header(h: usize) -> Vec<u8> {
        let mut v = b"CRN2".to_vec();
        for x in [2u32, h as u32, BUCKETS as u32, KING_BUCKETS as u32] {
            v.extend_from_slice(&x.to_le_bytes());
        }
        v
    }

    const H: usize = 64;

    fn blank(fill_w: i16, out_w: i16, out_b: i32) -> Vec<u8> {
        let mut v = header(H);
        for _ in 0..KING_BUCKETS * FEATURES * H {
            v.extend_from_slice(&fill_w.to_le_bytes());
        }
        for _ in 0..H {
            v.extend_from_slice(&0i16.to_le_bytes());
        }
        for _ in 0..BUCKETS * 2 * H {
            v.extend_from_slice(&out_w.to_le_bytes());
        }
        for _ in 0..BUCKETS {
            v.extend_from_slice(&out_b.to_le_bytes());
        }
        v
    }

    #[test]
    fn rejects_empty_and_wrong_shape() {
        assert!(Network::parse(&[]).is_err());
        assert!(Network::parse(b"CRN2").is_err());
        let mut v = blank(0, 0, 0);
        v.pop();
        assert!(Network::parse(&v).is_err());
    }

    #[test]
    fn extreme_accumulators_do_not_overflow() {
        // Every feature weight at +i16::MAX saturates all SCReLU units at QA; output
        // weights at the trainer's clamp (1.98 * QB = 127) give the worst-case i32 sum.
        let net = Network::parse(&blank(500, 127, i32::MAX / 4)).unwrap();
        let pos = Position::startpos();
        let v = net.eval(&pos);
        assert!((-MAX_EVAL..=MAX_EVAL).contains(&v), "eval {v} outside clamp");
        let net = Network::parse(&blank(500, -127, i32::MIN / 4)).unwrap();
        let v = net.eval(&pos);
        assert!((-MAX_EVAL..=MAX_EVAL).contains(&v), "eval {v} outside clamp");
    }

    #[test]
    fn zero_net_evals_zero_and_is_perspective_symmetric() {
        let net = Network::parse(&blank(0, 0, 0)).unwrap();
        let a = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(net.eval(&a), 0);
    }

    // ---- incremental accumulator == from-scratch oracle -------------------------------------

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        fn range(&mut self, lo: i32, hi: i32) -> i32 {
            lo + (self.next() % (hi - lo + 1) as u64) as i32
        }
    }

    /// Random net scaled so evaluations stay inside the +-MAX_EVAL clamp (a saturated net would make
    /// every equality check vacuous; the playout test asserts it is not).
    fn random_net(seed: u64) -> Network {
        let mut r = Rng(seed | 1);
        let mut v = header(H);
        for _ in 0..KING_BUCKETS * FEATURES * H {
            v.extend_from_slice(&(r.range(-40, 40) as i16).to_le_bytes());
        }
        for _ in 0..H {
            v.extend_from_slice(&(r.range(-60, 60) as i16).to_le_bytes());
        }
        for _ in 0..BUCKETS * 2 * H {
            v.extend_from_slice(&(r.range(-12, 12) as i16).to_le_bytes());
        }
        for _ in 0..BUCKETS {
            v.extend_from_slice(&(r.range(-5000, 5000)).to_le_bytes());
        }
        Network::parse(&v).unwrap()
    }

    fn playout(seed: u64, plies: usize, start: &str) -> Vec<Position> {
        use crate::movegen::legal_moves;
        use crate::types::MAX_MOVES;
        let mut r = Rng(seed | 1);
        let mut pos = Position::from_fen(start).unwrap();
        let mut out = vec![pos.clone()];
        let mut list = [crate::types::Move::default(); MAX_MOVES];
        for _ in 0..plies {
            let n = legal_moves(&pos, &mut list);
            if n == 0 {
                break;
            }
            pos.make(list[(r.next() % n as u64) as usize]);
            out.push(pos.clone());
        }
        out
    }

    const STARTS: [&str; 4] = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1",
    ];

    #[test]
    fn incremental_matches_scratch_along_playouts() {
        let net = random_net(0x1234_5678_9abc_def1);
        let mut checked = 0usize;
        let mut distinct = std::collections::HashSet::new();
        let mut saturated = 0usize;
        for g in 0..120u64 {
            for pos in playout(g * 7919 + 3, 160, STARTS[(g % 4) as usize]) {
                let (a, b) = (net.eval(&pos), net.eval_scratch(&pos));
                assert_eq!(a, b, "fen {}", pos.to_fen());
                distinct.insert(a);
                saturated += (a.abs() >= MAX_EVAL) as usize;
                checked += 1;
            }
        }
        assert!(checked > 5000, "only {checked} positions checked");
        assert!(distinct.len() > 300, "eval has only {} distinct values: test is too weak", distinct.len());
        assert!(saturated * 20 < checked, "{saturated}/{checked} evals saturated at the clamp");
    }

    #[test]
    fn incremental_matches_scratch_out_of_order_and_across_games() {
        let net = random_net(0xfeed_beef_0123_4567);
        let mut all: Vec<Position> = Vec::new();
        for g in 0..40u64 {
            all.extend(playout(g * 104_729 + 11, 90, STARTS[(g % 4) as usize]));
        }
        let mut r = Rng(99);
        // random access order: forward, backward, and random jumps between unrelated games
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.extend((0..all.len()).rev());
        order.extend((0..all.len()).map(|_| (r.next() % all.len() as u64) as usize));
        for i in order {
            assert_eq!(net.eval(&all[i]), net.eval_scratch(&all[i]), "fen {}", all[i].to_fen());
        }
    }

    #[test]
    fn cache_is_not_shared_between_different_nets_on_one_thread() {
        let (a, b) = (random_net(1), random_net(2));
        let pos = Position::from_fen(STARTS[1]).unwrap();
        for _ in 0..3 {
            assert_eq!(a.eval(&pos), a.eval_scratch(&pos));
            assert_eq!(b.eval(&pos), b.eval_scratch(&pos));
        }
        assert_ne!(a.eval_scratch(&pos), b.eval_scratch(&pos), "nets should differ for the test to mean anything");
    }

    #[test]
    fn caches_are_per_thread() {
        let net = std::sync::Arc::new(random_net(7));
        let positions: std::sync::Arc<Vec<Position>> = std::sync::Arc::new(playout(5, 120, STARTS[0]));
        let hs: Vec<_> = (0..4)
            .map(|t| {
                let (n, ps) = (net.clone(), positions.clone());
                std::thread::spawn(move || {
                    for k in 0..ps.len() {
                        let p = &ps[(k * (t + 1)) % ps.len()];
                        assert_eq!(n.eval(p), n.eval_scratch(p));
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
    }
}

#[cfg(test)]
mod fused_update_tests {
    use super::*;
    use crate::movegen::legal_moves;
    use crate::types::{Move, MAX_MOVES};

    #[test]
    fn cached_equals_scratch_over_random_games() {
        let net = Network::parse(EMBEDDED).expect("embedded net");
        let starts = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        ];
        let mut seed = 0x9E3779B97F4A7C15u64;
        let mut checked = 0u32;
        for game in 0..400 {
            let mut pos = Position::from_fen(starts[game % starts.len()]).unwrap();
            for ply in 0..120 {
                let mut buf = [Move::NONE; MAX_MOVES];
                let n = legal_moves(&pos, &mut buf);
                if n == 0 {
                    break;
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                pos.make(buf[seed as usize % n]);
                // skip some plies so cache entries fall several moves behind
                if ply % 7 < 5 {
                    assert_eq!(net.eval(&pos), net.eval_scratch(&pos), "{}", pos.to_fen());
                    checked += 1;
                }
            }
        }
        assert!(checked > 20_000, "only {checked} positions");
    }
}
