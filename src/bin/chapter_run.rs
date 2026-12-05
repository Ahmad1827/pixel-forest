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
    // PF_DUMP=from:to:every (seconds) also writes frames in that span to shots/dump_*.png
    let dump: Option<Vec<f64>> = std::env::var("PF_DUMP").ok().map(|v| v.split(':').filter_map(|n| n.parse().ok()).collect());
    let mut next_dump = dump.as_ref().map_or(f64::MAX, |d| d[0]);
    // PF_ON=1 plays on from the meadow into the wood
    let on = std::env::var("PF_ON").as_deref() == Ok("1");
    let mut num_was = num;
    // PF_HINTS=1 logs each new hint, and writes a picture of it to shots/hint_*.png
    let hints = std::env::var("PF_HINTS").as_deref() == Ok("1");
    let mut hint_was = None;
    let done = |g: &Game| g.chapter.ended && (!on || g.chapter.num == 2);
    while !done(&game) && game.t < 600.0 {
        game.t += dt;
        let (dx, jump, act, lie) = pilot.input(&game);
        game.step(dt, dx, jump, act, lie);
        frames += 1;
        if game.chapter.num != num_was {
            println!("frame {frames}: chapter {} begins", game.chapter.num);
            num_was = game.chapter.num;
        }
        if hints {
            let h = game.chapter.hint(&game.world, &game.player).map(|c| (c.hint, c.mark.is_some()));
            if h != hint_was {
                if let Some((hint, mark)) = h {
                    println!("{:7.2}s  hint {hint:?}{}  (x {:.1})", game.t, if mark { " +mark" } else { "" }, game.player.x);
                    game.render_layers();
                    let f = game.compose(ww, wh);
                    game.paint(&f, ww, wh).save_png(&format!("shots/hint_{:07.2}_{hint:?}.png", game.t));
                }
                hint_was = h;
            }
        }
        if bench {
            let t0 = std::time::Instant::now();
            game.render_layers();
            let f = game.compose(ww, wh);
            std::hint::black_box(&f);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            total += ms;
            worst = worst.max(ms);
        }
        if let Some(d) = &dump {
            // with PF_DUMP_FRAMES=1 the span is in frames, not seconds
            let now = if std::env::var("PF_DUMP_FRAMES").is_ok() { frames as f64 } else { game.t };
            if now >= next_dump && now <= d[1] {
                game.render_layers();
                let f = game.compose(ww, wh);
                game.paint(&f, ww, wh).save_png(&format!("shots/dump_{:07.2}.png", game.t));
                next_dump += d[2];
            }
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
    println!("{} after {:.1}s ({frames} frames), x {:.1}", if done(&game) { "ended" } else { "STUCK" }, game.t, game.player.x);
}
