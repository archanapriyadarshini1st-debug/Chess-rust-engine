//! An unallocatable `Hash` must not abort the engine.
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn absurd_hash_keeps_the_engine_alive() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess-rust-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let cmds = "setoption name Hash value 18446744073709551615\nisready\nsetoption name Hash value 2\ngo depth 3\n";
    child.stdin.take().unwrap().write_all(cmds.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("readyok") && text.contains("bestmove "), "{text}");
}
