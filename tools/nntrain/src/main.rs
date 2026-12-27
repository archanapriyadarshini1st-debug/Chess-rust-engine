//! NextGen NNUE data converter + CPU trainer.
//!
//! Data: Lichess/chess-position-evaluations (CC0-1.0), Stockfish evals, White POV.
//! Net:  (KB x 768, horizontally mirrored) -> H x2 -> 8 output buckets, squared clipped ReLU.
//! No game results exist in this data, so the target is the eval only (no invented WDL).
//!
//!   nntrain convert <out.bin> <shard.parquet>...
//!   nntrain train <H> <minutes> <out.nnue> <data.bin>...
use arrow::array::{Array, Int64Array, StringArray};
use chess_rust_engine::board::Position;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use std::io::{Read, Write};
use std::time::Instant;

const KB: usize = 4;
const OB: usize = 8;
const REC: usize = 28;
const MIN_DEPTH: i64 = 18;
const MAX_CP: i64 = 2500;

fn king_bucket(k: usize) -> usize {
    let (r, f) = (k / 8, k % 8);
    if r == 0 { if f < 2 { 0 } else { 1 } } else if r < 3 { 2 } else { 3 }
}

#[derive(Default)]
struct Group { fen: String, best: Option<(i64, i64, String)>, mate_only: bool }

fn encode(g: &Group) -> Option<[u8; REC]> {
    let (cp, depth, mv) = g.best.as_ref()?;
    if *depth < MIN_DEPTH || cp.abs() > MAX_CP { return None; }
    let fen = format!("{} 0 1", g.fen.split(' ').take(4).collect::<Vec<_>>().join(" "));
    let wtm = g.fen.split(' ').nth(1) == Some("w");
    let pos = Position::from_fen(&fen)?;
    if pos.in_check() { return None; }
    let m = mv.as_bytes();
    if m.len() != 4 { return None; }
    let sq = |a: u8, b: u8| -> usize { ((b.wrapping_sub(b'1')) as usize & 7) * 8 + (a.wrapping_sub(b'a') as usize & 7) };
    let (from, to) = (sq(m[0], m[1]), sq(m[2], m[3]));
    let mut board = [255u8; 64];
    for (ri, row) in g.fen.split(' ').next()?.split('/').enumerate() {
        let mut f = 0;
        for c in row.chars() {
            if let Some(d) = c.to_digit(10) { f += d as usize; continue; }
            let t = "PNBRQKpnbrqk".find(c)?;
            if f > 7 || ri > 7 { return None; }
            board[(7 - ri) * 8 + f] = t as u8;
            f += 1;
        }
    }
    // quiet filter: best move is not a capture (incl. en passant)
    if board[to] != 255 && board[from] != 255 && (board[from] < 6) != (board[to] < 6) { return None; }
    if (board[from] == 0 || board[from] == 6) && from % 8 != to % 8 { return None; }
    let mut r = [0u8; REC];
    let mut occ = 0u64;
    let mut n = 0;
    let mut kings = 0;
    for s in 0..64 {
        let p = board[s];
        if p == 255 { continue; }
        if n >= 32 { return None; }
        occ |= 1 << s;
        r[8 + n / 2] |= p << (4 * (n % 2));
        if p % 6 == 5 { kings += 1; }
        n += 1;
    }
    if kings != 2 { return None; }
    r[..8].copy_from_slice(&occ.to_le_bytes());
    r[24] = !wtm as u8;
    let stm = if wtm { *cp } else { -*cp };
    r[25..27].copy_from_slice(&(stm as i16).to_le_bytes());
    Some(r)
}

