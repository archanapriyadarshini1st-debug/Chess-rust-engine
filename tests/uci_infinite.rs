//! `go infinite` must not send `bestmove` before `stop`, and must search rather
//! than answer from the opening book.
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn infinite_waits_for_stop() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess-rust-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let out = BufReader::new(child.stdout.take().unwrap());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in out.lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let lines_for = |ms: u64| {
        let mut seen = Vec::new();
        let end = std::time::Instant::now() + Duration::from_millis(ms);
        while let Ok(l) = rx.recv_timeout(end.saturating_duration_since(std::time::Instant::now())) {
            seen.push(l);
        }
        seen
    };
    for threads in [1, 3] {
        for position in [
            "startpos",                                  // in the book
            "fen 4k3/8/8/8/8/8/8/4K3 w - - 0 1",         // reaches maximum depth at once
            "fen 7k/6Q1/6K1/8/8/8/8/8 b - - 0 1",        // checkmated
        ] {
            writeln!(input, "setoption name Threads value {threads}\nposition {position}\ngo infinite").unwrap();
            let early = lines_for(700);
            assert!(!early.iter().any(|l| l.starts_with("bestmove")), "{position}: {early:?}");
            assert!(!early.iter().any(|l| l.contains("string book")), "{position} used the book");
            writeln!(input, "isready\nstop").unwrap();
            let after = lines_for(1500);
            assert!(after.iter().any(|l| l == "readyok"), "{after:?}");
            assert_eq!(after.iter().filter(|l| l.starts_with("bestmove")).count(), 1, "{after:?}");
        }
    }
    // A new position ends an infinite search too, and EOF must not hang.
    writeln!(input, "go infinite\nposition startpos\ngo depth 3").unwrap();
    assert_eq!(lines_for(1500).iter().filter(|l| l.starts_with("bestmove")).count(), 2);
    writeln!(input, "go infinite").unwrap();
    drop(input);
    lines_for(1500);
    // stdout closes a moment before the process can be reaped, so a single `try_wait` races.
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    let mut status = child.try_wait().unwrap();
    while status.is_none() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
        status = child.try_wait().unwrap();
    }
    if status.is_none() {
        let _ = child.kill();
    }
    assert!(status.is_some_and(|s| s.success()), "engine did not exit cleanly after EOF: {status:?}");
}
