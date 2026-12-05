//! The walker: momentum, slope-aware speed, a physical jump and a small animation state machine.
//!
//! He only moves left/right; his feet follow the meadow path. Standing still for a
//! moment, he sits down, leans back and lies in the grass; pressing a key makes him
//! get up again (the same frames in reverse) before he walks off.

use crate::sprites::Pose;
use crate::world::World;

pub const SPEED: f64 = 34.0; // top walking speed, world px / s
pub const ACCEL: f64 = 110.0; // px / s^2 when starting to walk
pub const DECEL: f64 = 150.0; // px / s^2 when stopping
pub const STRIDE_PX: f64 = 3.2; // world px travelled per walk frame (8 frames per cycle)
pub const SETTLE_AFTER: f64 = 2.4; // seconds standing before he sits down
pub const POSE_TIME: f64 = 0.13; // seconds per frame of getting up
/// Lying down takes its time: how long he stays in each pose on the way down
/// (standing, crouching, sitting a while, leaning back).
const SETTLE_HOLD: [f64; 4] = [0.16, 0.22, 0.6, 0.32];
pub const FOOT_Y: f64 = -4.0; // feet sit this far above the meadow's centre line
pub const JUMP_V: f64 = 118.0; // take-off speed, px / s (about 18 px high)
pub const GRAVITY: f64 = 380.0; // px / s^2
pub const ANTICIPATION: f64 = 0.075; // crouch before take-off, s
pub const LAND_TIME: f64 = 0.12; // squash after landing, s
pub const AIR_CONTROL: f64 = 0.35; // fraction of normal acceleration available mid-air
pub const HOP: f64 = 0.85; // a standing jump toward a direction still pushes off at this fraction of SPEED
pub const CARRY_SPEED: f64 = 0.6; // carrying a stone: slower,
pub const CARRY_ACCEL: f64 = 0.7; // heavier to get going, and no jumping at all
/// Seconds from take-off to landing.
pub const AIR_TIME: f64 = 2.0 * JUMP_V / GRAVITY;
/// How high a jump lifts his feet.
pub const JUMP_H: f64 = JUMP_V * JUMP_V / (2.0 * GRAVITY);
/// A ledge this low he just steps up onto; anything higher stops him.
pub const STEP_UP: f64 = 3.5;
pub const KNEEL_TIME: f64 = 0.34; // crouching down to pick something up or put it down
pub const CLAMBER_TIME: f64 = 0.42; // on his knees on top of something he has climbed, getting up

const LIE_SEQ: [Pose; 5] = [Pose::Stand, Pose::Crouch, Pose::Sit, Pose::Recline, Pose::Lie];
const LAST: usize = LIE_SEQ.len() - 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Lying,
    Rising,
    Standing,
    Walking,
    Settling,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jump {
    Crouch,
    Air,
    Land,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventKind {
    Takeoff,
    Land,
}

/// Something effects react to: (kind, x, y, speed).
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub kind: EventKind,
    pub x: f64,
    pub y: f64,
    pub v: f64,
}

pub struct Player {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub facing_right: bool,
    pub dist: f64, // distance walked, drives the walk cycle
    pub idle: f64,
    pub t: f64,
    pub state: State,
    pub seq_i: usize,
    pub seq_t: f64,
    pub steps: Vec<(f64, f64, f64)>, // footstep events (x, y, dir) for this frame
    pub z: f64,                      // height above the ground while jumping
    pub vz: f64,
    pub jump: Option<Jump>,
    pub jump_t: f64,
    pub events: Vec<Event>, // takeoff / land for effects
    pub carrying: bool,
    pub kneel: f64, // > 0 while crouched to pick up / put down
    pub reach: f64, // > 0 while reaching up after something
    /// in a jump up at something high (a trunk): arms up for the edge
    pub climb: bool,
    /// > 0 while pulling himself up onto it, on his knees
    pub clamber: f64,
    /// leaning into a boulder, pushing it (set by the chapter each frame)
    pub pushing: bool,
    pub wade: f64,  // how deep his feet are in water (drawn lower)
    /// a jump aimed at a stepping stone: no steering in the air, a clean stop on landing
    pub guided: bool,
    /// how fast he walks, as a share of SPEED (slower in the opening)
    pub pace: f64,
    /// standing still a while, he sits and lies down by himself (the other one does;
    /// the boy only lies down when asked to)
    pub auto_rest: bool,
    /// what he carries is the kite (held against him), not a stone
    pub hug_kite: bool,
    /// (from x, to x, height): things he can stand on (a stone, a fallen trunk)
    pub platforms: Vec<(f64, f64, f64)>,
    want: i32,
}

impl Player {
    pub fn new(x: f64, world: &World) -> Self {
        Player {
            x,
            y: world.path_y(x) + FOOT_Y,
            vx: 0.0,
            facing_right: true,
            dist: 0.0,
            idle: 0.0,
            t: 0.0,
            state: State::Lying,
            seq_i: LAST,
            seq_t: 0.0,
            steps: Vec::new(),
            z: 0.0,
            vz: 0.0,
            jump: None,
            jump_t: 0.0,
            events: Vec::new(),
            carrying: false,
            kneel: 0.0,
            reach: 0.0,
            climb: false,
            clamber: 0.0,
            pushing: false,
            wade: 0.0,
            guided: false,
            pace: 1.0,
            auto_rest: true,
            platforms: Vec::new(),
            hug_kite: false,
            want: 0,
        }
    }

