//! A player that plays Chapter 1 by itself (PF_DEMO=1, and the headless
//! `chapter_run` check). It also tries what a real player would: wandering off in
//! the past, jumping the brook without the stone, standing under the pine, and so
//! on. It names the moments worth a screenshot in `shot`.

use crate::chapter::{self, Act, KiteState, StoneAt, BRIDGE_STONE, GAPS, PINE_X, START_STONE};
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

/// The wood's moments, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wood {
    Arrive,
    ToTheCreek,
    PushItIn,
    FetchStone,
    CarryOut,
    CrossCreek,
    ToTrunk,
    BackForAStone,
    CarryToBoulder,
    Climb,
    ToTheString,
    OffTheTrunk,
    IntoTheDark,
    SetTheLightDown,
    PushInTheLight,
    FetchTheLight,
    ToTheStream,
    TryTheStream,
    CallTheWind,
    FlyIt,
    OnThroughTheDark,
    ToTheRavine,
    LetItGo,
    Hesitate,
    Across,
    WatchThemGo,
    OnOut,
}

pub struct Autopilot {
    step: Step,
    wood: Wood,
    /// under the kite in the pine, he has tried a jump from the ground
    tried: bool,
    /// pushing in the dark: where the boulder was, and how long it has not moved
    bx: f64,
    still: f64,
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
        Autopilot { step: Step::Past, wood: Wood::Arrive, tried: false, bx: 0.0, still: 0.0, since: 0.0, last_t: 0.0, seen: Vec::new(), shot: None, log: Vec::new() }
    }

    fn to(&mut self, s: Wood, t: f64) {
        self.log.push(format!("{t:7.2}s  {:?} -> {:?}", self.wood, s));
        self.wood = s;
        self.since = 0.0;
    }

    /// The wood, played through.
    fn steer_wood(&mut self, g: &Game) -> (i32, bool, bool) {
        use crate::chapter::StoneAt;
        use crate::wood::{CREEK_GAPS, HANG_X};
        let t = g.t;
        self.since += t - self.last_t;
        self.last_t = t;
        let p = &g.player;
        let ch = &g.chapter;
        let w = ch.wood.as_ref().unwrap();
        let grounded = p.jump.is_none() && p.kneel == 0.0;
        let toward = |x: f64| if (x - p.x).abs() < 1.5 { 0 } else if x > p.x { 1 } else { -1 };
        let edge = grounded && ch.dry(&g.world, p.x) && !ch.dry(&g.world, p.x + 4.0);
        let trunk = w.trunk;
        if p.wade > 0.0 {
            self.snap("w04_the_second_gap");
        }
        match self.wood {
            Wood::Arrive => {
                if self.since > 3.0 {
                    self.snap("w00_the_wood");
                }
                if self.since > 4.0 {
                    self.to(Wood::ToTheCreek, t);
                }
                (0, false, false)
            }
            Wood::ToTheCreek => {
                // past the boulder (a hop over it), to the water: too far to the stones
                if edge && p.x > w.creek.0 - 8.0 {
                    self.snap("w01_the_creek");
                    self.to(Wood::PushItIn, t);
                    return (0, false, false);
                }
                let b = w.boulders[0];
                let at_it = p.x > b.x - b.half - 6.0 && p.x < b.x && grounded;
                (1, at_it && self.since > 0.3, false)
            }
            Wood::PushItIn => {
                // back round behind the boulder, and push it over the edge
                let b = w.boulders[0];
                if b.sunk {
                    self.snap("w02_the_boulder_goes_in");
                    self.to(Wood::FetchStone, t);
                    return (0, false, false);
                }
                if p.x > b.x {
                    let at_it = p.x < b.x + b.half + 6.0 && grounded;
                    return (-1, at_it, false); // back over it
                }
                if p.pushing {
                    self.snap("w03_pushing");
                }
                (1, false, false)
            }
            Wood::FetchStone => {
                if p.carrying {
                    self.to(Wood::CarryOut, t);
                    return (0, false, false);
                }
                let sx = ch.stones.iter().find(|s| s.at == StoneAt::Ground).map_or(p.x, |s| s.x);
                let dx = toward(sx - 3.0);
                (dx, false, dx == 0 && grounded && self.since > 0.5)
            }
            Wood::CarryOut => {
                // out along the sunk boulder, and the stone into the next gap
                if ch.slots[CREEK_GAPS[0]].filled {
                    self.snap("w05_the_gap_filled");
                    self.to(Wood::CrossCreek, t);
                    return (0, false, false);
                }
                if edge && p.carrying && p.x > w.creek.0 && p.vx.abs() < 1.0 {
                    self.snap("w04_out_on_the_boulder");
                    return (0, false, true);
                }
                (1, false, false)
            }
            Wood::CrossCreek => {
                if p.x > w.creek.1 + 8.0 {
                    self.to(Wood::ToTrunk, t);
                }
                if p.wade > 0.0 {
                    self.log.push(format!("{t:7.2}s  fell in crossing"));
                }
                (1, edge, false)
            }
            Wood::ToTrunk => {
                // the second boulder is on the way: he pushes it along, up to the trunk
                let b = w.boulders[1];
                if p.pushing {
                    self.snap("w06_pushing_it_to_the_trunk");
                }
                if b.x + b.half > trunk.x0 - 0.5 && p.x < b.x {
                    if self.since > 1.0 {
                        self.snap("w07_too_high");
                        self.to(Wood::BackForAStone, t);
                    }
                    return (0, false, false);
                }
                self.since = 0.0;
                (1, false, false)
            }
            Wood::BackForAStone => {
                if p.carrying {
                    self.snap("w08_a_stone_out_of_the_creek");
                    self.to(Wood::CarryToBoulder, t);
                    return (0, false, false);
                }
                // to the bank, facing the water, and lift the last stepping stone out
                if p.x > w.creek.1 + 4.0 {
                    return (-1, false, false);
                }
                (0, false, grounded && self.since > 0.5)
            }
            Wood::CarryToBoulder => {
                let b = w.boulders[1];
                if !p.carrying && p.kneel == 0.0 {
                    self.snap("w09_a_stone_on_the_boulder");
                    self.to(Wood::Climb, t);
                    return (0, false, false);
                }
                if p.x > b.x - b.half - 8.0 && p.vx.abs() < 1.0 {
                    return (0, false, grounded);
                }
                (1, false, false)
            }
            Wood::Climb => {
                if p.z > trunk.h - 0.5 && p.jump.is_none() {
                    self.snap("w10_on_the_trunk");
                    self.to(Wood::ToTheString, t);
                    return (0, false, false);
                }
                // up onto the boulder, onto the stone on it, and up onto the trunk
                let b = w.boulders[1];
                let ready = grounded && p.clamber == 0.0 && self.since > 0.6;
                if p.z < 1.0 {
                    let at_it = p.x > b.x - b.half - 8.0;
                    return (1, at_it && ready, false);
                }
                let on_stone = p.z > b.h + 2.0;
                (1, on_stone && ready, false)
            }
            Wood::ToTheString => {
                if ch.held_kite {
                    self.to(Wood::OffTheTrunk, t);
                    return (0, false, false);
                }
                let dx = toward(HANG_X);
                (dx, dx == 0 && grounded && self.since > 1.0, false)
            }
            Wood::OffTheTrunk => {
                if self.since > 2.5 {
                    self.snap("w11_holding_it_again");
                }
                if p.z < 0.5 && p.x > trunk.x1 && p.jump.is_none() {
                    self.to(Wood::IntoTheDark, t);
                }
                (if self.since > 3.0 { 1 } else { 0 }, false, false)
            }
            Wood::IntoTheDark => {
                // on into the dark with the kite, to the boulder across the path
                let b = w.boulders[2];
                if p.x > w.dark.0 + 30.0 {
                    self.snap("w12_the_kite_is_the_light");
                }
                if b.sunk {
                    self.to(Wood::ToTheStream, t);
                    return (0, false, false);
                }
                if ch.held_kite && p.x > b.x - b.half - 2.0 && p.vx.abs() < 1.0 {
                    self.snap("w13_a_boulder_in_the_dark");
                    self.to(Wood::SetTheLightDown, t);
                    return (0, false, false);
                }
                (1, false, false)
            }
            Wood::SetTheLightDown => {
                if !ch.held_kite && p.kneel == 0.0 {
                    self.to(Wood::PushInTheLight, t);
                    return (0, false, false);
                }
                (0, false, grounded && self.since > 0.4)
            }
            Wood::PushInTheLight => {
                // as far as the kite's light reaches
                let b = w.boulders[2];
                if p.pushing && self.since > 0.5 {
                    self.snap("w14_pushing_in_the_light");
                }
                // (the boulder has not moved for a while: as far as the light goes)
                self.still = if (b.x - self.bx).abs() < 1e-6 { self.still + 1.0 / 60.0 } else { 0.0 };
                self.bx = b.x;
                if b.sunk || self.since > 1.0 && self.still > 0.6 {
                    self.to(Wood::FetchTheLight, t);
                    return (0, false, false);
                }
                (1, false, false)
            }
            Wood::FetchTheLight => {
                if ch.held_kite {
                    self.to(Wood::IntoTheDark, t);
                    return (0, false, false);
                }
                let dx = toward(ch.kite.x);
                (dx, false, dx == 0 && grounded && p.kneel == 0.0 && self.since > 0.3)
            }
            Wood::ToTheStream => {
                if !ch.held_kite {
                    let dx = toward(ch.kite.x);
                    return (dx, false, dx == 0 && grounded && p.kneel == 0.0);
                }
                if edge && p.x > w.stream.0 - 8.0 {
                    self.snap("w15_the_boulder_in_the_stream");
                    self.to(Wood::TryTheStream, t);
                    return (0, true, false); // a jump: not with his arms full
                }
                (1, false, false)
            }
            Wood::TryTheStream => {
                if self.since > 2.0 {
                    self.snap("w13_cannot_jump_holding_it");
                    self.to(Wood::CallTheWind, t);
                }
                (0, false, false)
            }
            Wood::CallTheWind => {
                if g.chapter.gust > 0.5 {
                    self.snap("w14_the_wind_comes");
                }
                if ch.kite.state == crate::chapter::KiteState::Held {
                    self.to(Wood::FlyIt, t);
                }
                (0, false, false)
            }
            Wood::FlyIt => {
                if self.since > 2.5 {
                    self.snap("w15_flying_it_again");
                }
                if p.x > w.stream.1 + 4.0 && p.jump.is_none() {
                    self.to(Wood::OnThroughTheDark, t);
                }
                (if self.since > 3.0 { 1 } else { 0 }, edge && self.since > 3.0, false)
            }
            Wood::OnThroughTheDark => {
                if ch.held_kite && self.since > 1.0 {
                    self.snap("w16_it_comes_down_again");
                }
                if p.x > w.dark.1 + 10.0 {
                    self.to(Wood::ToTheRavine, t);
                }
                (1, false, false)
            }
            Wood::ToTheRavine => {
                if edge && p.x > w.ravine.0 - 8.0 {
                    if self.since > 2.0 {
                        self.snap("w17_not_with_full_arms");
                        self.to(Wood::LetItGo, t);
                    }
                    return (0, false, false);
                }
                self.since = 0.0;
                (1, false, false)
            }
            Wood::LetItGo => {
                if !ch.held_kite && p.kneel == 0.0 {
                    self.to(Wood::Hesitate, t);
                    return (0, false, false);
                }
                (0, false, grounded && self.since > 0.5)
            }
            Wood::Hesitate => {
                // they kneel by it; he picks it up once more, and sets it down again
                if self.since > 2.5 {
                    self.snap("w18_they_stay_with_it");
                }
                if self.since > 3.0 && self.since < 3.1 && !ch.held_kite {
                    return (0, false, true);
                }
                if self.since > 5.0 && ch.held_kite && p.kneel == 0.0 {
                    return (0, false, true);
                }
                if self.since > 7.0 && !ch.held_kite && p.kneel == 0.0 {
                    self.to(Wood::Across, t);
                }
                (0, false, false)
            }
            Wood::Across => {
                if w.release.is_some() {
                    self.to(Wood::WatchThemGo, t);
                }
                (1, edge, false)
            }
            Wood::WatchThemGo => {
                if self.since > 3.0 {
                    self.snap("w19_they_take_it");
                }
                if self.since > 10.5 {
                    self.snap("w20_alone");
                }
                if self.since > 11.0 {
                    self.to(Wood::OnOut, t);
                }
                (0, false, false)
            }
            Wood::OnOut => {
                if ch.veil > 0.3 {
                    self.snap("w21_out_of_the_wood");
                }
                (1, false, false)
            }
        }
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
        let wood = g.chapter.num == 2;
        let (dx, jump, act) = if wood { self.steer_wood(g) } else { self.steer(g) };
        let p = &g.player;
        let rests = if wood {
            matches!(self.wood, Wood::CallTheWind)
        } else {
            matches!(
                self.step,
                Step::RestTogether | Step::RestByBrook | Step::WaitUnderPine | Step::RestByTheStream | Step::BackOver | Step::RestWithIt
            )
        };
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
                // the kite in the pine: once they are down on their hands and knees under it,
                // a jump from the ground first (too high), then up onto their back, and up
                let snagged = k.state == KiteState::Snagged || k.state == KiteState::Flying && k.leg == 4;
                if snagged {
                    self.snap("01a_caught_in_the_pine");
                    if !ch.boost {
                        // under it first, and a jump from the ground: too high
                        if !self.tried && k.state == KiteState::Snagged {
                            let dx = toward(chapter::HILL_KITE_X);
                            if dx == 0 && grounded {
                                self.tried = true;
                                return (0, true, false);
                            }
                            return (dx, false, false);
                        }
                        return (if p.jump.is_some() { 0 } else { toward(chapter::BOOST_X - 14.0) }, false, false);
                    }
                    self.snap("01c_they_give_him_a_boost");
                    let c = ch.companion.x;
                    if p.z > 5.0 {
                        self.snap("01d_on_their_back");
                        return (0, grounded && p.clamber == 0.0, false);
                    }
                    // beside them (either side), a jump up onto their back
                    if (p.x - c).abs() < 12.0 {
                        let dx = if c > p.x { 1 } else { -1 };
                        return (dx, grounded, false);
                    }
                    return (toward(c - 9.0), false, false);
                }
                if k.state == KiteState::Carried {
                    self.snap("01e_got_it_down");
                }
                // play about with the kite until the other one sits down, then go and lie by them
                if ch.resting && ch.companion.state != State::Walking {
                    self.snap("01b_they_sit_down");
                    let cx = ch.companion.x;
                    let dx = toward(if cx + 6.0 < chapter::PAST_RIGHT - 1.0 { cx + 6.0 } else { cx - 6.0 });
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
                if g.player.x > crate::chapter::END_X + 300.0 {
                    self.snap("24_into_the_wood");
                }
                (1, false, false)
            }
        }
    }
}