fn convert(out: &str, files: &[String]) {
    let w = std::sync::Mutex::new(std::io::BufWriter::new(std::fs::File::create(out).unwrap()));
    let total = std::sync::atomic::AtomicU64::new(0);
    std::thread::scope(|s| {
        for path in files {
            let (w, total) = (&w, &total);
            s.spawn(move || {
                let file = std::fs::File::open(path).unwrap();
                let builder = ParquetRecordBatchReaderBuilder::try_new(file).unwrap();
                let names = ["fen", "line", "depth", "cp", "mate"];
                let idx: Vec<usize> = names.iter().map(|n| builder.schema().index_of(n).unwrap()).collect();
                let mask = parquet::arrow::ProjectionMask::roots(builder.parquet_schema(), idx);
                let reader = builder.with_projection(mask).with_batch_size(8192).build().unwrap();
                let mut g = Group::default();
                let mut buf = Vec::with_capacity(1 << 20);
                let mut kept = 0u64;
                let flush = |g: &Group, buf: &mut Vec<u8>, kept: &mut u64| {
                    if let Some(r) = encode(g) { buf.extend_from_slice(&r); *kept += 1; }
                    if buf.len() >= (1 << 20) - REC { w.lock().unwrap().write_all(buf).unwrap(); buf.clear(); }
                };
                for batch in reader {
                    let b = batch.unwrap();
                    let s_col = |n: &str| b.column_by_name(n).unwrap().as_any().downcast_ref::<StringArray>().expect("utf8 column").clone();
                    let i_col = |n: &str| {
                        let c = arrow::compute::cast(b.column_by_name(n).unwrap(), &arrow::datatypes::DataType::Int64).unwrap();
                        c.as_any().downcast_ref::<Int64Array>().unwrap().clone()
                    };
                    let (fen, line) = (s_col("fen"), s_col("line"));
                    let (depth, cp) = (i_col("depth"), i_col("cp"));
                    for i in 0..b.num_rows() {
                        let f = fen.value(i);
                        if f != g.fen {
                            if !g.fen.is_empty() { flush(&g, &mut buf, &mut kept); }
                            g = Group { fen: f.to_string(), best: None, mate_only: false };
                        }
                        if cp.is_null(i) || line.is_null(i) { g.mate_only = true; continue; }
                        let white = f.split(' ').nth(1) == Some("w");
                        let c = cp.value(i);
                        let d = depth.value(i);
                        let key = |x: i64| if white { x } else { -x };
                        // deepest analysis wins; within it, the best line for the mover
                        let better = match &g.best { None => true, Some((bc, bd, _)) => d > *bd || (d == *bd && key(c) > key(*bc)) };
                        if better {
                            let mv = line.value(i).split(' ').next().unwrap_or("").to_string();
                            g.best = Some((c, d, mv));
                        }
                    }
                }
                flush(&g, &mut buf, &mut kept);
                w.lock().unwrap().write_all(&buf).unwrap();
                total.fetch_add(kept, std::sync::atomic::Ordering::Relaxed);
                println!("{path}: kept {kept}");
            });
        }
    });
    println!("total records {}", total.into_inner());
}

#[derive(Clone, Copy)]
struct Sample { f: [[u16; 32]; 2], n: usize, ob: usize, target: f32 }

fn decode(r: &[u8]) -> Sample {
    let occ = u64::from_le_bytes(r[..8].try_into().unwrap());
    let stm = r[24] as usize;
    let cp = i16::from_le_bytes([r[25], r[26]]) as f32;
    let mut pcs = [(0usize, 0usize); 32];
    let mut ks = [0usize; 2];
    let (mut bb, mut n) = (occ, 0);
    while bb != 0 {
        let s = bb.trailing_zeros() as usize;
        bb &= bb - 1;
        let p = ((r[8 + n / 2] >> (4 * (n % 2))) & 15) as usize;
        pcs[n] = (p, s);
        if p % 6 == 5 { ks[p / 6] = s; }
        n += 1;
    }
    let mut f = [[0u16; 32]; 2];
    for side in 0..2 {
        let p = if side == 0 { stm } else { stm ^ 1 };
        let k = ks[p] ^ (56 * p);
        let mirror = if k % 8 >= 4 { 7 } else { 0 };
        let kb = king_bucket(k ^ mirror);
        for i in 0..n {
            let (pc, s) = pcs[i];
            let rel = ((pc / 6) != p) as usize;
            f[side][i] = (kb * 768 + (rel * 6 + pc % 6) * 64 + (s ^ (56 * p) ^ mirror)) as u16;
        }
    }
    Sample { f, n, ob: ((n.saturating_sub(2)) / 4).min(OB - 1), target: 1.0 / (1.0 + (-cp / 400.0).exp()) }
}

