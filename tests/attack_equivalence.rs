//! Differential tests for the attack queries (EXP-VX1). The digests were recorded on main
//! 7694661 before `attacked_by` and `see_ge` were optimised; they pin both to the same
//! answers over a large set of positions reached by seeded random play.

use chess_rust_engine::board::Position;
use chess_rust_engine::movegen::legal_moves;
use chess_rust_engine::see::see_ge;
use chess_rust_engine::types::{Color, Move, Square, MAX_MOVES};

const SEEDS: &[&str] = &[
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1",
    "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1",
    "8/1q2r1b1/2k2n2/3pP3/2B1Q3/5N2/1K2R3/6B1 w - d6 0 1",
    "4k3/1r1q1r2/2bpnp2/3rP3/2PNPB2/1B1R4/3Q4/3RK3 w - - 0 1",
];

fn mix(h: &mut u64, v: u64) {
    *h = (*h ^ v).wrapping_mul(0x100_0000_01B3);
}

#[test]
fn attack_queries_match_reference_digests() {
    let mut rng = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let (mut atk, mut see) = (0xCBF2_9CE4_8422_2325u64, 0xCBF2_9CE4_8422_2325u64);
    let (mut positions, mut see_calls, mut see_true) = (0u64, 0u64, 0u64);
    for fen in SEEDS {
        let start = Position::from_fen(fen).expect("seed fen");
        for _game in 0..400 {
            let mut pos = start;
            for _ply in 0..80 {
                positions += 1;
                for sq in 0..64u8 {
                    for by in [Color::White, Color::Black] {
                        let got = pos.attacked_by(Square(sq), by);
                        // Independent of the optimised path: the full attacker set.
                        assert_eq!(got, pos.attackers_to(Square(sq), pos.occ(), by) != 0);
                        mix(&mut atk, got as u64);
                    }
                }
                let mut list = [Move::NONE; MAX_MOVES];
                let n = legal_moves(&pos, &mut list);
                if n == 0 {
                    break;
                }
                for &mv in &list[..n] {
                    for th in [-900, -300, -100, -1, 0, 1, 100, 300, 500, 900] {
                        let r = see_ge(&pos, mv, th);
                        see_calls += 1;
                        see_true += r as u64;
                        mix(&mut see, r as u64);
                    }
                }
                pos.make(list[(next() % n as u64) as usize]);
            }
        }
    }
    println!("positions={positions} see_calls={see_calls} see_true={see_true} atk={atk:#018x} see={see:#018x}");
    assert_eq!((atk, see), (ATK_DIGEST, SEE_DIGEST));
}

const ATK_DIGEST: u64 = 0x5a2b_e557_cbac_61b8;
const SEE_DIGEST: u64 = 0x9b1b_74f5_bbc1_4310;
