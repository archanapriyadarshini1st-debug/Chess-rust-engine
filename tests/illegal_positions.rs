//! Positions that used to abort the engine must be rejected by `from_fen`, and
//! harmless inconsistencies must be repaired. Extends EXP-GP2 (PR #66, Agent GP).
use chess_rust_engine::board::{Position, START_FEN};
use chess_rust_engine::perft::perft;

fn parse(fen: &str) -> Option<Position> {
    let _ = chess_rust_engine::attacks::tables();
    Position::from_fen(fen)
}

#[test]
fn rejects_unusable_positions() {
    for fen in [
        "8/8/8/8/8/8/8/8 w - - 0 1",
        "8/8/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/8 w - - 0 1",
        "4k3/8/8/8/8/8/8/K3K3 w - - 0 1",
        "4k3/4Q3/8/8/8/8/8/4K3 w - - 0 1", // white could capture the king
        "4k3/8/8/8/8/8/8/4K2r b - - 0 1",
        "4k3/8/8/8/8/8/8/P3K3 w - - 0 1",
        "p3k3/8/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/PPPPPPPP/P7/4K3 w - - 0 1",
    ] {
        assert!(parse(fen).is_none(), "should be rejected: {fen}");
    }
}

#[test]
fn drops_castling_rights_without_king_or_rook() {
    for fen in [
        "4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1",
        "r3k3/8/8/8/8/8/8/4K2R w KQkq - 0 1",
    ] {
        let p = parse(fen).unwrap();
        // used to panic inside move generation / make
        assert!(perft(&p, 3) > 0);
    }
    let p = parse("r3k3/8/8/8/8/8/8/4K2R w KQkq - 0 1").unwrap();
    assert_eq!(p.to_fen().split_whitespace().nth(2), Some("Kq"));
}

#[test]
fn stale_en_passant_target_does_not_change_the_hash() {
    let plain = parse("4k3/8/8/3P4/8/8/8/4K3 w - - 0 1").unwrap();
    for target in ["e6", "d6", "e4", "e3", "d5", "a1"] {
        let p = parse(&format!("4k3/8/8/3P4/8/8/8/4K3 w - {target} 0 1")).unwrap();
        assert_eq!(p.hash, plain.hash, "{target}");
        assert_eq!(p.to_fen().split_whitespace().nth(3), Some("-"), "{target}");
    }
    let p = parse("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
    assert_eq!(p.to_fen().split_whitespace().nth(3), Some("d6"));
}

#[test]
fn keeps_normal_positions() {
    for fen in [
        START_FEN,
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    ] {
        assert_eq!(parse(fen).unwrap().to_fen(), fen);
    }
}

/// Found by hill-climbing: 15 white queens give 222 pseudo-legal moves and
/// aborted the engine with an out-of-bounds move list.
#[test]
fn impossible_promotion_material_is_rejected() {
    assert!(chess_rust_engine::board::Position::from_fen("2QQQ3/Q5Q1/Q7/7Q/KQ3Q2/3Q3Q/k7/2Q1Q1QQ w - - 0 1").is_none());
    // Nine queens with no pawns left is reachable and must still load.
    assert!(chess_rust_engine::board::Position::from_fen("R6R/3Q4/1Q4Q1/4Q3/2Q4Q/Q4Q2/pp1Q4/kBNN1KB1 w - - 0 1").is_some());
}
