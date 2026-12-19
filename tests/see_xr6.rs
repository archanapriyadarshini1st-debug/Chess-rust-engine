use chess_rust_engine::{board::parse_uci_move, see::see_ge, Position};

// A knight takes a pawn and can be retaken by a knight. Only the pawn
// on the correct rank can recover that knight. Check the exact SEE boundary.
fn check(fen: &str, capture: &str, value: i32) {
    let pos = Position::from_fen(fen).unwrap();
    let mv = parse_uci_move(&pos, capture).unwrap();
    assert!(see_ge(&pos, mv, value), "{fen} {capture} below {value}");
    assert!(!see_ge(&pos, mv, value + 1), "{fen} {capture} above {value}");
    assert_eq!(see_ge(&pos, mv, 0), value >= 0);
}

#[test]
fn white_cannot_recapture_backwards() {
    check("7k/8/8/2P2n2/3p4/5N2/8/K7 w - - 0 1", "f3d4", -200);
}

#[test]
fn black_cannot_recapture_backwards() {
    check("k7/8/5n2/3P4/2p2N2/8/8/7K b - - 0 1", "f6d5", -200);
}

#[test]
fn genuine_pawn_recaptures_remain() {
    check("7k/8/8/5n2/3p4/2P2N2/8/K7 w - - 0 1", "f3d4", 100);
    check("k7/8/2p2n2/3P4/5N2/8/8/7K b - - 0 1", "f6d5", 100);
}

#[test]
fn no_defender() {
    check("7k/8/8/5n2/3p4/5N2/8/K7 w - - 0 1", "f3d4", -200);
}

#[test]
fn rh5_negative_pruning_threshold() {
    // RH5, issue #1: after ...cxd4 only e3 can recover the pawn.
    for (fen, expected) in [
        ("7k/8/8/2p1P3/3p4/5N2/8/K7 w - - 0 1", false),
        ("7k/8/8/2p5/3p4/4PN2/8/K7 w - - 0 1", true),
    ] {
        let pos = Position::from_fen(fen).unwrap();
        let mv = parse_uci_move(&pos, "f3d4").unwrap();
        assert_eq!(see_ge(&pos, mv, -150), expected);
    }
}
