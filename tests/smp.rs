//! Lazy SMP through the real UCI loop: legal answer, clean stop, quit.
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn threads_stop_cleanly_and_answer() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess-rust-engine"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut best = || loop {
        let l = out.next().unwrap().unwrap();
        if let Some(m) = l.strip_prefix("bestmove ") { return m.to_string(); }
    };
    writeln!(input, "setoption name Threads value 4\nposition fen 6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1\ngo depth 8").unwrap();
    assert_eq!(best(), "a1a8");
    for _ in 0..5 {
        writeln!(input, "ucinewgame\nposition startpos\ngo infinite").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(60));
        writeln!(input, "stop").unwrap();
        assert_eq!(best().len(), 4);
    }
    writeln!(input, "setoption name Threads value 1\ngo depth 5\n").unwrap();
    assert_eq!(best().len(), 4);
    writeln!(input, "quit").unwrap();
    assert!(child.wait().unwrap().success());
}
