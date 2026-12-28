//! Attack tables: leapers precomputed, sliders via fancy magic bitboards.
//! Magic multipliers are constants; rays are only used to build the tables.

use crate::bitboard::Bitboard;
use crate::types::{Color, Square};
use std::sync::OnceLock;

const NORTH: usize = 0;
const SOUTH: usize = 1;
const EAST: usize = 2;
const WEST: usize = 3;
const NE: usize = 4;
const NW: usize = 5;
const SE: usize = 6;
const SW: usize = 7;

#[derive(Clone, Copy)]
struct Magic {
    mask: u64,
    magic: u64,
    shift: u32,
    offset: u32,
}

pub struct AttackTables {
    pub pawn: [[u64; 64]; 2],
    pub knight: [u64; 64],
    pub king: [u64; 64],
    #[allow(dead_code)]
    rays: [[u64; 64]; 8],
    pub bishop_rays: [u64; 64],
    pub rook_rays: [u64; 64],
    /// Squares strictly in front of `sq` for `color` on the same file.
    pub forward_file: [[u64; 64]; 2],
    /// Passed-pawn span: front file + adjacent files, in front of the pawn.
    pub passed: [[u64; 64]; 2],
    bishop_magic: [Magic; 64],
    rook_magic: [Magic; 64],
    slider: Vec<u64>,
}

static TABLES: OnceLock<AttackTables> = OnceLock::new();

pub fn tables() -> &'static AttackTables {
    TABLES.get_or_init(AttackTables::init)
}

fn try_step(sq: i32, df: i32, dr: i32) -> Option<u8> {
    let f = sq % 8 + df;
    let r = sq / 8 + dr;
    if (0..8).contains(&f) && (0..8).contains(&r) {
        Some((r * 8 + f) as u8)
    } else {
        None
    }
}

fn walk_ray(sq: i32, df: i32, dr: i32) -> u64 {
    let mut bb = 0u64;
    let mut s = sq;
    while let Some(n) = try_step(s, df, dr) {
        bb |= 1u64 << n;
        s = n as i32;
    }
    bb
}

impl AttackTables {
    fn init() -> AttackTables {
        let mut pawn = [[0u64; 64]; 2];
        let mut knight = [0u64; 64];
        let mut king = [0u64; 64];
        let mut rays = [[0u64; 64]; 8];
        let mut bishop_rays = [0u64; 64];
        let mut rook_rays = [0u64; 64];
        let mut forward_file = [[0u64; 64]; 2];
        let mut passed = [[0u64; 64]; 2];

        const KNIGHT_D: [(i32, i32); 8] = [
            (1, 2),
            (2, 1),
            (2, -1),
            (1, -2),
            (-1, -2),
            (-2, -1),
            (-2, 1),
            (-1, 2),
        ];
        const KING_D: [(i32, i32); 8] = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        const RAY_D: [(i32, i32); 8] = [
            (0, 1),  // N
            (0, -1), // S
            (1, 0),  // E
            (-1, 0), // W
            (1, 1),  // NE
            (-1, 1), // NW
            (1, -1), // SE
            (-1, -1), // SW
        ];

        for sq in 0..64i32 {
            let i = sq as usize;
            if let Some(n) = try_step(sq, -1, 1) {
                pawn[0][i] |= 1u64 << n;
            }
            if let Some(n) = try_step(sq, 1, 1) {
                pawn[0][i] |= 1u64 << n;
            }
            if let Some(n) = try_step(sq, -1, -1) {
                pawn[1][i] |= 1u64 << n;
            }
            if let Some(n) = try_step(sq, 1, -1) {
                pawn[1][i] |= 1u64 << n;
            }
            for &(df, dr) in &KNIGHT_D {
                if let Some(n) = try_step(sq, df, dr) {
                    knight[i] |= 1u64 << n;
                }
            }
            for &(df, dr) in &KING_D {
                if let Some(n) = try_step(sq, df, dr) {
                    king[i] |= 1u64 << n;
                }
            }
            for dir in 0..8 {
                rays[dir][i] = walk_ray(sq, RAY_D[dir].0, RAY_D[dir].1);
            }
            bishop_rays[i] = rays[NE][i] | rays[NW][i] | rays[SE][i] | rays[SW][i];
            rook_rays[i] = rays[NORTH][i] | rays[SOUTH][i] | rays[EAST][i] | rays[WEST][i];

            let file = sq % 8;
            let rank = sq / 8;
            for r in (rank + 1)..8 {
                forward_file[0][i] |= 1u64 << (r * 8 + file);
            }
            for r in 0..rank {
                forward_file[1][i] |= 1u64 << (r * 8 + file);
            }
            let mut span = 0u64;
            for f in (file - 1).max(0)..=(file + 1).min(7) {
                for r in (rank + 1)..8 {
                    span |= 1u64 << (r * 8 + f);
                }
            }
            passed[0][i] = span;
            span = 0;
            for f in (file - 1).max(0)..=(file + 1).min(7) {
                for r in 0..rank {
                    span |= 1u64 << (r * 8 + f);
                }
            }
            passed[1][i] = span;
        }

        let mut slider = Vec::new();
        let mut bishop_magic = [Magic {
            mask: 0,
            magic: 0,
            shift: 0,
            offset: 0,
        }; 64];
        let mut rook_magic = bishop_magic;
        fill_magics(
            &rays,
            false,
            &mut bishop_magic,
            &mut slider,
        );
        fill_magics(&rays, true, &mut rook_magic, &mut slider);

        AttackTables {
            pawn,
            knight,
            king,
            rays,
            bishop_rays,
            rook_rays,
            forward_file,
            passed,
            bishop_magic,
            rook_magic,
            slider,
        }
    }
}

