//! `go nodes N` bounds the whole search, not only the main thread.
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn node_limit_covers_all_threads() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess-rust-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let cmds = "setoption name Threads value 4\nposition fen r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1\ngo nodes 200000\n";
    let mut input = child.stdin.take().unwrap();
    input.write_all(cmds.as_bytes()).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(3));
    input.write_all(b"quit\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let nodes: u64 = text
        .lines()
        .filter_map(|l| l.split(" nodes ").nth(1)?.split(' ').next()?.parse().ok())
        .max()
        .unwrap();
    assert!(nodes < 260_000, "{nodes}");
    assert!(text.contains("bestmove "));
}
