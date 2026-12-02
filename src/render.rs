//! The game state and how one frame is put together.
//!
//! The world (ground, trees, sun shaft) is composited on the CPU into two
//! 322x182 game-pixel layers: `back` (ground and the trees behind the walker) and
//! `front` (trees in front of him). Everything else (walker, shadow, grass tufts,
//! flecks, motes, foreground pines) is placed at exact screen positions, so the
//! camera can glide by fractions of a game pixel without anything snapping.
//! `compose` lists those draws; the window (or the headless tools) carries them out.

use std::collections::HashMap;

use crate::canvas::Canvas;
use crate::fx::{Flecks, Motes, Tufts};
use crate::lighting::{self, Lighting};
use crate::palette::{self as P, Rgb};
use crate::player::{EventKind, Player};
use crate::sprites::{self, BoyFrames, Pose, TreeKey, TuftKey};
use crate::world::{Camera, World, VIEW_H, VIEW_W};

pub const CW: i32 = lighting::W;
pub const CH: i32 = lighting::H;

/// Which pre-built sprite to draw.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sprite {
    /// facing right?, pose, frame
    Boy(bool, Pose, usize),
    Tuft(TuftKey),
    /// 0 stand, 1 lie
    Shadow(usize),
    Fg(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Back,
    Front,
}

/// One screen-space draw. Sizes are in window pixels; sprites are stretched to
/// (w, h) with nearest-neighbour sampling.
#[derive(Clone, Copy, Debug)]
pub enum Draw {
    Layer { layer: Layer, x: i32, y: i32, w: i32, h: i32 },
    Sprite { sprite: Sprite, x: i32, y: i32, w: i32, h: i32, alpha: u8 },
    Rect { x: i32, y: i32, w: i32, h: i32, col: Rgb },
}

/// Draws for one frame: fill the window with `INK`, clip to `clip`, run `draws` in order.
pub struct Frame {
    pub clip: (i32, i32, i32, i32),
    pub scale: i32,
    pub draws: Vec<Draw>,
}

pub struct Game {
    pub world: World,
    pub player: Player,
    pub cam: Camera,
    pub light: Lighting,
    pub flecks: Flecks,
    pub motes: Motes,
    pub tufts: Tufts,
    pub trees: HashMap<TreeKey, Canvas>,
    pub boy: [BoyFrames; 2],
    pub fg: Vec<Canvas>,
    pub shadows: [Canvas; 2],
    pub tuft_sprites: HashMap<TuftKey, Canvas>,
    pub back: Canvas,
    pub front: Canvas,
    pub t: f64,
}

impl Game {
    pub fn new(seed: i64) -> Self {
        let world = World::new(seed);
        let player = Player::new(0.0, &world);
        let mut cam = Camera::new(0.0, 0.0);
        cam.snap(player.x, player.y);
        Game {
            light: Lighting::new(sprites::tree_shadows()),
            world,
            player,
            cam,
            flecks: Flecks::new(),
            motes: Motes::new(46),
            tufts: Tufts::new(),
            trees: sprites::build_trees(),
            boy: sprites::build_boy(),
            fg: sprites::build_foreground(),
            shadows: sprites::build_shadows(),
            tuft_sprites: sprites::build_tufts(),
            back: Canvas::new(CW, CH),
            front: Canvas::new(CW, CH),
            t: 0.0,
        }
    }

    /// Advance the simulation by dt seconds (t has already been advanced by the caller's clock).
    pub fn step(&mut self, dt: f64, dx: i32, jump: bool) {
        self.player.update(dt, dx, &self.world, jump);
        let steps = std::mem::take(&mut self.player.steps);
        for &(x, y, d) in &steps {
            self.flecks.kick(x, y, d, self.world.sun(x, y) > 0.35);
        }
        self.player.steps = steps;
        for e in self.player.events.clone() {
            let lit = self.world.sun(e.x, e.y) > 0.35;
            match e.kind {
                EventKind::Takeoff => self.flecks.burst(e.x, e.y, lit, 5, 0.7),
                EventKind::Land => self.flecks.burst(e.x, e.y, lit, 10, 0.6 + e.v.min(160.0) / 160.0),
            }
        }
        self.flecks.update(dt);
        self.cam.follow(self.player.x, self.player.y, dt);
        self.world.update(self.cam.x);
    }