#[inline]
fn positive_ray(ray: u64, beyond: &[u64; 64], occ: u64) -> u64 {
    let blockers = ray & occ;
    if blockers == 0 {
        ray
    } else {
        ray ^ beyond[blockers.trailing_zeros() as usize]
    }
}

#[inline]
fn negative_ray(ray: u64, beyond: &[u64; 64], occ: u64) -> u64 {
    let blockers = ray & occ;
    if blockers == 0 {
        ray
    } else {
        ray ^ beyond[63 - blockers.leading_zeros() as usize]
    }
}

fn slow_bishop(rays: &[[u64; 64]; 8], sq: usize, occ: u64) -> u64 {
    positive_ray(rays[NE][sq], &rays[NE], occ)
        | positive_ray(rays[NW][sq], &rays[NW], occ)
        | negative_ray(rays[SE][sq], &rays[SE], occ)
        | negative_ray(rays[SW][sq], &rays[SW], occ)
}

fn slow_rook(rays: &[[u64; 64]; 8], sq: usize, occ: u64) -> u64 {
    positive_ray(rays[NORTH][sq], &rays[NORTH], occ)
        | positive_ray(rays[EAST][sq], &rays[EAST], occ)
        | negative_ray(rays[SOUTH][sq], &rays[SOUTH], occ)
        | negative_ray(rays[WEST][sq], &rays[WEST], occ)
}

fn rook_relevant(sq: usize) -> u64 {
    let r = sq / 8;
    let f = sq % 8;
    let mut m = 0u64;
    for rf in (f + 1)..7 {
        m |= 1u64 << (r * 8 + rf);
    }
    for rf in 1..f {
        m |= 1u64 << (r * 8 + rf);
    }
    for rr in (r + 1)..7 {
        m |= 1u64 << (rr * 8 + f);
    }
    for rr in 1..r {
        m |= 1u64 << (rr * 8 + f);
    }
    m
}

fn bishop_relevant(sq: usize) -> u64 {
    let r = sq / 8;
    let f = sq % 8;
    let mut m = 0u64;
    let mut rr = r + 1;
    let mut ff = f + 1;
    while rr < 7 && ff < 7 {
        m |= 1u64 << (rr * 8 + ff);
        rr += 1;
        ff += 1;
    }
    rr = r + 1;
    ff = f.wrapping_sub(1);
    while rr < 7 && ff >= 1 && ff < 8 {
        m |= 1u64 << (rr * 8 + ff);
        rr += 1;
        ff -= 1;
    }
    rr = r.wrapping_sub(1);
    ff = f + 1;
    while rr >= 1 && rr < 8 && ff < 7 {
        m |= 1u64 << (rr * 8 + ff);
        rr -= 1;
        ff += 1;
    }
    rr = r.wrapping_sub(1);
    ff = f.wrapping_sub(1);
    while rr >= 1 && rr < 8 && ff >= 1 && ff < 8 {
        m |= 1u64 << (rr * 8 + ff);
        rr -= 1;
        ff -= 1;
    }
    m
}

fn occupancy_from_index(index: usize, mask: u64) -> u64 {
    let mut occ = 0u64;
    let mut bits = mask;
    let mut i = 0;
    while bits != 0 {
        let sq = bits.trailing_zeros();
        bits &= bits - 1;
        if index & (1 << i) != 0 {
            occ |= 1u64 << sq;
        }
        i += 1;
    }
    occ
}

