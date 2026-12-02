//! Render a side-view map of the world and check determinism:
//! `cargo run --release --bin world_preview [seed] [origin_x] [out.png]`.
//! The image is 2000 px wide (world x) by 640 tall (world y -320..320).

use std::time::Instant;

use pixel_forest::canvas::Canvas;
use pixel_forest::world::World;

const W: i32 = 2000;
const H: i32 = 640;
const Y0: i32 = -320;
const FOREST: [u8; 3] = [20, 44, 40];
const BAND: [u8; 3] = [170, 190, 70];
const EDGE: [u8; 3] = [70, 110, 50];

fn vline(c: &mut Canvas, x: i32, y0: i32, y1: i32, col: [u8; 3]) {
    for y in y0.min(y1)..=y0.max(y1) {
        c.set(x, y, col);
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: i64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(1);
    let ox: i64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(-(W as i64) / 2);
    let out = a.get(3).cloned().unwrap_or_else(|| "world_preview.png".into());
    let mut w = World::new(seed);
    let t0 = Instant::now();
    let mut img = Canvas::new(W, H);
    img.fill([FOREST[0], FOREST[1], FOREST[2], 255]);
    for sx in 0..W {
        let x = (ox + sx as i64) as f64;
        let (py, hw) = (w.path_y(x), w.half_width(x));
        let (top, bot) = ((py - hw) as i32 - Y0, (py + hw) as i32 - Y0);
        vline(&mut img, sx, top - 6, top, EDGE);
        vline(&mut img, sx, bot, bot + 6, EDGE);
        vline(&mut img, sx, top, bot, BAND);
    }
    let trees = w.trees_in(ox, Y0 as i64, W as i64, H as i64);
    for t in &trees {
        // back to front: a small triangle per tree, lighter for bigger ones
        let (sx, sy) = ((t.x as i64 - ox) as f64, (t.y - Y0) as f64);
        let g = (40 + 25 * t.v) as u8;
        img.fill_triangle([(sx, sy - 22.0), (sx - 6.0, sy - 2.0), (sx + 6.0, sy - 2.0)], [10, g, 30, 255]);
    }
    for (x, _) in w.foreground_in(ox as f64, (ox + W as i64) as f64) {
        let sx = (x as i64 - ox) as f64;
        img.fill_triangle([(sx, (H - 110) as f64), (sx - 25.0, H as f64), (sx + 25.0, H as f64)], [4, 12, 16, 255]);
    }
    img.save_png(&out);
    let mut ok = World::new(seed).trees_in(ox, Y0 as i64, W as i64, H as i64) == trees;
    w.update(0.0);
    w.update(500000.0);
    w.update(0.0);
    ok = ok && w.trees_in(ox, Y0 as i64, W as i64, H as i64) == trees;
    println!(
        "{} trees, {:.2}s, deterministic={ok}, chunks={}",
        trees.len(),
        t0.elapsed().as_secs_f64(),
        w.chunk_count()
    );
    let t1 = Instant::now();
    for i in 0..200i64 {
        w.trees_in(ox + i * 7, -150 + i % 20, 448, 280);
    }
    println!("trees_in frame: {:.3} ms (warm)", t1.elapsed().as_secs_f64() / 200.0 * 1000.0);
    let ys: Vec<f64> = (0..W as i64).map(|i| w.path_y((ox + i) as f64)).collect();
    let hs: Vec<f64> = (0..W as i64).map(|i| w.half_width((ox + i) as f64)).collect();
    let mm = |v: &[f64]| (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max));
    let ((y0, y1), (h0, h1)) = (mm(&ys), mm(&hs));
    println!("path_y range {y0:.0}..{y1:.0}; half_width {h0:.0}..{h1:.0}; wrote {out}");
}
