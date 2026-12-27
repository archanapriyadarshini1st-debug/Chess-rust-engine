//! SEE must not treat a pawn of the wrong colour as a recapturer.
use chess_rust_engine::board::Position;
use chess_rust_engine::movegen::legal_moves;
use chess_rust_engine::see::see_ge;
use chess_rust_engine::types::{Move, MAX_MOVES};

fn see(fen: &str, uci: &str, threshold: i32) -> bool {
    let pos = Position::from_fen(fen).expect("fen");
    let mut buf = [Move::NONE; MAX_MOVES];
    let n = legal_moves(&pos, &mut buf);
    let mv = buf[..n].iter().copied().find(|m| m.to_string() == uci).expect("legal move");
    see_ge(&pos, mv, threshold)
}

/// Rxd5 Rxd5 loses a rook for a knight. The white pawn on c6 does not attack d5,
/// but the exchange loop used to count it and report the capture as winning.
#[test]
fn pawn_behind_the_target_is_not_an_attacker() {
    let fen = "3r3k/8/2P5/3n4/8/8/8/3R3K w - - 0 1";
    assert!(!see(fen, "d1d5", 0));
}

/// Qxd5 loses the queen to the rook; the white pawn on e6 cannot "recapture".
#[test]
fn losing_queen_capture_stays_losing() {
    let fen = "3r3k/8/4P3/3p4/8/8/8/3Q3K w - - 0 1";
    assert!(!see(fen, "d1d5", 0));
}
