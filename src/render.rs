//! The game state and how one frame is put together.
//!
//! The world (ground, trees, sun shaft) is composited on the CPU into two
//! game-pixel layers the size of the view plus a 2px margin: `back` (ground and the trees behind the walker) and
//! `front` (trees in front of him). Everything else (walker, shadow, grass tufts,
//! flecks, motes, foreground pines) is placed at exact screen positions, so the
//! camera can glide by fractions of a game pixel without anything snapping.
//! `compose` lists those draws; the window (or the headless tools) carries them out.

use std::collections::HashMap;

use crate::canvas::Canvas;
use crate::chapter::{self, Act, Chapter, Hint, KiteState, StoneAt, BESIDE};
use crate::fx::{Flecks, Motes, Seeds, Tufts};
use crate::lighting::{self, bayer, ihash, Lighting};
use crate::palette::{self as P, Rgb};
use crate::player::{EventKind, Player, State, FOOT_Y};
use crate::sprites::{self, lit_index, BoyFrames, Pose, TreeKey, TuftKey, ADULT_POSES, LIGHTS, POSES};
use crate::world::{Camera, World, VIEW_H, VIEW_W};

pub const CW: i32 = lighting::W;
pub const CH: i32 = lighting::H;

/// Which pre-built sprite to draw.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sprite {
    /// facing right?, light (sprites::LIGHTS), pose, frame
    Boy(bool, u8, Pose, usize),
    /// the other one: facing right?, light, pose, frame
    Adult(bool, u8, Pose, usize),
    /// the other one remembered: facing right?, level, pose, frame
    Ghost(bool, u8, Pose, usize),
    Tuft(TuftKey),
    /// 0 stand, 1 lie, 2 the other one lying
    Shadow(usize),
    Fg(usize),
    Prop(Prop),
}

/// The chapter's objects.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Prop {
    Rock,
    StepStone,
    /// leaning -1, 0, 1; worn (years later)
    Kite(i32, bool),
    KiteFlat,
    KiteShadow,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Back,
    Front,
    /// the dithered black of a fade, fixed to the screen
    Veil,
    /// the soft dark edges of a memory
    Vignette,
}

/// One screen-space draw. Sizes are in window pixels; sprites are stretched to
/// (w, h) with nearest-neighbour sampling.
#[derive(Clone, Copy, Debug)]
pub enum Draw {
    /// rows: the band of the layer's rows (first, count) that has anything in it; the
    /// window draws only that (painting on the CPU, the whole layer is the same)
    Layer { layer: Layer, x: i32, y: i32, w: i32, h: i32, rows: (i32, i32) },
    Sprite { sprite: Sprite, x: i32, y: i32, w: i32, h: i32, alpha: u8 },
    Rect { x: i32, y: i32, w: i32, h: i32, col: Rgb },
}

/// Draws for one frame: fill the window with `INK`, clip to `clip`, run `draws` in order.
pub struct Frame {
    pub clip: (i32, i32, i32, i32),
    pub scale: i32,
    pub draws: Vec<Draw>,
}

/// The whole-number scale the view is drawn at in a ww x wh window: the largest that
/// fits, or one larger if that fills the window and cuts off no more than a sliver of
/// the view's edges (a window a little smaller than 4x, or a TV that is not 1080p).
pub fn view_scale(ww: i32, wh: i32) -> i32 {
    let (w, h) = (VIEW_W, VIEW_H);
    let fit = 1.max((ww / w).min(wh / h));
    let cover = ((ww + w - 1) / w).max((wh + h - 1) / h);
    let cut = |view: i32, win: i32| (view - win) as f64 / view as f64;
    if cover > fit && cut(w * cover, ww) <= 0.12 && cut(h * cover, wh) <= 0.12 {
        cover
    } else {
        fit
    }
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
    pub boy: Vec<BoyFrames>,
    pub adult: Vec<BoyFrames>,
    pub ghosts: HashMap<(bool, u8, Pose, usize), Canvas>,
    pub fg: Vec<Canvas>,
    pub shadows: [Canvas; 3],
    pub tuft_sprites: HashMap<TuftKey, Canvas>,
    pub props: HashMap<Prop, Canvas>,
    pub chapter: Chapter,
    pub seeds: Seeds,
    drift: f64,
    pub back: Canvas,
    pub front: Canvas,
    /// the rows of `front` that trees were drawn into this frame
    front_rows: (i32, i32),
    pub veil: Canvas,
    veil_at: f64,
    pub vignette: Canvas,
    vignette_at: f64,
    pub t: f64,
}

