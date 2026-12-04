//! Chapter 2, the Wood: holding on.
//!
//! Where the meadow closed, the wood begins. It is dim under the trees, and light
//! only comes down in shafts. The kite drifts on ahead of him and snags in a dead
//! tree. He follows it:
//!
//! * a creek with two of its four stepping stones missing, and one stone to hand.
//!   Lying down on the bank, he remembers the missing stone nearest to him, and it is
//!   there while the other one stands in the water holding it. So the first gap has
//!   to be filled for real and the second remembered; the other way round, the
//!   second gap is still there;
//! * a fallen trunk along the path, too high to jump. With a stone set against it he
//!   can step up and climb on. There are no loose stones left this side of the creek,
//!   only its own stepping stones: the last one can be lifted out from the bank (and
//!   then the creek cannot be crossed back);
//! * the kite, snagged in a dead tree over the trunk, its string hanging down: out of
//!   reach from the ground or the stone, but a jump from the top of the trunk catches
//!   it. He holds it again. While he does, the light is warm, the old music comes back
//!   softly, and the other one walks beside him;
//! * the dark: a long stretch with no light, which he will not walk into. Holding the
//!   kite he can: it is the only light there is. Halfway through, a stream he has to
//!   jump, and he cannot with his arms full; setting the kite down leaves him in the
//!   dark. Where the trees open and the wind comes through, he lies down beside it and
//!   the wind lifts it on its string: he flies it again, as he did with them, and with
//!   his hands free he can jump. Where the trees close in, it comes down into his arms;
//! * a narrow ravine on the far side: an easy jump, but not with his arms full. He can
//!   set the kite down at the edge (the other one kneels beside it, and stays) and pick
//!   it up again as often as he likes. Only when he jumps across without it is it
//!   gone: he turns back, and the other one stands up with the kite in their arms,
//!   looks at him, and they go together.
//!
//! The pace is slow, and nothing is timed tightly: the puzzles are in what to do, and in
//! what order.

use crate::chapter::{feet_y, Act, Chapter, Echo, GhostView, Hint, Kite, KiteState, Pending, Slot, Stone, StoneAt};
use crate::player::{Jump, Player, State, GRAVITY, JUMP_H, KNEEL_TIME, SPEED};
use crate::sprites::{Pose, GHOST_LEVELS};
use crate::world::{smoothstep, Shape, Stream, World};

/// The wood lies in the same world as the meadow, straight on from it: everything in
/// it is placed from here (where he comes in, the meadow closed behind him).
pub const AT: f64 = crate::chapter::END_X + crate::chapter::WALK_ON + 20.0;
/// How far back toward the meadow he will go once he is in the wood.
const BACK: f64 = 260.0;
/// He walks more slowly under the trees.
pub const PACE: f64 = 0.82;
/// A stone on the ground is a step this high.
pub const STONE_H: f64 = 3.0;
/// The creek: two of its four stepping stones are missing (the first and the third).
pub const CREEK_X: f64 = AT + 360.0;
const CREEK_HALF: f64 = 45.0;
const CREEK_AT: [f64; 4] = [0.14, 0.38, 0.62, 0.86];
pub const CREEK_GAPS: [usize; 2] = [0, 2];
/// The fallen trunk lying along the path: (from, to, height). Too high to jump from
/// the ground (JUMP_H is a little over 18), not from a stone.
pub const TRUNK: (f64, f64, f64) = (AT + 560.0, AT + 612.0, 20.0);
/// Where the kite's string hangs down over the trunk, and how low it reaches.
pub const HANG_X: f64 = AT + 596.0;
const HANG_LOW: f64 = 44.0;
const KITE_Z: f64 = 66.0;
/// He reaches this far above his feet.
const REACH: f64 = 15.0;
/// The stretch with no light but the kite's.
pub const DARK: (f64, f64) = (AT + 700.0, AT + 1010.0);
/// In the dark, a stream to jump, and before it a gap in the trees where the wind
/// comes through: from here to a little past the stream it blows.
pub const STREAM_X: f64 = AT + 862.0;
const STREAM_HALF: f64 = 10.0;
pub const WINDY: (f64, f64) = (AT + 790.0, AT + 900.0);
/// The ravine at the far side: narrow enough to jump.
pub const RAVINE_X: f64 = AT + 1090.0;
const RAVINE_HALF: f64 = 10.0;
pub const END_X: f64 = AT + 1220.0;
const CLOSE_AT: f64 = AT + 1340.0;
/// Light comes down here: (x, half width).
const SHAFTS: [(f64, f64); 5] = [(AT + 20.0, 70.0), (AT + 360.0, 80.0), (AT + 590.0, 56.0), (AT + 1092.0, 50.0), (AT + 1215.0, 60.0)];
/// The light around the kite, in world pixels.
pub const KITE_LIGHT: f64 = 60.0;
/// A remembered stepping stone lasts this long after he gets up, then fades.
pub const WATCH_STONE: f64 = 7.0;
/// Lying still this long by the kite where the wind comes through, it lifts.
const CALL_WIND: f64 = 3.2;
/// Letting go, in seconds after he lands on the far side without it: he turns and
/// watches (and cannot move), they stand up with it, and then they are gone.
const RISE_AT: f64 = 1.6;
const WATCH_GO: f64 = 5.5;
const GONE_AT: f64 = 11.0;

