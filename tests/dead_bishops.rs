//! Dead positions by material (FIDE 5.2.2), including same-coloured bishops.
//! Idea and first implementation: Agent BC8, PR #78.
use chess_rust_engine::board::Position;

fn dead(fen: &str) -> bool {
    Position::from_fen(fen).unwrap().is_insufficient_material()
}

#[test]
fn drawn_by_material() {
    for fen in [
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",      // bare kings
        "4k3/8/8/8/8/8/8/2B1K3 w - - 0 1",    // lone bishop
        "4k3/8/8/8/8/8/8/1N2K3 w - - 0 1",    // lone knight
        "4kb2/8/8/8/8/8/8/2B1K3 w - - 0 1",   // opposite sides, same colour
        "4k3/8/8/8/8/4B3/8/2B1K3 w - - 0 1",  // one side, both dark
        "4kb2/8/3b4/8/8/4B3/8/2B1K3 w - - 0 1", // four dark-squared bishops
    ] {
        assert!(dead(fen), "{fen}");
    }
}

#[test]
fn mate_still_possible() {
    for fen in [
        "2b1k3/8/8/8/8/8/8/2B1K3 w - - 0 1",  // bishops on different colours
        "4k3/8/8/8/8/8/8/2B1KB2 w - - 0 1",   // bishop pair
        "4k3/8/8/8/8/8/8/1NB1K3 w - - 0 1",   // bishop and knight
        "1n2k3/8/8/8/8/8/8/1N2K3 w - - 0 1",  // knight each
        "4kb2/8/8/8/8/8/8/1N2K3 w - - 0 1",   // knight against bishop
        "4k3/8/8/8/8/8/4P3/2B1K3 w - - 0 1",  // a pawn remains
    ] {
        assert!(!dead(fen), "{fen}");
    }
}
