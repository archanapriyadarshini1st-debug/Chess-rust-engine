//! Lockless transposition table (XOR-key verification, Stockfish-style).
//! Shared by Lazy SMP threads without a mutex.
//!
//! Entries are grouped in cache-line clusters. A new position takes an empty slot, or
//! else evicts the entry with the lowest `depth - 8 * searches_since_written`, so one
//! qsearch store no longer throws away a deep result that happens to share its index.

use crate::types::{Move, INF};
use std::sync::atomic::{AtomicU64, Ordering};

pub const BOUND_NONE: u8 = 0;
pub const BOUND_LOWER: u8 = 1; // fail-high / beta
pub const BOUND_UPPER: u8 = 2; // fail-low / alpha
pub const BOUND_EXACT: u8 = 3;

const PACK_MOVE: u64 = 0xFFFF;
const PACK_DEPTH: u64 = 0xFF;
const PACK_BOUND: u64 = 0x3;
const PACK_AGE: u64 = 0x3F;

/// data layout: move 16 | score 16 | depth 8 | bound 2 | age 6 | unused 16
#[inline]
fn pack(mv: Move, score: i32, depth: i32, bound: u8, age: u8) -> u64 {
    let s = (score as i16) as u16 as u64;
    (mv.0 as u64)
        | (s << 16)
        | ((depth.clamp(0, 255) as u64) << 32)
        | ((bound as u64) << 40)
        | ((age as u64) << 42)
}

#[inline]
fn unpack(data: u64) -> (Move, i32, i32, u8, u8) {
    let mv = Move((data & PACK_MOVE) as u16);
    let score = ((data >> 16) as u16) as i16 as i32;
    let depth = ((data >> 32) & PACK_DEPTH) as i32;
    let bound = ((data >> 40) & PACK_BOUND) as u8;
    let age = ((data >> 42) & PACK_AGE) as u8;
    (mv, score, depth, bound, age)
}

struct Entry {
    key: AtomicU64,
    data: AtomicU64,
}

impl Entry {
    fn empty() -> Entry {
        Entry {
            key: AtomicU64::new(0),
            data: AtomicU64::new(0),
        }
    }
}

const CLUSTER: usize = 4;

/// One cache line.
#[repr(align(64))]
struct Cluster([Entry; CLUSTER]);

pub struct TranspositionTable {
    table: Vec<Cluster>,
    mask: u64,
    age: std::sync::atomic::AtomicU8,
}

impl TranspositionTable {
    pub fn new(mb: usize) -> TranspositionTable {
        Self::try_new(mb).expect("transposition table allocation")
    }

    /// `None` when the allocator refuses the size. The release profile aborts
    /// on a failed infallible allocation, which forfeits the game.
    pub fn try_new(mb: usize) -> Option<TranspositionTable> {
        let bytes = mb.max(1) * 1024 * 1024;
        let mut n = 1usize;
        while n <= bytes / (std::mem::size_of::<Cluster>() * 2) {
            n *= 2;
        }
        n = n.max(256);
        let mut table = Vec::new();
        table.try_reserve_exact(n).ok()?;
        for _ in 0..n {
            table.push(Cluster(std::array::from_fn(|_| Entry::empty())));
        }
        Some(TranspositionTable {
            table,
            mask: (n - 1) as u64,
            age: std::sync::atomic::AtomicU8::new(1),
        })
    }

    pub fn resize(&mut self, mb: usize) {
        *self = TranspositionTable::new(mb);
    }

    pub fn clear(&self) {
        for e in self.table.iter().flat_map(|c| &c.0) {
            e.key.store(0, Ordering::Relaxed);
            e.data.store(0, Ordering::Relaxed);
        }
    }

    pub fn new_search(&self) {
        self.age.fetch_add(1, Ordering::Relaxed);
    }

    #[inline]
    fn idx(&self, hash: u64) -> usize {
        (hash & self.mask) as usize
    }