#[derive(Clone, Copy, Debug)]
pub struct Log {
    pub x0: f64,
    pub x1: f64,
    pub h: f64,
}

/// How far behind him the other one walks, and how far up the path from him (the path
/// under the trees is narrow: any further up and they walk among the trunks).
const COMP_GAP: f64 = 10.0;
const COMP_UP: f64 = 1.5;

/// The wood's own state.
pub struct Wood {
    pub dark: (f64, f64),
    pub trunk: Log,
    /// where the path runs into and out of the creek, the stream in the dark, the ravine
    pub creek: (f64, f64),
    pub stream: (f64, f64),
    pub ravine: (f64, f64),
    /// he has come to the trunk (and so knows a stone is wanted there)
    pub seen_trunk: bool,
    /// seconds lying still beside the kite where the wind comes through
    calm: f64,
    /// 0..1: the other one walking beside him while he has the kite
    pub company: f64,
    comp_x: f64,
    comp_y: f64,
    comp_walking: bool,
    comp_right: bool,
    comp_dist: f64,
    /// which side of him they keep (-1 behind a walker going right), and how long he has
    /// been walking the other way (they only change sides once he really has turned)
    comp_side: f64,
    comp_turn: f64,
    /// seconds since he landed on the far side of the ravine without the kite
    pub release: Option<f64>,
}

/// Add the wood to the meadow's shape, on past where the meadow closes.
pub fn extend(shape: &mut Shape, seed: i64) {
    let plain = World::new(seed);
    let stream = |x: f64, half: f64| Stream { x0: x, y0: feet_y(&plain, x), half, lean: 0.3 };
    let mid = (TRUNK.0 + TRUNK.1) / 2.0;
    shape.wood_from = Some(AT);
    shape.wood_to = CLOSE_AT;
    shape.streams.extend([stream(CREEK_X, CREEK_HALF), stream(STREAM_X, STREAM_HALF), stream(RAVINE_X, RAVINE_HALF)]);
    // the dead tree, room on the path for the trunk, and no trees in front (lower
    // down) whose crowns would hide the trunk or the ravine
    shape.clear.extend([
        (HANG_X - 4.0, plain.path_y(HANG_X) - 12.0, 18.0),
        (mid, plain.path_y(mid), 34.0),
        (mid, plain.path_y(mid) + 40.0, 40.0),
        (RAVINE_X, plain.path_y(RAVINE_X) + 36.0, 34.0),
        // the gap in the trees where the wind gets in
        ((WINDY.0 + STREAM_X) / 2.0, plain.path_y(AT + 820.0) - 30.0, 34.0),
    ]);
    shape.shafts = SHAFTS.to_vec();
    shape.dark = Some(DARK);
}

/// He comes in from the meadow, standing at the edge of the trees.
pub fn start_player(world: &World) -> Player {
    let mut p = Player::standing(AT - 20.0, world);
    p.auto_rest = false;
    p.pace = PACE;
    p
}

/// How clearly things come back in the wood.
pub fn memory_cap(echo: Echo) -> f64 {
    match echo {
        Echo::Brook(_) => 0.8,
        _ => 0.5,
    }
}

