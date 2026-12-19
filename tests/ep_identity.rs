use chess_rust_engine::{board::parse_uci_move, movegen::legal_moves, types::MAX_MOVES, Move, Position};

fn verify(fen: &str, expected: usize) {
    let p = Position::from_fen(fen).unwrap();
    assert_eq!(p.to_fen(), fen, "raw EP target must round-trip");
    let mut fields: Vec<_> = fen.split_whitespace().collect();
    fields[3] = "-";
    let no_ep = Position::from_fen(&fields.join(" ")).unwrap();
    let mut list = [Move::NONE; MAX_MOVES];
    let n = legal_moves(&p, &mut list);
    assert_eq!(list[..n].iter().filter(|m| m.is_ep()).count(), expected);
    assert_eq!(p.hash != no_ep.hash, expected > 0, "{fen}");
    for &mv in &list[..n] {
        let mut child = p;
        child.make(mv);
        assert_eq!(child.hash, Position::from_fen(&child.to_fen()).unwrap().hash);
    }
}

#[test]
fn file_pin() { verify("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", 0); }
#[test]
fn horizontal_discovery() { verify("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1", 0); }
#[test]
fn one_of_two_pawns_is_pinned() { verify("k3r3/8/8/2PpP3/8/8/8/4K3 w - d6 0 1", 1); }
#[test]
fn capture_checking_pawn() { verify("k7/8/8/3pP3/4K3/8/8/8 w - d6 0 1", 1); }
#[test]
fn black_can_capture_both_ways() { verify("4k3/8/8/8/2pPp3/8/8/4K3 b - d3 0 1", 2); }
#[test]
fn phantom_target_and_reversible_cycle() {
    let mut p = Position::startpos();
    p.make(parse_uci_move(&p, "e2e4").unwrap());
    let key = p.hash;
    assert!(p.to_fen().contains(" e3 "));
    for mv in ["g8f6", "g1f3", "f6g8", "f3g1"] {
        p.make(parse_uci_move(&p, mv).unwrap());
        assert_eq!(p.hash, Position::from_fen(&p.to_fen()).unwrap().hash);
    }
    assert_eq!(p.hash, key);
}
