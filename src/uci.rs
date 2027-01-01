//! Universal Chess Interface. Reckless / Viridithas / Stockfish all speak UCI
//! over stdin/stdout; GUIs (Cute Chess, Fastchess, En Croissant) drive us.

use crate::board::{parse_uci_move, Position, START_FEN};
use crate::eval::evaluate;
use crate::perft::{divide, perft};
use crate::search::{bench, lazy_smp, ThreadData};
use crate::time::{Limits, TimeManager};
use crate::tt::TranspositionTable;
use crate::types::Color;
use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

pub const ENGINE_NAME: &str = "Chess-rust-engine";
pub const ENGINE_AUTHOR: &str = "Chess-rust-engine authors";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Tokens that end a `go searchmoves` list.
const GO_KEYWORDS: &[&str] = &[
    "searchmoves", "ponder", "wtime", "btime", "winc", "binc", "movestogo", "depth", "nodes",
    "mate", "movetime", "infinite", "perft",
];

pub struct Engine {
    pos: Position,
    moves_played: Vec<u64>,
    tt: Arc<TranspositionTable>,
    hash_mb: usize,
    overhead_ms: u64,
    threads: usize,
}

impl Engine {
    pub fn new() -> Engine {
        Engine {
            pos: Position::startpos(),
            moves_played: Vec::new(),
            tt: Arc::new(TranspositionTable::new(16)),
            hash_mb: 16,
            overhead_ms: 20,
            threads: 1,
        }
    }

    fn reset_hist(&mut self) {
        self.moves_played.clear();
    }

    fn apply_uci_moves(&mut self, moves: &[&str]) {
        for tok in moves {
            // Moves after a bad one belong to a different game; stop there
            // instead of applying them to the wrong position.
            let Some(mv) = parse_uci_move(&self.pos, tok) else {
                println!("info string illegal move ignored, with all after it: {tok}");
                break;
            };
            // Search pushes the root itself; store only its predecessors.
            self.moves_played.push(self.pos.hash);
            self.pos.make(mv);
        }
    }
}

/// A clock value from `go`. Some GUIs report a negative remaining time once a
/// flag has fallen; that means "no time left", not "no clock" (which would make
/// the search run until `stop`).
fn clock_ms(s: &str) -> Option<u64> {
    s.parse::<i64>().ok().map(|v| v.max(0) as u64)
}

