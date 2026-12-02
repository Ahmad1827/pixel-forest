//! A player that plays Chapter 1 by itself (PF_DEMO=1, and the headless
//! `chapter_run` check). It also tries what a real player would: jumping the brook
//! without the stone, standing under the pine, and so on. It names the moments
//! worth a screenshot in `shot`.

use crate::chapter::{KiteState, StoneAt, CAIRN_X, PINE_X, START_STONE};
use crate::player::{Jump, State};
use crate::render::Game;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Wake,
    TryTheBrook,
    Splashed,
    FetchStone,
    CarryToBrook,
    Cross,
    FollowKite,
    WaitUnderPine,
    TakeAStone,
    ToCairn,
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
        Autopilot { step: Step::Wake, since: 0.0, last_t: 0.0, seen: Vec::new(), shot: None, log: Vec::new() }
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
        if p.reach > 0.0 {
            self.snap("02_the_kite_slips_away");
        }
        if p.wade > 0.0 {
            self.snap("04_fell_in_the_brook");
        }
        if k.state == KiteState::Caught && ch.gust > 0.6 {
            self.snap("09_the_wind_comes");
        }
        match self.step {
            Step::Wake => {
                if t > 1.0 {
                    self.snap("00_waking_with_the_kite");
                }
                if t > 3.0 {
                    self.go(Step::TryTheBrook, t);
                }
                (0, false, false)
            }
            Step::TryTheBrook => {
                if t > 4.6 {
                    self.snap("01_walking_with_the_kite");
                }
                if edge && p.state == State::Walking {
                    self.snap("03_the_brook");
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
                    self.snap("05_carrying_the_stone");
                }
                if ch.slots[0].filled {
                    self.snap("06_the_missing_stone");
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
                    self.snap("07_stepping_stones");
                }
                if p.x > ch.slots[2].x + 12.0 {
                    self.go(Step::FollowKite, t);
                }
                (1, edge && self.since > 0.6, false)
            }
            Step::FollowKite => {
                if k.state == KiteState::Caught {
                    self.snap("08_caught_in_the_pine");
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
                if k.state == KiteState::Flying {
                    self.snap("10_freed");
                }
                if k.state == KiteState::Flying && self.since > 2.0 && ch.gust > 0.2 {
                    self.go(Step::TakeAStone, t);
                }
                (0, false, false)
            }
            Step::TakeAStone => {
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
                        self.snap("11_the_cairn");
                    }
                    if self.since > 1.6 {
                        self.go(Step::IntoTheWood, t);
                    }
                    return (0, false, false);
                }
                let dx = toward(CAIRN_X - 8.0);
                (dx, false, dx == 0 && grounded)
            }
            Step::IntoTheWood => {
                if ch.veil > 0.3 {
                    self.snap("12_into_the_wood");
                }
                (1, false, false)
            }
        }
    }
}
