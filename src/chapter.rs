//! Chapter 1, the Meadow: wanting.
//!
//! He wakes on the hilltop holding a kite. When he gets up, a gust takes it and it
//! drifts away downhill. Following it he meets three small things:
//!
//! * a brook with one stepping stone missing: carry a stone to it and let it go;
//! * the lone pine the kite is caught in: no jump reaches it, only lying still
//!   brings the wind that frees it;
//! * a cairn at the edge of the forest: anyone may add a stone. Nothing happens.
//!
//! Then the meadow closes into the dark wood and the picture fades.
//! No text anywhere; everything is told by the world.

use crate::fx::Flecks;
use crate::palette::{self as P, Rgb};
use crate::player::{EventKind, Jump, Player, State, AIR_TIME, FOOT_Y, KNEEL_TIME, SETTLE_AFTER};
use crate::sprites::CAIRN_MAX;
use crate::world::{smoothstep, Shape, Stream, Tree, World};

pub const SEED: i64 = 7;
pub const LEFT_WALL: f64 = -90.0;
pub const START_STONE: f64 = 150.0;
pub const STREAM_X: f64 = 305.0; // where the brook crosses the path
const STREAM_HALF: f64 = 27.0;
/// stepping stones, as fractions of the way across; the first is missing
const SLOT_AT: [f64; 3] = [0.2, 0.66, 0.86];
/// the longest hop that will carry him onto a stone (the missing one makes the gap longer)
const HOP_REACH: f64 = 32.0;
const STREAM_LEAN: f64 = 0.3;
pub const KITE_REST: f64 = 410.0; // it comes down in the grass across the brook
pub const PINE_X: f64 = 560.0;
pub const LATE_STONES: [f64; 2] = [688.0, 736.0];
pub const CAIRN_X: f64 = 862.0;
const CLOSE_AT: f64 = 1120.0;
pub const END_X: f64 = 1070.0;
const KITE_AWAY: f64 = 1500.0;

const PINE_UP: f64 = 14.0; // the pine stands this far above the path line
const PINE_KITE_Z: f64 = 74.0; // and holds the kite this high
const STILL_WIND: f64 = 1.2; // seconds lying still before the wind starts to rise
const STILL_FREE: f64 = 5.4; // ... and before it frees the kite

/// Where the walker's feet are at x.
fn feet_y(world: &World, x: f64) -> f64 {
    world.path_y(x) + FOOT_Y
}