/// The chapter as it begins.
pub fn begin(world: &World, player: &Player) -> Chapter {
    let mut ch = Chapter::blank(world, player);
    ch.num = 2;
    ch.act = Act::Present;
    ch.end_x = END_X;
    let creek = crate::chapter::crossing(world, CREEK_X);
    let (xa, xb) = creek;
    ch.slots = CREEK_AT
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let x = (xa + (xb - xa) * f).round();
            Slot { x, y: feet_y(world, x), filled: !CREEK_GAPS.contains(&i) }
        })
        .collect();
    let sx = (xa - 38.0).round();
    let sy = feet_y(world, sx) + 1.0;
    ch.stones = vec![Stone { x: sx, y: sy, z: 0.0, at: StoneAt::Ground, home: (sx, sy) }];
    // the kite, on the wind, far ahead over the trees
    ch.kite = Kite { x: AT + 60.0, y: world.path_y(AT + 60.0) - 12.0, z: 64.0, state: KiteState::Flying, leg: 3, flutter: 0.0 };
    ch.last_dry = player.x;
    ch.wood = Some(Wood {
        dark: DARK,
        trunk: Log { x0: TRUNK.0, x1: TRUNK.1, h: TRUNK.2 },
        creek,
        stream: crate::chapter::crossing(world, STREAM_X),
        ravine: crate::chapter::crossing(world, RAVINE_X),
        seen_trunk: false,
        calm: 0.0,
        company: 0.0,
        comp_x: player.x,
        comp_y: player.y,
        comp_walking: false,
        comp_right: true,
        comp_dist: 0.0,
        comp_side: -1.0,
        comp_turn: 0.0,
        release: None,
    });
    ch
}

impl Chapter {
    fn w(&self) -> &Wood {
        self.wood.as_ref().expect("the wood")
    }

    /// What he can stand on: stones on the ground, and the trunk.
    pub(crate) fn platforms(&self) -> Vec<(f64, f64, f64)> {
        let t = self.w().trunk;
        let mut v = vec![(t.x0, t.x1, t.h)];
        for s in &self.stones {
            if s.at == StoneAt::Ground {
                v.push((s.x - 3.5, s.x + 3.5, STONE_H));
            }
        }
        v
    }

    /// The kite's light, the only light in the dark: (x, y, radius), while he holds it,
    /// flies it, or where he set it down.
    pub fn kite_light(&self) -> Option<(f64, f64, f64)> {
        let k = &self.kite;
        match k.state {
            KiteState::Carried => Some((k.x, k.y, KITE_LIGHT)),
            KiteState::Held => Some((k.x - 18.0, k.y + 18.0, KITE_LIGHT * 1.25)), // from above, wider
            KiteState::Dropped => Some((k.x, k.y, KITE_LIGHT * 0.75)),
            _ => None,
        }
    }

    /// The kite set down at the edge of the ravine, the other one kneeling beside it.
    fn left_at_ravine(&self) -> bool {
        let r = self.w().ravine;
        self.kite.state == KiteState::Dropped && self.kite.x > r.0 - 40.0 && self.kite.x < r.0 + 2.0
    }

    /// After he has crossed without it, he stands and watches them go.
    pub(crate) fn watching_kite_go(&self) -> bool {
        self.num == 2 && self.w().release.is_some_and(|t| t < WATCH_GO)
    }

    /// Whether the other one has the kite in their arms (at the last).
    pub fn ghost_has_kite(&self) -> bool {
        self.num == 2 && self.w().release.is_some_and(|t| t > RISE_AT)
    }

    /// The warmth of the wood: a little while he has the kite, more while he flies it,
    /// and all of it, once, as they go.
    pub(crate) fn wood_warmth(&self) -> f64 {
        let w = self.w();
        let flying = if self.kite.state == KiteState::Held { 0.5 } else { 0.3 };
        let held = w.company * flying;
        match w.release {
            Some(t) => held.max(0.85 * smoothstep(0.5, 3.0, t) * (1.0 - smoothstep(6.0, 10.0, t))),
            None => held,
        }
    }

