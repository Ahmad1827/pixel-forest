//! Endless side-view forest: a winding meadow path across an x-infinite world.
//!
//! Everything is deterministic per (seed, x, y), so a chunk that is dropped and
//! regenerated later is identical.

use std::collections::HashMap;

pub const VIEW_W: i32 = 480;
pub const VIEW_H: i32 = 270;
pub const CHUNK: i64 = 128; // world pixels of x per chunk (chunks span all y)
const CELL_W: i64 = 17; // tree jitter-grid cell (rows of trees)
const CELL_H: i64 = 15;
const KEEP_RADIUS: i64 = 3; // chunks further than this (in x) from the camera are dropped
const NUM_VARIANTS: i64 = 6;
pub const NUM_FG_VARIANTS: i64 = 4;
const TREE_SPAN: f64 = 300.0; // trees exist within path_y +- TREE_SPAN
pub const SLOPE: f64 = 0.27; // the meadow runs diagonally down to the right
const PATH_AMP: f64 = 16.0; // gentle wobble on top of the slope
const FRINGE: f64 = 6.0; // sharp meadow edge above the band
const LOW_GRASS: f64 = 60.0; // grass fades to forest floor over this distance below the band
const FG_CELL: i64 = 58; // foreground silhouette grid
const CAM_Y_FRAC: f64 = 0.62;
const FRONT_GAP: f64 = 125.0; // open (shaded) grass below the band before the lower forest starts

pub const SUN_U: f64 = 1.3; // sunlight and shafts run along u = x - SUN_U * y
const SUN_PERIOD: f64 = 560.0; // a sunlit grove every ~this many u units
const SUN_U0: f64 = -30.0; // puts the first grove in the top-left of the opening view

/// 64-bit integer mix of (seed, a, b, salt).
pub fn hash(seed: i64, a: i64, b: i64, salt: i64) -> u64 {
    let mut h = (seed as u64)
        .wrapping_mul(0x9E3779B97F4A7C15)
        .wrapping_add((a as u64).wrapping_mul(0xBF58476D1CE4E5B9))
        .wrapping_add((b as u64).wrapping_mul(0x94D049BB133111EB))
        .wrapping_add((salt as u64).wrapping_mul(0xD6E8FEB86659FD93))
        .wrapping_add(0x1234567);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58476D1CE4E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D049BB133111EB);
    h ^= h >> 31;
    h
}

pub fn rand01(seed: i64, a: i64, b: i64, salt: i64) -> f64 {
    (hash(seed, a, b, salt) >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

pub fn smoothstep(lo: f64, hi: f64, v: f64) -> f64 {
    if v <= lo {
        0.0
    } else if v >= hi {
        1.0
    } else {
        smooth((v - lo) / (hi - lo))
    }
}

/// Smooth value noise in 0..1 on a unit lattice.
pub fn value_noise(seed: i64, x: f64, y: f64, salt: i64) -> f64 {
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i64, yf as i64);
    let (fx, fy) = (smooth(x - xf), smooth(y - yf));
    let a = rand01(seed, xi, yi, salt);
    let b = rand01(seed, xi + 1, yi, salt);
    let c = rand01(seed, xi, yi + 1, salt);
    let d = rand01(seed, xi + 1, yi + 1, salt);
    let top = a + (b - a) * fx;
    let bot = c + (d - c) * fx;
    top + (bot - top) * fy
}

pub fn fbm(seed: i64, x: f64, y: f64, octaves: i64, salt: i64) -> f64 {
    let (mut total, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves {
        total += amp * value_noise(seed, x * f, y * f, salt + o * 17);
        norm += amp;
        amp *= 0.5;
        f *= 2.0;
    }
    total / norm
}

/// A tree: trunk base (x, y), size variant, tone (1..7) and rim (1 = backlit with a bright rim).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tree {
    pub x: i32,
    pub y: i32,
    pub v: i32,
    pub tone: i32,
    pub rim: i32,
}

struct Chunk {
    trees: Vec<Tree>, // sorted by y
}

/// A brook running down the hillside, across the meadow. It crosses the path at
/// (x0, y0) and wanders a little to either side above and below.
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    pub x0: f64,
    pub y0: f64,
    pub half: f64,
    pub lean: f64,
}