/// The hand-made part of the world for this chapter.
pub fn shape(seed: i64) -> Shape {
    let plain = World::new(seed);
    let pine_y = plain.path_y(PINE_X) - PINE_UP;
    let cairn_y = plain.path_y(CAIRN_X) - 7.0;
    Shape {
        open_from: -40.0,
        close_at: CLOSE_AT,
        streams: vec![Stream { x0: STREAM_X, y0: feet_y(&plain, STREAM_X), half: STREAM_HALF, lean: STREAM_LEAN }],
        extra_trees: vec![Tree { x: PINE_X as i32, y: pine_y as i32, v: 5, tone: 5, rim: 0 }],
        clear: vec![(PINE_X, pine_y, 20.0), (CAIRN_X, cairn_y, 16.0)],
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KiteState {
    /// on its string in his hand
    Held,
    /// carried by the wind toward the next place it will stop
    Flying,
    /// down in the grass
    Resting,
    /// tangled in the lone pine
    Caught,
    /// gone on ahead, out of reach for good
    Away,
}

pub struct Kite {
    pub x: f64,
    pub y: f64, // the ground point under it
    pub z: f64, // height above that point
    pub state: KiteState,
    leg: usize, // 0: to the grass past the brook, 1: into the pine, 2: away
    pub flutter: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Ground,
    Slot(usize),
    Cairn,
    Water,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StoneAt {
    Ground,
    Held,
    /// in the air from (x, y) to the target, t seconds in
    Thrown { t: f64, fx: f64, fy: f64, to: Target, tx: f64, ty: f64 },
    Gone,
}

pub struct Stone {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub at: StoneAt,
}

/// A stepping stone place in the brook.
pub struct Slot {
    pub x: f64,
    pub y: f64,
    pub filled: bool,
}

const THROW_TIME: f64 = 0.42;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pending {
    None,
    PickUp(usize),
    PutDown,
}

pub struct Chapter {
    pub kite: Kite,
    pub stones: Vec<Stone>,
    pub slots: Vec<Slot>,
    pub cairn: usize,
    pub cairn_xy: (f64, f64),
    pub pine_xy: (f64, f64),
    /// wind strength 0..1: sways grass and trees, carries seeds and the kite
    pub gust: f64,
    gust_hold: f64,
    gust_peak: f64,
    /// how long he has lain still under the pine
    pub still: f64,
    stood: f64, // seconds since he first got up (for the opening gust)
    pending: Pending,
    returning: Option<f64>, // walking back out of the water to this x
    last_dry: f64,
    /// 0 clear .. 1 black: the opening fade-in and the closing fade-out
    pub veil: f64,
    pub ended: bool,
    t: f64,
}

impl Chapter {
    pub fn new(world: &World, player: &Player) -> Self {
        let st = &world.shape.as_ref().expect("chapter world").streams[0];
        // where the path runs into and out of the water
        let wet = |x: f64| st.depth(x, feet_y(world, x)) > 0.0;
        let mut xa = STREAM_X - 80.0;
        while !wet(xa) {
            xa += 0.25;
        }
        let mut xb = xa;
        while wet(xb) {
            xb += 0.25;
        }
        let span = xb - xa;
        // three stepping stones; the first one is missing
        let slots = SLOT_AT
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let x = (xa + span * f).round();
                Slot { x, y: feet_y(world, x), filled: i != 0 }
            })
            .collect();
        let mut stones: Vec<Stone> = Vec::new();
        for x in std::iter::once(START_STONE).chain(LATE_STONES) {
            stones.push(Stone { x, y: feet_y(world, x) + 1.0, z: 0.0, at: StoneAt::Ground });
        }
        let pine = world.shape.as_ref().unwrap().extra_trees[0];
        Chapter {
            kite: Kite {
                x: player.x + 30.0,
                y: player.y - 22.0,
                z: 52.0,
                state: KiteState::Held,
                leg: 0,
                flutter: 0.0,
            },
            stones,
            slots,
            cairn: 3,
            cairn_xy: (CAIRN_X, world.path_y(CAIRN_X) - 7.0),
            pine_xy: (pine.x as f64, pine.y as f64),
            gust: 0.1,
            gust_hold: 0.0,
            gust_peak: 0.0,
            still: 0.0,
            stood: 0.0,
            pending: Pending::None,
            returning: None,
            last_dry: player.x,
            veil: 1.0,
            ended: false,
            t: 0.0,
        }
    }

    /// Solid footing at x: dry ground, or a stepping stone.
    pub fn dry(&self, world: &World, x: f64) -> bool {
        world.water(x, feet_y(world, x)) <= 0.0 || self.slots.iter().any(|s| s.filled && (x - s.x).abs() <= 3.5)
    }

    /// Footing across the water within reach of a hop from x toward dir: a stepping
    /// stone's middle, or a little way onto the far bank.
    pub fn footing_ahead(&self, world: &World, x: f64, dir: f64) -> Option<f64> {
        let mut s = 0.5;
        // the water has to start right in front of him
        while self.dry(world, x + dir * s) {
            s += 0.5;
            if s > 6.0 {
                return None;
            }
        }
        while s <= HOP_REACH {
            let p = x + dir * s;
            if self.dry(world, p) {
                let to = match self.slots.iter().find(|sl| sl.filled && (sl.x - p).abs() <= 3.5) {
                    Some(sl) => sl.x,
                    None => p + dir * 3.0,
                };
                return if (to - x).abs() <= HOP_REACH { Some(to) } else { None };
            }
            s += 0.5;
        }
        None
    }

    /// At take-off beside the brook, aim the hop at the next footing, if one is in reach.
    fn aim(&self, player: &mut Player, world: &World) {
        if player.vx.abs() < 1.0 {
            return;
        }
        let dir = player.vx.signum();
        if let Some(to) = self.footing_ahead(world, player.x, dir) {
            player.vx = (to - player.x) / (AIR_TIME - 1.0 / 60.0);
            player.guided = true;
        }
    }

    fn gust(&mut self, peak: f64, hold: f64) {
        self.gust_peak = self.gust_peak.max(peak);
        self.gust_hold = self.gust_hold.max(hold);
    }

    /// Filter the player's input: while he wades back out of the water, he does that.
    pub fn input(&mut self, player: &Player, dx: i32, jump: bool) -> (i32, bool) {
        if self.ended || self.veil > 0.0 && player.x > END_X {
            return (1, false); // walking on into the dark
        }
        match self.returning {
            Some(x) => (if x > player.x { 1 } else { -1 }, false),
            None => (dx, jump),
        }
    }

    /// Everything the chapter does after the walker has moved this frame.
    pub fn update(&mut self, dt: f64, act: bool, prev_x: f64, player: &mut Player, world: &World, flecks: &mut Flecks) {
        self.t += dt;
        let t = self.t;

        // ---- ground: the hilltop behind him, the brook in front
        if player.x < LEFT_WALL {
            player.x = LEFT_WALL;
            player.vx = player.vx.max(0.0);
            player.y = feet_y(world, player.x);
        }
        if player.events.iter().any(|e| e.kind == EventKind::Takeoff) {
            self.aim(player, world);
        }
        let airborne = player.jump == Some(Jump::Air);
        let landed = player.events.iter().any(|e| e.kind == EventKind::Land);
        match self.returning {
            Some(x) => {
                if self.dry(world, player.x) && (player.x - x).abs() < 4.0 {
                    self.returning = None;
                    player.wade = 0.0;
                }
            }
            None if !airborne && !self.dry(world, player.x) => {
                if landed || !self.dry(world, prev_x) {
                    // fell short: a splash, and he wades back to where he jumped from
                    let wy = feet_y(world, player.x);
                    flecks.burst_cols(player.x, wy, water_cols(world, player.x, wy), 14, 1.0);
                    self.returning = Some(self.last_dry);
                    player.wade = 3.0;
                    player.jump = None;
                    player.vx *= 0.3;
                } else {
                    // the water's edge: he stops on the bank
                    player.x = prev_x;
                    player.vx = 0.0;
                    player.y = feet_y(world, player.x);
                }
            }
            None => {}
        }
        if self.returning.is_none() && !airborne && self.dry(world, player.x) {
            self.last_dry = player.x;
        }
        if player.wade > 0.0 {
            // wading: little splashes instead of grass
            for &(x, y, _) in &player.steps {
                flecks.burst_cols(x, y, water_cols(world, x, y), 3, 0.4);
            }
        }

        // ---- picking up and putting down
        self.handle_stones(dt, act, player, world, flecks);

        // ---- the kite
        if player.state != State::Lying && player.state != State::Rising && player.state != State::Settling {
            self.stood += dt;
        }
        self.update_kite(dt, player, world);

        // ---- wind: a soft breeze, gusts, and the long wind that comes to someone lying still
        let near_pine = (player.x - self.pine_xy.0).abs() < 120.0;
        if self.kite.state == KiteState::Caught && player.state == State::Lying && near_pine {
            self.still += dt;
        } else {
            self.still = (self.still - dt * 1.5).max(0.0);
        }
        if self.kite.state == KiteState::Caught && self.still > STILL_FREE {
            self.kite.state = KiteState::Flying;
            self.kite.leg = 2;
            self.gust(1.0, 3.5);
        }
        self.gust_hold -= dt;
        if self.gust_hold <= 0.0 {
            self.gust_peak = 0.0;
        }
        let breeze = 0.1 + 0.06 * (t * 0.21).sin();
        let calm_wind = smoothstep(STILL_WIND, STILL_FREE - 0.6, self.still);
        let target = breeze.max(self.gust_peak).max(calm_wind);
        let rate = if target > self.gust { 0.9 } else { 0.3 };
        self.gust += (target - self.gust).clamp(-rate * dt, rate * dt);

        // ---- the opening and the ending
        if player.x > END_X {
            self.veil = (self.veil + dt / 3.5).min(1.0);
            if self.veil >= 1.0 {
                self.ended = true;
            }
        } else {
            self.veil = (self.veil - dt / 2.5).max(0.0);
        }
    }

    fn handle_stones(&mut self, dt: f64, act: bool, player: &mut Player, world: &World, flecks: &mut Flecks) {
        let on_ground = player.jump.is_none() && self.returning.is_none() && matches!(player.state, State::Standing | State::Walking);
        let dir = if player.facing_right { 1.0 } else { -1.0 };
        if player.kneel == 0.0 && self.pending == Pending::None && on_ground {
            let rest = player.carrying && player.state == State::Standing && player.idle > SETTLE_AFTER;
            if act && player.carrying || rest {
                // to rest, you have to put down what you carry
                self.pending = Pending::PutDown;
                player.kneel = KNEEL_TIME;
                player.vx = 0.0;
            } else if act && !player.carrying {
                let near = self
                    .stones
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.at == StoneAt::Ground && (s.x - player.x).abs() < 9.0)
                    .min_by(|a, b| (a.1.x - player.x).abs().total_cmp(&(b.1.x - player.x).abs()));
                if let Some((i, s)) = near {
                    player.facing_right = s.x >= player.x;
                    self.pending = Pending::PickUp(i);
                    player.kneel = KNEEL_TIME;
                    player.vx = 0.0;
                }
            }
        }
        // the hands reach the ground halfway through the crouch
        if self.pending != Pending::None && player.kneel < KNEEL_TIME / 2.0 {
            match self.pending {
                Pending::PickUp(i) => {
                    self.stones[i].at = StoneAt::Held;
                    player.carrying = true;
                }
                Pending::PutDown => {
                    let i = self.stones.iter().position(|s| s.at == StoneAt::Held).unwrap();
                    let (fx, fy) = (player.x + dir * 4.0, player.y);
                    let (to, tx, ty) = if (player.x - self.cairn_xy.0).abs() < 18.0 && self.cairn < CAIRN_MAX {
                        (Target::Cairn, self.cairn_xy.0, self.cairn_xy.1)
                    } else if !self.dry(world, player.x + dir * 5.0) {
                        // at the water's edge he lets it go into the brook
                        match self.slots.iter().position(|s| !s.filled && (s.x - player.x) * dir > 0.0 && (s.x - player.x).abs() < 26.0) {
                            Some(k) => (Target::Slot(k), self.slots[k].x, self.slots[k].y + 1.0),
                            None => {
                                let x = player.x + dir * 12.0;
                                (Target::Water, x, feet_y(world, x))
                            }
                        }
                    } else {
                        (Target::Ground, player.x + dir * 5.0, player.y + 1.0)
                    };
                    self.stones[i].at = StoneAt::Thrown { t: 0.0, fx, fy, to, tx, ty };
                    player.carrying = false;
                }
                Pending::None => {}
            }
            self.pending = Pending::None;
        }
        // stones in the air
        for s in &mut self.stones {
            if let StoneAt::Thrown { t, fx, fy, to, tx, ty } = s.at {
                let t = t + dt;
                let short = to == Target::Ground;
                let dur = if short { THROW_TIME * 0.5 } else { THROW_TIME };
                let u = (t / dur).min(1.0);
                s.x = fx + (tx - fx) * u;
                s.y = fy + (ty - fy) * u;
                let lift = if short { 2.0 } else if to == Target::Cairn { 14.0 } else { 9.0 };
                let z0 = if to == Target::Cairn { 5.0 } else { 4.0 };
                s.z = z0 * (1.0 - u) + lift * (u * std::f64::consts::PI).sin();
                s.at = StoneAt::Thrown { t, fx, fy, to, tx, ty };
                if u >= 1.0 {
                    s.z = 0.0;
                    match to {
                        Target::Ground => s.at = StoneAt::Ground,
                        Target::Slot(k) => {
                            self.slots[k].filled = true;
                            s.at = StoneAt::Gone;
                            flecks.burst_cols(tx, ty, water_cols(world, tx, ty), 16, 0.9);
                        }
                        Target::Water => {
                            s.at = StoneAt::Gone;
                            flecks.burst_cols(tx, ty, water_cols(world, tx, ty), 18, 1.0);
                        }
                        Target::Cairn => {
                            self.cairn += 1;
                            s.at = StoneAt::Gone;
                        }
                    }
                }
            }
        }
    }

    fn update_kite(&mut self, dt: f64, player: &mut Player, world: &World) {
        let t = self.t;
        let k = &mut self.kite;
        k.flutter = (t * (3.0 + 5.0 * self.gust)).sin() * (0.4 + self.gust);
        match k.state {
            KiteState::Held => {
                // flying on its string, a little ahead and above
                let (tx, ty) = (player.x + 30.0 + (t * 0.7).sin() * 4.0, player.y - 22.0);
                let tz = 52.0 + (t * 1.3).sin() * 3.0;
                let e = 1.0 - (-2.0 * dt).exp();
                k.x += (tx - k.x) * e;
                k.y += (ty - k.y) * e;
                k.z += (tz - k.z) * e;
                // the first gust after he gets up takes it out of his hand
                if self.stood > 1.1 || player.x > 16.0 {
                    k.state = KiteState::Flying;
                    k.leg = 0;
                    player.reach = 0.9;
                    self.gust_peak = 1.0;
                    self.gust_hold = 2.6;
                }
            }
            KiteState::Flying => {
                let (tx, tz) = match k.leg {
                    0 => (KITE_REST, 0.0),
                    1 => (self.pine_xy.0, PINE_KITE_Z),
                    _ => (KITE_AWAY, 56.0),
                };
                let ty = if k.leg == 1 { self.pine_xy.1 } else { world.path_y(k.x) - 12.0 };
                let dist = tx - k.x;
                // it leads him on: it slows down when it gets too far ahead
                let ahead = k.x - player.x;
                let lead = if k.leg == 2 { 1.0 - 0.85 * smoothstep(150.0, 230.0, ahead) } else { 1.0 };
                let v = (22.0 + 26.0 * self.gust) * lead;
                k.x += dist.signum() * (v * dt).min(dist.abs());
                k.y += (ty - k.y) * (1.0 - (-1.5 * dt).exp());
                let alt = match k.leg {
                    0 => 62.0 * smoothstep(0.0, 120.0, dist) + 3.0 * (t * 1.7).sin() * smoothstep(0.0, 60.0, dist),
                    1 => tz + 10.0 * smoothstep(0.0, 90.0, dist),
                    _ => tz + 6.0 * (t * 0.9).sin(),
                };
                k.z += (alt - k.z) * (1.0 - (-2.0 * dt).exp());
                if dist.abs() < 1.0 && k.leg < 2 && (k.z - tz).abs() < 2.0 {
                    k.state = if k.leg == 0 { KiteState::Resting } else { KiteState::Caught };
                }
                if k.leg == 2 && k.x > CLOSE_AT + 120.0 {
                    k.state = KiteState::Away;
                }
            }
            KiteState::Resting => {
                k.z = 0.0;
                if player.x > k.x - 46.0 {
                    // just as he gets close, the wind takes it again
                    k.state = KiteState::Flying;
                    k.leg = 1;
                    self.gust_peak = 0.9;
                    self.gust_hold = 2.0;
                }
            }
            KiteState::Caught => {
                // it tugs at the branches as the wind rises
                k.z = PINE_KITE_Z + (t * 9.0).sin() * self.gust * 1.2;
            }
            KiteState::Away => {}
        }
    }

    /// Where his hand is, for the kite string (offset from the feet, facing right).
    pub fn hand(player: &Player) -> (f64, f64) {
        use crate::sprites::Pose::*;
        let (pose, _) = player.frame();
        let (hx, hy) = match pose {
            Lie => (-3.0, -3.0),
            Recline => (-4.0, -1.0),
            Sit => (-3.0, -2.0),
            Crouch => (2.0, -4.0),
            Reach | JumpRise => (1.0, -15.0),
            _ => (1.0, -7.0),
        };
        let d = if player.facing_right { 1.0 } else { -1.0 };
        (player.x + hx * d, player.y - player.z + hy)
    }
}

/// Splash colours for water at (x, y): bright in the sun, cool in the shade.
pub fn water_cols(world: &World, x: f64, y: f64) -> [Rgb; 3] {
    if world.sun(x, y) > 0.35 {
        [P::Y2, P::FLOWER, P::MIST]
    } else {
        [P::MIST, P::FLOWER, P::M1]
    }
}