    /// Where he remembers the other one, lying at x, in the wood: in the creek beside
    /// the missing stepping stone nearest to him, or beside him in the leaves.
    pub(crate) fn echo_wood(&self, x: f64) -> Echo {
        let near = CREEK_GAPS
            .iter()
            .filter(|&&k| !self.slots[k].filled && (x - self.slots[k].x).abs() < 70.0)
            .min_by(|&&a, &&b| (x - self.slots[a].x).abs().total_cmp(&(x - self.slots[b].x).abs()));
        match near {
            Some(&k) => Echo::Brook(k),
            None => Echo::Beside,
        }
    }

    /// The other one beside him while he has the kite (kneeling by it where he left it
    /// at the ravine), and how much of them shows.
    pub(crate) fn company_view(&self, player: &Player) -> Option<(GhostView, u8)> {
        let w = self.w();
        if w.company < 0.02 {
            return None;
        }
        let strength = match w.release {
            Some(t) => w.company * (0.55 + 0.45 * smoothstep(0.3, 2.5, t)),
            None => w.company * 0.55,
        };
        // whole and see-through: a dithered figure on the move breaks up into stripes
        let alpha = Some(strength.min(1.0));
        let toward = player.x >= w.comp_x;
        let (pose, frame, right) = if w.release.is_some_and(|t| t < RISE_AT) || w.release.is_none() && self.left_at_ravine() {
            (Pose::Crouch, None, true) // kneeling by the kite
        } else if w.release.is_some() {
            (Pose::Stand, None, toward) // standing with it, looking at him
        } else if w.comp_walking {
            (Pose::Walk, Some((w.comp_dist / crate::player::STRIDE_PX) as usize), w.comp_right)
        } else if self.kite.state == KiteState::Held {
            (Pose::Stand, None, self.kite.x >= w.comp_x) // watching it fly
        } else {
            (Pose::Stand, None, toward)
        };
        Some((GhostView { x: w.comp_x, y: w.comp_y, pose, right, wet: false, frame, alpha }, GHOST_LEVELS))
    }