    /// Integer camera position the world layers are drawn at.
    pub fn cam_px(&self) -> (i64, i64) {
        (self.cam.x.floor() as i64, self.cam.y.floor() as i64)
    }

    /// Paint the two game-pixel layers for the current state.
    pub fn render_layers(&mut self) {
        let (cx, cy) = self.cam_px();
        self.light.draw_ground(&mut self.back, &mut self.world, cx, cy);
        self.front.fill([0, 0, 0, 0]);
        let trees = self.world.trees_in(cx - 24, cy - 8, CW as i64 + 48, CH as i64 + 110);
        for t in trees {
            // sorted back to front
            let shape = (t.x as i64 * 31 + t.y as i64 * 17).rem_euclid(sprites::SHAPES as i64) as i32;
            let img = &self.trees[&(t.v, shape, t.tone, t.rim)];
            let layer = if t.y as f64 > self.player.y { &mut self.front } else { &mut self.back };
            layer.blit(img, t.x - img.w / 2 - cx as i32, t.y - img.h + 2 - cy as i32);
        }
        self.light.apply(&mut self.back, &self.world, cx, cy, self.t);
    }

    pub fn sprite(&self, s: Sprite) -> &Canvas {
        match s {
            Sprite::Boy(right, pose, i) => &self.boy[if right { 0 } else { 1 }][&pose][i],
            Sprite::Tuft(k) => &self.tuft_sprites[&k],
            Sprite::Shadow(i) => &self.shadows[i],
            Sprite::Fg(i) => &self.fg[i],
        }
    }

