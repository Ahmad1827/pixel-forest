//! Wordless hints in the meadow: what can be done next, and where. (The wood has none.)
//!
//! At every point in the meadow and the wood there is a next step: a key to press,
//! somewhere to press it, and often a thing it is about (a stone, a gap in the water,
//! the kite). Close to that place the key shows over his head with a little picture
//! of what it does, and a small bobbing arrow marks the thing. Standing about
//! anywhere else for a moment, an arrow over his head shows the way there.

use crate::chapter::{crossing, Chapter, Hint, KiteState, StoneAt, BROOK2_X, GAPS, STREAM_X};
use crate::player::{Player, State};
use crate::world::World;

/// Getting nowhere this long (standing about, or walking into a bank or the water)
/// away from the next thing to do, an arrow shows the way.
const STUCK: f64 = 1.5;

/// A hint to draw: the picture, where (over his head), and what it is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub hint: Hint,
    pub x: f64,
    pub y: f64,
    /// a small arrow over the thing (or the place) it is about
    pub mark: Option<(f64, f64)>,
}

/// The next thing to do: press this, standing between these x, after standing still
/// this long (and facing this way, if it matters).
struct Step {
    hint: Hint,
    from: f64,
    to: f64,
    wait: f64,
    face: Option<i32>,
    mark: Option<(f64, f64)>,
}

impl Step {
    fn at(hint: Hint, from: f64, to: f64) -> Self {
        Step { hint, from, to, wait: 0.0, face: None, mark: None }
    }
    /// On toward the next place, shown only once he has stood about for a while.
    fn onward(dir: i32) -> Self {
        Step::at(Hint::Toward(dir), f64::NEG_INFINITY, f64::INFINITY).wait(STUCK)
    }
    fn wait(mut self, s: f64) -> Self {
        self.wait = s;
        self
    }
    fn face(mut self, dir: i32) -> Self {
        self.face = Some(dir);
        self
    }
    fn mark(mut self, x: f64, y: f64) -> Self {
        self.mark = Some((x, y));
        self
    }
}

/// Pick up the stone (or kite) lying at (x, y).
fn take(x: f64, y: f64) -> Step {
    Step::at(Hint::Take, x - 7.0, x + 7.0).mark(x, y - 5.0)
}

impl Chapter {
    /// The hint for now, after the opening: the next step if he is there, the way to
    /// it if he has stood about, or a hop over the water in front of him.
    pub(crate) fn present_cue(&self, world: &World, player: &Player) -> Option<Cue> {
        if self.num == 2 {
            return None; // the wood is left to him: no hints there
        }
        let up = matches!(player.state, State::Standing | State::Walking) && player.jump.is_none() && player.kneel == 0.0;
        if !up || self.veil > 0.6 || self.returning.is_some() {
            return None;
        }
        let over = (player.x, player.y - 24.0);
        let cue = |hint: Hint, mark: Option<(f64, f64)>| Some(Cue { hint, x: over.0, y: over.1, mark });
        if !self.moved {
            return if self.present_t > 3.0 { cue(Hint::Walk, None) } else { None };
        }
        let x = player.x;
        let facing = if player.facing_right { 1 } else { -1 };
        let step = self.meadow_step(world, player);
        let here = step.as_ref().is_some_and(|s| x >= s.from && x <= s.to);
        // a hop over the water in front of him, onto a stepping stone or the far bank
        let hop = step.as_ref().is_none_or(|s| !(here && s.hint == Hint::Rest));
        if hop && !player.carrying && player.z < 1.0 {
            let dir = facing as f64;
            let edge = self.dry(world, x) && !self.dry(world, x + dir * 5.0);
            if edge && self.footing_ahead(world, x, dir).is_some() {
                return cue(Hint::Jump, None);
            }
        }
        let s = step?;
        if here {
            self.guiding.set(None);
            if self.stalled < s.wait {
                return None;
            }
            return match s.face {
                Some(f) if f != facing => cue(Hint::Toward(f), s.mark), // turn round first
                _ => cue(s.hint, s.mark),
            };
        }
        // once shown, the way stays shown until he is there (or there is somewhere else to be)
        let same = |g: (f64, f64)| (g.0 - s.from).abs() < 4.0 && (g.1 - s.to).abs() < 4.0
            || g.0 == f64::NEG_INFINITY && s.from == f64::NEG_INFINITY;
        if self.stalled > STUCK || self.guiding.get().is_some_and(same) {
            self.guiding.set(Some((s.from, s.to)));
            return cue(Hint::Toward(if x < s.from { 1 } else { -1 }), s.mark);
        }
        self.guiding.set(None);
        None
    }