    /// The wood each frame, after he has moved: the dark, the wind in the gap, the kite
    /// and the one who comes with it, the trunk, the ravine.
    pub(crate) fn update_wood(&mut self, dt: f64, prev_x: f64, player: &mut Player, world: &World) {
        let light = self.kite_light();
        let has_kite = matches!(self.kite.state, KiteState::Carried | KiteState::Held);
        let left = self.left_at_ravine();
        let kite = (self.kite.x, self.kite.state);
        let lying = player.state == State::Lying;
        let windy = player.x > WINDY.0 && player.x < WINDY.1;
        let w = self.wood.as_mut().expect("the wood");

        // ---- leaving it: across the ravine without it, he turns back and they go with it
        let landed = player.jump.is_none() && player.x > w.ravine.1 + 2.0;
        if w.release.is_none() && left && landed {
            w.release = Some(0.0);
            self.kite.state = KiteState::Away; // in their arms now
        }
        if let Some(t) = w.release {
            let t = t + dt;
            w.release = Some(t);
            if t < WATCH_GO {
                player.facing_right = w.comp_x >= player.x;
            }
        }

        // ---- the wind in the gap in the trees: lying still by the kite, it comes, and
        // lifts the kite on its string; away from the gap it drops, and the kite comes down
        let by_it = kite.1 == KiteState::Dropped && (kite.0 - player.x).abs() < 16.0;
        if lying && windy && by_it {
            w.calm += dt;
        } else {
            w.calm = (w.calm - dt * 1.5).max(0.0);
        }
        let calm = w.calm;
        if calm > 0.6 {
            self.gust_peak = self.gust_peak.max(0.35 + 0.5 * smoothstep(0.6, CALL_WIND, calm));
            self.gust_hold = self.gust_hold.max(0.5);
        }
        if calm > CALL_WIND {
            self.kite.state = KiteState::Held; // up on its string, in his hand
            self.kite.z = 4.0;
            let w = self.wood.as_mut().expect("the wood");
            w.calm = 0.0;
        }
        if self.kite.state == KiteState::Held {
            if windy || player.jump.is_some() {
                self.gust_peak = self.gust_peak.max(0.7);
                self.gust_hold = self.gust_hold.max(0.5);
            } else if !player.carrying && player.kneel == 0.0 {
                self.take_kite(player); // the wind gone, it comes down into his arms
            }
        }

        // ---- the other one: beside him while he has the kite, kneeling by it where he
        // left it at the ravine, and at the last standing up with it
        let w = self.wood.as_mut().expect("the wood");
        let target = match w.release {
            Some(t) => 1.0 - smoothstep(6.0, GONE_AT - 1.0, t),
            None if has_kite || left => 1.0,
            None => 0.0,
        };
        let rate = if target > w.company { 0.35 } else { 0.6 };
        w.company += (target - w.company).clamp(-rate * dt, rate * dt);
        if w.release.is_none() {
            // a step behind him at his pace, or by the kite he left. They keep their side
            // until he has walked the other way for a while, and walk at a steady speed
            // (easing in and out) rather than in hops.
            let walking = player.state == State::Walking && player.x != prev_x;
            let going = if walking {
                (player.x - prev_x).signum()
            } else {
                -w.comp_side
            };
            if going == w.comp_side {
                w.comp_turn += dt;
                if w.comp_turn > 0.7 {
                    w.comp_side = -going;
                    w.comp_turn = 0.0;
                }
            } else {
                w.comp_turn = 0.0;
            }
            if w.company <= 0.0 {
                w.comp_x = player.x + w.comp_side * COMP_GAP;
            }
            let to = if left {
                kite.0 - 5.0
            } else {
                player.x + w.comp_side * COMP_GAP
            };
            let d = to - w.comp_x;
            // start when they fall behind, stop only once they are there
            if d.abs() > 3.0 {
                w.comp_walking = true;
            } else if d.abs() < 0.3 {
                w.comp_walking = false;
            }
            if w.comp_walking {
                let v = (d.abs() * 3.0).clamp(SPEED * 0.45, SPEED * 1.1);
                let step = d.signum() * (v * dt).min(d.abs());
                w.comp_x += step;
                w.comp_dist += step.abs();
                w.comp_right = d > 0.0;
            }
        } else {
            w.comp_walking = false;
        }
        w.comp_y = feet_y(world, w.comp_x) - COMP_UP;

        // ---- the meadow is behind him now: he does not go back out of the trees
        if player.x < AT - BACK && player.x < prev_x {
            player.x = prev_x.max(AT - BACK);
        }

        // ---- he will not walk into the dark: only as far as the kite's light reaches
        let (d0, d1) = w.dark;
        let reach = match light {
            Some((lx, _, r)) => (lx + r * 0.55).max(d0),
            None => d0,
        };
        if player.x > reach && player.x < d1 && player.x > prev_x && player.jump.is_none() {
            player.x = prev_x.max(reach);
            player.vx = 0.0;
            player.y = feet_y(world, player.x);
        }
        if light.is_none() && player.x > d0 + 2.0 && player.x < d1 && self.returning.is_none() {
            self.returning = Some(d0 - 6.0); // no light: he goes back out of the dark
        }
        if player.x > w.trunk.x0 - 30.0 {
            w.seen_trunk = true;
        }

        // ---- the kite's string, from the top of the trunk
        let up_high = (player.x - HANG_X).abs() < 6.0 && player.z + REACH >= HANG_LOW;
        if self.kite.state == KiteState::Snagged && player.jump == Some(Jump::Air) && !player.carrying && up_high {
            self.take_kite(player);
            player.reach = 0.3;
            self.sounds.push(crate::sound::Sfx::Stone);
        }
    }

    /// At take-off by the trunk: up onto it from a stone, or (too high) straight up and
    /// down again. Returns whether the trunk was there to aim at.
    pub(crate) fn aim_at_log(&self, player: &mut Player) -> bool {
        let dir = if player.want_dir() != 0 { player.want_dir() as f64 } else if player.facing_right { 1.0 } else { -1.0 };
        let base = player.z;
        let l = self.w().trunk;
        let face = if dir > 0.0 { l.x0 } else { l.x1 };
        let d = (face - player.x) * dir;
        if !(-0.5..12.0).contains(&d) || base >= l.h - 1.0 {
            return false;
        }
        if player.vx.abs() < 1.0 && player.want_dir() == 0 {
            return true; // a jump on the spot, beside it
        }
        let rise = l.h - base + 1.0;
        if rise > JUMP_H {
            player.vx = 0.0; // too high from here: he only jumps up against it
            return true;
        }
        let to_x = if dir > 0.0 { l.x0 + 6.0 } else { l.x1 - 6.0 };
        let v = (2.0 * GRAVITY * rise).sqrt();
        // time until he comes down onto the top: base + v t - g t^2 / 2 = h
        let drop = (v * v + 2.0 * GRAVITY * (base - l.h)).max(0.0).sqrt();
        let t = (v + drop) / GRAVITY;
        player.vz = -v;
        player.vx = (to_x - player.x) / t;
        player.guided = true;
        true
    }