fn build_props() -> HashMap<Prop, Canvas> {
    let mut m = HashMap::new();
    m.insert(Prop::Rock, sprites::rock(5, 3));
    m.insert(Prop::StepStone, sprites::stepping_stone());
    for tilt in -1..=1 {
        for worn in [false, true] {
            m.insert(Prop::Kite(tilt, worn), sprites::kite(tilt, worn));
        }
    }
    m.insert(Prop::KiteFlat, sprites::kite_flat());
    m.insert(Prop::KiteShadow, sprites::kite_shadow());
    m
}

impl Game {
    pub fn new(seed: i64) -> Self {
        let world = World::shaped(seed, chapter::shape(seed));
        let player = chapter::start_player(&world);
        let adult = sprites::build_adult();
        let mut cam = Camera::new(0.0, 0.0);
        cam.snap(player.x, player.y);
        Game {
            chapter: Chapter::new(&world, &player),
            seeds: Seeds::new(),
            drift: 0.0,
            props: build_props(),
            veil: Canvas::new(CW, CH),
            veil_at: -1.0,
            vignette: Canvas::new(CW, CH),
            vignette_at: -1.0,
            ghosts: sprites::build_ghosts(&adult),
            adult,
            light: Lighting::new(sprites::tree_shadows()),
            world,
            player,
            cam,
            flecks: Flecks::new(),
            motes: Motes::new(46 * 9 / 4), // as dense as before over the larger view
            tufts: Tufts::new(),
            trees: sprites::build_trees(),
            boy: sprites::build_boy(),
            fg: sprites::build_foreground(),
            shadows: sprites::build_shadows(),
            tuft_sprites: sprites::build_tufts(),
            back: Canvas::new(CW, CH),
            front: Canvas::new(CW, CH),
            front_rows: (0, 0),
            t: 0.0,
        }
    }

    /// Back to the hilltop, as at the start (the sprites are kept).
    pub fn restart(&mut self) {
        let seed = self.world.seed;
        self.world = World::shaped(seed, chapter::shape(seed));
        self.player = chapter::start_player(&self.world);
        self.cam.snap(self.player.x, self.player.y);
        self.chapter = Chapter::new(&self.world, &self.player);
        self.flecks = Flecks::new();
        self.seeds = Seeds::new();
        self.drift = 0.0;
        self.t = 0.0;
    }

    /// Every sprite `compose` may ask for (to upload them once).
    pub fn all_sprites(&self) -> Vec<Sprite> {
        let mut v = Vec::new();
        for right in [true, false] {
            for l in 0..LIGHTS as u8 {
                let frames = &self.boy[lit_index(right, l)];
                for pose in POSES {
                    for i in 0..frames[&pose].len() {
                        v.push(Sprite::Boy(right, l, pose, i));
                    }
                }
                let frames = &self.adult[lit_index(right, l)];
                for pose in ADULT_POSES {
                    for i in 0..frames[&pose].len() {
                        v.push(Sprite::Adult(right, l, pose, i));
                    }
                }
            }
        }
        v.extend(self.ghosts.keys().map(|&(r, l, pose, i)| Sprite::Ghost(r, l, pose, i)));
        v.extend(self.tuft_sprites.keys().map(|k| Sprite::Tuft(*k)));
        v.extend((0..self.shadows.len()).map(Sprite::Shadow));
        v.extend((0..self.fg.len()).map(Sprite::Fg));
        v.extend(self.props.keys().map(|k| Sprite::Prop(*k)));
        v
    }