    /// On his feet from the start, instead of waking in the grass.
    pub fn standing(x: f64, world: &World) -> Self {
        let mut p = Player::new(x, world);
        p.state = State::Standing;
        p.seq_i = 0;
        p
    }

    // ------------------------------------------------------------ update
    /// Sit down and lie back in the grass, if he is standing with his hands free.
    pub fn lie_down(&mut self) {
        if self.state == State::Standing && self.jump.is_none() && self.kneel == 0.0 && !self.carrying {
            self.state = State::Settling;
            self.seq_t = 0.0;
            self.seq_i = 0;
        }
    }

    /// Lying (or going down), get up again.
    pub fn get_up(&mut self) {
        if matches!(self.state, State::Lying | State::Settling) {
            self.state = State::Rising;
            self.seq_t = 0.0;
        }
    }

    pub fn update(&mut self, dt: f64, keys_dx: i32, world: &World, mut jump_pressed: bool) {
        use State::*;
        self.t += dt;
        self.steps.clear();
        self.events.clear();
        let mut want = keys_dx;
        if self.kneel > 0.0 || self.reach > 0.0 || self.clamber > 0.0 {
            self.kneel = (self.kneel - dt).max(0.0);
            self.reach = (self.reach - dt).max(0.0);
            self.clamber = (self.clamber - dt).max(0.0);
            want = 0;
            jump_pressed = false;
        }
        if self.carrying {
            jump_pressed = false; // arms full, too heavy
        }
        if matches!(self.state, Lying | Settling) && (want != 0 || jump_pressed) {
            self.state = Rising;
            self.seq_t = 0.0;
            jump_pressed = false;
        }
        if jump_pressed && self.jump.is_none() && matches!(self.state, Standing | Walking) {
            self.jump = Some(Jump::Crouch);
            self.jump_t = 0.0;
            self.idle = 0.0;
        }
        if self.state == Settling {
            self.seq_t += dt;
            while self.seq_i < LAST && self.seq_t >= SETTLE_HOLD[self.seq_i] {
                self.seq_t -= SETTLE_HOLD[self.seq_i];
                self.seq_i += 1;
            }
            if self.seq_i == LAST {
                self.state = Lying;
            }
        } else if self.state == Rising {
            self.advance_seq(dt, -1);
            if self.seq_i == 0 {
                self.state = Standing;
            }
        }
        if matches!(self.state, Lying | Rising | Settling) {
            want = 0;
        }

        if want != 0 {
            self.facing_right = want > 0;
        }
        self.want = want;
        // slope: a little faster downhill, slower uphill
        let slope = (world.path_y(self.x + 2.0) - world.path_y(self.x - 2.0)) / 4.0;
        let wantf = want as f64;
        let downhill = slope * wantf;
        let mut target = wantf * SPEED * self.pace * (1.0 + 0.6 * downhill.clamp(-0.5, 0.5));
        let mut rate = if target.abs() > self.vx.abs() { ACCEL } else { DECEL };
        if self.carrying {
            target *= CARRY_SPEED;
            rate *= CARRY_ACCEL;
        }
        if self.wade > 0.0 {
            target *= 0.45; // knee-deep in the brook
        }
        match self.jump {
            Some(Jump::Air) if self.guided => rate = 0.0,
            Some(Jump::Air) => rate *= AIR_CONTROL, // momentum carries him; only a little steering
            Some(Jump::Crouch) | Some(Jump::Land) => rate *= 0.5,
            None => {}
        }
        let dv = target - self.vx;
        self.vx += (-rate * dt).max((rate * dt).min(dv)); // like max(-r, min(r, dv)): never panics
        self.update_jump(dt);
        let prev = self.dist;
        let old_x = self.x;
        self.x += self.vx * dt;
        self.dist += self.vx.abs() * dt;
        self.y = world.path_y(self.x) + FOOT_Y;
        // what he stands on: up a small step by himself, stopped by anything higher,
        // and off an edge he drops
        let mut f = self.floor_at(self.x);
        let guided_air = self.guided && self.jump == Some(Jump::Air);
        if f - self.z > STEP_UP && !guided_air {
            self.x = old_x;
            self.vx = 0.0;
            self.y = world.path_y(self.x) + FOOT_Y;
            f = self.floor_at(self.x);
        }
        if self.jump.is_none() {
            if self.z > f + 0.5 {
                self.jump = Some(Jump::Air);
                self.jump_t = 0.0;
                self.vz = 0.0;
            } else if self.z < f && f - self.z <= STEP_UP {
                self.z = f;
            }
        }

        // footsteps: a foot plants at walk frames 0 and 4
        if self.vx.abs() > 4.0 && self.jump.is_none() {
            let (a, b) = ((prev / STRIDE_PX) as i64, (self.dist / STRIDE_PX) as i64);
            for f in a + 1..=b {
                if f % 4 == 0 {
                    self.steps.push((self.x, self.y, if self.vx > 0.0 { 1.0 } else { -1.0 }));
                }
            }
        }

        if matches!(self.state, Standing | Walking) {
            self.state = if self.vx.abs() > 2.0 || want != 0 { Walking } else { Standing };
            self.idle = if self.state == Walking || self.jump.is_some() { 0.0 } else { self.idle + dt };
            if self.state == Standing && self.idle > SETTLE_AFTER && self.auto_rest && !self.carrying && self.kneel == 0.0 {
                self.state = Settling;
                self.seq_t = 0.0;
                self.seq_i = 0;
            }
        }
    }