    /// The meadow, after the opening: what to do next.
    fn meadow_step(&self, world: &World, player: &Player) -> Option<Step> {
        let x = player.x;
        let (ba, bb) = self.bridge;
        let carrying = player.carrying;
        let lying_stone = |k: usize| {
            let s = &self.stones[k];
            (s.at == StoneAt::Ground).then_some((s.x, s.y))
        };
        let last_open = !self.slots[GAPS[1]].filled;

        // the bridge, remembered: over it while it lasts (with the stone, if it is wanted)
        if self.bridge_up() {
            if let Some(a) = self.anchor {
                let dir = if a.at < a.x { 1.0 } else { -1.0 };
                let (near, far) = if dir > 0.0 { (ba, bb) } else { (bb, ba) };
                let before = (far - x) * dir > 0.0 && (x - near) * dir > -30.0;
                if before {
                    let wanted = self.seen_last_brook && last_open && !carrying;
                    if let Some((sx, sy)) = lying_stone(1).filter(|s| wanted && (s.0 - x).abs() < 30.0) {
                        return Some(take(sx, sy)); // take it up again first
                    }
                    if carrying || self.leaving > 0.0 {
                        return Some(Step::at(Hint::Toward(dir as i32), f64::NEG_INFINITY, f64::INFINITY));
                    }
                }
            }
        }

        // the first brook: a stone into the gap
        let g0 = &self.slots[GAPS[0]];
        if !g0.filled {
            if carrying {
                let edge = crossing(world, STREAM_X).0;
                return Some(Step::at(Hint::Put, edge - 5.0, edge).face(1).mark(g0.x, g0.y - 4.0));
            }
            return lying_stone(0).map(|(sx, sy)| take(sx, sy));
        }

        // the kite in the pine: lie down nearby and keep still, and the wind comes
        if self.kite.state == KiteState::Caught {
            let px = self.pine_xy.0;
            return Some(Step::at(Hint::Rest, px - 60.0, px + 60.0));
        }

        if !last_open {
            return Some(Step::onward(1));
        }
        // the deep stream: lie down by the posts and remember the bridge
        let rest_near = Step::at(Hint::Rest, ba - 18.0, ba + 3.0).wait(0.3);
        if !self.seen_last_brook {
            return Some(if x < ba { rest_near } else { Step::onward(1) });
        }
        // the last brook: its only stone is back across the stream, by the posts
        let g1 = &self.slots[GAPS[1]];
        if carrying {
            if x > bb {
                let edge = crossing(world, BROOK2_X).0;
                return Some(Step::at(Hint::Put, edge - 5.0, edge).face(1).mark(g1.x, g1.y - 4.0));
            }
            // C sets it down, and he lies beside it
            return Some(rest_near);
        }
        match lying_stone(1) {
            // back over the stream for it: remember the bridge from this side
            Some((sx, _)) if sx < ba && x > ba => {
                Some(Step::at(Hint::Rest, bb - 3.0, bb + 18.0).wait(0.3))
            }
            Some((sx, sy)) => Some(take(sx, sy)),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::{whole_shape, Act, SEED};

    fn world() -> World {
        World::shaped(SEED, whole_shape(SEED))
    }

    /// The chapter after the opening, with him standing at x, still for `idle` seconds.
    fn at(num: u8, world: &World, x: f64, idle: f64) -> (Chapter, Player) {
        let start = if num == 2 { crate::wood::start_player(world) } else { crate::chapter::start_player(world) };
        let mut ch = Chapter::new(num, world, &start);
        ch.act = Act::Present;
        ch.moved = true;
        ch.veil = 0.0;
        ch.kite.state = if num == 2 { KiteState::Snagged } else { KiteState::Away };
        let mut p = Player::standing(x, world);
        p.facing_right = true;
        p.idle = idle;
        ch.stalled = idle;
        (ch, p)
    }

    fn hint(ch: &Chapter, world: &World, p: &Player) -> Option<Hint> {
        ch.hint(world, p).map(|c| c.hint)
    }

    /// The opening, played by the hints alone: up the hill, the kite up, a gust takes it
    /// into the pine, out of reach from the ground but not from the other one's back; got
    /// down, they lie back in the grass, and he lies down beside them.
    #[test]
    fn opening() {
        let mut g = crate::render::Game::new(SEED, 1);
        let dt = 1.0 / 60.0;
        let (mut dir, mut cool, mut jumped_from_ground, mut in_that_jump) = (-1, 0.0, false, false);
        while g.chapter.act == Act::Past && g.t < 150.0 {
            g.t += dt;
            cool -= dt;
            let (mut dx, mut jump, mut lie) = (0, false, false);
            let p = &g.player;
            match g.chapter.hint(&g.world, p).map(|c| c.hint) {
                Some(Hint::Toward(d)) => (dir, dx) = (d, d),
                Some(Hint::Walk) => dx = dir,
                Some(Hint::Jump) if cool <= 0.0 => {
                    jump = true;
                    dx = if p.z > 5.0 { 0 } else if g.chapter.companion.x > p.x { 1 } else { -1 };
                    cool = 1.0;
                }
                Some(Hint::Rest) if cool <= 0.0 => (lie, cool) = (true, 1.0),
                _ => {}
            }
            // a try from the ground first, right under it: it does not reach
            let k = &g.chapter.kite;
            if k.state == KiteState::Snagged && !g.chapter.boost && !jumped_from_ground {
                let to = crate::chapter::HILL_KITE_X;
                dx = if (p.x - to).abs() < 1.0 { 0 } else if to > p.x { 1 } else { -1 };
                if dx == 0 && p.jump.is_none() {
                    (jump, jumped_from_ground, in_that_jump) = (true, true, true);
                }
            }
            g.step(dt, dx, jump, false, lie);
            if in_that_jump {
                assert_eq!(g.chapter.kite.state, KiteState::Snagged, "out of reach from the ground");
                in_that_jump = g.player.jump.is_some() || g.player.z > 0.0;
            }
        }
        assert!(jumped_from_ground);
        assert_eq!(g.chapter.act, Act::Cut, "the opening plays through on its hints");
    }

    #[test]
    fn at_the_water() {
        // at the water's edge, holding the key into it, the way to the stone shows
        let world = world();
        let edge = crossing(&world, STREAM_X).0;
        let (mut ch, mut p) = at(1, &world, edge - 1.0, 0.0);
        p.state = State::Walking;
        ch.stalled = 2.0;
        assert_eq!(hint(&ch, &world, &p), Some(Hint::Toward(-1)));
    }

    #[test]
    fn meadow() {
        let world = world();
        let edge = crossing(&world, STREAM_X).0;
        // at the first brook with nothing to fill it: back to the stone, which is marked
        let (ch, p) = at(1, &world, edge - 1.0, 3.0);
        let c = ch.hint(&world, &p).unwrap();
        assert_eq!(c.hint, Hint::Toward(-1));
        assert!((c.mark.unwrap().0 - ch.stones[0].x).abs() < 1.0);
        // by the stone: take it up; with it at the water: put it in the gap
        let (ch, p) = at(1, &world, ch.stones[0].x + 3.0, 0.0);
        assert_eq!(hint(&ch, &world, &p), Some(Hint::Take));
        let (mut ch, mut p) = at(1, &world, edge - 1.0, 0.0);
        ch.stones[0].at = StoneAt::Held;
        p.carrying = true;
        assert_eq!(hint(&ch, &world, &p), Some(Hint::Put));
        // the deep stream: lie down by the posts
        let (mut ch, p) = at(1, &world, ch.bridge.0 - 4.0, 0.5);
        ch.slots[GAPS[0]].filled = true;
        assert_eq!(hint(&ch, &world, &p), Some(Hint::Rest));
        // the last brook with no stone on this side: back for the one by the posts
        let edge2 = crossing(&world, BROOK2_X).0;
        let (mut ch, p) = at(1, &world, edge2 - 1.0, 3.0);
        ch.slots[GAPS[0]].filled = true;
        ch.seen_last_brook = true;
        assert_eq!(hint(&ch, &world, &p), Some(Hint::Toward(-1)));
        // and on the far bank of the stream, lie down to remember the bridge again
        let (mut ch, p) = at(1, &world, ch.bridge.1 + 4.0, 0.5);
        ch.slots[GAPS[0]].filled = true;
        ch.seen_last_brook = true;
        assert_eq!(hint(&ch, &world, &p), Some(Hint::Rest));
    }

    #[test]
    fn none_in_the_wood() {
        let world = world();
        let (ch, p) = at(2, &world, crate::wood::CREEK_X - 60.0, 5.0);
        assert_eq!(hint(&ch, &world, &p), None);
    }
}