impl Stream {
    fn wiggle(y: f64) -> f64 {
        (y * 0.03).sin() * 6.0 + (y * 0.011 + 1.0).sin() * 12.0
    }

    /// x of the middle of the water on row y.
    pub fn centre(&self, y: f64) -> f64 {
        self.x0 + (y - self.y0) * self.lean + Self::wiggle(y) - Self::wiggle(self.y0)
    }

    pub fn half_at(&self, y: f64) -> f64 {
        self.half + (y * 0.05).sin() * 1.5
    }

    /// How far inside the water (x, y) is; negative on dry land.
    pub fn depth(&self, x: f64, y: f64) -> f64 {
        self.half_at(y) - (x - self.centre(y)).abs()
    }
}

/// A hand-shaped stretch of the world (a chapter): where the meadow opens and closes,
/// brooks, authored trees and spots kept free of trees. Without one the forest is endless.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    /// the meadow opens up to the right of this x (dense forest to the left)
    pub open_from: f64,
    /// the meadow narrows into dark forest here, and the sun fades out before it
    pub close_at: f64,
    pub streams: Vec<Stream>,
    pub extra_trees: Vec<Tree>,
    /// (x, y, r): no generated trees within r of these points
    pub clear: Vec<(f64, f64, f64)>,
    /// where the meadow, once it has closed, becomes a wood: a narrow path under the
    /// trees, dim except where shafts of light come down (None: no wood)
    pub wood_from: Option<f64>,
    /// where the wood opens out again at its far end
    pub wood_to: f64,
    /// (x, half width): where light comes down through the canopy (wood only)
    pub shafts: Vec<(f64, f64)>,
    /// (from, to): a stretch with no light at all (wood only)
    pub dark: Option<(f64, f64)>,
    /// how long a stretch the meadow takes to close (0: the usual short one)
    pub close_over: f64,
}

impl Shape {
    /// 0..1: how much a shaft of light comes down at x.
    fn shaft(&self, x: f64) -> f64 {
        self.shafts.iter().map(|&(c, h)| 1.0 - smoothstep(h * 0.4, h, (x - c).abs())).fold(0.0, f64::max)
    }

    /// How long a stretch the meadow closes over.
    fn closing(&self) -> f64 {
        if self.close_over > 0.0 {
            self.close_over
        } else {
            180.0
        }
    }

    /// 0..1: how deep into the dark stretch x is.
    pub fn darkness(&self, x: f64) -> f64 {
        match self.dark {
            Some((a, b)) => smoothstep(a - 4.0, a + 40.0, x) * (1.0 - smoothstep(b - 30.0, b + 20.0, x)),
            None => 0.0,
        }
    }

    /// 0..1 in the wood: how open it is toward its far end (the way out).
    fn wood_ends(&self, x: f64) -> f64 {
        smoothstep(self.wood_to - 220.0, self.wood_to, x)
    }

    /// 0 in the meadow .. 1 in the wood: the one turns into the other gradually, as he
    /// walks, with no seam.
    pub fn wood_at(&self, x: f64) -> f64 {
        match self.wood_from {
            Some(w) => smoothstep(w - 250.0, w + 50.0, x),
            None => 0.0,
        }
    }

    fn meadow_open(&self, x: f64) -> f64 {
        smoothstep(self.open_from - 140.0, self.open_from, x) * (1.0 - smoothstep(self.close_at - self.closing(), self.close_at, x))
    }

    fn meadow_day(&self, x: f64) -> f64 {
        1.0 - smoothstep(self.close_at - self.closing() - 80.0, self.close_at - 20.0, x)
    }

    fn wood_open(&self, x: f64) -> f64 {
        0.42 + 0.45 * self.wood_ends(x) + 0.13 * self.shaft(x)
    }

