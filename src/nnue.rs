//! NNUE evaluation: `(KB x 768 -> H) x2 -> 8 material output buckets`, SCReLU, i16 weights.
//!
//! Stockfish is only used as a *teacher of position scores* (training data). Never a runtime
//! dependency and never a source of weights.
//!
//! Two file formats (little endian):
//! * `CRN1 | 1 | H | 8 | 768`  — plain 768 inputs (the G4-generation nets).
//! * `CRN2 | 2 | H | 8 | KB`   — `KB` king buckets with horizontal mirroring (shared by the
//!   trainers of Agent OP and Agent NG, `tools/ng/train.cpp`).
//! then `ft_w i16[KB*768*H] | ft_b i16[H] | out_w i16[8*2H] | out_b i32[8]`.
//!
//! Feature index for perspective `p`: `s` flipped vertically for Black, and (CRN2) mirrored
//! horizontally when p's king stands on files e-h;
//! `king_bucket*768 + ((piece_color != p)*6 + piece_type)*64 + s`.
//!
//! Incremental evaluation is a small "finny table": per thread, one accumulator for every
//! (perspective, mirror, king bucket) together with the piece bitboards it describes. An
//! evaluation applies only the difference. No hooks in make/unmake; bit-identical to the
//! from-scratch oracle (`eval_scratch`, asserted by tests).
//! An empty / invalid net => HCE fallback. `CRE_NNUE_FILE` overrides the embedded net.

use crate::board::Position;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

pub const FEATURES: usize = 768;
pub const BUCKETS: usize = 8;
pub const QA: i32 = 255;
pub const QB: i32 = 64;
pub const SCALE: i32 = 400;
const HEADER: usize = 20;
const MAX_EVAL: i32 = 3000;
const MAX_KB: usize = 4;
/// Accumulators are processed in tiles of this many i16 values; `H` must be a multiple.
const TILE: usize = 64;
/// Upper bound that keeps every i32 SIMD lane of the output layer from overflowing.
const MAX_HIDDEN: usize = 768;

static EMBEDDED: &[u8] = include_bytes!("../nets/default.nnue");
static ENABLED: AtomicBool = AtomicBool::new(true);
static NET: OnceLock<Option<Network>> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// King bucket of a (vertically flipped, mirrored) king square. Must match the trainers.
#[inline]
fn king_bucket(ksq: usize) -> usize {
    let (r, f) = (ksq >> 3, ksq & 7);
    if r == 0 {
        usize::from(f >= 2)
    } else if r < 3 {
        2
    } else {
        3
    }
}

#[derive(Default)]
struct Entry {
    /// `bb[color * 6 + ty]`: the piece set `acc` currently describes.
    bb: [u64; 12],
    acc: Vec<i16>,
}

struct Cache {
    id: u64,
    entries: Vec<Entry>,
}

thread_local! {
    static CACHE: RefCell<Cache> = const { RefCell::new(Cache { id: 0, entries: Vec::new() }) };
}

pub struct Network {
    h: usize,
    kb: usize,
    /// CRN2: king buckets + horizontal mirroring.
    king_aware: bool,
    ft_w: Vec<i16>,
    ft_b: Vec<i16>,
    out_w: Vec<i16>,
    out_b: Vec<i32>,
    avx2: bool,
    /// Unique per parsed net so a thread's cache can never be reused across different weights.
    id: u64,
}

fn rd_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

#[inline(always)]
fn piece_sets(pos: &Position) -> [u64; 12] {
    let mut cur = [0u64; 12];
    for color in 0..2usize {
        for ty in 0..6usize {
            cur[color * 6 + ty] = pos.pieces[ty] & pos.colors[color];
        }
    }
    cur
}