struct Layout { h: usize, ft: usize, fb: usize, ow: usize, ob: usize, len: usize }
impl Layout {
    fn new(h: usize) -> Layout {
        let ft = 0;
        let fb = ft + KB * 768 * h;
        let ow = fb + h;
        let ob = ow + OB * 2 * h;
        Layout { h, ft, fb, ow, ob, len: ob + OB }
    }
}

#[inline(always)]
fn add(a: &mut [f32], b: &[f32]) { for (x, y) in a.iter_mut().zip(b) { *x += *y; } }

/// forward (+ backward when `grad` is Some). returns squared error.
#[inline]
fn run(l: &Layout, w: &[f32], s: &Sample, grad: Option<&mut [f32]>, acc: &mut [Vec<f32>; 2], gacc: &mut [Vec<f32>; 2]) -> f32 {
    let h = l.h;
    for side in 0..2 {
        acc[side].copy_from_slice(&w[l.fb..l.fb + h]);
        for &f in &s.f[side][..s.n] {
            let at = l.ft + f as usize * h;
            add(&mut acc[side], &w[at..at + h]);
        }
    }
    let ow = &w[l.ow + s.ob * 2 * h..l.ow + (s.ob + 1) * 2 * h];
    let mut lanes = [0f32; 16];
    for side in 0..2 {
        for (a, wt) in acc[side].chunks_exact(16).zip(ow[side * h..(side + 1) * h].chunks_exact(16)) {
            for i in 0..16 {
                let c = a[i].clamp(0.0, 1.0);
                lanes[i] += c * c * wt[i];
            }
        }
    }
    let out = lanes.iter().sum::<f32>() + w[l.ob + s.ob];
    let p = 1.0 / (1.0 + (-out).exp());
    let err = p - s.target;
    if let Some(g) = grad {
        let d = 2.0 * err * p * (1.0 - p);
        g[l.ob + s.ob] += d;
        for side in 0..2 {
            let base = l.ow + s.ob * 2 * h + side * h;
            let gw = &mut g[base..base + h];
            for i in 0..h {
                let a = acc[side][i];
                let c = a.clamp(0.0, 1.0);
                gw[i] += d * c * c;
                let inside = (a > 0.0 && a < 1.0) as i32 as f32;
                gacc[side][i] = d * ow[side * h + i] * 2.0 * c * inside;
            }
        }
        for side in 0..2 {
            add(&mut g[l.fb..l.fb + h], &gacc[side]);
            for &f in &s.f[side][..s.n] {
                let at = l.ft + f as usize * h;
                add(&mut g[at..at + h], &gacc[side]);
            }
        }
    }
    err * err
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn f(&mut self, a: f32) -> f32 { ((self.next() % 2_000_001) as f32 / 1_000_000.0 - 1.0) * a }
}

fn export(l: &Layout, w: &[f32], path: &str) {
    let mut o = Vec::new();
    o.extend_from_slice(b"CRN2");
    for v in [2u32, l.h as u32, OB as u32, KB as u32] { o.extend_from_slice(&v.to_le_bytes()); }
    for &x in &w[l.ft..l.ow] { o.extend_from_slice(&((x * 255.0).round() as i16).to_le_bytes()); }
    for &x in &w[l.ow..l.ob] { o.extend_from_slice(&((x * 64.0).round().clamp(-127.0, 127.0) as i16).to_le_bytes()); }
    for &x in &w[l.ob..l.len] { o.extend_from_slice(&((x * 255.0 * 64.0).round() as i32).to_le_bytes()); }
    std::fs::write(path, o).unwrap();
}

