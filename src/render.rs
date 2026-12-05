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
use crate::wood;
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
    KiteHeld,
    KiteShadow,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Back,
    Front,
    /// the black of a fade, fixed to the screen
    Veil,
    /// the soft dark edges of a memory
    Vignette,
    /// the wood's dark stretch (moves with the world)
    Dark,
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
    /// the meadow's seed
    pub seed: i64,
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
    /// the wood's dark stretch, with the light of the remembered figure cut out of it
    pub dark: Canvas,
    dark_on: bool,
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
    m.insert(Prop::KiteHeld, sprites::kite_held());
    m.insert(Prop::KiteShadow, sprites::kite_shadow());
    m
}

/// Chapter `num`'s world and the walker as he starts it (the meadow from `seed`).
fn chapter_world(seed: i64, num: u8) -> (World, Player) {
    // one world for both: the wood goes on from where the meadow closes
    let world = World::shaped(seed, chapter::whole_shape(seed));
    let player = if num == 2 {
        wood::start_player(&world)
    } else {
        chapter::start_player(&world)
    };
    (world, player)
}

impl Game {
    /// The game at the start of chapter `num` (1 the meadow, 2 the wood).
    pub fn new(seed: i64, num: u8) -> Self {
        let (world, player) = chapter_world(seed, num);
        let adult = sprites::build_adult();
        let mut cam = Camera::new(0.0, 0.0);
        cam.snap(player.x, player.y);
        Game {
            chapter: Chapter::new(num, &world, &player),
            seed,
            dark: Canvas::new(CW, CH),
            dark_on: false,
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
        self.load(1);
    }

    /// Begin chapter `num` (the sprites are kept).
    pub fn load(&mut self, num: u8) {
        (self.world, self.player) = chapter_world(self.seed, num);
        self.light = Lighting::new(sprites::tree_shadows());
        self.tufts = Tufts::new();
        self.cam.snap(self.player.x, self.player.y);
        self.chapter = Chapter::new(num, &self.world, &self.player);
        self.flecks = Flecks::new();
        self.seeds = Seeds::new();
        self.drift = 0.0;
        self.t = 0.0;
    }

    /// On from the meadow into the wood. It is the same world and he is still walking:
    /// nothing on the screen changes, only what the chapter asks of him. The kite flies
    /// on where it was.
    fn walk_into_wood(&mut self) {
        let kite = self.chapter.kite;
        self.chapter = Chapter::new(2, &self.world, &self.player);
        self.chapter.veil = 0.0;
        if kite.state == KiteState::Flying {
            let k = &mut self.chapter.kite;
            (k.x, k.y, k.z, k.flutter) = (kite.x, kite.y, kite.z, kite.flutter);
        }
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
        if self.chapter.ended && self.chapter.num == 1 {
            self.walk_into_wood(); // the meadow has closed: on into the wood
        }
        if self.chapter.num == 2 {
            // a slower walk under the trees, slowing gradually
            self.player.pace += (wood::PACE - self.player.pace).clamp(-0.1 * dt, 0.1 * dt);
        }
        let (dx, jump, lie) = self.chapter.input(&self.player, dx, jump, lie);
        let prev_x = self.player.x;
        if lie && dx == 0 && !jump {
            if matches!(self.player.state, State::Lying | State::Settling) {
                self.player.get_up();
            } else if self.chapter.can_lie(&self.world, &self.player) {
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
            // in front of the path or behind it, wherever he is (no tree swaps sides as he walks)
            let in_front = t.y as f64 > self.world.path_y(t.x as f64) + FOOT_Y + 0.5;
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
            lighting::warm(&mut self.back, warm, (cx, cy));
            lighting::warm(&mut self.front, warm, (cx, cy));
        }
        let vq = (warm * 16.0).round() / 16.0;
        if self.vignette_at != vq {
            self.vignette_at = vq;
            lighting::vignette(&mut self.vignette, vq * 0.75);
        }
        self.draw_dark(cx, cy);
        if self.veil_at != self.chapter.veil {
            self.veil_at = self.chapter.veil;
            // an even darkening: a dither fixed to the screen would crawl over the ground
            // as the camera moves under it
            let a = (self.veil_at.clamp(0.0, 1.0) * 255.0).round() as u8;
            for y in 0..CH {
                for x in 0..CW {
                    self.veil.set_rgba(x, y, [P::INK[0], P::INK[1], P::INK[2], a]);
                }
            }
        }
    }

    /// The wood's things on the ground: the fallen trunk along the path, the dead tree
    /// the kite is snagged in, and the kite where he left it.
    fn draw_wood(&self, d: &mut Vec<Draw>, to_screen: &dyn Fn(f64, f64) -> (i32, i32), s: i32) {
        let ch = &self.chapter;
        let Some(w) = &ch.wood else { return };
        let dot = |d: &mut Vec<Draw>, x: f64, y: f64, col: Rgb| {
            let (sx, sy) = to_screen(x, y);
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col });
        };
        let feet = |x: f64| (self.world.path_y(x) + FOOT_Y).round();
        let lit = |x: f64, y: f64| self.world.sun(x, y) > 0.35;
        // the dead tree, grey and bare, behind the path
        let (tx, ty) = (wood::HANG_X - 6.0, (self.world.path_y(wood::HANG_X) - 10.0).round());
        for k in 0..96 {
            let y = ty - k as f64;
            let lean = (k as f64 * 0.04).round();
            let wdt = if k < 6 { 4 } else if k < 60 { 3 } else { 2 };
            for i in 0..wdt {
                let col = if i == 0 { P::STONE_R[2] } else if i == wdt - 1 { P::STONE_R[4] } else { P::STONE_R[3] };
                dot(d, tx + i as f64 + lean, y, col);
            }
        }
        // bare branches, one reaching out over the trunk where the kite hangs
        for (k0, len, dir, drop) in [(40, 14.0, -1.0, 0.5), (58, 18.0, 1.0, 0.25), (70, 10.0, -1.0, 0.7), (80, 8.0, 1.0, 0.6)] {
            for i in 0..len as i32 {
                let fi = i as f64;
                dot(d, tx + 1.0 + (k0 as f64 * 0.04).round() + dir * fi, ty - k0 as f64 + (fi * drop).round() - fi * 0.4, P::STONE_R[3]);
            }
        }
        // the fallen trunk lying along the path: a round body of bark, lit along the top
        // and dark underneath, with long grain, moss on its back, two knots and two
        // broken-off branches; its root plate stands up at one end, the other end is
        // snapped off, pale and splintered
        let l = w.trunk;
        let (x0, x1) = (l.x0.round() as i64, l.x1.round() as i64);
        let hash = crate::lighting::ihash;
        // the root plate: a clod of earth and roots standing on end, taller than the trunk
        let (rx, rb) = (x0 as f64 - 1.0, feet(l.x0) + 4.0);
        let rh = (l.h * 1.45).round();
        for k in 0..=(rh as i64) {
            let v = k as f64 / rh; // 0 at the ground, 1 at the top
            let half = (1.0 - (2.0 * v - 1.0).powi(2)).max(0.0).sqrt() * 2.6 + 0.6;
            for dx in -(half.round() as i64)..=0 {
                let col = if dx == -(half.round() as i64) {
                    P::D2 // its lit rim
                } else if hash(dx, k, 93) < 0.22 {
                    P::COAT_R[4] // a root end
                } else if hash(dx, k / 2, 96) < 0.5 {
                    P::BG
                } else {
                    P::D1
                };
                dot(d, rx + dx as f64, rb - k as f64 - 1.0, col);
            }
        }
        // roots straggling out of it
        for (i, (len, at, lean)) in [(7.0, 0.25, 0.35), (6.0, 0.55, -0.2), (5.0, 0.8, -0.6), (4.0, 0.95, 0.2)].iter().enumerate() {
            let y0 = rb - 1.0 - at * rh;
            for j in 1..=(*len as i64) {
                let jf = j as f64;
                let y = y0 + (jf * lean).round() + if i == 0 { (jf * 0.3).round() } else { 0.0 };
                dot(d, rx - 3.0 - jf, y, if j as f64 > len - 2.0 { P::COAT_R[3] } else { P::COAT_R[4] });
            }
        }
        for xi in x0..=x1 {
            let x = xi as f64;
            let base = feet(x) + 3.0;
            let broken = xi > x1 - 3;
            // the snapped end is ragged and lower
            let ragged = if broken { 2.0 + (hash(xi, 0, 94) as f64 * 5.0).round() } else { 0.0 };
            // its back is where his feet are when he stands on it
            let top = feet(x) + 1.0 - l.h + ragged;
            let tall = base - (feet(x) + 1.0 - l.h);
            let n = (base - top) as i64;
            let sun = lit(x, top);
            let moss = hash(xi.div_euclid(5), 0, 95) < 0.55 || hash(xi.div_euclid(3), 1, 95) < 0.25;
            for r in 0..=n {
                let y = top + r as f64;
                let v = (r as f64 + ragged) / tall; // 0 on top .. 1 underneath, as if whole
                // the grain: long dark lines along the trunk, broken here and there
                let grain = r % 3 == 1 && hash(xi.div_euclid(7) + r * 13, r, 91) < 0.55;
                let col = if broken && r < 2 {
                    P::COAT_R[1] // splinters
                } else if xi == x1 {
                    if v > 0.85 { P::BG0 } else if hash(0, r, 97) < 0.5 { P::COAT_R[1] } else { P::COAT_R[2] } // the pale snapped face
                } else if r == 0 {
                    if moss { P::MOSS_R[if sun { 1 } else { 2 }] } else { P::COAT_R[if sun { 2 } else { 3 }] }
                } else if v < 0.14 {
                    if moss && r < 3 { P::MOSS_R[if sun { 0 } else { 1 }] } else { P::COAT_R[if sun { 1 } else { 2 }] }
                } else if v < 0.42 {
                    if grain { P::COAT_R[3] } else { P::COAT_R[2] }
                } else if v < 0.78 {
                    if grain { P::COAT_R[4] } else { P::COAT_R[3] }
                } else if v < 0.92 {
                    P::COAT_R[4]
                } else {
                    P::BG0 // the shadow underneath, where it lies on the ground
                };
                dot(d, x, y, col);
            }
        }
        // knots, and two branches snapped off short, standing up from its back
        for &(at, row) in &[(17i64, 0.5), (38, 0.35)] {
            let x = (x0 + at) as f64;
            let y = feet(x) + 1.0 - l.h + (row * l.h).round();
            for (dx, dy, col) in [(0.0, 0.0, P::BG0), (1.0, 0.0, P::COAT_R[4]), (0.0, -1.0, P::COAT_R[4]), (-1.0, 0.0, P::COAT_R[2])] {
                dot(d, x + dx, y + dy, col);
            }
        }
        for &(at, len) in &[(12i64, 5), (30, 3)] {
            let x = (x0 + at) as f64;
            let top = feet(x) + 1.0 - l.h;
            for k in 1..=len {
                let lean = -(k as f64 * 0.5).round();
                dot(d, x + lean, top - k as f64, P::COAT_R[3]);
                dot(d, x + lean + 1.0, top - k as f64, P::COAT_R[4]);
            }
            dot(d, x - (len as f64 * 0.5).round(), top - len as f64 - 1.0, P::COAT_R[1]); // the snapped tip
        }
        // the boulders: round grey rocks, mossy on top, lit from the upper left; one
        // pushed into the water sits in it, its top level with the bank
        for (bi, b) in w.boulders.iter().enumerate() {
            let (x0, x1) = ((b.x - b.half).round() as i64, (b.x + b.half).round() as i64);
            for xi in x0..=x1 {
                let x = xi as f64;
                let u = ((x - b.x) / b.half).clamp(-1.0, 1.0);
                let ground = feet(x) + 1.0;
                let (top, n) = if b.sunk {
                    (ground, 3) // just its top, and the water round it
                } else {
                    let hc = (b.h * (1.0 - u.powi(6)).max(0.0).sqrt()).round().max(2.0);
                    (ground - hc, hc as i64 + 1)
                };
                let sun = lit(x, top);
                for r in 0..=n {
                    let y = top + r as f64;
                    let v = r as f64 / n.max(1) as f64;
                    let crack = hash(xi.div_euclid(3) + bi as i64 * 7, r / 2, 98) < 0.12 && r > 1;
                    let col = if r == 0 {
                        if hash(xi, bi as i64, 99) < 0.6 { P::MOSS_R[if sun { 1 } else { 2 }] } else { P::STONE_R[if sun { 0 } else { 1 }] }
                    } else if v > 0.85 && !b.sunk {
                        P::BG0 // where it sits on the ground
                    } else if crack {
                        P::STONE_R[4]
                    } else {
                        // lighter on the sunny left, darker down and to the right
                        let k = (1.0 + v * 2.0 + u * 0.8 + if sun { 0.0 } else { 0.7 }).round().clamp(0.0, 4.0);
                        P::STONE_R[k as usize]
                    };
                    dot(d, x, y, col);
                }
                if b.sunk && (xi == x0 || xi == x1) {
                    dot(d, x + if xi == x0 { -1.0 } else { 1.0 }, ground + 1.0, P::MIST); // the water round it
                }
            }
        }
        // the kite, set down in the leaves
        let k = &ch.kite;
        let laid = k.state == KiteState::Dropped && k.moving.is_none();
        let theirs = w.release.is_some_and(|t| t < wood::RISE_AT); // still there while they kneel by it
        if laid || theirs {
            let (sx, sy) = to_screen(k.x - 4.0, k.y - 1.0);
            let c = self.sprite(Sprite::Prop(Prop::KiteFlat));
            d.push(Draw::Sprite { sprite: Sprite::Prop(Prop::KiteFlat), x: sx, y: sy, w: c.w * s, h: c.h * s, alpha: 255 });
        }
    }

