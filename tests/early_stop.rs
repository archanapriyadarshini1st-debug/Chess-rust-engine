//! A `stop` (or a node limit) that lands before depth 1 has finished must not make the
//! engine play the first move in its list.

use chess_rust_engine::search::{iterative_deepening, ThreadData};
use chess_rust_engine::time::{Limits, TimeManager};
use chess_rust_engine::tt::TranspositionTable;
use chess_rust_engine::Position;
use std::sync::Arc;

fn best_move(fen: &str, limits: Limits, stop_first: bool) -> String {
    let pos = Position::from_fen(fen).unwrap();
    let tm = Arc::new(TimeManager::new(limits, true, 0));
    if stop_first {
        tm.request_stop();
    }
    let mut td = ThreadData::new(Arc::new(TranspositionTable::new(1)), tm);
    td.silent = true;
    iterative_deepening(&pos, &mut td, false).best.to_uci()
}

/// White wins the queen with Rxd5.
const HANGING_QUEEN: &str = "4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1";

#[test]
fn stop_already_pending_still_completes_depth_one() {
    assert_eq!(best_move(HANGING_QUEEN, Limits::default(), true), "d1d5");
}

#[test]
fn one_node_limit_still_completes_depth_one() {
    let limits = Limits { nodes: Some(1), ..Limits::default() };
    assert_eq!(best_move(HANGING_QUEEN, limits, false), "d1d5");
}
