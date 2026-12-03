//! A player that plays Chapter 1 by itself (PF_DEMO=1, and the headless
//! `chapter_run` check). It also tries what a real player would: wandering off in
//! the past, jumping the brook without the stone, standing under the pine, and so
//! on. It names the moments worth a screenshot in `shot`.

use crate::chapter::{Act, Farewell, KiteState, StoneAt, CAIRN_X, LOOK_BACK_AT, PINE_X, START_STONE};
use crate::sprites::Pose;
use crate::player::{Jump, State};
use crate::render::Game;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Past,
    RestTogether,
    Wake,
    TryTheBrook,
    Splashed,
    RestByBrook,
    FetchStone,
    CarryToBrook,
    Cross,
    FollowKite,
    WaitUnderPine,
    TakeAStone,
    ToCairn,
    ToTheEdge,
    Goodbye,
    IntoTheWood,
}

pub struct Autopilot {
    step: Step,
    since: f64,
    last_t: f64,
    seen: Vec<&'static str>,
    pub shot: Option<&'static str>,
    pub log: Vec<String>,
}

impl Default for Autopilot {
    fn default() -> Self {
        Self::new()
    }
}

impl Autopilot {
    pub fn new() -> Self {
        Autopilot { step: Step::Past, since: 0.0, last_t: 0.0, seen: Vec::new(), shot: None, log: Vec::new() }
    }

    fn go(&mut self, s: Step, t: f64) {
        self.log.push(format!("{t:7.2}s  {:?} -> {:?}", self.step, s));
        self.step = s;
        self.since = 0.0;
    }

    fn snap(&mut self, name: &'static str) {
        if !self.seen.contains(&name) && self.shot.is_none() {
            self.seen.push(name);
            self.shot = Some(name);
        }
    }