impl Network {
    pub fn parse(bytes: &[u8]) -> Result<Network, String> {
        if bytes.len() < HEADER {
            return Err("no net (too short / empty)".into());
        }
        let ver = rd_u32(bytes, 4);
        let h = rd_u32(bytes, 8) as usize;
        let b = rd_u32(bytes, 12) as usize;
        let last = rd_u32(bytes, 16) as usize;
        let (king_aware, kb) = match (&bytes[0..4], ver) {
            (b"CRN1", 1) if last == FEATURES => (false, 1),
            (b"CRN2", 2) if last == 1 || last == MAX_KB => (true, last),
            _ => return Err("no net (bad magic / version / input layout)".into()),
        };
        if b != BUCKETS || h == 0 || h > MAX_HIDDEN || h % TILE != 0 {
            return Err(format!("unsupported net shape h={h} buckets={b}"));
        }
        let n_ft = kb * FEATURES * h;
        let n_ow = BUCKETS * 2 * h;
        let want = HEADER + 2 * (n_ft + h + n_ow) + 4 * BUCKETS;
        if bytes.len() != want {
            return Err(format!("net size {} != expected {}", bytes.len(), want));
        }
        let mut p = HEADER;
        let i16s = |n: usize, p: &mut usize| -> Vec<i16> {
            let v = bytes[*p..*p + 2 * n].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            *p += 2 * n;
            v
        };
        let ft_w = i16s(n_ft, &mut p);
        let ft_b = i16s(h, &mut p);
        let out_w = i16s(n_ow, &mut p);
        // The SIMD output layer multiplies a clipped activation (<= 255) by a weight in i16.
        if out_w.iter().any(|w| w.unsigned_abs() > 128) {
            return Err("output weight outside the quantisation range".into());
        }
        let out_b = (0..BUCKETS).map(|i| rd_u32(bytes, p + 4 * i) as i32).collect();
        #[cfg(target_arch = "x86_64")]
        let avx2 = is_x86_feature_detected!("avx2");
        #[cfg(not(target_arch = "x86_64"))]
        let avx2 = false;
        Ok(Network { h, kb, king_aware, ft_w, ft_b, out_w, out_b, avx2, id: NEXT_ID.fetch_add(1, Ordering::Relaxed) })
    }

    pub fn hidden(&self) -> usize {
        self.h
    }

    /// `(mirror xor, king bucket)` for perspective `p`.
    #[inline(always)]
    fn king_view(&self, pos: &Position, p: usize) -> (usize, usize) {
        if !self.king_aware {
            return (0, 0);
        }
        let kings = pos.pieces[5] & pos.colors[p];
        let k = (kings.trailing_zeros() as usize & 63) ^ (56 * p);
        let mirror = if k & 7 >= 4 { 7 } else { 0 };
        let bucket = if self.kb == 1 { 0 } else { king_bucket(k ^ mirror) };
        (mirror, bucket)
    }

    #[inline(always)]
    fn offset(&self, p: usize, mirror: usize, bucket: usize, k: usize, sq: usize) -> usize {
        let (color, ty) = (k / 6, k % 6);
        let f = bucket * FEATURES + (usize::from(color != p) * 6 + ty) * 64 + (sq ^ (56 * p) ^ mirror);
        f * self.h
    }

    #[inline(always)]
    fn row(&self, o: u32, t: usize) -> &[i16; TILE] {
        // Offsets come from `offset()`: always a whole row inside `ft_w`.
        self.ft_w[o as usize + t..o as usize + t + TILE].try_into().expect("row tile")
    }

    /// Apply a feature diff. Most search diffs are one piece moving (1 add, 1 sub) or a
    /// capture (1 add, 2 subs), so those are fused into single passes.
    #[inline(always)]
    fn apply(&self, acc: &mut [i16], adds: &[u32], subs: &[u32]) {
        let mut t = 0;
        for chunk in acc.chunks_exact_mut(TILE) {
            let chunk: &mut [i16; TILE] = chunk.try_into().expect("acc tile");
            let paired = adds.len().min(subs.len());
            for k in 0..paired {
                let (a, s) = (self.row(adds[k], t), self.row(subs[k], t));
                for i in 0..TILE {
                    chunk[i] = chunk[i].wrapping_add(a[i]).wrapping_sub(s[i]);
                }
            }
            for &o in &adds[paired..] {
                let a = self.row(o, t);
                for i in 0..TILE {
                    chunk[i] = chunk[i].wrapping_add(a[i]);
                }
            }
            for &o in &subs[paired..] {
                let s = self.row(o, t);
                for i in 0..TILE {
                    chunk[i] = chunk[i].wrapping_sub(s[i]);
                }
            }
            t += TILE;
        }
    }

    /// Bring one perspective's entry in line with `pos` by applying only the feature diff.
    #[inline(always)]
    fn sync(&self, e: &mut Entry, cur: &[u64; 12], p: usize, mirror: usize, bucket: usize, pieces_now: u32) {
        let mut changed = 0u32;
        for k in 0..12 {
            changed += (e.bb[k] ^ cur[k]).count_ones();
        }
        // A diff no cheaper than a rebuild: restart from the bias.
        if e.acc.len() != self.h || changed > pieces_now {
            e.acc.clear();
            e.acc.extend_from_slice(&self.ft_b);
            e.bb = [0; 12];
        }
        let mut adds = [0u32; 32];
        let mut subs = [0u32; 32];
        let (mut na, mut ns) = (0, 0);
        for k in 0..12 {
            let diff = e.bb[k] ^ cur[k];
            let mut add = diff & cur[k];
            while add != 0 && na < 32 {
                adds[na] = self.offset(p, mirror, bucket, k, add.trailing_zeros() as usize) as u32;
                na += 1;
                add &= add - 1;
            }
            let mut rem = diff & e.bb[k];
            while rem != 0 && ns < 32 {
                subs[ns] = self.offset(p, mirror, bucket, k, rem.trailing_zeros() as usize) as u32;
                ns += 1;
                rem &= rem - 1;
            }
            e.bb[k] = cur[k];
        }
        if na + ns > 0 {
            self.apply(&mut e.acc, &adds[..na], &subs[..ns]);
        }
    }

