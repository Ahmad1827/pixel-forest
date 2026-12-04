//! Palette-strict ground and light shafts.
//!
//! Everything is drawn with palette colours only. The ground is baked once per
//! world-anchored tile (meadow, shaded grass, dark forest floor, flowers, tree
//! shadows, the glow of sunlit groves). Each frame only the hazy sun shaft is
//! applied: pixels inside it move up the colour ramp (palette::RAMP) with ordered
//! dithering at the edges, so the output never leaves the palette.
//!
//! The arithmetic deliberately mixes f32 and f64 exactly where the original numpy
//! code did, so the baked pixels match it one for one.

use std::collections::HashMap;

use crate::canvas::Canvas;
use crate::palette::{self as P, Rgb};
use crate::world::{World, SUN_U};

pub const W: i32 = crate::world::VIEW_W + 2; // render canvas: the view plus a 2px margin for sub-pixel scrolling
pub const H: i32 = crate::world::VIEW_H + 2;
const CELL: i64 = 8; // world-aligned grid for clearing sampling
pub const GT: i64 = 64; // ground tile size (baked once per tile)

const BAYER4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

#[inline]
pub fn bayer(x: i64, y: i64) -> f32 {
    BAYER4[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] as f32 / 16.0 + 1.0 / 32.0
}

/// Integer hash of world coords -> f32 in 0..1.
#[inline]
pub fn ihash(a: i64, b: i64, salt: i64) -> f32 {
    let m = 0xFFFF_FFFFi64;
    let mut h = a
        .wrapping_mul(374761393)
        .wrapping_add(b.wrapping_mul(668265263))
        .wrapping_add(salt.wrapping_mul(1442695041))
        & m;
    h = ((h ^ (h >> 13)).wrapping_mul(1274126177)) & m;
    h ^= h >> 16;
    h as f32 / 4294967296.0f32
}

/// Smooth value noise on world coords -> 0..1 (f64, with f32 lattice values).
fn vnoise(x: f64, y: f64, scale: f64, salt: i64) -> f64 {
    let (fx, fy) = (x / scale, y / scale);
    let (ix, iy) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - ix, fy - iy);
    let (tx, ty) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let (ix, iy) = (ix as i64, iy as i64);
    let (a, b) = (ihash(ix, iy, salt), ihash(ix + 1, iy, salt));
    let (c, d) = (ihash(ix, iy + 1, salt), ihash(ix + 1, iy + 1, salt));
    (a as f64 + (b - a) as f64 * tx) * (1.0 - ty) + (c as f64 + (d - c) as f64 * tx) * ty
}

fn pack(c: Rgb) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

/// Ramp index of an opaque pixel, if it is a ramp colour.
#[inline]
fn ramp_of(p: [u8; 4]) -> Option<usize> {
    P::ramp_index([p[0], p[1], p[2]])
}

pub struct Lighting {
    clear_cache: HashMap<(i64, i64), (f32, f32)>,
    tiles: HashMap<(i64, i64), Canvas>,
    shadow_shapes: Vec<[(f64, f64); 3]>,
    tile_shadow: Canvas,
    u0: Vec<f32>,
    shaft_fade: Vec<f32>,
}

impl Lighting {
    pub fn new(shadow_shapes: Vec<[(f64, f64); 3]>) -> Self {
        let mut u0 = Vec::with_capacity((W * H) as usize);
        let mut shaft_fade = Vec::with_capacity((W * H) as usize);
        for y in 0..H {
            for x in 0..W {
                let (xf, yf) = (x as f32, y as f32);
                u0.push(xf - SUN_U as f32 * yf);
                // strongest at the top, gone by the meadow
                shaft_fade.push((1.15f32 - yf / 105.0f32).clamp(0.0, 1.0));
            }
        }
        Lighting {
            clear_cache: HashMap::new(),
            tiles: HashMap::new(),
            shadow_shapes,
            tile_shadow: Canvas::new(GT as i32, GT as i32),
            u0,
            shaft_fade,
        }
    }

    // ---------------------------------------------------------------- fields
    fn clear_val(&mut self, world: &World, cx: i64, cy: i64) -> (f32, f32) {
        if let Some(v) = self.clear_cache.get(&(cx, cy)) {
            return *v;
        }
        let x = (cx * CELL) as f64 + CELL as f64 / 2.0;
        let y = (cy * CELL) as f64 + CELL as f64 / 2.0;
        let v = (world.clearing(x, y) as f32, world.sun(x, y) as f32);
        if self.clear_cache.len() > 60000 {
            self.clear_cache.clear();
        }
        self.clear_cache.insert((cx, cy), v);
        v
    }

