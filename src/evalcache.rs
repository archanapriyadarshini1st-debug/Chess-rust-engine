//! Direct-mapped, per-thread cache of the raw static evaluation (EXP-EC1).
//!
//! The raw eval depends only on the pieces and the side to move, both part of the Zobrist
//! hash, so a hit returns what a fresh evaluation would. Correction history is applied by
//! the caller, after the lookup.

/// Number of slot-index bits. At least 16, so that index plus the stored tag (hash bits
/// 16..64) verify the whole 64-bit key.
const BITS: u32 = 16;
const SLOTS: usize = 1 << BITS;
const TAG: u64 = !0xFFFF;

pub struct EvalCache {
    /// One word per slot: tag in bits 16..64, eval in bits 0..16. Zero means empty.
    slots: Box<[u64]>,
}

impl Default for EvalCache {
    fn default() -> EvalCache {
        EvalCache { slots: vec![0; SLOTS].into_boxed_slice() }
    }
}

impl EvalCache {
    /// Must be called whenever the evaluator may have changed.
    pub fn clear(&mut self) {
        self.slots.fill(0);
    }

    #[inline(always)]
    pub fn get_or_insert_with(&mut self, hash: u64, eval: impl FnOnce() -> i32) -> i32 {
        let slot = &mut self.slots[hash as usize & (SLOTS - 1)];
        let tag = hash & TAG;
        if *slot != 0 && *slot & TAG == tag {
            return *slot as u16 as i16 as i32;
        }
        let v = eval();
        // An eval outside i16 (only conceivable for the hand-crafted fallback) is not cached.
        if let Ok(short) = i16::try_from(v) {
            *slot = tag | short as u16 as u64;
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_returns_the_stored_value_without_reevaluating() {
        let mut c = EvalCache::default();
        for v in [-3000, -1, 0, 1, 3000] {
            let h = 0xABCD_EF01_2345_0000u64 | (v + 4000) as u64;
            assert_eq!(c.get_or_insert_with(h, || v), v);
            assert_eq!(c.get_or_insert_with(h, || panic!("cached")), v);
        }
    }

    #[test]
    fn same_slot_with_another_key_misses() {
        let mut c = EvalCache::default();
        c.get_or_insert_with(0x1_0007, || 11);
        assert_eq!(c.get_or_insert_with(0x2_0007, || 22), 22);
        assert_eq!(c.get_or_insert_with(0x1_0007, || 33), 33);
    }

    #[test]
    fn empty_slot_is_never_a_hit_and_clear_forgets() {
        let mut c = EvalCache::default();
        assert_eq!(c.get_or_insert_with(0, || 4), 4);
        c.clear();
        assert_eq!(c.get_or_insert_with(5, || 7), 7);
        c.clear();
        assert_eq!(c.get_or_insert_with(5, || 9), 9);
    }

    #[test]
    fn out_of_range_values_pass_through_uncached() {
        let mut c = EvalCache::default();
        assert_eq!(c.get_or_insert_with(1 << 20, || 40_000), 40_000);
        assert_eq!(c.get_or_insert_with(1 << 20, || 2), 2);
    }
}
