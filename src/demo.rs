//! A player that plays Chapter 1 by itself (PF_DEMO=1, and the headless
//! `chapter_run` check). It also tries what a real player would: wandering off in
//! the past, jumping the brook without the stone, standing under the pine, and so
//! on. It names the moments worth a screenshot in `shot`.

use crate::chapter::{Act, KiteState, StoneAt, BRIDGE_STONE, GAPS, PINE_X, START_STONE};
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
    ToTheStream,
    TryTheStream,
    RestByTheStream,
    OverTheBridge,
    ToTheLastBrook,
    BackOver,
    FetchTheStone,
    RestWithIt,
    CarryItOver,
    FillTheGap,
    CrossTheLast,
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

    /// (dx, jump, act, lie) for this frame. Where the autopilot means to rest, it stands
    /// a moment and then presses the rest key, the way a player would.
    pub fn input(&mut self, g: &Game) -> (i32, bool, bool, bool) {
        let (dx, jump, act) = self.steer(g);
        let p = &g.player;
        let rests = matches!(
            self.step,
            Step::RestTogether | Step::RestByBrook | Step::WaitUnderPine | Step::RestByTheStream | Step::BackOver | Step::RestWithIt
        );
        let lie = rests && dx == 0 && !jump && !act && p.state == State::Standing && p.idle > 0.8;
        (dx, jump, act, lie)
    }

    fn steer(&mut self, g: &Game) -> (i32, bool, bool) {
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
                if self.since > 3.0 {
                    self.snap("00_the_past");
                }
                if self.since > 5.0 && self.since < 6.0 {
                    self.snap("00a_carrying_the_kite");
                }
                if g.chapter.hint(&g.world, p).is_some() && self.since > 3.0 {
                    self.snap("00b_walk_hint");
                }
                if self.since < 2.5 {
                    return (0, false, false); // a real player looks first
                }
                if ch.waiting {
                    self.snap("00c_they_wait_for_him");
                }
                if ch.launch.is_some_and(|lt| lt > 1.8) {
                    self.snap("00d_handing_him_the_string");
                }
                if ch.kite_up {
                    self.snap("01_the_kite_goes_up");
                    self.go(Step::RestTogether, t);
                }
                // dawdle a moment halfway, so they wait
                let dawdle = p.x < 90.0 && p.x > 70.0 && self.since < 8.0;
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
                    return (if self.since > 1.0 { dx } else { 0 }, false, false);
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
                    if self.since > 4.0 {
                        self.go(Step::FetchStone, t);
                    }
                }
                if self.since > 12.0 {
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
                    self.go(Step::ToTheStream, t);
                }
                (0, false, false)
            }
            Step::ToTheStream => {
                if ch.leaving > 1.2 && ch.ghost_view(p).is_some() {
                    self.snap("13b_watching_him_go");
                }
                if p.x > ch.bridge.0 - 14.0 {
                    self.snap("14_the_posts");
                    self.go(Step::TryTheStream, t);
                }
                (1, false, false)
            }
            Step::TryTheStream => {
                // a real player tries to jump it first
                if p.wade > 0.0 {
                    self.snap("15_too_wide");
                }
                if p.wade == 0.0 && self.since > 2.0 && ch.dry(&g.world, p.x) {
                    self.go(Step::RestByTheStream, t);
                }
                (if self.since < 1.0 { 1 } else { 0 }, edge && self.since < 1.0, false)
            }
            Step::RestByTheStream => {
                if ch.bridge_up() && ch.ghost_level() >= 2 {
                    self.snap("16_the_bridge_remembered");
                }
                if ch.bridge_up() && ch.memory > 0.6 {
                    self.go(Step::OverTheBridge, t);
                }
                (0, false, false)
            }
            Step::OverTheBridge => {
                if p.x > ch.bridge.0 + 10.0 && p.x < ch.bridge.1 {
                    self.snap("17_on_the_bridge");
                }
                if p.x > ch.bridge.1 + 6.0 {
                    self.go(Step::ToTheLastBrook, t);
                }
                (1, false, false)
            }
            Step::ToTheLastBrook => {
                if !ch.bridge_up() && self.since > 1.0 {
                    self.snap("18_gone_behind_him");
                }
                if edge && p.x > ch.slots[GAPS[1]].x - 40.0 {
                    if self.since > 2.0 {
                        self.snap("19_nothing_to_fill_it");
                    }
                    if self.since > 3.5 {
                        self.go(Step::BackOver, t);
                    }
                    return (0, false, false);
                }
                (1, false, false)
            }
            Step::BackOver => {
                // back to the far bank, lie down and remember it, and cross back
                if p.x < ch.bridge.0 - 2.0 && p.wade == 0.0 {
                    self.go(Step::FetchTheStone, t);
                    return (0, false, false);
                }
                if ch.bridge_up() && ch.memory > 0.6 || ch.bridge_up() && ch.leaving > 0.0 {
                    return (-1, false, false);
                }
                if p.x > ch.bridge.1 + 4.0 && !p.lying_down() && ch.memory == 0.0 {
                    return (-1, false, false);
                }
                (0, false, false)
            }
            Step::FetchTheStone => {
                if p.carrying {
                    self.snap("20_the_stone_by_the_posts");
                    self.go(Step::RestWithIt, t);
                    return (0, false, false);
                }
                let s = ch.stones.iter().find(|s| s.at == StoneAt::Ground && s.x > PINE_X).map(|s| s.x).unwrap_or(BRIDGE_STONE);
                let dx = toward(s - 3.0);
                (dx, false, dx == 0 && grounded && self.since > 0.3)
            }
            Step::RestWithIt => {
                // to the water's edge, then stand: he sets it down and lies beside it
                if ch.bridge_up() && ch.memory > 0.65 {
                    self.snap("21_setting_it_down_to_remember");
                    self.go(Step::CarryItOver, t);
                    return (0, false, false);
                }
                if p.carrying && !edge && p.kneel == 0.0 && p.jump.is_none() {
                    return (1, false, false);
                }
                (0, false, false)
            }
            Step::CarryItOver => {
                if p.carrying && p.x > ch.bridge.0 + 6.0 {
                    self.snap("22_carrying_it_over");
                }
                if p.carrying && p.x > ch.bridge.1 + 6.0 {
                    self.log.push(format!("{t:7.2}s  over with the stone: {:.2}s watched, memory {:.2}", ch.leaving, ch.memory));
                    self.go(Step::FillTheGap, t);
                    return (1, false, false);
                }
                if !p.carrying {
                    // pick it up again, then go
                    let near = ch.stones.iter().find(|s| s.at == StoneAt::Ground && (s.x - p.x).abs() < 9.0);
                    if let Some(s) = near {
                        let dir = if s.x > p.x { 1 } else { -1 };
                        if !matches!(p.state, State::Standing | State::Walking) {
                            return (dir, false, false); // up first
                        }
                        return (0, false, grounded);
                    }
                    if p.wade > 0.0 || self.since > 30.0 {
                        self.log.push(format!("{t:7.2}s  lost the stone"));
                    }
                    return (-1, false, false);
                }
                (1, false, false)
            }
            Step::FillTheGap => {
                if ch.slots[GAPS[1]].filled {
                    self.snap("23_the_last_stone");
                    self.go(Step::CrossTheLast, t);
                    return (0, false, false);
                }
                if edge && p.carrying {
                    return (0, false, true);
                }
                (if p.carrying { 1 } else { 0 }, false, false)
            }
            Step::CrossTheLast => {
                if p.x > ch.slots[GAPS[1] + 2].x + 12.0 {
                    self.go(Step::IntoTheWood, t);
                }
                (1, edge && self.since > 0.6, false)
            }
            Step::IntoTheWood => {
                if ch.veil > 0.3 {
                    self.snap("24_into_the_wood");
                }
                (1, false, false)
            }
        }
    }
}
