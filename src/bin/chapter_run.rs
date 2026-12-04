//! Plays Chapter 1 headless with the autopilot at 60 fps and writes a screenshot
//! of each moment it names to shots/run_*.png (three times the game size).
//!
//! `cargo run --release --bin chapter_run [seed]`. With PF_BENCH=1 it also draws every
//! frame and reports how long that takes.

use pixel_forest::chapter;
use pixel_forest::demo::Autopilot;
use pixel_forest::render::Game;
use pixel_forest::world::{VIEW_H, VIEW_W};

fn main() {
    let seed: i64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(chapter::SEED);
    let num = std::env::var("PF_CHAPTER").ok().and_then(|v| v.parse().ok()).unwrap_or(1u8);
    let mut game = Game::new(seed, num);
    let mut pilot = Autopilot::new();
    let _ = std::fs::create_dir_all("shots");
    let dt = 1.0 / 60.0;
    let (ww, wh) = (VIEW_W * 3, VIEW_H * 3);
    let mut frames = 0;
    let bench = std::env::var("PF_BENCH").as_deref() == Ok("1");
    let (mut total, mut worst) = (0.0f64, 0.0f64);
    while !game.chapter.ended && game.t < 420.0 {
        game.t += dt;
        let (dx, jump, act, lie) = pilot.input(&game);
        game.step(dt, dx, jump, act, lie);
        frames += 1;
        if bench {
            let t0 = std::time::Instant::now();
            game.render_layers();
            let f = game.compose(ww, wh);
            std::hint::black_box(&f);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            total += ms;
            worst = worst.max(ms);
        }
        if let Some(name) = pilot.shot.take() {
            game.render_layers();
            let f = game.compose(ww, wh);
            game.paint(&f, ww, wh).save_png(&format!("shots/run_{name}.png"));
            println!("{:7.2}s  shot {name}  (x {:.1})", game.t, game.player.x);
        }
    }
    if bench {
        println!("draw: {:.2} ms per frame on average, {:.2} ms at worst", total / frames as f64, worst);
    }
    for l in &pilot.log {
        println!("{l}");
    }
    println!("{} after {:.1}s ({frames} frames), x {:.1}", if game.chapter.ended { "ended" } else { "STUCK" }, game.t, game.player.x);
}