pub fn run() {
    let mut engine = Engine::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    // Pre-init attack tables so `isready` is instant.
    let _ = crate::attacks::tables();
    let mut search_job: Option<(Arc<TimeManager>, JoinHandle<()>)> = None;
    // Learned move-ordering tables survive between `go` commands of one game.
    let persist: Arc<Mutex<Option<Box<ThreadData>>>> = Arc::new(Mutex::new(None));

    let helpers: Arc<Mutex<Vec<Box<ThreadData>>>> = Arc::new(Mutex::new(Vec::new()));

    fn wait_search(job: &mut Option<(Arc<TimeManager>, JoinHandle<()>)>) {
        if let Some((tm, handle)) = job.take() {
            tm.release();
            let _ = handle.join();
        }
    }

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(cmd) = parts.next() else { continue };
        match cmd {
            "uci" => {
                println!("id name {} {}", ENGINE_NAME, ENGINE_VERSION);
                println!("id author {}", ENGINE_AUTHOR);
                println!("option name Hash type spin default 16 min 1 max 65536");
                println!("option name Threads type spin default 1 min 1 max 256");
                println!("option name MoveOverhead type spin default 20 min 0 max 5000");
                println!("option name Clear Hash type button");
                println!("option name UseNNUE type check default true");
                for line in crate::params::uci_options() {
                    println!("{}", line);
                }
                println!("uciok");
            }
            "isready" => {
                let _ = crate::attacks::tables();
                println!("readyok");
            }
            "ucinewgame" => {
                wait_search(&mut search_job);
                engine.tt.clear();
                *persist.lock().unwrap() = None;
                helpers.lock().unwrap().clear();
                engine.pos = Position::startpos();
                engine.reset_hist();
            }
            "setoption" => {
                let toks: Vec<&str> = line.split_whitespace().collect();
                // setoption name Hash value 128
                if let Some(name_i) = toks.iter().position(|&t| t == "name") {
                    // Only a `value` after `name` separates the two; one before
                    // it used to produce an inverted slice and abort.
                    let value_i = toks[name_i + 1..]
                        .iter()
                        .position(|&t| t == "value")
                        .map(|i| name_i + 1 + i);
                    let name = if let Some(v) = value_i {
                        toks[name_i + 1..v].join(" ")
                    } else {
                        toks[name_i + 1..].join(" ")
                    };
                    let value = value_i.map(|v| toks[v + 1..].join(" "));
                    match name.as_str() {
                        "Hash" => {
                            if let Some(v) = value.and_then(|s| s.parse::<usize>().ok()) {
                                match TranspositionTable::try_new(v.min(65536)) {
                                    Some(tt) => {
                                        engine.hash_mb = v.min(65536);
                                        engine.tt = Arc::new(tt);
                                    }
                                    None => println!(
                                        "info string cannot allocate {v} MB hash, keeping {} MB",
                                        engine.hash_mb
                                    ),
                                }
                            }
                        }
                        "Threads" => {
                            if let Some(v) = value.and_then(|s| s.trim().parse::<usize>().ok()) {
                                wait_search(&mut search_job);
                                engine.threads = v.clamp(1, 256);
                                helpers.lock().unwrap().clear();
                            }
                        }
                        "MoveOverhead" => {
                            if let Some(v) = value.and_then(|s| s.parse().ok()) {
                                engine.overhead_ms = v;
                            }
                        }
                        "Clear Hash" => engine.tt.clear(),
                        "UseNNUE" => {
                            if let Some(v) = value {
                                crate::nnue::set_enabled(v.eq_ignore_ascii_case("true"));
                            }
                        }
                        other => {
                            // Search tunables (src/params.rs). Unknown names are ignored per UCI.
                            if let Some(v) = value.and_then(|s| s.trim().parse::<i32>().ok()) {
                                crate::params::set(other, v);
                            }
                        }
                    }
                }
            }
            "params" => {
                // OpenBench-style SPSA spec: name, int, default, min, max, c_end, r_end
                for line in crate::params::spsa_spec() {
                    println!("{}", line);
                }
            }
            "position" => {
                wait_search(&mut search_job);
                let rest: Vec<&str> = line.split_whitespace().skip(1).collect();
                if rest.is_empty() {
                    continue;
                }
                let (fen, moves_at) = if rest[0] == "startpos" {
                    let m = rest.iter().position(|&t| t == "moves");
                    (START_FEN.to_string(), m)
                } else if rest[0] == "fen" {
                    let m = rest.iter().position(|&t| t == "moves");
                    let end = m.unwrap_or(rest.len());
                    (rest[1..end].join(" "), m)
                } else {
                    continue;
                };
                if let Some(p) = Position::from_fen(&fen) {
                    engine.pos = p;
                    engine.reset_hist();
                    if let Some(mi) = moves_at {
                        engine.apply_uci_moves(&rest[mi + 1..]);
                    }
                } else {
                    println!("info string invalid position ignored: {fen}");
                }
            }
            "go" => {
                wait_search(&mut search_job);
                let rest: Vec<&str> = line.split_whitespace().skip(1).collect();
                let mut limits = Limits::default();
                let mut perft_only = false;
                let mut search_moves = Vec::new();
                let mut i = 0;
                while i < rest.len() {
                    match rest[i] {
                        "wtime" if i + 1 < rest.len() => {
                            limits.wtime = clock_ms(rest[i + 1]);
                            i += 2;
                        }
                        "btime" if i + 1 < rest.len() => {
                            limits.btime = clock_ms(rest[i + 1]);
                            i += 2;
                        }
                        "winc" if i + 1 < rest.len() => {
                            limits.winc = rest[i + 1].parse().unwrap_or(0);
                            i += 2;
                        }
                        "binc" if i + 1 < rest.len() => {
                            limits.binc = rest[i + 1].parse().unwrap_or(0);
                            i += 2;
                        }
                        "movestogo" if i + 1 < rest.len() => {
                            limits.movestogo = rest[i + 1].parse().ok();
                            i += 2;
                        }
                        "depth" if i + 1 < rest.len() => {
                            limits.depth = rest[i + 1].parse().ok();
                            i += 2;
                        }
                        "nodes" if i + 1 < rest.len() => {
                            limits.nodes = rest[i + 1].parse().ok();
                            i += 2;
                        }
                        "movetime" if i + 1 < rest.len() => {
                            limits.movetime = clock_ms(rest[i + 1]);
                            i += 2;
                        }
                        "searchmoves" => {
                            i += 1;
                            // The list runs to the next `go` keyword; anything
                            // that is not a legal move is skipped.
                            while i < rest.len() && !GO_KEYWORDS.contains(&rest[i]) {
                                search_moves.extend(parse_uci_move(&engine.pos, rest[i]));
                                i += 1;
                            }
                        }
                        "infinite" => {
                            limits.infinite = true;
                            i += 1;
                        }
                        "perft" if i + 1 < rest.len() => {
                            let d: u32 = rest[i + 1].parse().unwrap_or(1);
                            let start = std::time::Instant::now();
                            let n = perft(&engine.pos, d);
                            let ms = start.elapsed().as_millis().max(1);
                            println!();
                            println!(
                                "info string perft {} = {} ({:.3} Mnps)",
                                d,
                                n,
                                n as f64 / ms as f64 / 1000.0
                            );
                            i = rest.len();
                            perft_only = true;
                        }
                        _ => i += 1,
                    }
                }
                // Every real `go` must be answered, so `depth 0` searches depth 1.
                limits.depth = limits.depth.map(|d| d.max(1));
                if perft_only {
                    let _ = stdout.flush();
                    continue;
                }
                let use_book = limits.wtime.is_some()
                    || limits.btime.is_some()
                    || limits.movetime.is_some();
                // `infinite` is analysis: always search, never answer from the book.
                let infinite = limits.infinite;
                let tm = Arc::new(TimeManager::new(
                    limits,
                    engine.pos.side == Color::White,
                    engine.overhead_ms,
                ));
                let reused = persist.lock().unwrap().take();
                let mut td = match reused {
                    Some(mut b) => {
                        b.prepare(engine.tt.clone(), tm.clone());
                        b
                    }
                    None => Box::new(ThreadData::new(engine.tt.clone(), tm.clone())),
                };
                td.hash_hist = engine.moves_played.clone();
                td.root_filter = search_moves;
                let pos = engine.pos;
                let tm_for_job = tm.clone();
                let tm_wait = tm.clone();
                let persist_job = persist.clone();
                let helpers_job = helpers.clone();
                let n_helpers = engine.threads - 1;
                let handle = thread::spawn(move || {
                    let mut helpers = helpers_job.lock().unwrap();
                    while helpers.len() < n_helpers {
                        helpers.push(Box::new(ThreadData::new(td.tt.clone(), td.time.clone())));
                    }
                    let res = lazy_smp(&pos, &mut td, &mut helpers, use_book);
                    drop(helpers);
                    *persist_job.lock().unwrap() = Some(td);
                    // UCI: no `bestmove` for `go infinite` before `stop`, even if
                    // the search has nothing left to do (mate, maximum depth).
                    while infinite && !tm_wait.released() {
                        thread::sleep(std::time::Duration::from_millis(2));
                    }
                    println!("bestmove {}", res.best);
                    let _ = io::stdout().flush();
                });
                search_job = Some((tm_for_job, handle));
            }
            "stop" => {
                if let Some((tm, _)) = &search_job {
                    tm.release();
                }
            }
            "quit" => {
                wait_search(&mut search_job);
                break;
            }
            "d" => print!("{}", engine.pos.display()),
            "eval" => {
                let e = evaluate(&engine.pos);
                println!("info string eval {} cp (side to move)", e);
                println!(
                    "info string eval_hce {} eval_nnue {}",
                    crate::eval::evaluate_hce(&engine.pos),
                    crate::nnue::evaluate(&engine.pos).map_or("none".to_string(), |v| v.to_string())
                );
            }
            "perft" => {
                let d: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                let start = std::time::Instant::now();
                let n = perft(&engine.pos, d);
                println!("info string perft {} nodes {} time {} ms", d, n, start.elapsed().as_millis());
            }
            "divide" => {
                let d: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                divide(&engine.pos, d);
            }
            "bench" => {
                let d: i32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(8);
                let _ = bench(d);
            }
            "compiler" => {
                println!(
                    "info string rustc {} target {} opt-level 3 lto",
                    option_env!("RUSTC_VERSION").unwrap_or("unknown"),
                    std::env::consts::ARCH
                );
            }
            _ => {}
        }
        let _ = stdout.flush();
    }
    wait_search(&mut search_job);
}

/// `stop` while searching requires a non-blocking stdin. Spawn a helper that
/// only watches for stop/quit when we later add Lazy SMP. Kept for the API.
#[allow(dead_code)]
fn spawn_stop_watcher(tm: Arc<TimeManager>) {
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            match line.trim() {
                "stop" => tm.request_stop(),
                "quit" => {
                    tm.request_stop();
                    break;
                }
                _ => {}
            }
        }
    });
}