    /// Screen-space draws for a window of ww x wh pixels.
    pub fn compose(&mut self, ww: i32, wh: i32) -> Frame {
        let (w, h) = (VIEW_W, VIEW_H);
        let s = 1.max((ww / w).min(wh / h));
        let (ox, oy) = ((ww - w * s).div_euclid(2), (wh - h * s).div_euclid(2));
        let (camx, camy) = (self.cam.x, self.cam.y);
        let sf = s as f64;
        let to_screen =
            |wx: f64, wy: f64| (ox + ((wx - camx) * sf).round_ties_even() as i32, oy + ((wy - camy) * sf).round_ties_even() as i32);
        let mut d = Vec::new();
        let big = |g: &Game, sp: Sprite, x: i32, y: i32| {
            let c = g.sprite(sp);
            Draw::Sprite { sprite: sp, x, y, w: c.w * s, h: c.h * s, alpha: 255 }
        };

        let (cx, cy) = self.cam_px();
        let shift = to_screen(cx as f64, cy as f64);
        d.push(Draw::Layer { layer: Layer::Back, x: shift.0, y: shift.1, w: CW * s, h: CH * s });

        let t = self.t;
        let vis = self.tufts.visible(&self.world, camx, w as f64);
        let tuft_draws = |g: &Game, d: &mut Vec<Draw>, front: bool| {
            for tf in &vis {
                if (tf.y > g.player.y) != front {
                    continue;
                }
                let bend = Tufts::bend(tf, &g.player, t);
                let (sx, sy) = to_screen(tf.x - 3.0, tf.y - 5.0);
                d.push(big(g, Sprite::Tuft((tf.tone, bend, tf.v)), sx, sy));
            }
        };
        tuft_draws(self, &mut d, false);

        // soft contact shadow: longer when he lies down, smaller and fainter the higher he jumps
        let p = &self.player;
        let lying = p.lying_down();
        let sh = &self.shadows[lying as usize];
        let (mut sw, mut shh, mut alpha) = (sh.w * s, sh.h * s, 255u8);
        if p.z > 0.5 {
            let k = (1.0 - p.z / 30.0).max(0.45);
            sw = 2.max((sw as f64 * k) as i32);
            shh = 2.max((shh as f64 * k) as i32);
            alpha = (255.0 * (0.55 + 0.45 * k)) as u8;
        }
        let (sx, sy) = to_screen(p.x + if lying { 1.5 } else { 0.5 }, p.y + 0.5);
        d.push(Draw::Sprite {
            sprite: Sprite::Shadow(lying as usize),
            x: sx - sw.div_euclid(2),
            y: sy - shh.div_euclid(2),
            w: sw,
            h: shh,
            alpha,
        });

        let (pose, fi) = p.frame();
        let (bx, by) = to_screen(p.x - sprites::ANCHOR.0, p.y - p.z - sprites::ANCHOR.1);
        d.push(big(self, Sprite::Boy(p.facing_right, pose, fi), bx, by));
        tuft_draws(self, &mut d, true);

        for f in &self.flecks.items {
            let (sx, sy) = to_screen(f.x, f.y);
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col: f.col });
        }
        d.push(Draw::Layer { layer: Layer::Front, x: shift.0, y: shift.1, w: CW * s, h: CH * s });
        for (wx, wy, col) in self.motes.visible(&self.world, camx, camy, t) {
            let (sx, sy) = to_screen(wx, wy);
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col });
        }

        // near-black foreground pines, closer to the viewer => faster parallax
        let fx0 = camx * 1.35;
        for (x, v) in self.world.foreground_in(fx0 - 80.0, fx0 + w as f64 + 80.0) {
            let i = v as usize % self.fg.len();
            let img = &self.fg[i];
            let (iw, ih) = (img.w * s, img.h * s);
            let top = 92 + (x as i64 * 7919).rem_euclid(44) as i32;
            let px = ox + ((x as f64 - fx0) * sf).round_ties_even() as i32 - iw.div_euclid(2);
            d.push(Draw::Sprite { sprite: Sprite::Fg(i), x: px, y: oy + top * s, w: iw, h: ih, alpha: 255 });
        }
        Frame { clip: (ox, oy, w * s, h * s), scale: s, draws: d }
    }

    /// Carry out a frame on the CPU (headless tools, screenshots in tests). The window
    /// does the same on the GPU.
    pub fn paint(&self, frame: &Frame, ww: i32, wh: i32) -> Canvas {
        let mut out = Canvas::new(ww, wh);
        out.fill([P::INK[0], P::INK[1], P::INK[2], 255]);
        let (cx0, cy0, cw, ch) = frame.clip;
        let (cx1, cy1) = ((cx0 + cw).min(ww), (cy0 + ch).min(wh));
        let (cx0, cy0) = (cx0.max(0), cy0.max(0));
        let mut stretch = |src: &Canvas, x: i32, y: i32, w: i32, h: i32, alpha: u8| {
            if w <= 0 || h <= 0 {
                return;
            }
            // nearest-neighbour at pixel centres, the way the GPU samples
            for yy in y.max(cy0)..(y + h).min(cy1) {
                let sy = (((yy - y) as i64 * 2 + 1) * src.h as i64 / (2 * h as i64)) as i32;
                for xx in x.max(cx0)..(x + w).min(cx1) {
                    let sx = (((xx - x) as i64 * 2 + 1) * src.w as i64 / (2 * w as i64)) as i32;
                    let p = src.get(sx, sy);
                    let a = p[3] as u32 * alpha as u32 / 255;
                    if a == 0 {
                        continue;
                    }
                    let i = (yy * ww + xx) as usize;
                    let dst = out.px[i];
                    let mix = |s: u8, d: u8| ((s as u32 * a + d as u32 * (255 - a) + 127) / 255) as u8;
                    out.px[i] = [mix(p[0], dst[0]), mix(p[1], dst[1]), mix(p[2], dst[2]), 255];
                }
            }
        };
        for d in &frame.draws {
            match *d {
                Draw::Layer { layer, x, y, w, h } => {
                    let src = if layer == Layer::Back { &self.back } else { &self.front };
                    stretch(src, x, y, w, h, 255);
                }
                Draw::Sprite { sprite, x, y, w, h, alpha } => stretch(self.sprite(sprite), x, y, w, h, alpha),
                Draw::Rect { x, y, w, h, col } => {
                    let mut px = Canvas::new(1, 1);
                    px.set(0, 0, col);
                    stretch(&px, x, y, w, h, 255);
                }
            }
        }
        out
    }
}