    /// (dx, jump, act) for this frame.
    pub fn input(&mut self, g: &Game) -> (i32, bool, bool) {
        let t = g.t;
        self.since += t - self.last_t;
        self.last_t = t;
        let p = &g.player;
        let ch = &g.chapter;
        let k = &ch.kite;
        let grounded = p.jump.is_none() && p.kneel == 0.0;
        let toward = |x: f64| if (x - p.x).abs() < 1.5 { 0 } else if x > p.x { 1 } else { -1 };
        let edge = grounded && ch.dry(&g.world, p.x) && !ch.dry(&g.world, p.x + 4.0);
        if p.wade > 0.0 {
            self.snap("06_fell_in_the_brook");
        }
        if k.state == KiteState::Caught && ch.gust > 0.6 {
            self.snap("11_the_wind_comes");
        }
        match self.step {
            Step::Past => {
                // walk up the hill behind the other one, until the kite goes up
                if self.since > 4.5 {
                    self.snap("00_the_past");
                }
                if self.since > 8.0 && self.since < 9.0 {
                    self.snap("00a_carrying_the_kite");
                }
                if g.chapter.hint(&g.world, p).is_some() && self.since > 3.0 {
                    self.snap("00b_walk_hint");
                }
                if self.since < 6.0 {
                    return (0, false, false); // a real player looks first
                }
                if ch.waiting {
                    self.snap("00c_they_wait_for_him");
                }
                if ch.launch.is_some_and(|lt| lt > 2.8) {
                    self.snap("00d_handing_him_the_string");
                }
                if ch.kite_up {
                    self.snap("01_the_kite_goes_up");
                    self.go(Step::RestTogether, t);
                }
                // dawdle a moment halfway, so they wait
                let dawdle = p.x < 130.0 && p.x > 100.0 && self.since < 14.0;
                (if dawdle { 0 } else { -1 }, false, false)
            }
            Step::RestTogether => {
                if ch.companion.lying_down() && p.lying_down() {
                    self.snap("02_lying_together");
                }
                if ch.act == Act::Present {
                    self.go(Step::Wake, t);
                }
                // play about with the kite until the other one sits down, then go and lie by them
                if ch.resting && ch.companion.state != State::Walking {
                    self.snap("01b_they_sit_down");
                    let dx = toward(ch.companion.x + 6.0);
                    return (if self.since > 2.5 { dx } else { 0 }, false, false);
                }
                self.since = 0.0;
                // walk a little, stop a little, the way someone plays with a kite
                let ph = (t * 0.2).fract();
                let dx = if ph < 0.3 { -1 } else if ph < 0.6 { 1 } else { 0 };
                (dx, false, false)
            }
            Step::Wake => {
                if self.since > 3.4 {
                    self.snap("03_alone");
                }
                if ch.memory > 0.7 {
                    self.snap("04_remembering");
                    self.go(Step::TryTheBrook, t);
                }
                (0, false, false)
            }
            Step::TryTheBrook => {
                if self.since > 1.0 && ch.memory < 0.05 && p.state == State::Walking {
                    self.snap("05_the_kite_far_off");
                }
                if edge && p.state == State::Walking {
                    // first a running jump without the stone: it is too far
                    return (1, true, false);
                }
                if p.wade > 0.0 {
                    self.go(Step::Splashed, t);
                }
                (1, false, false)
            }
            Step::Splashed => {
                if p.wade == 0.0 && self.since > 1.0 {
                    self.go(Step::RestByBrook, t);
                }
                (0, false, false)
            }
            Step::RestByBrook => {
                // lying by the water, he remembers who stood in the gap
                if ch.ghost_level() >= 2 {
                    self.snap("06b_someone_stood_here");
                    if self.since > 9.0 {
                        self.go(Step::FetchStone, t);
                    }
                }
                if self.since > 20.0 {
                    self.go(Step::FetchStone, t);
                }
                (0, false, false)
            }
            Step::FetchStone => {
                if p.carrying {
                    self.go(Step::CarryToBrook, t);
                    return (0, false, false);
                }
                let dx = toward(START_STONE - 3.0);
                (dx, false, dx == 0 && grounded && self.since > 0.5)
            }
            Step::CarryToBrook => {
                if self.since > 1.5 {
                    self.snap("07_carrying_the_stone");
                }
                if ch.slots[0].filled {
                    self.snap("08_the_missing_stone");
                    self.go(Step::Cross, t);
                    return (0, false, false);
                }
                if edge && p.carrying {
                    return (0, false, true);
                }
                (if p.carrying { 1 } else { 0 }, false, false)
            }
            Step::Cross => {
                if p.jump == Some(Jump::Air) && self.since > 1.0 {
                    self.snap("09_stepping_stones");
                }
                if p.x > ch.slots[2].x + 12.0 {
                    self.go(Step::FollowKite, t);
                }
                (1, edge && self.since > 0.6, false)
            }
            Step::FollowKite => {
                if k.state == KiteState::Caught {
                    self.snap("10_caught_in_the_pine");
                }
                if k.state == KiteState::Caught && p.x > PINE_X - 20.0 {
                    self.go(Step::WaitUnderPine, t);
                    // a real player jumps for it first
                    return (0, true, false);
                }
                (1, false, false)
            }
            Step::WaitUnderPine => {
                if self.since < 1.0 && grounded {
                    return (0, true, false);
                }
                if ch.ghost_level() >= 2 {
                    self.snap("12_beside_him_again");
                }
                if k.state == KiteState::Flying {
                    self.snap("13_freed");
                }
                if k.state == KiteState::Flying && self.since > 2.0 && ch.gust > 0.2 {
                    self.go(Step::TakeAStone, t);
                }
                (0, false, false)
            }
            Step::TakeAStone => {
                if ch.leaving > 1.2 && ch.ghost_view(p).is_some() {
                    self.snap("13b_watching_him_go");
                }
                if p.carrying {
                    self.go(Step::ToCairn, t);
                    return (0, false, false);
                }
                let s = ch.stones.iter().find(|s| s.at == StoneAt::Ground && s.x > PINE_X).map(|s| s.x).unwrap_or(p.x);
                let dx = toward(s - 3.0);
                (dx, false, dx == 0 && grounded && self.since > 0.3)
            }
            Step::ToCairn => {
                if !p.carrying && p.kneel == 0.0 {
                    if self.since > 0.8 {
                        self.snap("14_the_cairn");
                    }
                    if self.since > 1.6 {
                        self.go(Step::ToTheEdge, t);
                    }
                    return (0, false, false);
                }
                let dx = toward(CAIRN_X - 8.0);
                (dx, false, dx == 0 && grounded)
            }
            Step::ToTheEdge => {
                if p.x > LOOK_BACK_AT && !p.facing_right {
                    self.snap("15_looking_back");
                    self.go(Step::Goodbye, t);
                }
                (1, false, false)
            }
            Step::Goodbye => {
                // lie down one last time, and stay until they have gone
                if ch.ghost_view(p).is_some_and(|g| g.pose == Pose::Sit) {
                    self.snap("16_they_sit_up");
                }
                if ch.farewell == Farewell::Done {
                    self.snap("17_gone");
                    if self.since > 1.0 {
                        self.go(Step::IntoTheWood, t);
                    }
                } else {
                    self.since = 0.0;
                }
                (0, false, false)
            }
            Step::IntoTheWood => {
                if ch.veil > 0.3 {
                    self.snap("18_into_the_wood");
                }
                (1, false, false)
            }
        }
    }
}
