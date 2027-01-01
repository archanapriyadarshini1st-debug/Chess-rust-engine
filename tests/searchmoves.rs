//! `go searchmoves` restricts the root, and only for that search.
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

const KIWIPETE: &str =
    "position fen r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

fn best(out: &str) -> Vec<&str> {
    out.lines()
        .filter_map(|l| l.strip_prefix("bestmove "))
        .collect()
}

#[test]
fn only_listed_moves_are_played_in_either_argument_order() {
    for go in [
        "go searchmoves a2a3 depth 6",
        "go depth 6 searchmoves a2a3",
        "go searchmoves zzzz a2a3 depth 6",
    ] {
        assert_eq!(best(&run(&format!("{KIWIPETE}\n{go}"))), ["a2a3"], "{go}");
    }
    let two = run(&format!("{KIWIPETE}\ngo depth 6 searchmoves a2a3 g2g3"));
    assert!(["a2a3", "g2g3"].contains(&best(&two)[0]), "{two}");
}

#[test]
fn restriction_holds_with_helper_threads_and_over_the_book() {
    let smp = run(&format!(
        "setoption name Threads value 4\n{KIWIPETE}\ngo depth 7 searchmoves a2a3"
    ));
    assert_eq!(best(&smp), ["a2a3"], "{smp}");
    // The start position is in the built-in book (d2d4); a clock enables it.
    let book = run("position startpos\ngo movetime 200 searchmoves a2a3");
    assert_eq!(best(&book), ["a2a3"], "{book}");
}

#[test]
fn next_search_is_unrestricted() {
    let out = run(&format!(
        "{KIWIPETE}\ngo depth 6 searchmoves a2a3\nisready\ngo depth 6"
    ));
    let b = best(&out);
    assert_eq!(b.len(), 2, "{out}");
    assert_ne!(b[1], "a2a3", "{out}");
}
