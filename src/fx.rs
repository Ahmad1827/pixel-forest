//! World effects drawn at screen resolution so they move smoothly:
//! footstep grass flecks, dust motes in the sunlight, swaying grass tufts that bend
//! around the walker and hide his feet. The renderer draws them; this module only
//! decides where they are.

use std::collections::HashMap;

use crate::palette::{self as P, Rgb};
use crate::player::Player;
use crate::pyrand::PyRandom;
use crate::world::{rand01, World, VIEW_H, VIEW_W};

pub struct Fleck {
    pub x: f64,
    pub y: f64,
    vx: f64,
    vy: f64,
    age: f64,
    life: f64,
    pub col: Rgb,
    ground: f64,
}

/// Bits of grass kicked up behind each footstep; they arc and fall back.
pub struct Flecks {
    pub items: Vec<Fleck>,
    rng: PyRandom,
}

fn fleck_cols(lit: bool) -> [Rgb; 3] {
    if lit {
        [P::Y1, P::M2, P::Y2]
    } else {
        [P::M2, P::M1, P::D4]
    }
}

impl Flecks {
    pub fn new() -> Self {
        Flecks { items: Vec::new(), rng: PyRandom::new(3) }
    }

    pub fn kick(&mut self, x: f64, y: f64, d: f64, lit: bool) {
        let cols = fleck_cols(lit);
        for _ in 0..3 {
            let r = &mut self.rng;
            let fx = x - d * (1.0 + r.random() * 2.0);
            let vx = -d * (8.0 + r.random() * 16.0);
            let vy = -(14.0 + r.random() * 18.0);
            let life = 0.35 + r.random() * 0.25;
            let col = cols[(r.random() * 3.0) as usize];
            self.items.push(Fleck { x: fx, y: y - 0.5, vx, vy, age: 0.0, life, col, ground: y });
        }
    }

    /// A ring of grass and dust thrown out sideways, e.g. on landing.
    pub fn burst(&mut self, x: f64, y: f64, lit: bool, n: usize, power: f64) {
        self.burst_cols(x, y, fleck_cols(lit), n, power);
    }

    /// The same with other colours (water splashes).
    pub fn burst_cols(&mut self, x: f64, y: f64, cols: [Rgb; 3], n: usize, power: f64) {
        for i in 0..n {
            let r = &mut self.rng;
            let d = if i % 2 == 1 { -1.0 } else { 1.0 };
            let fx = x + d * r.random() * 2.0;
            let vx = d * (12.0 + r.random() * 26.0) * power;
            let vy = -(10.0 + r.random() * 22.0) * power;
            let life = 0.3 + r.random() * 0.3;
            let col = cols[(r.random() * 3.0) as usize];
            self.items.push(Fleck { x: fx, y: y - 0.5, vx, vy, age: 0.0, life, col, ground: y });
        }
    }

    pub fn update(&mut self, dt: f64) {
        for p in &mut self.items {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 110.0 * dt;
            p.age += dt;
            if p.y > p.ground {
                // land on the grass
                p.y = p.ground;
                p.vy = 0.0;
                p.vx *= 0.4;
            }
        }
        self.items.retain(|p| p.age < p.life);
    }
}

impl Default for Flecks {
    fn default() -> Self {
        Self::new()
    }
}

/// Dust and pollen drifting in the light: only visible where the sun reaches.
pub struct Motes {
    items: Vec<[f64; 4]>,
}

/// The area dust motes wrap round in: the view and a margin.
const MOTE_W: f64 = VIEW_W as f64 + 20.0;
const MOTE_H: f64 = VIEW_H as f64 + 10.0;

impl Motes {
    #[allow(clippy::approx_constant)] // 6.28, not TAU: keeps the original motes' phases
    pub fn new(n: usize) -> Self {
        let mut rng = PyRandom::new(11);
        let items = (0..n)
            .map(|_| {
                let a = rng.random() * MOTE_W;
                let b = rng.random() * MOTE_H;
                let c = rng.random() * 6.28;
                let d = 0.5 + rng.random();
                [a, b, c, d]
            })
            .collect();
        Motes { items }
    }

    /// Visible motes as (world x, world y, colour).
    /// `drift` is how far the wind has pushed them (0 for still air).
    pub fn visible(&self, world: &World, cam_x: f64, cam_y: f64, t: f64, drift: f64) -> Vec<(f64, f64, Rgb)> {
        let mut out = Vec::new();
        for m in &self.items {
            // screen-space wrap with slow drift up and right, plus a lazy wobble
            let mut u = m[0] + t * 3.0 * m[3] - cam_x * 0.15;
            if drift != 0.0 {
                u += drift * m[3];
            }
            let u = u.rem_euclid(MOTE_W) - 10.0;
            let v = (m[1] - t * 1.6 * m[3]).rem_euclid(MOTE_H) - 5.0;
            let (wx, wy) = (cam_x + u + (t * 0.7 + m[2]).sin() * 3.0, cam_y + v);
            let sun = world.sun(wx, wy + 40.0);
            let tw = 0.5 + 0.5 * (t * 2.1 * m[3] + m[2]).sin();
            if sun * tw < 0.25 {
                continue;
            }
            out.push((wx, wy, if sun * tw > 0.55 { P::Y2 } else { P::Y1 }));
        }
        out
    }
}

