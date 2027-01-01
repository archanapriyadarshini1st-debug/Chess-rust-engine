//! Malformed or unusual UCI input must neither abort the engine nor leave a
//! `go` unanswered.
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Feed `script` then `quit`; panic if the engine aborts or hangs.
fn run(script: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess-rust-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "{script}\nquit").unwrap();
    drop(input);
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            panic!("engine hung on: {script}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "engine aborted on: {script}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn value_before_name_does_not_abort() {
    for line in ["setoption value 1 name Hash", "setoption value name", "setoption name"] {
        assert!(run(&format!("{line}\nisready")).contains("readyok"));
    }
}

#[test]
fn non_ascii_move_token_does_not_abort() {
    for tok in ["a\u{e9}e4", "e\u{e9}2e4", "\u{265e}f3g1"] {
        let out = run(&format!("position startpos moves {tok}\nisready"));
        assert!(out.contains("readyok"));
    }
}

#[test]
fn moves_after_an_illegal_one_are_not_applied() {
    let out = run("position startpos moves e2e4 zzzz e7e5\nd");
    assert!(out.contains("fen: rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b "), "{out}");
}

#[test]
fn go_depth_zero_and_negative_still_search() {
    for d in ["0", "-1"] {
        let out = run(&format!("position startpos\ngo depth {d}"));
        assert!(out.contains("info depth 1 "), "{out}");
        assert!(out.contains("bestmove "), "{out}");
    }
}

#[test]
fn go_perft_prints_a_count_and_no_bestmove() {
    let out = run("position startpos\ngo perft 3");
    assert!(out.contains("8902") && !out.contains("bestmove"), "{out}");
}