    /// Where a stone he sets down here goes: snug against the trunk, to step up on.
    pub(crate) fn against_log(&self, x: f64, dir: f64) -> Option<f64> {
        let l = self.w().trunk;
        let face = if dir > 0.0 { l.x0 } else { l.x1 };
        let d = (face - x) * dir;
        (d > -0.5 && d < 12.0).then_some(face - dir * 3.0)
    }

    /// The pick-up key in the wood: the kite (set down, picked up, or pulled down from
    /// the wind) and the creek's stepping stones (lifted out from the bank). Returns
    /// whether it did anything.
    pub(crate) fn wood_hands(&mut self, player: &mut Player, world: &World) -> bool {
        let dir = if player.facing_right { 1.0 } else { -1.0 };
        if player.carrying {
            if self.held_kite {
                self.pending = Pending::PutDown;
                player.kneel = KNEEL_TIME;
                player.vx = 0.0;
                return true;
            }
            return false;
        }
        let k = &self.kite;
        if k.state == KiteState::Held {
            self.take_kite(player); // reeled in, into his arms
            return true;
        }
        if k.state == KiteState::Dropped && (k.x - player.x).abs() < 9.0 {
            player.facing_right = k.x >= player.x;
            self.pending = Pending::PickKite;
            player.kneel = KNEEL_TIME;
            player.vx = 0.0;
            return true;
        }
        // a stepping stone just out from the bank he stands on
        let on_bank = world.water(player.x, feet_y(world, player.x)) <= 0.0;
        let loose = self.stones.iter().any(|s| s.at == StoneAt::Ground && (s.x - player.x).abs() < 9.0);
        if on_bank && !loose {
            let slot = (0..self.slots.len())
                .filter(|&i| self.slots[i].filled && (self.slots[i].x - player.x) * dir > 0.0 && (self.slots[i].x - player.x).abs() < 17.0)
                .min_by(|&a, &b| (self.slots[a].x - player.x).abs().total_cmp(&(self.slots[b].x - player.x).abs()));
            if let Some(i) = slot {
                self.pending = Pending::Lift(i);
                player.kneel = KNEEL_TIME;
                player.vx = 0.0;
                return true;
            }
        }
        false
    }

    pub(crate) fn drop_kite(&mut self, player: &mut Player, world: &World) {
        let dir = if player.facing_right { 1.0 } else { -1.0 };
        // in front of him, or at his feet if the water is right there
        let x = if self.dry(world, player.x + dir * 7.0) { player.x + dir * 6.0 } else { player.x - dir * 2.0 };
        let k = &mut self.kite;
        (k.x, k.y, k.z) = (x, world.path_y(x) + crate::player::FOOT_Y, 0.0);
        k.state = KiteState::Dropped;
        self.held_kite = false;
        player.carrying = false;
        player.hug_kite = false;
    }

    pub(crate) fn take_kite(&mut self, player: &mut Player) {
        self.kite.state = KiteState::Carried;
        self.held_kite = true;
        player.carrying = true;
        player.hug_kite = true;
    }

    pub(crate) fn lift_slot(&mut self, k: usize, player: &mut Player, world: &World) {
        self.slots[k].filled = false;
        let (x, y) = (player.x, feet_y(world, player.x) + 1.0);
        self.stones.push(Stone { x, y, z: 0.0, at: StoneAt::Held, home: (x, y) });
        player.carrying = true;
        self.sounds.push(crate::sound::Sfx::Splash);
    }