    /// The wood's dark stretch over everything in it: a deep, soft dark that leaves the
    /// shapes of the trees just visible, opened only by the kite's light around him.
    fn draw_dark(&mut self, cx: i64, cy: i64) {
        let Some(shape) = &self.world.shape else { return };
        let on = shape.dark.is_some_and(|(a, b)| (cx as f64) < b + 40.0 && (cx + CW as i64) as f64 > a - 40.0);
        if !on {
            if self.dark_on {
                self.dark.fill([0, 0, 0, 0]);
                self.dark_on = false;
            }
            return;
        }
        self.dark_on = true;
        let light = self.chapter.kite_light();
        let zone: Vec<f64> = (0..CW).map(|x| shape.darkness((cx + x as i64) as f64)).collect();
        for y in 0..CH {
            let wy = (cy + y as i64) as f64;
            for x in 0..CW {
                let z = zone[x as usize];
                let mut d = z * 0.8;
                if z > 0.0 {
                    if let Some((lx, ly, r)) = light {
                        let dist = ((cx + x as i64) as f64 - lx).hypot((wy - (ly - 8.0)) * 1.25);
                        d *= 0.12 + 0.88 * crate::world::smoothstep(r * 0.25, r, dist);
                    }
                }
                self.dark.set_rgba(x, y, [P::INK[0], P::INK[1], P::INK[2], (d * 255.0) as u8]);
            }
        }
    }