// Magic multipliers, previously searched for at every process start with a
// fixed-seed xorshift. The search always produced these values, so the tables
// are unchanged; only the ~0.3 s start-up cost is gone.
/// Bishop magics, a1..h8.
#[rustfmt::skip]
const BISHOP_MAGICS: [u64; 64] = [
    0x0004_0400_A404_0080, 0x0004_0104_2102_0058, 0x0121_0104_0081_0308, 0x0004_0420_8084_A040,
    0x0061_1040_0149_0010, 0x0400_9004_2000_0400, 0x1204_0208_2524_0400, 0x0001_0041_0420_0290,
    0x4480_0420_0284_0100, 0x1112_0250_4105_0101, 0x8001_4880_8102_0108, 0x8000_6404_2880_0078,
    0x9000_5202_1090_4882, 0x1000_0088_0441_0010, 0x0000_1128_0824_4400, 0x5110_0080_80F0_1008,
    0x0041_5111_1082_0080, 0x0004_0088_0144_4400, 0x0018_0051_0A02_2202, 0x0024_014A_4010_8008,
    0x0044_8004_00A0_1002, 0x4081_0002_1012_0100, 0x0504_0401_0148_0280, 0x1802_0002_5044_0430,
    0x2408_8404_20A0_0201, 0x2010_0209_0508_2A08, 0x0824_1001_0101_0021, 0x0112_0800_0400_4048,
    0x0000_9400_0580_6000, 0x0210_1300_0022_8808, 0x0061_0200_0048_0400, 0x0001_0030_3244_0402,
    0x0121_1009_2040_0908, 0x1488_0104_0089_4800, 0x2002_0801_000A_0A00, 0x4080_4048_0084_8200,
    0x87C0_0100_1001_0040, 0x0042_4803_0802_0080, 0x0091_0841_1402_0101, 0x4004_0100_400A_0060,
    0x0438_0170_4943_1003, 0x0400_8218_2030_1202, 0x4006_0108_4100_0809, 0x0820_0220_1801_0308,
    0x6410_1020_1040_6200, 0x1040_0528_4104_0880, 0x0004_1004_0050_0100, 0x4808_8881_0200_0445,
    0x3004_1908_8210_0020, 0x0015_0080_B008_8402, 0x0040_1586_1809_00C6, 0x8000_0206_4202_1801,
    0x4048_0010_0202_0800, 0x0821_70A0_0929_0208, 0x0020_0410_0220_4000, 0x0238_0810_A886_0000,
    0x0880_4400_8401_6000, 0x004A_0080_8801_10C2, 0x0400_2809_0098_0400, 0x0000_0400_2442_0200,
    0x0000_0840_2042_0480, 0x0000_0020_0404_0829, 0x2010_1005_100C_0048, 0x1520_0810_4040_4040,
];
/// Rook magics, a1..h8.
#[rustfmt::skip]
const ROOK_MAGICS: [u64; 64] = [
    0x1080_0040_0020_8010, 0x4040_1000_4000_2000, 0xC200_0810_8042_0320, 0x0100_0410_0100_0820,
    0x0100_0801_0010_0402, 0x0500_060C_0018_0700, 0x4100_0400_8100_0200, 0x4200_0200_2840_8407,
    0x0043_0022_4300_8000, 0x2002_8040_0020_0080, 0x6004_8020_0010_0086, 0x4005_0010_0009_0520,
    0x2005_0008_0051_0004, 0x408A_0002_0004_1008, 0x0001_0002_0001_0004, 0x1841_0008_8052_0900,
    0x0080_0040_0020_0040, 0x2101_0200_4082_0020, 0x0320_0080_1000_8028, 0x0010_0100_0C10_2101,
    0x0089_5100_2801_0004, 0x0000_0801_0440_2010, 0x0014_8080_0100_0200, 0x0005_0200_1050_8104,
    0x0002_4004_8000_8420, 0x0280_2000_8080_4000, 0x0100_4107_0020_0010, 0x0105_0009_0020_1000,
    0x6000_0800_8080_0400, 0x3004_0400_8080_0200, 0x4800_0204_0018_3051, 0x0080_0042_0000_8411,
    0x0480_0020_1040_0044, 0x2000_4010_0040_2004, 0x0040_1000_8080_2000, 0x1800_8010_0080_0802,
    0x0008_0200_4040_0400, 0x09C2_0080_0280_2400, 0x2010_0618_5400_1005, 0x0000_0889_1200_0044,
    0x5001_8062_4002_8000, 0x0010_0020_0040_4009, 0x0029_4304_2001_0010, 0x0008_0A00_2012_0040,
    0x0004_0080_4008_0800, 0x3008_0200_0400_8080, 0x0400_0610_280C_0005, 0x0442_8080_CC0A_0007,
    0x1100_4000_8000_2280, 0x0000_4000_8020_0080, 0x0180_3000_8020_0180, 0x0104_4010_200A_0200,
    0x0208_0011_0004_0900, 0x0402_0080_0400_0280, 0x0401_0022_0004_1100, 0x0002_8094_4304_2200,
    0x0002_A900_4210_8001, 0x4040_8040_0210_2701, 0x0200_C100_1020_000D, 0x004B_0010_0220_0805,
    0x0101_0004_0800_1013, 0x0001_0008_0214_0031, 0x0270_0208_0491_300C, 0x0610_0504_0020_508A,
];

