//! A player who knows nothing but the hints: plays the meadow (the opening and Chapter 1)
//! following them only. `cargo run --release --example hint_bot -- 1` ends with ENDED, or
//! says where it got STUCK. (The wood has no hints, so it stops there.)
use pixel_forest::chapter::{Act, Hint};
use pixel_forest::player::State;
use pixel_forest::render::Game;

fn main() {
    let num: u8 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    let on = std::env::args().nth(2).is_some();
    let mut g = Game::new(pixel_forest::chapter::SEED, num);
    let dt = 1.0 / 60.0;
    let mut dir = if num == 1 { -1 } else { 1 };
    let (mut cool, mut lain) = (0.0, 0.0);
    let (mut best_x, mut best_t) = (g.player.x, 0.0);
    let mut last = String::new();
    while g.t < 900.0 {
        g.t += dt;
        let ch = &g.chapter;
        if ch.ended && (!on || ch.num == 2) { println!("ENDED at {:.1}s", g.t); return; }
        let cue = ch.hint(&g.world, &g.player);
        let note = format!("{:?} act {:?} kite {:?}", cue.map(|c| c.hint), ch.act, ch.kite.state);
        if note != last { println!("{:7.2}s x {:7.1} {note}", g.t, g.player.x); last = note; }
        let (mut dx, mut jump, mut act, mut lie) = (0, false, false, false);
        cool -= dt;
        if matches!(g.player.state, State::Lying | State::Settling) {
            lain += dt;
            if lain > 10.0 { dx = dir; } // up again after a while
        } else {
            lain = 0.0;
            match cue.map(|c| c.hint) {
                Some(Hint::Toward(d)) => { dir = d; dx = d; }
                Some(Hint::Walk) => dx = dir,
                Some(Hint::Rest) => if cool <= 0.0 { lie = true; cool = 1.0 },
                Some(Hint::Take | Hint::Put) => if cool <= 0.0 { act = true; cool = 1.0 },
                Some(Hint::Jump) => if cool <= 0.0 {
                    jump = true;
                    // up onto the other one's back (toward them), or on over the water
                    let c = &ch.companion;
                    let by_them = ch.boost && g.player.z < 5.0;
                    dx = if g.player.z > 5.0 { 0 } else if by_them { if c.x > g.player.x { 1 } else { -1 } } else if g.player.facing_right { 1 } else { -1 };
                    cool = 1.0
                },
                None => dx = if ch.act == Act::Present && cool <= 0.0 { dir } else { 0 },
            }
        }
        g.step(dt, dx, jump, act, lie);
        if g.player.x > best_x + 1.0 || g.chapter.act != Act::Present { best_x = g.player.x; best_t = g.t; }
        if g.t - best_t > 60.0 { println!("STUCK at x {:.1} ({:.1}s)", g.player.x, g.t); return; }
    }
    println!("TIMEOUT x {:.1}", g.player.x);
}