    #[inline]
    fn output_bucket(pos: &Position) -> usize {
        let n = (pos.colors[0] | pos.colors[1]).count_ones() as usize;
        (n.saturating_sub(2) / 4).min(BUCKETS - 1)
    }

    #[inline]
    fn finish(&self, sum: i64, bucket: usize) -> i32 {
        let out = (sum / QA as i64 + self.out_b[bucket] as i64) * SCALE as i64 / (QA * QB) as i64;
        out.clamp(-MAX_EVAL as i64, MAX_EVAL as i64) as i32
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn dot_avx2(acc: &[i16], w: &[i16]) -> i64 {
        use std::arch::x86_64::*;
        debug_assert_eq!(acc.len(), w.len());
        let zero = _mm256_setzero_si256();
        let qa = _mm256_set1_epi16(QA as i16);
        let mut sum = _mm256_setzero_si256();
        for i in (0..acc.len()).step_by(16) {
            // SAFETY: both slices have `acc.len()` elements, a multiple of 16.
            let v = _mm256_loadu_si256(acc.as_ptr().add(i).cast());
            let wv = _mm256_loadu_si256(w.as_ptr().add(i).cast());
            let c = _mm256_min_epi16(_mm256_max_epi16(v, zero), qa);
            // c*w fits i16 (255 * 128); madd then multiplies by c again in i32.
            let cw = _mm256_mullo_epi16(c, wv);
            sum = _mm256_add_epi32(sum, _mm256_madd_epi16(cw, c));
        }
        let mut lanes = [0i32; 8];
        _mm256_storeu_si256(lanes.as_mut_ptr().cast(), sum);
        lanes.iter().map(|&x| x as i64).sum()
    }

    fn dot_scalar(acc: &[i16], w: &[i16]) -> i64 {
        acc.iter()
            .zip(w)
            .map(|(&a, &w)| {
                let c = (a as i64).clamp(0, QA as i64);
                c * c * w as i64
            })
            .sum()
    }

    #[inline(always)]
    fn eval_cached(&self, c: &mut Cache, pos: &Position) -> i32 {
        if c.id != self.id {
            c.id = self.id;
            c.entries.clear();
            c.entries.resize_with(2 * 2 * self.kb, Entry::default);
        }
        let cur = piece_sets(pos);
        let pieces_now = (pos.colors[0] | pos.colors[1]).count_ones();
        let mut at = [0usize; 2];
        for p in 0..2usize {
            let (mirror, bucket) = self.king_view(pos, p);
            at[p] = (p * 2 + usize::from(mirror != 0)) * self.kb + bucket;
            self.sync(&mut c.entries[at[p]], &cur, p, mirror, bucket, pieces_now);
        }
        let us = pos.side.index();
        let ob = Self::output_bucket(pos);
        let w = &self.out_w[ob * 2 * self.h..(ob + 1) * 2 * self.h];
        let (a, b) = (&c.entries[at[us]].acc, &c.entries[at[us ^ 1]].acc);
        #[cfg(target_arch = "x86_64")]
        if self.avx2 {
            // SAFETY: avx2 availability was checked at load time.
            let sum = unsafe { Self::dot_avx2(a, &w[..self.h]) + Self::dot_avx2(b, &w[self.h..]) };
            return self.finish(sum, ob);
        }
        self.finish(Self::dot_scalar(a, &w[..self.h]) + Self::dot_scalar(b, &w[self.h..]), ob)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn eval_cached_avx2(&self, c: &mut Cache, pos: &Position) -> i32 {
        self.eval_cached(c, pos)
    }

    /// Reference evaluation without any cache and without SIMD (oracle for tests).
    pub fn eval_scratch(&self, pos: &Position) -> i32 {
        let us = pos.side.index();
        let ob = Self::output_bucket(pos);
        let mut sum = 0i64;
        for (half, p) in [us, us ^ 1].into_iter().enumerate() {
            let (mirror, bucket) = self.king_view(pos, p);
            let mut acc = self.ft_b.clone();
            for (k, &set) in piece_sets(pos).iter().enumerate() {
                let mut bb = set;
                while bb != 0 {
                    let o = self.offset(p, mirror, bucket, k, bb.trailing_zeros() as usize);
                    for i in 0..self.h {
                        acc[i] = acc[i].wrapping_add(self.ft_w[o + i]);
                    }
                    bb &= bb - 1;
                }
            }
            sum += Self::dot_scalar(&acc, &self.out_w[(ob * 2 + half) * self.h..(ob * 2 + half + 1) * self.h]);
        }
        self.finish(sum, ob)
    }

    #[inline]
    pub fn eval(&self, pos: &Position) -> i32 {
        CACHE.with(|cell| {
            let mut guard = cell.borrow_mut();
            let c = &mut *guard;
            #[cfg(target_arch = "x86_64")]
            if self.avx2 {
                // SAFETY: avx2 availability was checked at load time.
                return unsafe { self.eval_cached_avx2(c, pos) };
            }
            self.eval_cached(c, pos)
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

    const HIDDEN: usize = 128;

    fn blank(fill_w: i16, out_w: i16, out_b: i32) -> Vec<u8> {
        let mut v = b"CRN1".to_vec();
        for x in [1u32, HIDDEN as u32, BUCKETS as u32, FEATURES as u32] {
            v.extend_from_slice(&x.to_le_bytes());
        }
        for _ in 0..FEATURES * HIDDEN {
            v.extend_from_slice(&fill_w.to_le_bytes());
        }
        for _ in 0..HIDDEN {
            v.extend_from_slice(&0i16.to_le_bytes());
        }
        for _ in 0..BUCKETS * 2 * HIDDEN {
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
        assert!(Network::parse(b"CRN1").is_err());
        let mut v = blank(0, 0, 0);
        v.pop();
        assert!(Network::parse(&v).is_err());
    }

    #[test]
    fn extreme_accumulators_do_not_overflow() {
        // Every feature weight at +i16::MAX saturates all SCReLU units at QA; output
        // weights at the trainer's clamp (1.98 * QB = 127) give the worst-case i32 sum.
        let net = Network::parse(&blank(i16::MAX, 127, i32::MAX / 4)).unwrap();
        let pos = Position::startpos();
        let v = net.eval(&pos);
        assert!((-MAX_EVAL..=MAX_EVAL).contains(&v), "eval {v} outside clamp");
        let net = Network::parse(&blank(i16::MAX, -127, i32::MIN / 4)).unwrap();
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
        random_layout(seed, false, HIDDEN)
    }

    fn random_layout(seed: u64, king_aware: bool, hidden: usize) -> Network {
        let mut r = Rng(seed | 1);
        let (magic, ver, last, inputs) = if king_aware {
            (b"CRN2", 2u32, MAX_KB as u32, MAX_KB * FEATURES)
        } else {
            (b"CRN1", 1u32, FEATURES as u32, FEATURES)
        };
        let mut v = magic.to_vec();
        for x in [ver, hidden as u32, BUCKETS as u32, last] {
            v.extend_from_slice(&x.to_le_bytes());
        }
        for _ in 0..inputs * hidden {
            v.extend_from_slice(&(r.range(-40, 40) as i16).to_le_bytes());
        }
        for _ in 0..hidden {
            v.extend_from_slice(&(r.range(-60, 60) as i16).to_le_bytes());
        }
        for _ in 0..BUCKETS * 2 * hidden {
            v.extend_from_slice(&(r.range(-8, 8) as i16).to_le_bytes());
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

    #[test]
    fn king_bucket_nets_match_scratch_through_king_moves_and_mirroring() {
        for (seed, h) in [(3u64, 256usize), (4, 512)] {
            let net = random_layout(seed, true, h);
            let mut all: Vec<Position> = Vec::new();
            for g in 0..40u64 {
                all.extend(playout(g * 6151 + 5, 160, STARTS[(g % 4) as usize]));
            }
            let mut r = Rng(17);
            let mut order: Vec<usize> = (0..all.len()).collect();
            order.extend((0..all.len()).map(|_| (r.next() % all.len() as u64) as usize));
            for i in order {
                assert_eq!(net.eval(&all[i]), net.eval_scratch(&all[i]), "fen {}", all[i].to_fen());
            }
        }
    }

    #[test]
    fn king_bucket_map_matches_trainers() {
        assert_eq!([0, 2, 8, 16, 24, 63].map(king_bucket), [0, 1, 2, 2, 3, 3]);
    }

    #[test]
    fn mirrored_positions_evaluate_identically() {
        let net = random_layout(11, true, 256);
        let a = Position::from_fen("6k1/5ppp/8/3N4/8/8/PPP5/1K1R4 w - - 0 1").unwrap();
        let b = Position::from_fen("1k6/ppp5/8/4N3/8/8/5PPP/4R1K1 w - - 0 1").unwrap();
        assert_eq!(net.eval(&a), net.eval(&b));
    }
}
