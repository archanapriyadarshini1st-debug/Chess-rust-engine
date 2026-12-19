//! Exercise the real UCI history path, including the first known position.
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn probe(clock: u8, cycles: usize) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess-rust-engine"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let input = child.stdin.as_mut().unwrap();
    let prior = "f6f7 h8h7 f7f6 h7h8 ".repeat(cycles);
    writeln!(input, "position fen 7k/8/5K2/6Q1/8/8/8/8 w - - {clock} 2 moves {prior}f6f7 h8h7 f7f6\ngo depth 6").unwrap();
    let mut info = String::new();
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let line = line.unwrap();
        if line.starts_with("bestmove") { break; }
        if line.starts_with("info depth 6 ") { info = line; }
    }
    writeln!(input, "quit").unwrap();
    assert!(child.wait().unwrap().success());
    info
}

#[test]
fn forced_return_is_not_claimable_on_second_occurrence() {
    for clock in [0, 1] {
        let line = probe(clock, 0);
        assert!(line.contains("score mate -1 ") && line.contains("h7h8 g5g7"), "{line}");
    }
}

#[test]
fn forced_return_is_claimable_on_third_occurrence() {
    for clock in [0, 1] {
        let line = probe(clock, 1);
        assert!(line.contains("score cp 0 "), "{line}");
    }
}