    /// Advance the simulation by dt seconds (t has already been advanced by the caller's clock).
    /// `act` picks up or puts down.
    pub fn step(&mut self, dt: f64, dx: i32, jump: bool, act: bool, lie: bool) {
        let (dx, jump, lie) = self.chapter.input(&self.player, dx, jump, lie);
        let prev_x = self.player.x;
        if lie && dx == 0 && !jump {
            if matches!(self.player.state, State::Lying | State::Settling) {
                self.player.get_up();
            } else {
                self.player.lie_down();
            }
        }
        self.player.update(dt, dx, &self.world, jump);
        if self.player.wade == 0.0 {
            let steps = std::mem::take(&mut self.player.steps);
            for &(x, y, d) in &steps {
                self.flecks.kick(x, y, d, self.world.sun(x, y) > 0.35);
            }
            self.player.steps = steps;
        }
        for e in self.player.events.clone() {
            if !self.chapter.dry(&self.world, e.x) {
                continue; // the chapter splashes instead
            }
            let lit = self.world.sun(e.x, e.y) > 0.35;
            match e.kind {
                EventKind::Takeoff => self.flecks.burst(e.x, e.y, lit, 5, 0.7),
                EventKind::Land => self.flecks.burst(e.x, e.y, lit, 10, 0.6 + e.v.min(160.0) / 160.0),
            }
        }
        self.chapter.update(dt, (act, lie), prev_x, &mut self.player, &self.world, &mut self.flecks);
        self.flecks.update(dt);
        let gust = self.chapter.gust;
        self.drift += (gust - 0.15).max(0.0) * 45.0 * dt;
        self.cam.follow(self.player.x, self.player.y, dt);
        self.seeds.update(dt, gust, self.cam.x, self.cam.y, self.t);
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
        self.draw_water(cx, cy);
        self.front.fill([0, 0, 0, 0]);
        let (mut f0, mut f1) = (CH, 0);
        let trees = self.world.trees_in(cx - 24, cy - 8, CW as i64 + 48, CH as i64 + 110);
        // in the wind the trees sway from their roots, the lone pine most of all
        let g = self.chapter.gust;
        let amp = ((g - 0.3) / 0.7).max(0.0) * 1.7;
        let pine = self.chapter.pine_xy;
        for t in trees {
            // sorted back to front
            let shape = (t.x as i64 * 31 + t.y as i64 * 17).rem_euclid(sprites::SHAPES as i64) as i32;
            let img = &self.trees[&(t.v, shape, t.tone, t.rim)];
            let in_front = t.y as f64 > self.player.y;
            let layer = if in_front { &mut self.front } else { &mut self.back };
            let (x, y) = (t.x - img.w / 2 - cx as i32, t.y - img.h + 2 - cy as i32);
            if in_front {
                (f0, f1) = (f0.min(y), f1.max(y + img.h));
            }
            let lone = t.x as f64 == pine.0 && t.y as f64 == pine.1;
            let a = if lone { (g - 0.15).max(0.0) * 2.8 } else { amp };
            if a > 0.0 {
                let top = a * (self.t * if lone { 3.1 } else { 2.1 } + t.x as f64 * 0.07).sin();
                layer.blit_sway(img, x, y, top);
            } else {
                layer.blit(img, x, y);
            }
        }
        self.front_rows = (f0.clamp(0, CH), (f1.clamp(0, CH) - f0.clamp(0, CH)).max(0));
        self.light.apply(&mut self.back, &self.world, cx, cy, self.t);
        let warm = self.chapter.warmth();
        if warm > 0.01 {
            lighting::warm(&mut self.back, warm);
            lighting::warm(&mut self.front, warm);
        }
        let vq = (warm * 16.0).round() / 16.0;
        if self.vignette_at != vq {
            self.vignette_at = vq;
            lighting::vignette(&mut self.vignette, vq * 0.75);
        }
        if self.veil_at != self.chapter.veil {
            self.veil_at = self.chapter.veil;
            let v = self.veil_at as f32;
            for y in 0..CH {
                for x in 0..CW {
                    let a = if v >= 1.0 || bayer(x as i64, y as i64) < v { 255 } else { 0 };
                    self.veil.set_rgba(x, y, [P::INK[0], P::INK[1], P::INK[2], a]);
                }
            }
        }
    }

