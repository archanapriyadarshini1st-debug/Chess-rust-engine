use chess_rust_engine::{
    search::{iterative_deepening, SearchResult, ThreadData},
    time::{Limits, TimeManager},
    tt::TranspositionTable,
    Position,
};
use std::sync::Arc;

const FORCED: &str = "7k/8/5K2/6Q1/8/8/8/8 b - - 0 1";

fn run(fen: &str, limits: Limits) -> SearchResult {
    let pos = Position::from_fen(fen).unwrap();
    let white = fen.contains(" w ");
    let tm = TimeManager::new(limits, white, 0);
    let mut td = ThreadData::new(Arc::new(TranspositionTable::new(1)), Arc::new(tm));
    td.silent = true;
    iterative_deepening(&pos, &mut td, false)
}

fn clocks() -> Limits {
    Limits {
        wtime: Some(60000),
        btime: Some(60000),
        ..Limits::default()
    }
}

#[test]
fn only_reply_banks_clock_for_either_side() {
    for (fen, best) in [(FORCED, "h8h7"), ("8/8/8/8/6q1/5k2/8/7K w - - 0 1", "h1h2")] {
        let result = run(fen, clocks());
        assert_eq!(result.depth, 8);
        assert_eq!(result.best.to_uci(), best);
        assert_eq!(result.pv[0], result.best);
    }
}

#[test]
fn explicit_limits_never_take_shortcut() {
    assert_eq!(
        run(
            FORCED,
            Limits {
                depth: Some(11),
                ..clocks()
            }
        )
        .depth,
        11
    );
    for limits in [
        Limits {
            nodes: Some(10000),
            ..clocks()
        },
        Limits {
            movetime: Some(5000),
            ..clocks()
        },
        Limits {
            infinite: true,
            ..clocks()
        },
        Limits {
            btime: None,
            ..clocks()
        },
    ] {
        assert!(run(FORCED, limits).depth > 8);
    }
}

#[test]
fn multiple_replies_keep_searching() {
    // Insufficient material makes this control cheap even at the depth ceiling.
    assert!(run("7k/8/8/8/8/8/8/K7 b - - 0 1", clocks()).depth > 8);
}