    /// Cell values bilinearly upsampled to pixels; [k][l] is world pixel
    /// (cx0*CELL+4+k, cy0*CELL+4+l). Returns (clearing, sun) fields, indexed [k * size + l].
    fn fields(&mut self, world: &World, cx0: i64, cy0: i64, n: usize) -> (Vec<f32>, Vec<f32>) {
        let mut g = [vec![0f32; n * n], vec![0f32; n * n]];
        for i in 0..n {
            for j in 0..n {
                let v = self.clear_val(world, cx0 + i as i64, cy0 + j as i64);
                g[0][i * n + j] = v.0;
                g[1][i * n + j] = v.1;
            }
        }
        let c = CELL as usize;
        let m = (n - 1) * c;
        let t = |k: usize| (k % c) as f32 / c as f32;
        let up = |g: &Vec<f32>| {
            // along the first axis
            let mut a = vec![0f32; m * n];
            for k in 0..m {
                let i = k / c;
                for j in 0..n {
                    let (lo, hi) = (g[i * n + j], g[(i + 1) * n + j]);
                    a[k * n + j] = lo + (hi - lo) * t(k);
                }
            }
            // along the second axis
            let mut b = vec![0f32; m * m];
            for k in 0..m {
                for l in 0..m {
                    let j = l / c;
                    let (lo, hi) = (a[k * n + j], a[k * n + j + 1]);
                    b[k * m + l] = lo + (hi - lo) * t(l);
                }
            }
            b
        };
        (up(&g[0]), up(&g[1]))
    }

    // ---------------------------------------------------------------- ground
    fn ground_tile(&mut self, world: &mut World, bx: i64, by: i64) -> Canvas {
        let (x0, y0) = (bx * GT, by * GT);
        let (cx0, cy0) = (x0.div_euclid(CELL) - 1, y0.div_euclid(CELL) - 1);
        let n = (GT / CELL + 2) as usize;
        let (cf, sf) = self.fields(world, cx0, cy0, n);
        let m = (n - 1) * CELL as usize;

        // tree shadows (cast toward the lower right)
        let red = [255, 0, 0, 255];
        self.tile_shadow.fill([0, 0, 0, 255]);
        for t in world.trees_in(x0 - 56, y0 - 26, GT + 64, GT + 30) {
            let shape = self.shadow_shapes[t.v as usize % self.shadow_shapes.len()];
            let (ox, oy) = ((t.x as i64 - x0) as f64, (t.y as i64 - y0) as f64);
            let pts = shape.map(|(px, py)| (ox + px, oy + py));
            self.tile_shadow.fill_triangle(pts, red);
        }

        let mut tile = Canvas::new(GT as i32, GT as i32);
        for py in 0..GT {
            for px in 0..GT {
                let (wx, wy) = (x0 + px, y0 + py);
                let k = (px + 4) as usize * m + (py + 4) as usize;
                let (c0, sun) = (cf[k], sf[k]);
                // ragged meadow edge
                let c = c0 + (ihash(wx.div_euclid(3), wy.div_euclid(2), 5) - 0.5) * 0.2f32;
                let cc = c.clamp(0.0, 1.0);
                // big soft blotches, stretched along the slope like brushed grass
                let sx = wx as f64 * 0.96 + wy as f64 * 0.27;
                let sy = wy as f64 - wx as f64 * 0.27;
                let blot = vnoise(sx, sy * 2.0, 9.0, 3) * 0.6 + vnoise(sx, sy * 2.0, 22.0, 4) * 0.4;
                let tex = (blot - 0.5) * 2.6 + ((ihash(wx.div_euclid(2), wy, 13) - 0.5) * 0.35f32) as f64;
                // ramp index: 1 forest floor .. 8 sunlit meadow (Y1), sunlit groves glow
                let lit = 0.6f32 + cc.powf(1.15) * (5.4f32 + 2.6f32 * sun);
                let spread = (cc * 1.5f32).clamp(0.15, 1.0);
                let grove = sun * 1.4f32 * (1.0 - cc);
                let mut g = lit as f64 + tex * spread as f64 + grove as f64;
                let shadowed = self.tile_shadow.get(px as i32, py as i32)[0] > 0;
                if shadowed {
                    g -= 1.6;
                }
                let idx = ((g + bayer(px, py) as f64 - 0.5).floor()).clamp(0.0, 8.0) as usize;
                let mut col = P::RAMP[idx];
                // misty, cool shaded grass on the slope below the meadow (checkered like the painting)
                if c > 0.3f32 && c < 0.55f32 && (wx + wy).rem_euclid(2) == 0 && blot > 0.64 && !shadowed {
                    col = P::MIST;
                }
                // flowers and sun-specks in the meadow
                let fl = ihash(wx, wy, 21);
                if fl < 0.005f32 && c > 0.72f32 && sun > 0.3f32 {
                    col = P::FLOWER;
                }
                if fl > 0.996f32 && c > 0.6f32 && sun > 0.3f32 {
                    col = P::Y2;
                }
                tile.set(px as i32, py as i32, col);
            }
        }
        tile
    }