fn fill_magics(rays: &[[u64; 64]; 8], rook: bool, out: &mut [Magic; 64], table: &mut Vec<u64>) {
    let magics = if rook { &ROOK_MAGICS } else { &BISHOP_MAGICS };
    for sq in 0..64 {
        let mask = if rook {
            rook_relevant(sq)
        } else {
            bishop_relevant(sq)
        };
        let bits = mask.count_ones();
        let size = 1usize << bits;
        let mut occupancies = vec![0u64; size];
        let mut attacks = vec![0u64; size];
        for i in 0..size {
            occupancies[i] = occupancy_from_index(i, mask);
            attacks[i] = if rook {
                slow_rook(rays, sq, occupancies[i])
            } else {
                slow_bishop(rays, sq, occupancies[i])
            };
        }
        let shift = 64 - bits;
        let offset = table.len() as u32;
        let magic = magics[sq];
        table.resize(table.len() + size, 0);
        for i in 0..size {
            let idx = ((occupancies[i].wrapping_mul(magic)) >> shift) as usize;
            table[offset as usize + idx] = attacks[i];
        }
        out[sq] = Magic {
            mask,
            magic,
            shift,
            offset,
        };
    }
}

#[inline]
fn magic_attacks(sq: Square, occ: u64, magics: &[Magic; 64], table: &[u64]) -> u64 {
    let m = magics[sq.index()];
    let idx = ((occ & m.mask).wrapping_mul(m.magic) >> m.shift) as usize;
    table[m.offset as usize + idx]
}

#[inline]
pub fn bishop_attacks(sq: Square, occ: u64) -> u64 {
    let t = tables();
    magic_attacks(sq, occ, &t.bishop_magic, &t.slider)
}

#[inline]
pub fn rook_attacks(sq: Square, occ: u64) -> u64 {
    let t = tables();
    magic_attacks(sq, occ, &t.rook_magic, &t.slider)
}

#[inline]
pub fn queen_attacks(sq: Square, occ: u64) -> u64 {
    bishop_attacks(sq, occ) | rook_attacks(sq, occ)
}

#[inline]
pub fn pawn_attacks(color: Color, sq: Square) -> u64 {
    tables().pawn[color.index()][sq.index()]
}

#[inline]
pub fn knight_attacks(sq: Square) -> u64 {
    tables().knight[sq.index()]
}

#[inline]
pub fn king_attacks(sq: Square) -> u64 {
    tables().king[sq.index()]
}

#[inline]
pub fn pawn_attacks_bb(color: Color, pawns: u64) -> u64 {
    let bb = Bitboard(pawns);
    if color == Color::White {
        (bb.nw() | bb.ne()).0
    } else {
        (bb.sw() | bb.se()).0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every relevant occupancy of every square must index to the ray-walked
    /// attack set. This is exhaustive: a wrong or colliding magic fails here.
    #[test]
    fn constant_magics_are_exhaustively_correct() {
        let t = tables();
        for rook in [false, true] {
            for sq in 0..64usize {
                let (m, mask) = if rook {
                    (&t.rook_magic[sq], rook_relevant(sq))
                } else {
                    (&t.bishop_magic[sq], bishop_relevant(sq))
                };
                assert_eq!(m.mask, mask);
                for index in 0..1usize << mask.count_ones() {
                    let occ = occupancy_from_index(index, mask);
                    let want = if rook {
                        slow_rook(&t.rays, sq, occ)
                    } else {
                        slow_bishop(&t.rays, sq, occ)
                    };
                    let idx = (occ.wrapping_mul(m.magic) >> m.shift) as usize;
                    assert_eq!(t.slider[m.offset as usize + idx], want, "rook={rook} sq={sq}");
                }
            }
        }
    }
}
