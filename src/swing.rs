//! The old rope swing over the deep stream in the meadow.
//!
//! It hangs from a long branch of a tree on the near bank, out over the water. He
//! jumps for the rope and hangs from it; leaning with the swing (the arrow key the way
//! it is going) swings him higher; the jump key lets go, and he flies on the way he was
//! going. Let go too soon, or on the way back, and he drops into the water and wades
//! back out. Someone used to push him on swings; this one he works himself.

use crate::chapter::{feet_y, Chapter};
use crate::player::{Jump, Player, GRAVITY};
use crate::world::World;

/// How long the rope is, and where it hangs from: above the path, out over the water.
pub const ROPE: f64 = 42.0;
const PIVOT_UP: f64 = 64.0;
const PIVOT_OUT: f64 = 18.0;
/// Air and the water take some of the swing each second, more from the rope alone.
const DAMP_HELD: f64 = 0.08;
const DAMP_FREE: f64 = 0.7;
/// Leaning with the swing speeds it up (radians a second, a second).
const PUMP: f64 = 1.0;
/// It goes no higher than this either way.
const MAX: f64 = 1.25;
/// Hanging from it, his hands are this far above his feet.
pub const HANG: f64 = 15.0;

#[derive(Clone, Copy, Debug)]
pub struct Swing {
    /// where the rope is tied (y on the screen-facing plane, down is +)
    pub px: f64,
    pub py: f64,
    /// the rope's angle from straight down (+ toward the far bank), and how fast it turns
    pub theta: f64,
    pub omega: f64,
    /// he hangs from it
    pub held: bool,
    /// the tree it hangs from, on the near bank
    pub tree_x: f64,
    /// after letting go, a moment before he can catch it again
    regrab: f64,
    /// this frame's keys while he hangs on: leaning, and letting go
    pub(crate) lean: i32,
    pub(crate) let_go: bool,
}

impl Swing {
    pub fn new(world: &World, deep: (f64, f64)) -> Self {
        let px = deep.0 + PIVOT_OUT;
        Swing { px, py: feet_y(world, px) - PIVOT_UP, theta: 0.0, omega: 0.0, held: false, tree_x: deep.0 - 10.0, regrab: 0.0, lean: 0, let_go: false }
    }

    /// The end of the rope (where his hands are, hanging from it).
    pub fn end(&self) -> (f64, f64) {
        (self.px + ROPE * self.theta.sin(), self.py + ROPE * self.theta.cos())
    }

    /// How fast the end of the rope is going: (across, down).
    fn velocity(&self) -> (f64, f64) {
        (ROPE * self.omega * self.theta.cos(), -ROPE * self.omega * self.theta.sin())
    }

    fn step(&mut self, dt: f64, damp: f64, lean: f64) {
        let mut acc = -(GRAVITY / ROPE) * self.theta.sin() - damp * self.omega;
        // leaning with it (or, hanging still, starting it off)
        if lean != 0.0 && (lean * self.omega > 0.0 || self.omega.abs() < 0.3) && self.theta.abs() < MAX {
            acc += PUMP * lean;
        }
        self.omega += acc * dt;
        self.theta += self.omega * dt;
        if self.theta.abs() > MAX {
            self.theta = MAX * self.theta.signum();
            self.omega = 0.0;
        }
    }

    /// Where he would come down if he let go now, moving toward the far bank.
    pub fn landing(&self, world: &World) -> Option<f64> {
        let (vx, vy) = self.velocity();
        if vx <= 0.0 {
            return None;
        }
        let (ex, ey) = self.end();
        let z0 = feet_y(world, ex) - (ey + HANG);
        let up = -vy;
        let t = (up + (up * up + 2.0 * GRAVITY * z0.max(0.0)).sqrt()) / GRAVITY;
        Some(ex + vx * t)
    }
}

impl Chapter {
    /// While he hangs from the swing, his keys work it (and the walker stands still).
    /// Returns the keys left for the walker, if the swing took them.
    pub(crate) fn swing_keys(&mut self, dx: i32, jump: bool) -> Option<(i32, bool, bool)> {
        let s = self.swing.as_mut()?;
        if !s.held {
            return None;
        }
        s.lean = dx;
        s.let_go |= jump;
        Some((0, false, false))
    }

    /// A jump from the bank toward the rope goes to it.
    pub(crate) fn aim_at_rope(&self, player: &mut Player) -> bool {
        let Some(s) = self.swing.filter(|s| !s.held) else { return false };
        let (ex, _) = s.end();
        let d = ex - player.x;
        if !(4.0..34.0).contains(&d) || player.want_dir() < 0 || player.carrying {
            return false;
        }
        player.vx = d / 0.42; // at the rope near the top of the jump
        player.facing_right = true;
        true
    }

    /// The swing each frame: the rope on its own, him catching it, swinging, letting go.
    pub(crate) fn update_swing(&mut self, dt: f64, player: &mut Player, world: &World) {
        let Some(mut s) = self.swing else { return };
        s.regrab = (s.regrab - dt).max(0.0);
        if s.held {
            s.step(dt, DAMP_HELD, s.lean as f64);
            let (ex, ey) = s.end();
            // hanging from the end of it, arms up
            player.x = ex;
            player.y = feet_y(world, ex);
            player.z = (player.y - (ey + HANG)).max(0.0);
            player.jump = Some(Jump::Air);
            (player.vx, player.vz) = (0.0, 0.0);
            player.guided = true;
            player.reach = 0.05;
            player.events.clear();
            if s.omega.abs() > 0.2 {
                player.facing_right = s.omega > 0.0;
            }
            if s.let_go {
                // let go: on the way it was going
                let (vx, vy) = s.velocity();
                (player.vx, player.vz) = (vx, vy);
                player.jump_t = 0.0;
                player.reach = 0.0;
                s.held = false;
                s.regrab = 0.6;
            }
        } else {
            s.step(dt, DAMP_FREE, 0.0);
            // caught in a jump: his hands at the rope
            let hands = (player.x, player.y - player.z - HANG);
            let dy = hands.1 - s.py;
            let airborne = player.jump == Some(Jump::Air);
            if airborne && !player.carrying && s.regrab == 0.0 && dy > 4.0 && dy < ROPE + 2.0 {
                let rx = s.px + dy * s.theta.tan();
                if (hands.0 - rx).abs() < 3.5 {
                    s.held = true;
                    s.omega = (player.vx / ROPE) * 0.8 + s.omega * 0.5;
                    self.sounds.push(crate::sound::Sfx::Stone);
                }
            }
        }
        s.lean = 0;
        s.let_go = false;
        self.swing = Some(s);
    }
}