fn train(h: usize, minutes: f64, out: &str, files: &[String]) {
    let mut data = Vec::new();
    let mut inputs = Vec::new();
    for f in files {
        let d = read_records(f);
        inputs.push(format!("{{\"file\": {f:?}, \"records\": {}}}", d.len() / REC));
        data.extend_from_slice(&d);
    }
    let total = data.len() / REC;
    // Validation is a separate shard when NNTRAIN_VAL is set (preferred: nothing from it is
    // ever trained on, and neighbouring positions of one game cannot straddle the split).
    // Otherwise every 500th record of the training files.
    let val_file = std::env::var("NNTRAIN_VAL").ok();
    if let Some(v) = &val_file {
        assert!(!files.contains(v), "NNTRAIN_VAL {v} is also a training file");
    }
    let held = val_file.as_deref().map(read_records);
    let val: Vec<Sample> = match &held {
        Some(d) => {
            let n = d.len() / REC;
            (0..n).step_by((n / 200_000).max(1)).take(200_000).map(|i| decode(&d[i * REC..(i + 1) * REC])).collect()
        }
        None => (0..total).step_by(500).take(200_000).map(|i| decode(&data[i * REC..(i + 1) * REC])).collect(),
    };
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let mut order: Vec<u32> = (0..total as u32).filter(|i| held.is_some() || i % 500 != 0).collect();
    for i in (1..order.len()).rev() { let j = (rng.next() % (i as u64 + 1)) as usize; order.swap(i, j); }
    println!("records {total} train {} val {} H {h}", order.len(), val.len());
    let l = Layout::new(h);
    let mut w = vec![0f32; l.len];
    for x in &mut w[l.ft..l.fb] { *x = rng.f(0.05); }
    for x in &mut w[l.fb..l.ow] { *x = 0.2 + rng.f(0.05); }
    for x in &mut w[l.ow..l.ob] { *x = rng.f(0.03); }
    let (mut m, mut v) = (vec![0f32; l.len], vec![0f32; l.len]);
    let nt = std::thread::available_parallelism().unwrap().get();
    let mut grads: Vec<Vec<f32>> = (0..nt).map(|_| vec![0f32; l.len]).collect();
    const BATCH: usize = 16384;
    let start = Instant::now();
    let budget = minutes * 60.0;
    let (mut pos, mut step, mut seen, mut run_loss, mut run_n) = (0usize, 0i32, 0u64, 0f64, 0u64);
    let mut last = Instant::now();
    while start.elapsed().as_secs_f64() < budget {
        if pos + BATCH > order.len() { pos = 0; rng.next(); let r = (rng.next() % order.len() as u64) as usize; order.rotate_left(r); }
        let batch = &order[pos..pos + BATCH.min(order.len())];
        pos += BATCH;
        let loss: f64 = std::thread::scope(|s| {
            let hs: Vec<_> = grads.iter_mut().zip(batch.chunks(batch.len().div_ceil(nt))).map(|(g, ch)| {
                let (l, w, data) = (&l, &w, &data);
                s.spawn(move || {
                    let mut acc = [vec![0f32; h], vec![0f32; h]];
                    let mut gacc = [vec![0f32; h], vec![0f32; h]];
                    let mut e = 0f64;
                    for &i in ch {
                        let i = i as usize;
                        let smp = decode(&data[i * REC..(i + 1) * REC]);
                        e += run(l, w, &smp, Some(g), &mut acc, &mut gacc) as f64;
                    }
                    e
                })
            }).collect();
            hs.into_iter().map(|h| h.join().unwrap()).sum()
        });
        run_loss += loss;
        run_n += batch.len() as u64;
        seen += batch.len() as u64;
        step += 1;
        // cosine learning-rate schedule over the wall-clock budget
        let t = (start.elapsed().as_secs_f64() / budget).min(1.0) as f32;
        let warm = (step as f32 / 100.0).min(1.0);
        let lr = warm * (0.00003 + 0.5 * (0.0015 - 0.00003) * (1.0 + (std::f32::consts::PI * t).cos()));
        let (b1, b2) = (0.9f32, 0.999f32);
        let c = lr * (1.0 - b2.powi(step)).sqrt() / (1.0 - b1.powi(step));
        let chunk = l.len.div_ceil(nt);
        std::thread::scope(|s| {
            let mut gs: Vec<Vec<&mut [f32]>> = (0..nt).map(|_| Vec::new()).collect();
            for g in grads.iter_mut() {
                for (k, part) in g.chunks_mut(chunk).enumerate() { gs[k].push(part); }
            }
            for (k, (((wc, mc), vc), mut parts)) in w.chunks_mut(chunk).zip(m.chunks_mut(chunk)).zip(v.chunks_mut(chunk)).zip(gs).enumerate() {
                let l = &l;
                s.spawn(move || {
                    let base = k * chunk;
                    let (first, rest) = parts.split_first_mut().unwrap();
                    for p in rest.iter_mut() { add(first, p); p.fill(0.0); }
                    let g = &mut **first;
                    for i in 0..wc.len() {
                        let gi = g[i] / BATCH as f32;
                        g[i] = 0.0;
                        mc[i] = b1 * mc[i] + (1.0 - b1) * gi;
                        vc[i] = b2 * vc[i] + (1.0 - b2) * gi * gi;
                        let at = base + i;
                        let lim = if at >= l.ob { 100.0 } else { 1.98 };
                        wc[i] = (wc[i] - c * mc[i] / (vc[i].sqrt() + 1e-8)).clamp(-lim, lim);
                    }
                });
            }
        });
        if last.elapsed().as_secs() >= 60 || step == 50 {
            last = Instant::now();
            let mut acc = [vec![0f32; h], vec![0f32; h]];
            let mut gacc = [vec![0f32; h], vec![0f32; h]];
            let vl: f64 = val.iter().map(|s| run(&l, &w, s, None, &mut acc, &mut gacc) as f64).sum::<f64>() / val.len() as f64;
            println!("t {:.0}s step {step} seen {seen} ({:.0}k/s) train {:.5} val {:.5} lr {lr:.6}",
                start.elapsed().as_secs_f64(), seen as f64 / start.elapsed().as_secs_f64() / 1000.0, run_loss / run_n as f64, vl);
            println!("::notice title=train-{h}::t={:.0} seen={seen} val={:.5} records={total}", start.elapsed().as_secs_f64(), vl);
            run_loss = 0.0;
            run_n = 0;
            export(&l, &w, out);
        }
    }
    export(&l, &w, out);
    let mut acc = [vec![0f32; h], vec![0f32; h]];
    let mut gacc = [vec![0f32; h], vec![0f32; h]];
    let vl: f64 = val.iter().map(|s| run(&l, &w, s, None, &mut acc, &mut gacc) as f64).sum::<f64>() / val.len() as f64;
    let manifest = format!(
        "{{\n \"format\": \"CRN2\",\n \"hidden\": {h},\n \"king_buckets\": {KB},\n \"output_buckets\": {OB},\n \"scale\": {},\n \"minutes\": {minutes},\n \"seed\": \"0x9E3779B97F4A7C15\",\n \"threads\": {nt},\n \"min_depth\": {MIN_DEPTH},\n \"max_cp\": {MAX_CP},\n \"label_perspective\": \"source White POV; stored side-to-move\",\n \"records_seen\": {seen},\n \"validation\": {:?},\n \"validation_records\": {},\n \"validation_loss\": {vl:.6},\n \"inputs\": [{}]\n}}\n",
        chess_rust_engine::nnue::SCALE,
        val_file.as_deref().unwrap_or("every-500th-record"),
        val.len(),
        inputs.join(", "),
    );
    std::fs::write(format!("{out}.manifest.json"), manifest).unwrap();
}