    /// Hint the CPU to pull this hash's slot into cache. Called right after a
    /// move is made so the DRAM latency overlaps with the child node's setup
    /// (a pure performance hint: it never changes search results).
    #[inline(always)]
    pub fn prefetch(&self, hash: u64) {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use std::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
            let p = self.table.as_ptr().add(self.idx(hash)) as *const i8;
            _mm_prefetch(p, _MM_HINT_T0);
        }
        #[cfg(not(target_arch = "x86_64"))]
        let _ = hash;
    }

    pub fn probe(&self, hash: u64) -> Option<(Move, i32, i32, u8)> {
        for e in &self.table[self.idx(hash)].0 {
            let key = e.key.load(Ordering::Relaxed);
            let data = e.data.load(Ordering::Relaxed);
            if key ^ data == hash {
                let (mv, score, depth, bound, _) = unpack(data);
                return Some((mv, score, depth, bound));
            }
        }
        None
    }

    pub fn store(&self, hash: u64, mv: Move, mut score: i32, depth: i32, bound: u8) {
        score = score.clamp(-INF + 1, INF - 1);
        // only 6 bits are stored, so compare in the same width or every entry
        // looks stale once the counter passes 63
        let age = self.age.load(Ordering::Relaxed) & PACK_AGE as u8;
        let mut mv = mv;
        let cluster = &self.table[self.idx(hash)].0;
        let mut victim = &cluster[0];
        let mut victim_worth = i32::MAX;
        for e in cluster {
            let data = e.data.load(Ordering::Relaxed);
            let key = e.key.load(Ordering::Relaxed);
            if key ^ data == hash {
                let (old_mv, _, old_depth, _, old_age) = unpack(data);
                // a fail-low / qsearch store has no move: keep the one we know
                if mv.is_none() {
                    mv = old_mv;
                }
                if depth + 2 < old_depth && old_age == age {
                    return;
                }
                victim = e;
                break;
            }
            let (_, _, old_depth, old_bound, old_age) = unpack(data);
            let worth = if old_bound == BOUND_NONE {
                i32::MIN
            } else {
                old_depth - 8 * (age.wrapping_sub(old_age) & PACK_AGE as u8) as i32
            };
            if worth < victim_worth {
                victim = e;
                victim_worth = worth;
            }
        }
        let data = pack(mv, score, depth, bound, age);
        victim.data.store(data, Ordering::Relaxed);
        victim.key.store(hash ^ data, Ordering::Relaxed);
    }
}

/// Adjust mate scores so they stay relative to the root when stored in the TT.
pub fn to_tt(score: i32, ply: i32) -> i32 {
    if score >= crate::types::MATE_IN_MAX {
        score + ply
    } else if score <= -crate::types::MATE_IN_MAX {
        score - ply
    } else {
        score
    }
}

pub fn from_tt(score: i32, ply: i32) -> i32 {
    if score >= crate::types::MATE_IN_MAX {
        score - ply
    } else if score <= -crate::types::MATE_IN_MAX {
        score + ply
    } else {
        score
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_requested_size() {
        for mb in [1usize, 16, 64] {
            let tt = TranspositionTable::new(mb);
            assert_eq!(tt.table.len() * std::mem::size_of::<Cluster>(), mb << 20);
        }
    }

    /// Keys that share one cluster of a 1 MB table.
    fn colliding(i: u64) -> u64 {
        (i << 32) | 7
    }

    #[test]
    fn a_shallow_store_does_not_evict_a_deep_neighbour() {
        let tt = TranspositionTable::new(1);
        tt.store(colliding(1), Move::NONE, 1, 20, BOUND_EXACT);
        for i in 2..20 {
            tt.store(colliding(i), Move::NONE, 2, 0, BOUND_LOWER);
        }
        assert_eq!(tt.probe(colliding(1)).unwrap().2, 20);
        assert_eq!(tt.probe(colliding(19)).unwrap().2, 0, "a new position must always be stored");
    }

    #[test]
    fn stale_entries_are_evicted_before_fresh_shallow_ones() {
        let tt = TranspositionTable::new(1);
        tt.store(colliding(1), Move::NONE, 1, 20, BOUND_EXACT);
        for _ in 0..3 {
            tt.new_search();
        }
        for i in 2..=4 {
            tt.store(colliding(i), Move::NONE, 2, 1, BOUND_LOWER);
        }
        tt.store(colliding(5), Move::NONE, 3, 1, BOUND_LOWER);
        assert!(tt.probe(colliding(1)).is_none(), "depth 20 - 8*3 is below a fresh depth 1");
        assert!((2..=5).all(|i| tt.probe(colliding(i)).is_some()));
    }

    #[test]
    fn depth_preferred_replacement_survives_age_wrap() {
        let tt = TranspositionTable::new(1);
        for _ in 0..100 {
            tt.new_search();
        }
        tt.store(42, Move::NONE, 1, 20, BOUND_EXACT);
        tt.store(42, Move::NONE, 2, 1, BOUND_LOWER);
        assert_eq!(tt.probe(42).unwrap().2, 20, "shallow store replaced a same-age deep entry");
    }
}