    /// The old footbridge over the deep stream: its posts broken off short on both
    /// banks, and while he remembers it the deck between them, dithered in and out
    /// with the memory.
    fn draw_bridge(&self, d: &mut Vec<Draw>, to_screen: &dyn Fn(f64, f64) -> (i32, i32), s: i32) {
        let ch = &self.chapter;
        let (a, b) = ch.bridge;
        let (x0, x1) = (a.floor() as i64 - 3, b.ceil() as i64 + 3);
        let feet = |x: f64| (self.world.path_y(x) + FOOT_Y).round();
        let dot = |d: &mut Vec<Draw>, x: f64, y: f64, col: Rgb| {
            let (sx, sy) = to_screen(x, y);
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col });
        };
        let level = if ch.bridge_up() { ch.ghost_level() } else { 0 };
        if level > 0 {
            let frac = level as f32 / sprites::GHOST_LEVELS as f32;
            for xi in x0..=x1 {
                let x = xi as f64;
                let y = feet(x);
                let lit = self.world.sun(x, y) > 0.35;
                let seam = xi.rem_euclid(4) == 0;
                for dy in -3..=2i64 {
                    if bayer(xi, y as i64 + dy) >= frac {
                        continue;
                    }
                    let col = if dy == 2 {
                        P::COAT_R[4] // the shadowed edge
                    } else if seam {
                        P::COAT_R[3]
                    } else if dy == -3 {
                        P::COAT_R[if lit { 0 } else { 1 }]
                    } else {
                        P::COAT_R[if lit { 1 } else { 2 }]
                    };
                    dot(d, x, y + dy as f64, col);
                }
            }
        }
        // the posts, one each side of the path at both ends, broken off short
        for x in [x0, x1] {
            let y = feet(x as f64);
            for (side, h) in [(-4.0, 4), (3.0, 3)] {
                for k in 0..h {
                    let yy = y + side - k as f64;
                    dot(d, x as f64, yy, if k == h - 1 { P::COAT_R[2] } else { P::COAT_R[3] });
                    dot(d, x as f64 + 1.0, yy, P::COAT_R[4]);
                }
            }
        }
    }

    /// The brook, painted over the baked ground: dark water that keeps the light and
    /// shadow of the ground under it, bright banks on the sunny side, and glints
    /// running downstream.
    fn draw_water(&mut self, cx: i64, cy: i64) {
        let Some(shape) = &self.world.shape else { return };
        let t = self.t;
        for st in &shape.streams {
            for y in 0..CH {
                let wy = cy + y as i64;
                let (c, h) = (st.centre(wy as f64), st.half_at(wy as f64));
                let x0 = ((c - h - 2.0).floor() as i64 - cx).max(0) as i32;
                let x1 = ((c + h + 2.0).ceil() as i64 - cx).min(CW as i64 - 1) as i32;
                for x in x0..=x1 {
                    let wx = cx + x as i64;
                    let d = h - (wx as f64 + 0.5 - c).abs();
                    let p = self.back.get(x, y);
                    let gi = P::ramp_index([p[0], p[1], p[2]]).unwrap_or(6) as f64;
                    let left = (wx as f64) < c;
                    let b = bayer(wx, wy) as f64;
                    if d < -1.0 {
                        continue;
                    }
                    let col = if d < 0.0 {
                        P::RAMP[((gi - 2.0).max(0.0)) as usize] // wet earth along the bank
                    } else if d < 1.0 {
                        // lit lip on the near bank, dark undercut on the far one
                        if left { P::RAMP[(gi as usize).clamp(4, 7)] } else { P::BG0 }
                    } else {
                        // grey-green water that keeps the light of the ground under it,
                        // darker in the deep middle
                        let level = 0.9 + gi * 0.42 - 0.8 * ((d - 1.0) / 9.0).min(1.0) + b - 0.5;
                        let li = (level.floor() as i64).clamp(0, 3) as usize;
                        let mut col = [P::BG, P::D1, P::D2, P::MIST][li];
                        // ripples: short level dashes drifting downstream
                        let row = (wy as f64 - t * 12.0).floor() as i64;
                        let u = wx + row * 7;
                        if ihash(u.div_euclid(4), row, 67) < 0.13 && u.rem_euclid(4) < 3 {
                            col = if li >= 3 { P::FLOWER } else if li >= 1 { P::MIST } else { P::D2 };
                            if gi >= 7.0 && ihash(u, row, 68) < 0.3 {
                                col = P::Y2; // sun on the water
                            }
                        }
                        col
                    };
                    self.back.set(x, y, col);
                }
            }
        }
    }

    /// How much light falls on a figure standing at (x, y): 0 sun, 1 open meadow, 2 shade.
    /// Remembering, everything is in the sun.
    pub fn light_at(&self, x: f64, y: f64) -> u8 {
        if self.chapter.warmth() > 0.5 {
            return 0;
        }
        let w = &self.world;
        if w.sun(x, y) > 0.35 {
            0
        } else if w.clearing(x, y) > 0.55 && w.daylight(x) > 0.45 {
            1
        } else {
            2
        }
    }

    pub fn sprite(&self, s: Sprite) -> &Canvas {
        match s {
            Sprite::Boy(right, l, pose, i) => &self.boy[lit_index(right, l)][&pose][i],
            Sprite::Adult(right, l, pose, i) => &self.adult[lit_index(right, l)][&pose][i],
            Sprite::Ghost(right, l, pose, i) => &self.ghosts[&(right, l, pose, i)],
            Sprite::Tuft(k) => &self.tuft_sprites[&k],
            Sprite::Shadow(i) => &self.shadows[i],
            Sprite::Fg(i) => &self.fg[i],
            Sprite::Prop(p) => &self.props[&p],
        }
    }

    /// Screen-space draws for a window of ww x wh pixels.
    pub fn compose(&mut self, ww: i32, wh: i32) -> Frame {
        let (w, h) = (VIEW_W, VIEW_H);
        let s = view_scale(ww, wh);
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
        d.push(Draw::Layer { layer: Layer::Back, x: shift.0, y: shift.1, w: CW * s, h: CH * s, rows: (0, CH) });

        let t = self.t;
        let ch = &self.chapter;
        let gust = ch.gust;
        let px = |c: Rgb| move |d: &mut Vec<Draw>, (x, y): (i32, i32)| d.push(Draw::Rect { x, y, w: s, h: s, col: c });
        // a line of whole world pixels (it moves with the world, so it never shimmers)
        let pixel_line = |d: &mut Vec<Draw>, pts: &[(f64, f64)], col: Rgb| {
            let mut last = (i64::MIN, i64::MIN);
            for w in pts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
                for i in 0..=n {
                    let u = i as f64 / n as f64;
                    let q = ((a.0 + (b.0 - a.0) * u).round() as i64, (a.1 + (b.1 - a.1) * u).round() as i64);
                    if q != last {
                        last = q;
                        px(col)(d, to_screen(q.0 as f64, q.1 as f64));
                    }
                }
            }
        };

        // ---- things on the ground, behind him
        let k = &ch.kite;
        let carried = ch.act == Act::Past && !ch.kite_up;
        let string_held = !carried || ch.launch.is_some_and(|lt| lt > chapter::HANDED);
        if !carried && k.z > 2.0 && k.state != KiteState::Away && k.state != KiteState::Caught {
            // the kite's shadow, cast toward the lower right like the trees'
            let (sx, sy) = to_screen(k.x + k.z * 0.5 - 2.0, k.y + k.z * 0.22 - 1.0);
            let a = (150.0 * (1.0 - k.z / 140.0).max(0.35)) as u8;
            let c = self.sprite(Sprite::Prop(Prop::KiteShadow));
            d.push(Draw::Sprite { sprite: Sprite::Prop(Prop::KiteShadow), x: sx, y: sy, w: c.w * s, h: c.h * s, alpha: a });
        }
        for (i, sl) in ch.slots.iter().enumerate() {
            if sl.filled {
                let (sx, sy) = to_screen(sl.x - 3.0, sl.y - 1.0);
                d.push(big(self, Sprite::Prop(Prop::StepStone), sx, sy));
                // the brook breaking round it
                let ph = ((t * 3.0 + i as f64 * 1.7) as i64).rem_euclid(3);
                px(P::MIST)(&mut d, to_screen(sl.x - 4.0 - (ph == 0) as i32 as f64, sl.y + 2.0));
                px(P::MIST)(&mut d, to_screen(sl.x + 4.0 + (ph == 1) as i32 as f64, sl.y + 2.0));
                if ph == 2 {
                    px(P::FLOWER)(&mut d, to_screen(sl.x + 5.0, sl.y + 1.0));
                }
            }
        }
        self.draw_bridge(&mut d, &to_screen, s);
        for (i, st) in ch.stones.iter().enumerate() {
            if st.at == StoneAt::Ground {
                let (sx, sy) = to_screen(st.x - 2.0, st.y - 2.0);
                d.push(big(self, Sprite::Prop(Prop::Rock), sx, sy));
                // a glint now and then when he comes near: something could be done with it
                let near = (st.x - self.player.x).abs() < 40.0 && !self.player.carrying;
                if near && (t * 0.9 + i as f64 * 0.37).fract() < 0.12 {
                    px(P::Y2)(&mut d, to_screen(st.x - 1.0, st.y - 3.0));
                }
            }
        }
        if k.state == KiteState::Resting {
            let (sx, sy) = to_screen(k.x - 4.0, k.y - 1.0);
            d.push(big(self, Sprite::Prop(Prop::KiteFlat), sx, sy));
            // its string lies in the grass behind it
            let pts: Vec<(f64, f64)> = (0..=4).map(|i| (k.x - 4.0 - i as f64 * 3.0, k.y + 1.0 + ((i as f64) * 1.3).sin())).collect();
            pixel_line(&mut d, &pts, P::SHOE);
        }

        let vis: Vec<_> = self
            .tufts
            .visible(&self.world, camx, w as f64)
            .into_iter()
            .filter(|tf| self.world.water(tf.x, tf.y) < -1.0)
            .collect();
        let tuft_draws = |g: &Game, d: &mut Vec<Draw>, front: bool| {
            for tf in &vis {
                if (tf.y > g.player.y) != front {
                    continue;
                }
                let bend = Tufts::bend(tf, &g.player, t, gust);
                let (sx, sy) = to_screen(tf.x - 3.0, tf.y - 5.0);
                d.push(big(g, Sprite::Tuft((tf.tone, bend, tf.v)), sx, sy));
            }
        };
        tuft_draws(self, &mut d, false);

        // the other one, a little further into the picture: walking with him in the past,
        // lying beside him when he remembers
        let p = &self.player;
        if matches!(ch.act, Act::Past | Act::Cut) {
            let c = &ch.companion;
            let cy = c.y - BESIDE;
            let lying = c.lying_down();
            let sh = Sprite::Shadow(if lying { 2 } else { 0 });
            let shc = self.sprite(sh);
            let (sx, sy) = to_screen(c.x + if lying { 2.0 } else { 0.5 }, cy + 0.5);
            d.push(Draw::Sprite { sprite: sh, x: sx - shc.w * s / 2, y: sy - shc.h * s / 2, w: shc.w * s, h: shc.h * s, alpha: 255 });
            let (pose, fi) = c.frame();
            let (ax, ay) = to_screen(c.x - sprites::ADULT_ANCHOR.0, cy - sprites::ADULT_ANCHOR.1);
            d.push(big(self, Sprite::Adult(c.facing_right, self.light_at(c.x, cy), pose, fi), ax, ay));
        }
        let level = ch.ghost_level();
        if let Some(g) = ch.ghost_view(p) {
            // where he remembers them depends on where he lies: the places remember
            let (gx, gy, pose, right, wet) = (g.x, g.y, g.pose, g.right, g.wet);
            // grounded by a shadow that comes and goes with the memory
            let alpha = (255.0 * level as f64 / sprites::GHOST_LEVELS as f64) as u8;
            if !wet {
                let lying = matches!(pose, Pose::Lie | Pose::Recline | Pose::Sit);
                let sh = Sprite::Shadow(if lying { 2 } else { 0 });
                let shc = self.sprite(sh);
                let (sx, sy) = to_screen(gx + if lying { 2.0 } else { 0.5 }, gy + 0.5);
                d.push(Draw::Sprite { sprite: sh, x: sx - shc.w * s / 2, y: sy - shc.h * s / 2, w: shc.w * s, h: shc.h * s, alpha });
            }
            let n = self.ghosts.keys().filter(|k| k.0 == right && k.1 == level && k.2 == pose).count().max(1);
            let fi = ((t / 1.5) as usize + 1) % n; // breathing out of step with him
            let sink = if wet { 3.0 } else { 0.0 };
            let (ax, ay) = to_screen(gx - sprites::ADULT_ANCHOR.0, gy + sink - sprites::ADULT_ANCHOR.1);
            d.push(big(self, Sprite::Ghost(right, level, pose, fi), ax, ay));
            if wet {
                // the brook closes round the remembered legs
                let ph = ((t * 3.0) as i64).rem_euclid(3) as f64;
                px(P::MIST)(&mut d, to_screen(gx - 3.0 - (ph == 0.0) as i32 as f64, gy + 1.0));
                px(P::MIST)(&mut d, to_screen(gx + 3.0 + (ph == 1.0) as i32 as f64, gy + 1.0));
            }
        }

        // soft contact shadow: longer when he lies down, smaller and fainter the higher he jumps
        let lying = p.lying_down();
        let sh = &self.shadows[lying as usize];
        let (mut sw, mut shh, mut alpha) = (sh.w * s, sh.h * s, 255u8);
        if p.z > 0.5 {
            let k = (1.0 - p.z / 30.0).max(0.45);
            sw = 2.max((sw as f64 * k) as i32);
            shh = 2.max((shh as f64 * k) as i32);
            alpha = (255.0 * (0.55 + 0.45 * k)) as u8;
        }
        if p.wade == 0.0 {
            let (sx, sy) = to_screen(p.x + if lying { 1.5 } else { 0.5 }, p.y + 0.5);
            d.push(Draw::Sprite {
                sprite: Sprite::Shadow(lying as usize),
                x: sx - sw.div_euclid(2),
                y: sy - shh.div_euclid(2),
                w: sw,
                h: shh,
                alpha,
            });
        }

        let (pose, fi) = p.frame();
        let (bx, by) = to_screen(p.x - sprites::ANCHOR.0, p.y - p.z + p.wade - sprites::ANCHOR.1);
        let light = self.light_at(p.x, p.y);
        d.push(big(self, Sprite::Boy(p.facing_right, light, pose, fi), bx, by));
        if ch.act == Act::Present && !p.carrying && p.kneel == 0.0 && p.wade == 0.0 {
            // all that is left in his hand: a short end of string
            let (hx, hy) = Chapter::hand(p);
            let dir = if p.facing_right { 1.0 } else { -1.0 };
            let sway = (t * 1.7).sin() * 0.6 - p.vx * 0.03;
            let lying = p.lying_down();
            let pts: Vec<(f64, f64)> = (0..=3)
                .map(|i| {
                    let i = i as f64;
                    if lying { (hx + dir * (i * 1.2), hy + 1.0 + i * 0.3) } else { (hx - dir * 0.3 * i + sway * i * 0.4, hy + 1.0 + i) }
                })
                .collect();
            pixel_line(&mut d, &pts, P::SHOE_R[2]);
        }
        if let Some((hint, hx, hy)) = ch.hint(&self.world, p) {
            if (t * 0.8).fract() < 0.78 {
                // no words: a small picture says what can be done
                const ARROW: [&str; 5] = ["#..", "##.", "###", "##.", "#.."];
                const KEY_C: [&str; 9] = ["#######", "#.....#", "#..##.#", "#.#...#", "#.#...#", "#.#...#", "#..##.#", "#.....#", "#######"];
                const KEY: [&str; 9] = ["#######", "#.....#", "#.###.#", "#.#...#", "#.##..#", "#.#...#", "#.###.#", "#.....#", "#######"];
                const SPACE: [&str; 5] = ["#############", "#...........#", "#...........#", "#.#.......#.#", "#############"];
                let stamp = |d: &mut Vec<Draw>, rows: &[&str], cx: f64, cy: f64, flip: bool| {
                    let w = rows[0].len() as f64;
                    let (x0, y0) = ((cx - (w / 2.0).floor()).round(), (cy - rows.len() as f64).round());
                    for (j, row) in rows.iter().enumerate() {
                        for (i, ch) in row.chars().enumerate() {
                            if ch == '#' {
                                let i = if flip { w as usize - 1 - i } else { i };
                                px(P::FLOWER)(d, to_screen(x0 + i as f64, y0 + j as f64));
                            }
                        }
                    }
                };
                match hint {
                    Hint::Walk => {
                        stamp(&mut d, &ARROW, hx + 5.0, hy, false);
                        stamp(&mut d, &ARROW, hx - 5.0, hy, true);
                    }
                    Hint::Toward(dir) => stamp(&mut d, &ARROW, hx + 5.0 * dir as f64, hy, dir < 0),
                    Hint::Rest => stamp(&mut d, &KEY_C, hx, hy, false),
                    Hint::Act => stamp(&mut d, &KEY, hx, hy, false),
                    Hint::Jump => stamp(&mut d, &SPACE, hx, hy, false),
                }
            }
        }
        if p.wade > 0.0 {
            // knee-deep: the water closes over his feet, rippling round his legs
            let (fx, fy) = (p.x.round(), (p.y + 1.0).round());
            let (lx, ly) = ((fx - cx as f64) as i32, (fy - cy as f64) as i32);
            for row in 0..p.wade as i32 {
                for dx in -3..=3 {
                    let c = if ly - row >= 0 && ly - row < CH && lx + dx >= 0 && lx + dx < CW {
                        let q = self.back.get(lx + dx, ly - row);
                        [q[0], q[1], q[2]]
                    } else {
                        P::D2
                    };
                    let edge = row == p.wade as i32 - 1 && (dx == -3 || dx == 3 || ((t * 6.0) as i32 + dx).rem_euclid(4) == 0);
                    px(if edge { P::MIST } else { c })(&mut d, to_screen(fx + dx as f64, fy - row as f64));
                }
            }
        }
        tuft_draws(self, &mut d, true);

        for f in &self.flecks.items {
            let (sx, sy) = to_screen(f.x, f.y);
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col: f.col });
        }
        // stones in the air, between his hands and where they land
        for st in &ch.stones {
            if let StoneAt::Thrown { .. } = st.at {
                let (sx, sy) = to_screen(st.x - 2.0, st.y - st.z - 2.0);
                d.push(big(self, Sprite::Prop(Prop::Rock), sx, sy));
            }
        }
        if self.front_rows.1 > 0 {
            d.push(Draw::Layer { layer: Layer::Front, x: shift.0, y: shift.1, w: CW * s, h: CH * s, rows: self.front_rows });
        }
        for (wx, wy, col) in self.motes.visible(&self.world, camx, camy, t, self.drift) {
            let (sx, sy) = to_screen(wx, wy);
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col });
        }
        for &(x, y, _, _, col) in &self.seeds.items {
            px(col)(&mut d, to_screen(x, y));
        }

        // ---- the kite, high up
        if !matches!(k.state, KiteState::Resting | KiteState::Away) {
            let tilt = (k.flutter * 1.4).round().clamp(-1.0, 1.0) as i32;
            let (kx, ky) = (k.x, k.y - k.z);
            // its tail streams downwind and below, waving
            let tail: Vec<(f64, f64)> = (0..=10)
                .map(|i| {
                    let i = i as f64;
                    if carried {
                        // hanging down by their side, swinging a little
                        return (kx + (t * 2.0 + i * 0.5).sin() * i * 0.12, ky + 6.0 + i * 0.9);
                    }
                    let wave = (t * 7.0 - i * 0.9).sin() * i * 0.2;
                    (kx - i * (0.5 + 0.6 * gust), ky + 6.0 + i * (0.8 - 0.4 * gust) + wave)
                })
                .collect();
            pixel_line(&mut d, &tail, P::SHIRT_DARK);
            for &i in &[3usize, 6, 9] {
                let (bx, by) = tail[i];
                px(P::FLOWER)(&mut d, to_screen((bx - 1.0).round(), by.round()));
                px(P::FLOWER)(&mut d, to_screen((bx + 1.0).round(), by.round()));
            }
            // the string: in his hand, or trailing loose
            let start = (kx, ky + 3.0);
            let pts: Vec<(f64, f64)> = if k.state == KiteState::Held {
                let (hx, hy) = Chapter::hand(p);
                let sag = 10.0 + 4.0 * (t * 0.8).sin();
                (0..=16)
                    .map(|i| {
                        let u = i as f64 / 16.0;
                        let (lx, ly) = (hx + (start.0 - hx) * u, hy + (start.1 - hy) * u);
                        (lx, ly + sag * 4.0 * u * (1.0 - u))
                    })
                    .collect()
            } else {
                // the loose end hangs under it, swinging
                (0..=7)
                    .map(|i| {
                        let i = i as f64;
                        (start.0 + 1.0 - i * 0.3 * gust + (t * 2.0 + i * 0.4).sin() * i * 0.25, start.1 + 2.0 + i * 2.4)
                    })
                    .collect()
            };
            if string_held {
                pixel_line(&mut d, &pts, P::FLOWER);
            }
            let (sx, sy) = to_screen(kx - 5.0, ky - 5.0);
            d.push(big(self, Sprite::Prop(Prop::Kite(tilt, ch.act == Act::Present)), sx, sy));
        }

        // near-black foreground pines, closer to the viewer => faster parallax
        let fx0 = camx * 1.35;
        for (x, v) in self.world.foreground_in(fx0 - 80.0, fx0 + w as f64 + 80.0) {
            let i = v as usize % self.fg.len();
            let img = &self.fg[i];
            let (iw, ih) = (img.w * s, img.h * s);
            let top = h - 88 + (x as i64 * 7919).rem_euclid(44) as i32;
            let px = ox + ((x as f64 - fx0) * sf).round_ties_even() as i32 - iw.div_euclid(2);
            d.push(Draw::Sprite { sprite: Sprite::Fg(i), x: px, y: oy + top * s, w: iw, h: ih, alpha: 255 });
        }
        if self.vignette_at > 0.0 {
            d.push(Draw::Layer { layer: Layer::Vignette, x: ox, y: oy, w: CW * s, h: CH * s, rows: (0, CH) });
        }
        if self.chapter.veil > 0.0 {
            d.push(Draw::Layer { layer: Layer::Veil, x: ox, y: oy, w: CW * s, h: CH * s, rows: (0, CH) });
        }
        // when the view is a little larger than the window, its edges are cut off
        let (x0, y0) = (ox.max(0), oy.max(0));
        let clip = (x0, y0, (ox + w * s).min(ww) - x0, (oy + h * s).min(wh) - y0);
        Frame { clip, scale: s, draws: d }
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
                Draw::Layer { layer, x, y, w, h, .. } => {
                    let src = match layer {
                        Layer::Back => &self.back,
                        Layer::Front => &self.front,
                        Layer::Veil => &self.veil,
                        Layer::Vignette => &self.vignette,
                    };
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

#[cfg(test)]
mod tests {
    use super::view_scale;

    #[test]
    fn fills_the_window() {
        assert_eq!(view_scale(1920, 1080), 4); // fullscreen 1080p: exact
        assert_eq!(view_scale(1908, 1006), 4); // maximized under a title bar and taskbar
        assert_eq!(view_scale(1366, 768), 3); // a 768p TV
        assert_eq!(view_scale(960, 540), 2);
        assert_eq!(view_scale(1920, 1200), 4); // 16:10: filling would cut too much
        assert_eq!(view_scale(300, 200), 1);
    }
}