    fn update_jump(&mut self, dt: f64) {
        let Some(j) = self.jump else { return };
        self.jump_t += dt;
        match j {
            Jump::Crouch if self.jump_t >= ANTICIPATION => {
                self.jump = Some(Jump::Air);
                self.vz = -JUMP_V;
                if self.want != 0 {
                    // a standing jump toward somewhere still pushes off properly
                    let w = self.want as f64;
                    self.vx = w * (self.vx * w).max(HOP * SPEED);
                }
                self.events.push(Event { kind: EventKind::Takeoff, x: self.x, y: self.y, v: self.vx });
            }
            Jump::Air => {
                self.vz += GRAVITY * dt;
                self.z -= self.vz * dt;
                let floor = self.floor_at(self.x);
                if self.z <= floor && self.vz > 0.0 {
                    self.events.push(Event { kind: EventKind::Land, x: self.x, y: self.y, v: self.vz.abs() });
                    self.z = floor;
                    self.vz = 0.0;
                    self.jump = Some(Jump::Land);
                    self.jump_t = 0.0;
                    self.vx *= 0.75; // the landing eats some speed
                    if self.guided {
                        self.vx = 0.0;
                        self.guided = false;
                    }
                    if self.climb {
                        // up on top: a moment on his knees, pulling himself up
                        if floor > 5.0 {
                            self.clamber = CLAMBER_TIME;
                            self.vx = 0.0;
                        }
                        self.climb = false;
                    }
                }
            }
            Jump::Land if self.jump_t >= LAND_TIME => self.jump = None,
            _ => {}
        }
    }

    fn advance_seq(&mut self, dt: f64, step: i64) {
        self.seq_t += dt;
        while self.seq_t >= POSE_TIME {
            self.seq_t -= POSE_TIME;
            self.seq_i = (self.seq_i as i64 + step).clamp(0, LAST as i64) as usize;
        }
    }

    /// The way he is being steered this frame (-1, 0, 1).
    pub fn want_dir(&self) -> i32 {
        self.want
    }

    /// The height of what he would stand on at x (0: the ground).
    pub fn floor_at(&self, x: f64) -> f64 {
        self.platforms.iter().filter(|p| x >= p.0 && x <= p.1).map(|p| p.2).fold(0.0, f64::max)
    }

    // ------------------------------------------------------------ drawing
    pub fn lying_down(&self) -> bool {
        matches!(self.state, State::Lying | State::Settling | State::Rising) && self.seq_i >= 3
    }

    /// (pose, frame index) to draw this frame.
    pub fn frame(&self) -> (Pose, usize) {
        if self.kneel > 0.0 {
            return (Pose::Crouch, 0);
        }
        if self.clamber > 0.0 {
            return (Pose::Crouch, 0);
        }
        if self.reach > 0.0 {
            return (Pose::Reach, (self.t / 0.22) as usize % 2);
        }
        if self.climb && self.jump == Some(Jump::Air) && self.vz < 20.0 {
            return (Pose::Reach, 0); // arms up for the top of it
        }
        if self.pushing {
            return (Pose::Push, (self.dist / STRIDE_PX) as usize % 8);
        }
        if self.carrying && self.hug_kite {
            return match self.state {
                State::Walking => (Pose::HoldWalk, (self.dist / STRIDE_PX) as usize % 8),
                _ => (Pose::HoldStand, (self.t / 0.9) as usize % 2),
            };
        }
        if self.carrying {
            return match self.state {
                State::Walking => (Pose::CarryWalk, (self.dist / STRIDE_PX) as usize % 8),
                _ => (Pose::CarryStand, (self.t / 0.7) as usize % 2), // heavier breathing
            };
        }
        match self.jump {
            Some(Jump::Crouch) => return (Pose::JumpCrouch, 0),
            Some(Jump::Air) => return (if self.vz < -35.0 { Pose::JumpRise } else { Pose::JumpFall }, 0),
            Some(Jump::Land) => return (Pose::JumpLand, 0),
            None => {}
        }
        match self.state {
            State::Walking => (Pose::Walk, (self.dist / STRIDE_PX) as usize % 8),
            State::Standing => (Pose::Stand, (self.t / 0.9) as usize % 2), // slow breathing
            _ => {
                let pose = LIE_SEQ[self.seq_i];
                if pose == Pose::Lie {
                    (pose, (self.t / 1.3) as usize % 2)
                } else {
                    (pose, 0)
                }
            }
        }
    }
}