/// A record file must be a whole number of records; anything else is the wrong format.
fn read_records(path: &str) -> Vec<u8> {
    let mut d = Vec::new();
    std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}")).read_to_end(&mut d).unwrap();
    assert!(!d.is_empty() && d.len() % REC == 0, "{path}: {} bytes is not a multiple of {REC}", d.len());
    d
}

/// Engine-side (quantised) loss on the held-out records: must match the trainer's val loss.
fn verify(net: &str, data: &str) {
    let net = chess_rust_engine::nnue::Network::parse(&std::fs::read(net).unwrap()).unwrap();
    let d = std::fs::read(data).unwrap();
    let (mut e, mut n) = (0f64, 0u64);
    for i in (0..d.len() / REC).step_by(500).take(200_000) {
        let r = &d[i * REC..(i + 1) * REC];
        let occ = u64::from_le_bytes(r[..8].try_into().unwrap());
        let mut board = [' '; 64];
        let (mut bb, mut k) = (occ, 0);
        while bb != 0 {
            let s = bb.trailing_zeros() as usize;
            bb &= bb - 1;
            board[s] = "PNBRQKpnbrqk".as_bytes()[((r[8 + k / 2] >> (4 * (k % 2))) & 15) as usize] as char;
            k += 1;
        }
        let mut rows = Vec::new();
        for rank in (0..8).rev() {
            let (mut row, mut gap) = (String::new(), 0);
            for f in 0..8 {
                let c = board[rank * 8 + f];
                if c == ' ' { gap += 1; continue; }
                if gap > 0 { row += &gap.to_string(); gap = 0; }
                row.push(c);
            }
            if gap > 0 { row += &gap.to_string(); }
            rows.push(row);
        }
        let fen = format!("{} {} - - 0 1", rows.join("/"), if r[24] == 0 { "w" } else { "b" });
        let pos = Position::from_fen(&fen).unwrap();
        let p = 1.0 / (1.0 + (-(net.eval(&pos) as f64) / 400.0).exp());
        let t = decode(r).target as f64;
        e += (p - t) * (p - t);
        n += 1;
    }
    println!("engine-side loss {:.5} on {n} held-out records", e / n as f64);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "convert" => convert(&a[2], &a[3..]),
        "train" => train(a[2].parse().unwrap(), a[3].parse().unwrap(), &a[4], &a[5..]),
        "verify" => verify(&a[2], &a[3]),
        _ => panic!("convert | train | verify"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trainer features + float forward must agree with the engine's quantised inference.
    #[test]
    fn engine_matches_trainer_forward() {
        let l = Layout::new(64);
        let mut rng = Rng(12345);
        let mut w = vec![0f32; l.len];
        for x in &mut w[l.ft..l.fb] { *x = rng.f(0.15); }
        for x in &mut w[l.fb..l.ow] { *x = 0.2 + rng.f(0.05); }
        for x in &mut w[l.ow..l.ob] { *x = rng.f(0.2); }
        let path = std::env::temp_dir().join("nntrain_parity.nnue");
        export(&l, &w, path.to_str().unwrap());
        let net = chess_rust_engine::nnue::Network::parse(&std::fs::read(&path).unwrap()).unwrap();
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R b KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "6k1/5ppp/8/8/8/8/5PPP/3R2K1 b - - 0 1",
            "4k3/8/8/8/8/8/6KP/8 w - - 0 1",
        ];
        let mut distinct = std::collections::HashSet::new();
        for fen in fens {
            // any quiet king-or-pawn-independent move string: only the board matters here
            let g = Group { fen: fen.to_string(), best: Some((0, 99, "a3a3".into())), mate_only: false };
            let rec = encode(&g).expect("record");
            let s = decode(&rec);
            let mut acc = [vec![0f32; l.h], vec![0f32; l.h]];
            let mut out = w[l.ob + s.ob];
            for side in 0..2 {
                acc[side].copy_from_slice(&w[l.fb..l.fb + l.h]);
                for &f in &s.f[side][..s.n] {
                    add(&mut acc[side], &w[f as usize * l.h..(f as usize + 1) * l.h]);
                }
                let base = l.ow + s.ob * 2 * l.h + side * l.h;
                for i in 0..l.h {
                    let c = acc[side][i].clamp(0.0, 1.0);
                    out += c * c * w[base + i];
                }
            }
            let float_cp = out * chess_rust_engine::nnue::SCALE as f32;
            let pos = Position::from_fen(fen).unwrap();
            let engine_cp = net.eval(&pos) as f32;
            assert_eq!(net.eval(&pos), net.eval_scratch(&pos), "{fen}");
            // quantisation error only
            assert!((engine_cp - float_cp).abs() < 40.0 + 0.04 * float_cp.abs(), "{fen}: engine {engine_cp} float {float_cp}");
            distinct.insert(engine_cp as i32);
        }
        assert!(distinct.len() >= 4, "test too weak: {distinct:?}");
    }
}