    /// The kite in the wood: on the wind to the dead tree, snagged there, in his arms,
    /// on its string in the wind, or in the leaves.
    pub(crate) fn update_kite_wood(&mut self, dt: f64, player: &mut Player, world: &World) {
        let t = self.t;
        let gust = self.gust;
        let k = &mut self.kite;
        k.flutter = (t * (3.0 + 5.0 * gust)).sin() * (0.4 + gust);
        match k.state {
            KiteState::Flying => {
                // it drifts on ahead, slowing when it is far ahead of him
                let ahead = k.x - player.x;
                let lead = 1.0 - 0.9 * smoothstep(160.0, 240.0, ahead);
                let dist = HANG_X - k.x;
                k.x += dist.signum() * ((14.0 + 10.0 * gust) * lead * dt).min(dist.abs());
                let ty = world.path_y(k.x) - 6.0;
                k.y += (ty - k.y) * (1.0 - (-1.5 * dt).exp());
                let alt = KITE_Z + 8.0 * smoothstep(0.0, 80.0, dist) + 3.0 * (t * 0.8).sin();
                k.z += (alt - k.z) * (1.0 - (-2.0 * dt).exp());
                if dist.abs() < 0.5 {
                    k.state = KiteState::Snagged;
                }
            }
            KiteState::Held => {
                // flying on its string a little ahead and above him, as it did on the hill
                let (tx, ty) = (player.x + 24.0 + (t * 0.7).sin() * 3.0, player.y - 16.0);
                let tz = 38.0 + (t * 1.3).sin() * 3.0;
                let e = 1.0 - (-1.6 * dt).exp();
                k.x += (tx - k.x) * e;
                k.y += (ty - k.y) * e;
                k.z += (tz - k.z) * e;
            }
            KiteState::Snagged => {
                k.z = KITE_Z + (t * 1.1).sin() * 0.6;
            }
            KiteState::Carried => {
                (k.x, k.y, k.z) = (player.x, player.y, player.z);
            }
            _ => {}
        }
    }