    pub fn draw_ground(&mut self, target: &mut Canvas, world: &mut World, cam_x: i64, cam_y: i64) {
        if self.tiles.len() > 500 {
            self.tiles.clear();
        }
        for by in cam_y.div_euclid(GT)..=(cam_y + H as i64 - 1).div_euclid(GT) {
            for bx in cam_x.div_euclid(GT)..=(cam_x + W as i64 - 1).div_euclid(GT) {
                if !self.tiles.contains_key(&(bx, by)) {
                    let t = self.ground_tile(world, bx, by);
                    self.tiles.insert((bx, by), t);
                }
                target.blit(&self.tiles[&(bx, by)], (bx * GT - cam_x) as i32, (by * GT - cam_y) as i32);
            }
        }
        // bake one tile of the ring just outside the view ahead of time, so walking on
        // never has to bake a whole row of them in one frame
        let (x0, x1) = (cam_x.div_euclid(GT) - 1, (cam_x + W as i64 - 1).div_euclid(GT) + 1);
        let (y0, y1) = (cam_y.div_euclid(GT) - 1, (cam_y + H as i64 - 1).div_euclid(GT) + 1);
        let next = (y0..=y1).flat_map(|by| (x0..=x1).map(move |bx| (bx, by))).find(|k| !self.tiles.contains_key(k));
        if let Some((bx, by)) = next {
            let t = self.ground_tile(world, bx, by);
            self.tiles.insert((bx, by), t);
        }
    }

    // ---------------------------------------------------------------- shaft
    /// The hazy sun shaft beside each sunlit grove, pouring down-right from the top.
    pub fn apply(&self, surf: &mut Canvas, world: &World, cam_x: i64, cam_y: i64, t: f64) {
        let base = cam_x as f64 - SUN_U * cam_y as f64;
        let uc = base + W as f64 / 2.0;
        // (the shaft holds still: any drift would crawl its dithered edge over the ground)
        let _ = t;
        let center = world.sun_center(uc) + 108.0;
        let day = world.daylight(cam_x as f64 + W as f64 / 2.0); // 1 except where a chapter grows dark
        if day < 0.02 {
            return;
        }
        let base32 = base as f32;
        let inside_at = |i: usize| -> f32 {
            let u = (self.u0[i] + base32) as f64 - center;
            if u.abs() < 30.0 { self.shaft_fade[i] } else { 0.0 }
        };
        for y in 0..H {
            for x in 0..W {
                let i = (y * W + x) as usize;
                let inside = inside_at(i);
                if inside <= 0.0 {
                    continue;
                }
                let p = surf.px[i];
                let Some(ri) = ramp_of(p) else { continue };
                let mut amt = if ri <= 5 { 2.0 } else { 1.0 } * (inside * 1.6f32).min(1.0) as f64;
                if day < 1.0 {
                    amt *= day;
                }
                // the dither is pinned to the world, not the screen, so it moves with the ground
                let step = (amt + bayer(x as i64 + cam_x, y as i64 + cam_y) as f64 - 0.5).floor() as i64;
                let ni = (ri as i64 + step).clamp(0, P::RAMP.len() as i64 - 1) as usize;
                let c = P::RAMP[ni];
                surf.px[i] = [c[0], c[1], c[2], p[3]];
            }
        }
    }
}

/// The warm light of a memory: every ramp colour moves up the ramp by up to one step
/// (the lit greens more than the shadows), dithered, so it stays on the palette.
/// The cool misty grass warms into the meadow's half-light.
/// `cam` is the world position of the canvas' top-left: the dither is pinned to the world.
pub fn warm(surf: &mut Canvas, w: f64, cam: (i64, i64)) {
    for y in 0..surf.h {
        for x in 0..surf.w {
            let i = (y * surf.w + x) as usize;
            let p = surf.px[i];
            if p[3] == 0 {
                continue;
            }
            let b = bayer(x as i64 + cam.0, y as i64 + cam.1) as f64;
            let c = match ramp_of(p) {
                Some(ri) => {
                    let amt = w * if ri >= 3 { 1.0 } else { 0.5 };
                    let step = (amt + b - 0.5).floor().max(0.0) as usize;
                    P::RAMP[(ri + step).min(P::RAMP.len() - 1)]
                }
                None if [p[0], p[1], p[2]] == P::MIST && b < w * 0.8 => P::M1,
                None => continue,
            };
            surf.px[i] = [c[0], c[1], c[2], p[3]];
        }
    }
}

/// Soft dark edges, strongest in the corners: how a memory is framed. (Smooth, not
/// dithered: a dither fixed to the screen would crawl over the world as it moves.)
pub fn vignette(surf: &mut Canvas, strength: f64) {
    let (cx, cy) = (surf.w as f64 / 2.0, surf.h as f64 / 2.0);
    for y in 0..surf.h {
        for x in 0..surf.w {
            let (u, v) = ((x as f64 + 0.5 - cx) / cx, (y as f64 + 0.5 - cy) / cy);
            let e = u * u * 0.8 + v * v;
            let k = crate::world::smoothstep(0.45, 1.6, e) * strength;
            let a = (k.clamp(0.0, 1.0) * 255.0).round() as u8;
            surf.set_rgba(x, y, [P::INK[0], P::INK[1], P::INK[2], a]);
        }
    }
}

pub fn ramp_rgba(i: usize) -> [u8; 4] {
    pack(P::RAMP[i])
}