    /// The old tree on the bank of the deep stream: a thick, leaning trunk, one long
    /// branch reaching out over the water, and the rope swing hanging from it.
    fn draw_swing(&self, d: &mut Vec<Draw>, to_screen: &dyn Fn(f64, f64) -> (i32, i32), s: i32) {
        let Some(sw) = self.chapter.swing else { return };
        let feet = |x: f64| (self.world.path_y(x) + FOOT_Y).round();
        let dot = |d: &mut Vec<Draw>, x: f64, y: f64, col: Rgb| {
            let (sx, sy) = to_screen(x.round(), y.round());
            d.push(Draw::Rect { x: sx, y: sy, w: s, h: s, col });
        };
        let hash = crate::lighting::ihash;
        // the trunk, standing a little up the bank (behind the path), leaning out
        let (tx, base) = (sw.tree_x, feet(sw.tree_x) - 3.0);
        let top = sw.py - 10.0;
        let rows = (base - top) as i64;
        for k in 0..=rows {
            let y = base - k as f64;
            let lean = (k as f64 * 0.06).round();
            let wdt = if k < 4 { 7 } else if k < rows - 12 { 5 } else { 4 };
            for i in 0..wdt {
                let col = if i == 0 {
                    P::COAT_R[1] // lit from the upper left
                } else if i == wdt - 1 {
                    P::COAT_R[4]
                } else if hash(i, k / 3, 101) < 0.2 {
                    P::COAT_R[4] // furrows in the bark
                } else {
                    P::COAT_R[3]
                };
                dot(d, tx - (wdt / 2) as f64 + i as f64 + lean, y, col);
            }
        }
        // the branch: from high on the trunk out over the water, past where the rope hangs
        let (bx0, by0) = (tx + 2.0 + (rows as f64 * 0.06).round(), sw.py - 6.0);
        let (bx1, by1) = (sw.px + 5.0, sw.py - 1.0);
        let n = (bx1 - bx0).abs().ceil() as i64;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let (x, y) = (bx0 + (bx1 - bx0) * u, by0 + (by1 - by0) * u - (u * std::f64::consts::PI).sin() * 3.0);
            let thick = if u < 0.5 { 2 } else { 1 };
            for j in 0..=thick {
                dot(d, x, y + j as f64, if j == 0 { P::COAT_R[2] } else { P::COAT_R[4] });
            }
        }
        // leaves: dark clumps round the top of the trunk and along the branch
        let crown = [
            (tx - 2.0, top - 9.0, 10.0),
            (tx + 10.0, top - 5.0, 8.0),
            (tx - 13.0, top - 1.0, 7.0),
            (tx + 2.0, top + 4.0, 7.0),
            ((bx0 + bx1) / 2.0, by0 - 6.0, 6.0),
            (bx1 - 5.0, by1 - 5.0, 5.0),
        ];
        for (cx, cy, r) in crown {
            let ri = r as i64;
            for dy in -ri..=ri {
                for dx in -ri - 2..=ri + 2 {
                    let q = (dx as f64 / (r + 2.0)).powi(2) + (dy as f64 / r).powi(2);
                    let (x, y) = (cx + dx as f64, cy + dy as f64);
                    if q > 1.0 || (hash(x as i64, y as i64, 102) as f64) < 0.25 * q {
                        continue;
                    }
                    // a broad-leaved tree among the pines: lighter, lit on its upper left
                    let lit = dx + dy < -ri / 2;
                    let col = if lit && q < 0.7 { P::M2 } else if lit { P::M1 } else if q > 0.7 { P::D3 } else { P::D4 };
                    dot(d, x, y, col);
                }
            }
        }
        // the rope, from the branch to its knotted end (or his hands)
        let (ex, ey) = sw.end();
        let n = (sw.py - ey).abs().max((sw.px - ex).abs()).ceil() as i64;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            dot(d, sw.px + (ex - sw.px) * u, sw.py + (ey - sw.py) * u, P::SHOE_R[1]);
        }
        if !sw.held {
            dot(d, ex, ey + 1.0, P::SHOE_R[2]); // the knot at the end
            dot(d, ex + 1.0, ey + 1.0, P::SHOE_R[3]);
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
        if !carried && k.z > 2.0 && !matches!(k.state, KiteState::Away | KiteState::Caught | KiteState::Snagged | KiteState::Carried | KiteState::Dropped) {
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
        if ch.num == 1 {
            self.draw_swing(&mut d, &to_screen, s);
        } else {
            self.draw_wood(&mut d, &to_screen, s);
        }
        for (i, st) in ch.stones.iter().enumerate() {
            if st.at == StoneAt::Ground {
                // (on top of a boulder, as high up as it is)
                let (sx, sy) = to_screen(st.x - 2.0, st.y - st.z - 2.0);
                d.push(big(self, Sprite::Prop(Prop::Rock), sx, sy));
                // a glint now and then when he comes near: something could be done with it
                let near = (st.x - self.player.x).abs() < 40.0 && !self.player.carrying;
                if near && (t * 0.9 + i as f64 * 0.37).fract() < 0.12 {
                    px(P::Y2)(&mut d, to_screen(st.x - 1.0, st.y - 3.0));
                }
            }
        }
        if ch.num == 1 && k.state == KiteState::Dropped && k.moving.is_none() {
            // set down beside them in the grass, at the last of the opening (the wood
            // draws its own)
            let (sx, sy) = to_screen(k.x - 4.0, k.y - 1.0);
            d.push(big(self, Sprite::Prop(Prop::KiteFlat), sx, sy));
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
            let lying = c.lying_down() || ch.boost;
            let sh = Sprite::Shadow(if lying { 2 } else { 0 });
            let shc = self.sprite(sh);
            let (sx, sy) = to_screen(c.x + if lying { 2.0 } else { 0.5 }, cy + 0.5);
            d.push(Draw::Sprite { sprite: sh, x: sx - shc.w * s / 2, y: sy - shc.h * s / 2, w: shc.w * s, h: shc.h * s, alpha: 255 });
            // down on their hands and knees under the pine, for him to climb on
            let (pose, fi) = if ch.boost { (Pose::Stoop, 0) } else { c.frame() };
            let (ax, ay) = to_screen(c.x - sprites::ADULT_ANCHOR.0, cy - sprites::ADULT_ANCHOR.1);
            d.push(big(self, Sprite::Adult(c.facing_right, self.light_at(c.x, cy), pose, fi), ax, ay));
            if ch.comforting() && c.kneel > 0.0 {
                // an arm round him: from their shoulder over to his back
                let p = &self.player;
                let dir = if c.facing_right { 1.0 } else { -1.0 };
                let side = if c.x < p.x { -1.0 } else { 1.0 };
                let (sx0, sy0) = (c.x + dir * 2.0, cy - 10.0);
                let (sx1, sy1) = (p.x + side * 2.0, p.y - 5.5);
                let n = (sx1 - sx0).abs().ceil().max(1.0) as i64;
                for i in 0..=n {
                    let u = i as f64 / n as f64;
                    let (x, y) = (sx0 + (sx1 - sx0) * u, sy0 + (sy1 - sy0) * u - (u * std::f64::consts::PI).sin());
                    px(if i == n { P::SKIN } else { P::COAT_DARK })(&mut d, to_screen(x.round(), y.round()));
                }
            }
        }
        if let Some((g, level)) = ch.ghost(p) {
            // where he remembers them depends on where he lies: the places remember
            let (gx, gy, pose, right, wet) = (g.x, g.y, g.pose, g.right, g.wet);
            // grounded by a shadow that comes and goes with the memory
            let alpha = (255.0
                * g.alpha
                    .unwrap_or(level as f64 / sprites::GHOST_LEVELS as f64))
                as u8;
            if !wet {
                let lying = matches!(pose, Pose::Lie | Pose::Recline | Pose::Sit);
                let sh = Sprite::Shadow(if lying { 2 } else { 0 });
                let shc = self.sprite(sh);
                let (sx, sy) = to_screen(gx + if lying { 2.0 } else { 0.5 }, gy + 0.5);
                d.push(Draw::Sprite { sprite: sh, x: sx - shc.w * s / 2, y: sy - shc.h * s / 2, w: shc.w * s, h: shc.h * s, alpha });
            }
            let n = self.ghosts.keys().filter(|k| k.0 == right && k.1 == level && k.2 == pose).count().max(1);
            let fi = g.frame.map_or(((t / 1.5) as usize + 1) % n, |f| f % n); // breathing out of step with him
            let sink = if wet { 3.0 } else { 0.0 };
            let (ax, ay) = to_screen(gx - sprites::ADULT_ANCHOR.0, gy + sink - sprites::ADULT_ANCHOR.1);
            d.push(big(self, Sprite::Ghost(right, level, pose, fi), ax, ay));
            if wet {
                // the brook closes round the remembered legs
                let ph = ((t * 3.0) as i64).rem_euclid(3) as f64;
                px(P::MIST)(&mut d, to_screen(gx - 3.0 - (ph == 0.0) as i32 as f64, gy + 1.0));
                px(P::MIST)(&mut d, to_screen(gx + 3.0 + (ph == 1.0) as i32 as f64, gy + 1.0));
            }
            if let Some(rt) = ch.wood.as_ref().and_then(|w| w.release).filter(|&rt| rt >= wood::RISE_AT && rt < wood::RISE_AT + wood::LIFT) {
                // they take it up off the ground, into their arms
                let u = chapter::smooth01((rt - wood::RISE_AT) / wood::LIFT);
                let dir = if right { 1.0 } else { -1.0 };
                let (fx, fy) = (ch.kite.x, ch.kite.y);
                let (tx, ty) = (gx + dir * 3.0, gy - 10.0);
                let (sx, sy) = to_screen((fx + (tx - fx) * u - 3.0).round(), (fy + (ty - fy) * u - 4.0).round());
                let c = self.sprite(Sprite::Prop(Prop::KiteHeld));
                d.push(Draw::Sprite { sprite: Sprite::Prop(Prop::KiteHeld), x: sx, y: sy, w: c.w * s, h: c.h * s, alpha });
            }
            if ch.ghost_has_kite() {
                // at the last, the kite in their arms, going with them
                let dir = if right { 1.0 } else { -1.0 };
                let (sx, sy) = to_screen(gx + dir * 3.0 - 3.0, gy - 14.0);
                let c = self.sprite(Sprite::Prop(Prop::KiteHeld));
                d.push(Draw::Sprite { sprite: Sprite::Prop(Prop::KiteHeld), x: sx, y: sy, w: c.w * s, h: c.h * s, alpha });
            }
        }

        // soft contact shadow: longer when he lies down, smaller and fainter the higher he jumps
        let lying = p.lying_down();
        let sh = &self.shadows[lying as usize];
        let (mut sw, mut shh, mut alpha) = (sh.w * s, sh.h * s, 255u8);
        let floor = p.floor_at(p.x); // on a stone or a trunk, the shadow is on that
        let rise = p.z - floor;
        if rise > 0.5 {
            let k = (1.0 - rise / 30.0).max(0.45);
            sw = 2.max((sw as f64 * k) as i32);
            shh = 2.max((shh as f64 * k) as i32);
            alpha = (255.0 * (0.55 + 0.45 * k)) as u8;
        }
        if p.wade == 0.0 {
            let (sx, sy) = to_screen(p.x + if lying { 1.5 } else { 0.5 }, p.y + 0.5 - floor);
            d.push(Draw::Sprite {
                sprite: Sprite::Shadow(lying as usize),
                x: sx - sw.div_euclid(2),
                y: sy - shh.div_euclid(2),
                w: sw,
                h: shh,
                alpha,
            });
        }

        // the kite torn, sitting in the grass crying: his shoulders heave with each sob,
        // slower as the other one holds him
        let crying = ch.crying();
        let cry_t = ch.cry.unwrap_or(0.0);
        let sob_rate = if ch.comforting() { 1.6 } else { 2.6 };
        let sob = if crying && (cry_t * sob_rate).fract() < 0.35 { 1.0 } else { 0.0 };
        let (pose, fi) = if crying && cry_t > 0.5 { (Pose::Sit, 0) } else { p.frame() };
        let (bx, by) = to_screen(p.x - sprites::ANCHOR.0, p.y - p.z + p.wade - sprites::ANCHOR.1 + sob);
        let light = self.light_at(p.x, p.y);
        let arriving = k.moving.filter(|m| !m.to_ground);
        let held_kite = k.state == KiteState::Carried && arriving.is_none();
        let dir = if p.facing_right { 1.0 } else { -1.0 };
        let (kx, ky) = (p.x + dir * 3.0, p.y - p.z - 8.0); // in his arms, against his chest
        if held_kite {
            // its string trails behind him along the ground
            let end = (p.x - dir * 14.0, p.y + 1.0);
            let pts: Vec<(f64, f64)> = (0..=10)
                .map(|i| {
                    let u = i as f64 / 10.0;
                    (kx + (end.0 - kx) * u, ky + 4.0 + (end.1 - ky - 4.0) * u.powf(0.6) + (t * 1.3 + u * 6.0).sin() * 0.4 * u)
                })
                .collect();
            pixel_line(&mut d, &pts, P::SHOE_R[2]);
        }
        d.push(big(self, Sprite::Boy(p.facing_right, light, pose, fi), bx, by));
        if crying && cry_t > 0.8 && cry_t < chapter::CRY - 1.5 {
            // tears, one after another, running down from his eyes
            let dir = if p.facing_right { 1.0 } else { -1.0 };
            let (ex, ey) = (p.x + dir * 1.5, p.y - 6.5 + sob);
            for k in 0..2 {
                let u = (cry_t * 0.9 + k as f64 * 0.5).fract();
                let (tx, ty) = (ex + dir * k as f64, ey + u * 4.0);
                px([176, 206, 222])(&mut d, to_screen(tx.round(), ty.round()));
            }
        }
        if held_kite {
            // its tail hangs down beside his legs, swinging as he walks
            let sway = (t * 2.2).sin() * 0.8 - p.vx * 0.04;
            let tail: Vec<(f64, f64)> = (0..=7).map(|i| (kx + sway * i as f64 * 0.2, ky + 4.0 + i as f64)).collect();
            pixel_line(&mut d, &tail, P::SHIRT_DARK);
            for &i in &[3usize, 6] {
                px(P::FLOWER)(&mut d, to_screen(tail[i].0.round() + 1.0, tail[i].1.round()));
            }
            let (sx, sy) = to_screen(kx - 3.0, ky - 4.0);
            d.push(big(self, Sprite::Prop(Prop::KiteHeld), sx, sy));
        }
        // the kite on its way: down the string into his arms, up off the ground, or laid
        // down from his arms onto the ground
        if let Some(m) = k.moving {
            let u = m.u();
            let to = if m.to_ground { (k.x, k.y) } else { (kx, ky) };
            let (mx, my) = (m.from.0 + (to.0 - m.from.0) * u, m.from.1 + (to.1 - m.from.1) * u);
            if m.sky && u < 0.6 {
                // still a kite on the air, coming down its string to his hands
                let (hx, hy) = Chapter::hand(p);
                let pts: Vec<(f64, f64)> = (0..=12)
                    .map(|i| {
                        let v = i as f64 / 12.0;
                        (hx + (mx - hx) * v, hy + (my + 3.0 - hy) * v + 3.0 * v * (1.0 - v))
                    })
                    .collect();
                pixel_line(&mut d, &pts, P::FLOWER);
                let tilt = (k.flutter * 1.4).round().clamp(-1.0, 1.0) as i32;
                let (sx, sy) = to_screen((mx - 5.0).round(), (my - 5.0).round());
                d.push(big(self, Sprite::Prop(Prop::Kite(tilt, true)), sx, sy));
            } else {
                let (sx, sy) = to_screen((mx - 3.0).round(), (my - 4.0).round());
                d.push(big(self, Sprite::Prop(Prop::KiteHeld), sx, sy));
            }
        }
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
        if let Some(cue) = ch.hint(&self.world, p) {
            if (t * 0.8).fract() < 0.78 {
                // no words: a small picture says what can be done, and an arrow bobs over
                // the thing it is about
                const ARROW: [&str; 5] = ["#..", "##.", "###", "##.", "#.."];
                const KEY_C: [&str; 9] = ["#######", "#.....#", "#..##.#", "#.#...#", "#.#...#", "#.#...#", "#..##.#", "#.....#", "#######"];
                const KEY_E: [&str; 9] = ["#######", "#.....#", "#.###.#", "#.#...#", "#.##..#", "#.#...#", "#.###.#", "#.....#", "#######"];
                const SPACE: [&str; 5] = ["#############", "#...........#", "#...........#", "#.#.......#.#", "#############"];
                // what the key does: lie down, take up, set down, jump up and over
                const LIE: [&str; 3] = ["##.......", "##.######", "...######"];
                const UP: [&str; 6] = ["..#..", ".###.", "#.#.#", "..#..", "..#..", "..#.."];
                const DOWN: [&str; 6] = ["..#..", "..#..", "..#..", "#.#.#", ".###.", "..#.."];
                const HOP: [&str; 5] = ["..###..", ".#...#.", "#.....#", "#.....#", "......."];
                const MARK: [&str; 3] = ["#####", ".###.", "..#.."];
                // a row of pictures side by side, centred on cx, standing on cy, each drawn
                // over a dark shadow so it reads on sunlit grass and in the dark wood alike
                let stamp = |d: &mut Vec<Draw>, parts: &[(&[&str], bool)], cx: f64, cy: f64| {
                    let gap = 2.0;
                    let total: f64 = parts.iter().map(|(r, _)| r[0].len() as f64).sum::<f64>() + gap * (parts.len() as f64 - 1.0);
                    let mut x0 = (cx - (total / 2.0).floor()).round();
                    for &(rows, flip) in parts {
                        let w = rows[0].len();
                        let y0 = (cy - rows.len() as f64).round();
                        for (shade, off) in [(P::INK, 1.0), (P::FLOWER, 0.0)] {
                            for (j, row) in rows.iter().enumerate() {
                                for (i, c) in row.chars().enumerate() {
                                    if c == '#' {
                                        let i = if flip { w - 1 - i } else { i };
                                        px(shade)(d, to_screen(x0 + i as f64 + off, y0 + j as f64 + off));
                                    }
                                }
                            }
                        }
                        x0 += w as f64 + gap;
                    }
                };
                let (hx, hy) = (cue.x, cue.y);
                match cue.hint {
                    Hint::Walk => {
                        stamp(&mut d, &[(&ARROW, true), (&ARROW, false)], hx, hy);
                    }
                    Hint::Toward(dir) => {
                        // two arrows, pointing on the way
                        stamp(&mut d, &[(&ARROW, dir < 0), (&ARROW, dir < 0)], hx + 3.0 * dir as f64, hy);
                    }
                    Hint::Rest => stamp(&mut d, &[(&KEY_C, false), (&LIE, false)], hx, hy),
                    Hint::Take => stamp(&mut d, &[(&KEY_E, false), (&UP, false)], hx, hy),
                    Hint::Put => stamp(&mut d, &[(&KEY_E, false), (&DOWN, false)], hx, hy),
                    Hint::Jump => stamp(&mut d, &[(&SPACE, false), (&HOP, false)], hx, hy),
                }
                if let Some((mx, my)) = cue.mark {
                    let bob = ((t * 3.0).sin() * 1.5).round();
                    stamp(&mut d, &[(&MARK, false)], mx, my + bob);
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
        if !matches!(k.state, KiteState::Resting | KiteState::Away | KiteState::Carried | KiteState::Dropped) {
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

        if self.dark_on {
            d.push(Draw::Layer { layer: Layer::Dark, x: shift.0, y: shift.1, w: CW * s, h: CH * s, rows: (0, CH) });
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
                        Layer::Dark => &self.dark,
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