/// One grass clump: world position, tone (0 sunlit, 1 shade) and sprite variant.
#[derive(Clone, Copy)]
pub struct Tuft {
    pub x: f64,
    pub y: f64,
    pub tone: i32,
    pub v: i32,
}

/// Grass clumps across the sunny band. They sway with the wind, bend away from
/// the walker as he passes, and are depth-sorted with him so they cover his feet.
pub struct Tufts {
    cache: HashMap<i64, Vec<Tuft>>,
}

const TUFT_CELL: f64 = 5.0;

/// Python's float `a // b` (floor of the exact quotient, not of the rounded one).
fn py_floordiv(a: f64, b: f64) -> f64 {
    let m = a % b;
    let mut div = (a - m) / b;
    if m != 0.0 && ((b < 0.0) != (m < 0.0)) {
        div -= 1.0;
    }
    if div == 0.0 {
        return 0.0f64.copysign(a / b);
    }
    let f = div.floor();
    if div - f > 0.5 {
        f + 1.0
    } else {
        f
    }
}

impl Tufts {
    pub fn new() -> Self {
        Tufts { cache: HashMap::new() }
    }

    fn cell(&mut self, world: &World, g: i64) -> &Vec<Tuft> {
        if !self.cache.contains_key(&g) {
            if self.cache.len() > 4000 {
                self.cache.clear();
            }
            let s = world.seed;
            let mut out = Vec::new();
            for k in 0..3 {
                let x = g as f64 * TUFT_CELL + rand01(s, g, k, 71) * TUFT_CELL;
                let hw = world.half_width(x);
                let y = world.path_y(x) + (rand01(s, g, k, 72) - 0.5) * 2.0 * hw * 0.9;
                if rand01(s, g, k, 73) < 0.35 {
                    continue;
                }
                let tone = if world.sun(x, y) > 0.35 { 0 } else { 1 };
                out.push(Tuft { x, y, tone, v: (rand01(s, g, k, 74) * 3.0) as i32 });
            }
            self.cache.insert(g, out);
        }
        &self.cache[&g]
    }

    pub fn visible(&mut self, world: &World, cam_x: f64, view_w: f64) -> Vec<Tuft> {
        let g0 = py_floordiv(cam_x, TUFT_CELL) as i64 - 2;
        let g1 = py_floordiv(cam_x + view_w, TUFT_CELL) as i64 + 2;
        let mut out = Vec::new();
        for g in g0..g1 {
            out.extend_from_slice(self.cell(world, g));
        }
        out
    }

    /// Bend of a tuft this frame: wind sway, or pushed aside by the walker's legs.
    /// `gust` 0..1 leans them all with the wind.
    pub fn bend(tuft: &Tuft, player: &Player, t: f64, gust: f64) -> i32 {
        let sway = (t * 1.4 + tuft.x * 0.09).sin() * 0.75;
        let mut bend = if gust <= 0.0 {
            sway.round_ties_even() as i32
        } else {
            // in a gust they all lean downwind, flickering back as it passes over them
            let g = gust * (0.75 + 0.5 * (t * 5.0 - tuft.x * 0.12).sin().max(0.0));
            (sway * (1.0 - gust) + g * 1.6).round_ties_even().clamp(-1.0, 1.0) as i32
        };
        let (dx, dy) = (tuft.x - player.x, tuft.y - player.y);
        if dx.abs() < 5.0 && dy.abs() < 5.0 && !player.lying_down() && player.z < 3.0 {
            bend = if dx > 0.0 { 1 } else { -1 };
        }
        bend
    }
}

impl Default for Tufts {
    fn default() -> Self {
        Self::new()
    }
}

/// Seeds and petals carried across the meadow by the wind.
pub struct Seeds {
    pub items: Vec<(f64, f64, f64, f64, Rgb)>, // x, y, vx, phase, colour
    rng: PyRandom,
    acc: f64,
}

impl Seeds {
    pub fn new() -> Self {
        Seeds { items: Vec::new(), rng: PyRandom::new(5), acc: 0.0 }
    }

    pub fn update(&mut self, dt: f64, gust: f64, cam_x: f64, cam_y: f64, t: f64) {
        self.acc += dt * 46.0 * ((gust - 0.3) / 0.7).max(0.0).powi(2);
        while self.acc >= 1.0 {
            self.acc -= 1.0;
            let r = &mut self.rng;
            let y = cam_y - 10.0 + r.random() * (VIEW_H as f64 - 10.0);
            let vx = 45.0 + r.random() * 50.0;
            let ph = r.random() * std::f64::consts::TAU;
            let col = [P::FLOWER, P::Y2, P::Y1, P::M2][(r.random() * 4.0) as usize];
            self.items.push((cam_x - 6.0 - r.random() * 20.0, y, vx, ph, col));
        }
        let k = 0.4 + 0.6 * gust;
        for s in &mut self.items {
            s.0 += s.2 * k * dt;
            s.1 += ((t * 2.3 + s.3).sin() * 9.0 + 5.0) * dt;
        }
        self.items.retain(|s| s.0 < cam_x + VIEW_W as f64 + 20.0 && s.1 < cam_y + VIEW_H as f64 + 20.0);
    }
}

impl Default for Seeds {
    fn default() -> Self {
        Self::new()
    }
}
