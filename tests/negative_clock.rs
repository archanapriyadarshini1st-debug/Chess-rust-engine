//! A negative clock must produce a move at once, not an unbounded search.
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn negative_clock_still_answers() {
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
            if line.starts_with("bestmove") {
                let _ = tx.send(line);
            }
        }
    });
    // Not a book position, so the move has to come from the search.
    writeln!(input, "position fen r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
    for go in [
        "go wtime -50 btime 1000 winc 100 binc 100",
        "go movetime -10",
    ] {
        writeln!(input, "{go}").unwrap();
        let best = rx.recv_timeout(Duration::from_secs(5));
        if best.is_err() {
            let _ = child.kill();
            panic!("no bestmove for `{go}`");
        }
    }
    writeln!(input, "quit").unwrap();
    assert!(child.wait().unwrap().success());
}
