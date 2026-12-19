use chess_rust_engine::board::Position;
use chess_rust_engine::search::{iterative_deepening, ThreadData};
use chess_rust_engine::time::{Limits, TimeManager};
use chess_rust_engine::tt::TranspositionTable;
use std::sync::Arc;

fn search(fen: &str, depth: i32) -> (String, i32) {
    let _ = chess_rust_engine::attacks::tables();
    let pos = Position::from_fen(fen).expect("fen");
    let tt = Arc::new(TranspositionTable::new(1));
    let limits = Limits {
        depth: Some(depth),
        ..Default::default()
    };
    let tm = Arc::new(TimeManager::new(limits, true, 0));
    let mut td = ThreadData::new(tt, tm);
    td.silent = true;
    let r = iterative_deepening(&pos, &mut td, false);
    (r.best.to_uci(), r.score)
}

#[test]
fn bishop_only_dead_material() {
    for fen in [
        "4b3/1K6/8/1B6/8/k7/8/8 b - - 0 1",
        "3b4/6K1/8/6B1/8/7k/8/8 w - - 0 1",
        "4k3/8/8/8/8/2B5/1B6/B3K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/2N1K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
    ] {
        assert!(
            Position::from_fen(fen).unwrap().is_insufficient_material(),
            "{fen}"
        );
    }
}

#[test]
fn do_not_confuse_unforced_mate_with_impossible_mate() {
    for fen in [
        "4k3/8/8/8/8/8/8/2BBK3 w - - 0 1",
        "4k3/8/8/8/8/8/8/2BbK3 w - - 0 1",
        "4k3/8/8/8/8/8/8/2NNK3 w - - 0 1",
        "4k3/8/8/8/8/8/8/2BnK3 w - - 0 1",
        "4k3/8/8/8/8/8/1B6/B2NK3 w - - 0 1",
        "4k3/8/8/8/8/8/1BP5/B3K3 w - - 0 1",
    ] {
        assert!(
            !Position::from_fen(fen).unwrap().is_insufficient_material(),
            "{fen}"
        );
    }
}

#[test]
fn forced_capture_enters_dead_material() {
    // Kxb7 is the only evasion. It removes the last non-bishop, the queen.
    for depth in 1..=5 {
        let (best, score) = search("1K2b3/1q6/8/1B6/8/k7/8/8 w - - 0 1", depth);
        assert_eq!(best, "b8b7");
        assert_eq!(score, 0, "depth {depth}");
    }
}

#[test]
fn two_same_colour_bishops_do_not_win_after_forced_queen_capture() {
    for depth in 1..=5 {
        let (best, score) = search("B3K2k/4q3/8/1B6/8/8/8/8 w - - 0 1", depth);
        assert_eq!(best, "e8e7");
        assert_eq!(score, 0, "depth {depth}");
    }
}

#[test]
fn lk7_horizon_captures_with_and_without_check() {
    // Agent LK7's fixtures. Do not require a particular move in tied draws.
    for suffix in ["1r6/K1B5", "8/KrB5"] {
        let dead = format!("5b1k/8/8/8/8/8/{suffix} w - - 0 1");
        assert_eq!(search(&dead, 1).1, 0, "{dead}");
        // Moving f8 to e8 changes bishop colour. KxR no longer guarantees
        // dead material; avoid pinning a tunable evaluation to a cp value.
        let live = format!("4b2k/8/8/8/8/8/{suffix} w - - 0 1");
        let mut pos = Position::from_fen(&live).unwrap();
        let capture = if suffix.starts_with('1') {
            "a1b2"
        } else {
            "a1b1"
        };
        let mv = chess_rust_engine::board::parse_uci_move(&pos, capture).unwrap();
        pos.make(mv);
        assert!(!pos.is_insufficient_material(), "{live}");
    }
}