    fn wood_day(&self, x: f64) -> f64 {
        (0.22 + 0.78 * self.shaft(x).max(self.wood_ends(x))) * (1.0 - self.darkness(x))
    }
}

pub struct World {
    pub seed: i64,
    chunks: HashMap<i64, Chunk>,
    pub shape: Option<Shape>,
}

impl World {
    pub fn new(seed: i64) -> Self {
        World { seed, chunks: HashMap::new(), shape: None }
    }

    pub fn shaped(seed: i64, shape: Shape) -> Self {
        World { seed, chunks: HashMap::new(), shape: Some(shape) }
    }

    /// 0..1: how open the meadow is here (1 everywhere in the endless forest).
    pub fn openness(&self, x: f64) -> f64 {
        match &self.shape {
            None => 1.0,
            Some(s) => {
                let b = s.wood_at(x);
                (1.0 - b) * s.meadow_open(x) + b * s.wood_open(x)
            }
        }
    }

    /// 0..1: how much daylight reaches this part of the world.
    pub fn daylight(&self, x: f64) -> f64 {
        match &self.shape {
            None => 1.0,
            Some(s) => {
                let b = s.wood_at(x);
                (1.0 - b) * s.meadow_day(x) + b * s.wood_day(x)
            }
        }
    }

    /// Depth of water at (x, y), negative on dry land.
    pub fn water(&self, x: f64, y: f64) -> f64 {
        match &self.shape {
            None => -1e9,
            Some(s) => s.streams.iter().map(|st| st.depth(x, y)).fold(-1e9, f64::max),
        }
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    // ---- path / band --------------------------------------------------
    /// Centre line of the meadow band: a steady downhill diagonal with a soft wobble.
    pub fn path_y(&self, x: f64) -> f64 {
        let n = fbm(self.seed, x / 260.0, 0.5, 2, 11);
        SLOPE * x + (n - 0.5) * 2.0 * PATH_AMP
    }

    /// Half height of the sunny band (~14..24px).
    pub fn half_width(&self, x: f64) -> f64 {
        let w = fbm(self.seed, x / 300.0, 3.5, 2, 23);
        let hw = 9.0 + 9.0 * smoothstep(0.3, 0.7, w);
        if self.shape.is_none() {
            return hw;
        }
        hw * (0.2 + 0.8 * self.openness(x))
    }

    fn clear(dy: f64, hw: f64) -> f64 {
        if -hw <= dy && dy <= hw {
            return 1.0;
        }
        if dy < 0.0 {
            let d = -dy - hw;
            return if d >= FRINGE { 0.0 } else { 1.0 - smooth(d / FRINGE) };
        }
        let d = dy - hw;
        if d >= LOW_GRASS {
            return 0.0;
        }
        0.5 * (1.0 - smooth(d / LOW_GRASS))
    }

    /// 1 inside the band, smooth falloff outside; 0 far away.
    pub fn clearing(&self, x: f64, y: f64) -> f64 {
        Self::clear(y - self.path_y(x), self.half_width(x))
    }

    // ---- sunlight -----------------------------------------------------
    /// u-centre of the sunlit grove nearest to u.
    pub fn sun_center(&self, u: f64) -> f64 {
        let k = ((u - SUN_U0) / SUN_PERIOD + 0.5).floor() as i64;
        let jitter = if k != 0 { (rand01(self.seed, k, 0, 41) - 0.5) * 120.0 } else { 0.0 };
        SUN_U0 + k as f64 * SUN_PERIOD + jitter
    }

    /// 0..1: how much the sunlit grove lights this spot.
    pub fn sun(&self, x: f64, y: f64) -> f64 {
        let u = x - SUN_U * y;
        let s = 1.0 - smoothstep(30.0, 110.0, (u - self.sun_center(u)).abs());
        match &self.shape {
            None => s,
            Some(sh) => {
                let b = sh.wood_at(x);
                let meadow = if b < 1.0 { s * sh.meadow_day(x) } else { 0.0 };
                // in the wood, only where a shaft comes down (leaning like the light)
                let wood = if b > 0.0 {
                    let u = x - SUN_U * (y - self.path_y(x));
                    sh.shaft(u).max(0.6 * s * sh.wood_ends(x)) * (1.0 - sh.darkness(x))
                } else {
                    0.0
                };
                (1.0 - b) * meadow + b * wood
            }
        }
    }

    // ---- chunks -------------------------------------------------------
    fn make_chunk(&self, cx: i64) -> Chunk {
        let s = self.seed;
        let mut trees = Vec::new();
        let gx0 = (cx * CHUNK).div_euclid(CELL_W);
        let gx1 = ((cx + 1) * CHUNK - 1).div_euclid(CELL_W);
        let mid = ((SLOPE * (cx as f64 + 0.5) * CHUNK as f64) as i64).div_euclid(CELL_H);
        let rows = ((TREE_SPAN + PATH_AMP * 2.0 + SLOPE * CHUNK as f64) as i64).div_euclid(CELL_H) + 2;
        let (lo, hi) = ((cx * CHUNK) as f64, ((cx + 1) * CHUNK) as f64);
        for gx in gx0..=gx1 {
            for gy in (mid - rows)..=(mid + rows) {
                let x = (gx * CELL_W + 3) as f64 + rand01(s, gx, gy, 1) * (CELL_W - 6) as f64;
                if !(lo <= x && x < hi) {
                    continue;
                }
                let y = (gy * CELL_H + 2) as f64 + rand01(s, gx, gy, 2) * (CELL_H - 4) as f64;
                let (py, hw) = (self.path_y(x), self.half_width(x));
                let dy = y - py;
                if dy.abs() > TREE_SPAN {
                    continue;
                }
                let mut front_gap = FRONT_GAP;
                if let Some(sh) = &self.shape {
                    if self.water(x, y) > -3.0 || sh.clear.iter().any(|&(cx, cy, r)| (x - cx).hypot(y - cy) < r) {
                        continue;
                    }
                    // where the meadow closes, the lower forest closes in too
                    // (in a wood the lower forest stays well back, so its crowns never hide the path)
                    let b = sh.wood_at(x);
                    front_gap *= (1.0 - b) * (0.15 + 0.85 * sh.meadow_open(x)) + b * 0.9;
                }
                let dens = 0.8 + 0.2 * value_noise(s, x / 150.0, y / 150.0, 202);
                let (p, mut tone, size);
                if dy < 0.0 {
                    let d = -dy - hw + 3.0; // back forest: packed right up to the meadow edge
                    if d <= 0.0 {
                        continue;
                    }
                    p = dens * (0.75 - 0.35 * smoothstep(10.0, 90.0, d));
                    tone = 4.0 - d / 20.0;
                    size = 3.6 - d / 26.0; // perspective: far rows are smaller
                } else {
                    let d = dy - hw - front_gap;
                    if d <= -front_gap + 6.0 {
                        continue; // the sunny band itself stays open
                    }
                    // open shaded grass with a few strays, then the dense lower forest
                    p = if d <= 0.0 { 0.0 } else { dens * (0.2 + 0.75 * smoothstep(0.0, 30.0, d)) };
                    tone = 2.2 - d / 50.0;
                    size = 5.5;
                }
                if rand01(s, gx, gy, 3) >= p {
                    continue;
                }
                let sun = self.sun(x, y) * if dy < 0.0 { 1.0 } else { 0.35 };
                tone += sun * 3.0 + (rand01(s, gx, gy, 5) - 0.5) * 0.9;
                let mut rim = 0;
                if sun > 0.35 && rand01(s, gx, gy, 6) < 0.3 {
                    // backlit dark tree with a bright rim
                    tone = 1.0 + if rand01(s, gx, gy, 7) < 0.4 { 1.0 } else { 0.0 };
                    rim = 1;
                }
                let tone = (tone.round_ties_even() as i64).clamp(1, 7) as i32;
                let v = ((size + (rand01(s, gx, gy, 4) - 0.5) * 2.2) as i64).clamp(0, NUM_VARIANTS - 1) as i32;
                trees.push(Tree { x: x as i32, y: y as i32, v, tone, rim });
            }
        }
        if let Some(sh) = &self.shape {
            trees.extend(sh.extra_trees.iter().filter(|t| lo <= t.x as f64 && (t.x as f64) < hi));
        }
        trees.sort_by_key(|t| t.y); // stable, like Python's sort
        Chunk { trees }
    }

    fn chunk(&mut self, cx: i64) -> &Chunk {
        if !self.chunks.contains_key(&cx) {
            let ch = self.make_chunk(cx);
            self.chunks.insert(cx, ch);
        }
        &self.chunks[&cx]
    }

    /// Stream chunks around the camera centre (x only); drop far ones.
    pub fn update(&mut self, cam_x: f64) {
        let c = ((cam_x + VIEW_W as f64 / 2.0) / CHUNK as f64).floor() as i64;
        for k in c - 2..c + 3 {
            self.chunk(k);
        }
        self.chunks.retain(|k, _| (k - c).abs() <= KEEP_RADIUS);
    }

    // ---- queries ------------------------------------------------------
    /// Trees with trunk base inside the rect (x, y, w, h), sorted by y (back to front).
    /// Pad the rect by the sprite size.
    pub fn trees_in(&mut self, rx: i64, ry: i64, rw: i64, rh: i64) -> Vec<Tree> {
        let (x0, y0, x1, y1) = (rx, ry, rx + rw, ry + rh);
        let mut out: Vec<Tree> = Vec::new();
        for cx in x0.div_euclid(CHUNK)..=(x1 - 1).div_euclid(CHUNK) {
            let ch = self.chunk(cx);
            let a = ch.trees.partition_point(|t| (t.y as i64) < y0);
            let b = ch.trees.partition_point(|t| (t.y as i64) < y1);
            out.extend(ch.trees[a..b].iter().filter(|t| x0 <= t.x as i64 && (t.x as i64) < x1));
        }
        out.sort_by_key(|t| t.y);
        out
    }

    /// Sparse big silhouette pines for the bottom edge: (x, variant) sorted by x.
    /// Place them yourself at the bottom with parallax.
    pub fn foreground_in(&self, x0: f64, x1: f64) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        let g0 = (x0 / FG_CELL as f64).floor() as i64 - 1;
        let g1 = (x1 / FG_CELL as f64).floor() as i64 + 2;
        for g in g0..g1 {
            if rand01(self.seed, g, 0, 31) >= 0.85 {
                continue;
            }
            let x = (g * FG_CELL + 8) as f64 + rand01(self.seed, g, 0, 32) * (FG_CELL - 16) as f64;
            if x0 <= x && x < x1 {
                out.push((x as i32, (rand01(self.seed, g, 0, 33) * NUM_FG_VARIANTS as f64) as i32));
            }
        }
        out
    }
}

/// Top-left world position of the view (fractional). It eases after the
/// player, so it glides at walking speed while he moves through the world.
pub struct Camera {
    pub x: f64,
    pub y: f64,
    kx: f64,
    ky: f64,
}

impl Camera {
    pub fn new(x: f64, y: f64) -> Self {
        Camera { x, y, kx: 4.0, ky: 4.0 }
    }

    pub fn snap(&mut self, px: f64, py: f64) {
        self.x = px - VIEW_W as f64 / 2.0;
        self.y = py - VIEW_H as f64 * CAM_Y_FRAC;
    }

    pub fn follow(&mut self, px: f64, py: f64, dt: f64) {
        self.x += (px - VIEW_W as f64 / 2.0 - self.x) * (1.0 - (-self.kx * dt).exp());
        self.y += (py - VIEW_H as f64 * CAM_Y_FRAC - self.y) * (1.0 - (-self.ky * dt).exp());
    }
}