    /// Wordless hints in the wood: fewer, and later, than in the meadow.
    pub(crate) fn hint_wood(&self, world: &World, player: &Player) -> Option<(Hint, f64, f64)> {
        let over = (player.x, player.y - player.z - 24.0);
        let up = matches!(player.state, State::Standing | State::Walking) && player.jump.is_none() && player.kneel == 0.0;
        if self.veil > 0.6 || !up || self.watching_kite_go() {
            return None;
        }
        let w = self.w();
        let x = player.x;
        if !self.moved {
            return (self.t > 6.0).then_some((Hint::Walk, over.0, over.1));
        }
        let dir = if player.facing_right { 1.0 } else { -1.0 };
        let edge = self.dry(world, x) && !self.dry(world, x + 5.0);
        // carrying a stone
        if player.carrying && !self.held_kite {
            let at_gap = CREEK_GAPS.iter().any(|&k| {
                let s = &self.slots[k];
                !s.filled && (s.x - x) * dir > 0.0 && (s.x - x).abs() < 26.0
            });
            if at_gap && !self.dry(world, x + dir * 6.0) {
                return Some((Hint::Act, over.0, over.1));
            }
            if self.against_log(x, dir).is_some() && player.idle > 0.6 {
                return Some((Hint::Act, over.0, over.1));
            }
            return None;
        }
        // the kite in his arms, at water he cannot jump
        if self.held_kite {
            if edge && x > WINDY.0 && x < WINDY.1 && player.idle > 2.5 {
                return Some((Hint::Rest, over.0, over.1)); // lie down here, where the wind gets in
            }
            let at_ravine = edge && (x - w.ravine.0).abs() < 6.0;
            return (at_ravine && player.idle > 3.0).then_some((Hint::Act, over.0, over.1));
        }
        // a hop over water
        if edge && self.footing_ahead(world, x, 1.0).is_some() {
            return Some((Hint::Jump, over.0, over.1));
        }
        // out on a stepping stone with nowhere to hop: back to the bank, to remember
        let in_creek = x > w.creek.0 && x < w.creek.1 && world.water(x, feet_y(world, x)) > 0.0;
        if in_creek && player.idle > 2.0 {
            return Some((Hint::Toward(-1), over.0, over.1));
        }
        // the creek
        if edge && (x - w.creek.0).abs() < 4.0 && player.idle > 1.5 {
            let stone = self.stones.iter().find(|s| s.at == StoneAt::Ground && (s.x - x).abs() < 60.0);
            if let (Some(s), false) = (stone, self.slots[CREEK_GAPS[0]].filled) {
                return Some((Hint::Act, s.x, s.y - 9.0));
            }
            return Some((Hint::Rest, over.0, over.1));
        }
        // the trunk
        let trunk = w.trunk;
        let stone_at_trunk = self.stones.iter().any(|s| s.at == StoneAt::Ground && (s.x - (trunk.x0 - 3.0)).abs() < 2.0);
        if stone_at_trunk && (x - (trunk.x0 - 3.0)).abs() < 3.5 && player.z > 1.0 {
            return Some((Hint::Jump, over.0, over.1));
        }
        if !stone_at_trunk && (x - trunk.x0).abs() < 8.0 && player.z < 1.0 && player.idle > 6.0 {
            return Some((Hint::Toward(-1), over.0, over.1)); // nothing here to climb on
        }
        if self.kite.state == KiteState::Snagged && player.z > trunk.h - 1.0 && (x - HANG_X).abs() < 10.0 && player.idle > 1.0 {
            return Some((Hint::Jump, over.0, over.1));
        }
        // the dark, without the kite
        if (x - w.dark.0).abs() < 6.0 && player.idle > 3.0 && self.kite.state == KiteState::Snagged {
            return Some((Hint::Toward(-1), over.0, over.1));
        }
        // a stone worth lifting out of the creek, once he has seen the trunk
        let held_or_beyond = self.stones.iter().any(|s| s.at == StoneAt::Held || s.at == StoneAt::Ground && s.x > w.creek.1);
        if w.seen_trunk && !held_or_beyond {
            let b = &self.slots[3];
            if b.filled && x > w.creek.1 && x < w.creek.1 + 30.0 {
                return Some((Hint::Act, b.x, b.y - 9.0));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wood's puzzles hold: each gap in the creek is too wide to jump, every
    /// stepping stone is in reach of the next, the trunk needs the stone, the kite
    /// needs the trunk, and the stream in the dark and the ravine need only a jump.
    #[test]
    fn layout() {
        let world = World::shaped(crate::chapter::SEED, crate::chapter::whole_shape(crate::chapter::SEED));
        let player = start_player(&world);
        let mut ch = Chapter::new(2, &world, &player);
        let (xa, xb) = ch.w().creek;
        // as it is: no way across from the near bank
        assert!(ch.footing_ahead(&world, xa - 1.0, 1.0).is_none());
        // with the first gap filled: across to the stone after it, but not past the second gap
        ch.slots[CREEK_GAPS[0]].filled = true;
        let after = ch.slots[1].x;
        assert!(ch.footing_ahead(&world, after, 1.0).is_none(), "the second gap must be too wide");
        ch.slots[CREEK_GAPS[1]].filled = true;
        let mut x = xa - 1.0;
        while x < xb {
            x = ch.footing_ahead(&world, x, 1.0).expect("every hop in reach");
        }
        // the trunk: not from the ground, yes from a stone; the string: only from the top
        assert!(TRUNK.2 + 1.0 > JUMP_H && TRUNK.2 - STONE_H + 1.0 <= JUMP_H);
        assert!(STONE_H + JUMP_H + REACH < HANG_LOW && TRUNK.2 + JUMP_H + REACH >= HANG_LOW);
        assert!(HANG_X > TRUNK.0 + 6.0 && HANG_X < TRUNK.1 - 6.0);
        // the stream in the dark and the ravine: one hop from bank to bank
        for (a, b) in [ch.w().stream, ch.w().ravine] {
            assert!(ch.footing_ahead(&world, a - 1.0, 1.0).is_some_and(|to| to > b), "{a}..{b}");
        }
        // the stream lies in the dark, with the windy gap before it and past it
        let (sa, sb) = ch.w().stream;
        assert!(DARK.0 < WINDY.0 && WINDY.0 < sa - 30.0 && sb + 15.0 < WINDY.1 && WINDY.1 < DARK.1 - 40.0);
        // the loose stone lies on the near bank, and the dark lies between the trunk and the ravine
        assert!(ch.stones[0].x < xa - 10.0);
        assert!(TRUNK.1 < DARK.0 - 40.0 && DARK.1 < ch.w().ravine.0 - 40.0);
    }
}
