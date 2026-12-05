//! Chapter 1, the Meadow: what is behind him.
//!
//! It opens in the past, late and golden, with someone taller beside him. Who they are
//! is never said. They walk up the hill together, and on top they put the red kite up
//! and hand him the string. They fly it a while, until a gust tears it out of his hand
//! and into the pine at the edge of the hilltop, high up. No jump reaches it. The other
//! one gets down on their hands and knees under it; from their back he can jump for the
//! end of its string and pull it down (it tears on the branches). He sits down in the
//! grass with it and cries, and the other one kneels beside him with an arm round him
//! until he gets up again. Then they lie back in the grass, he lies down beside them,
//! and the picture goes dark. All of it at a stroll: the past goes slowly.
//!
//! (In the wood the kite snags in a tree just as high, and there is no one to get down
//! for him: he has to find something to climb on himself.)
//!
//! It comes back cooler. He lies on the same hilltop alone, holding a short end of
//! broken string; the kite, faded and torn, is far off downhill on the wind.
//! Following it he meets:
//!
//! * a brook with one stepping stone missing: carry a stone to it and let it go;
//! * the lone pine the kite is caught in: no jump reaches it. Lying still brings the
//!   wind that frees it, and the wind takes it on downhill. It is not his to keep;
//! * a deep stream, too wide to jump, and an old rope swing hanging from a tree on the
//!   bank out over the water. Someone used to push him on swings; now he has to do it
//!   himself: jump for the rope, swing himself higher by leaning with it, and let go
//!   at the right moment to fly over to the far bank (too soon, and he drops into the
//!   water and wades back).
//!
//! Wherever he lies still for a while, he remembers: the light warms and the other
//! one is there again, until he gets up. Where they are depends on where he lies:
//! beside him in the grass, or standing in a brook where a stone is missing, under
//! the pine looking up. The places remember what was done there.
//! The further downhill he goes, the fainter it is.
//!
//! Then the meadow closes into the dark wood and the picture fades.
//! No text anywhere; everything is told by the world.

use crate::fx::Flecks;
pub use crate::hints::Cue;
use crate::palette::{self as P, Rgb};
use crate::player::{EventKind, Jump, Player, State, AIR_TIME, FOOT_Y, KNEEL_TIME};
use crate::world::{smoothstep, Shape, Stream, Tree, World};

pub const SEED: i64 = 7;
pub const LEFT_WALL: f64 = -90.0;
/// The first brook, where the path crosses it.
pub const STREAM_X: f64 = 305.0;
const STREAM_HALF: f64 = 27.0;
/// The deep stream with the rope swing over it: too wide to jump.
pub const DEEP_X: f64 = 715.0;
const DEEP_HALF: f64 = 30.0;
/// stepping stones, as fractions of the way across; the first is missing
const SLOT_AT: [f64; 3] = [0.2, 0.66, 0.86];
/// the slot with no stone in it at first: the first
pub const GAPS: [usize; 1] = [0];
/// the longest hop that will carry him onto a stone (the missing one makes the gap longer)
const HOP_REACH: f64 = 32.0;
const STREAM_LEAN: f64 = 0.3;
/// The stone for the first brook, a little way up from it.
pub const START_STONE: f64 = 252.0;
pub const KITE_REST: f64 = 405.0; // it comes down in the grass across the brook
pub const PINE_X: f64 = 560.0;
pub const END_X: f64 = 1000.0;
/// Past the deep stream he walks on (about fifteen seconds) while the meadow closes
/// into the wood around him. It is all one world: the wood (Chapter 2) simply goes on
/// from there.
pub const WALK_ON: f64 = 480.0;
/// The meadow narrows over this stretch, ending here, where the wood has begun.
const CLOSE_OVER: f64 = 500.0;
const CLOSE_AT: f64 = END_X + WALK_ON + 60.0;
/// the kite flies on ahead of him, into the wood
const KITE_AWAY: f64 = crate::wood::AT + 60.0;

const PINE_UP: f64 = 14.0; // the pine stands this far above the path line
const PINE_KITE_Z: f64 = 74.0; // and holds the kite this high
const STILL_WIND: f64 = 0.8; // seconds lying still before the wind starts to rise
const STILL_FREE: f64 = 3.6; // ... and before it frees the kite

/// In the past he stays on the hilltop.
pub const PAST_RIGHT: f64 = 70.0;
const PAST_LEFT: f64 = -60.0;
/// Seconds of the opening before he can move, while the picture comes up.
pub const INTRO: f64 = 2.0;
/// The other one sets off up the hill after this long.
const SET_OFF: f64 = 2.4;
/// On the way up they both stroll.
const STROLL: f64 = 0.6;
/// Flying the kite on the hilltop, unhurried.
const PLAY_PACE: f64 = 0.75;
/// The kite down from the pine and torn, he sits in the grass and cries; the other one
/// comes over, kneels by him and holds him, and after this long he gets up again.
pub const CRY: f64 = 10.0;
/// (they come over a moment after he sits down, and kneel by him from this long in)
const COMFORT_AT: f64 = 2.6;
/// On the hilltop: the other one lifts the kite over their head, hands him the
/// string, and when the wind comes lets it go (seconds into that).
const RAISE: f64 = 1.0;
pub const HANDED: f64 = 1.5;
const RELEASE: f64 = 2.6;
/// The pine at the edge of the hilltop: after they have flown the kite a while, a gust
/// takes it out of his hand and into it, high up on this side, its string hanging down.
pub const HILL_PINE_X: f64 = 60.0;
pub const HILL_KITE_X: f64 = 52.0;
const SNAG_Z: f64 = 51.5;
/// How far below the kite the end of its string hangs.
const STRING_DROP: f64 = 21.0;
/// No jump from the ground reaches it. The other one gets down on their hands and knees
/// under it, and from their back (this high) a jump does.
pub const BOOST_X: f64 = HILL_KITE_X + 4.0; // their back under the string, their head clear of him
pub const BACK_H: f64 = 12.0;
/// How far above his feet his hands reach.
const BOY_REACH: f64 = 15.0;
/// With the kite down, they stand up, and after this long sit and lie back in the grass.
const SIT_AFTER: f64 = 3.0;
/// The past begins lower down the meadow: they walk up to the hilltop together, the
/// other one leading and carrying the kite.
pub const PAST_START: f64 = 120.0;
/// Where the other one stops on the hilltop and the kite goes up.
const HILLTOP: f64 = 10.0;
/// The other one waits for him if he falls this far behind.
const LEAD: f64 = 42.0;
/// After this much walking about with the kite (or this long after it went up), the
/// other one stops, sits down in the grass and lies back, and waits for him.
const PLAYED: f64 = 6.0;
const REST_BY: f64 = 12.0;
/// Walking into the edge of the hilltop with the kite up, the gust comes after this long.
const EDGE_PLAYED: f64 = 5.0;
/// How close he has to lie to them.
const NEAR: f64 = 26.0;
/// Seconds lying there together before the picture goes dark.
const TOGETHER: f64 = 3.5;
/// If he never rests, the past ends anyway.
const PAST_MAX: f64 = 90.0; // seconds after the kite went up
const CUT_DARK: f64 = 2.0; // fading out of the past
const CUT_HOLD: f64 = 1.0; // black
/// How far behind him (up the slope, into the picture) the other one walks and lies.
pub const BESIDE: f64 = 5.0;
const REMEMBER_AFTER: f64 = 1.4; // seconds lying still before the memory comes
const REMEMBER_RATE: f64 = 0.45; // how fast it comes back
/// Getting up, he is watched this long before they start to fade, and the fade is slow.
pub const WATCH: f64 = 2.6;
const WATCH_FADE: f64 = 0.3;

/// The boy at the start: lower down the meadow, turned uphill toward the top.
pub fn start_player(world: &World) -> Player {
    let mut p = Player::standing(PAST_START, world);
    p.facing_right = false;
    p.auto_rest = false; // he lies down only when you press C
    p
}

/// Where the walker's feet are at x.
pub(crate) fn feet_y(world: &World, x: f64) -> f64 {
    world.path_y(x) + FOOT_Y
}

/// The hand-made part of the world for this chapter.
pub fn shape(seed: i64) -> Shape {
    let plain = World::new(seed);
    let pine_y = plain.path_y(PINE_X) - PINE_UP;
    let hill_y = plain.path_y(HILL_PINE_X) - 10.0;
    let stream = |x: f64, half: f64| Stream { x0: x, y0: feet_y(&plain, x), half, lean: STREAM_LEAN };
    Shape {
        open_from: -40.0,
        close_at: CLOSE_AT,
        close_over: CLOSE_OVER,
        streams: vec![stream(STREAM_X, STREAM_HALF), stream(DEEP_X, DEEP_HALF)],
        extra_trees: vec![
            Tree { x: PINE_X as i32, y: pine_y as i32, v: 5, tone: 5, rim: 0 },
            Tree { x: HILL_PINE_X as i32, y: hill_y as i32, v: 3, tone: 5, rim: 0 },
        ],
        clear: vec![(PINE_X, pine_y, 20.0), (HILL_PINE_X, hill_y, 16.0)],
        ..Default::default()
    }
}

/// The whole world, the meadow and then the wood: one hillside, no seam.
pub fn whole_shape(seed: i64) -> Shape {
    let mut s = shape(seed);
    crate::wood::extend(&mut s, seed);
    s
}

/// Where the path runs into and out of the water of the stream crossing it at x0.
pub fn crossing(world: &World, x0: f64) -> (f64, f64) {
    let st = world.shape.as_ref().expect("chapter world").streams.iter().find(|s| s.x0 == x0).expect("stream");
    let wet = |x: f64| st.depth(x, feet_y(world, x)) > 0.0;
    let mut xa = x0 - 90.0;
    while !wet(xa) {
        xa += 0.25;
    }
    let mut xb = xa;
    while wet(xb) {
        xb += 0.25;
    }
    (xa, xb)
}

/// Which part of the chapter is playing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// the opening, on the hilltop with the other one
    Past,
    /// the picture going dark between the two
    Cut,
    /// alone, afterwards
    Present,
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
    /// snagged high in the dead tree in the wood, its string hanging down
    Snagged,
    /// in his arms
    Carried,
    /// set down in the leaves
    Dropped,
}

#[derive(Clone, Copy, Debug)]
pub struct Kite {
    pub x: f64,
    pub y: f64, // the ground point under it
    pub z: f64, // height above that point
    pub state: KiteState,
    pub(crate) leg: usize, // 0: to the grass past the brook, 1: into the pine, 2: away (3: the wood, 4: into the pine on the hilltop)
    pub flutter: f64,
    /// on its way into his arms or down onto the ground (only how it looks: where it is
    /// for the game has already changed)
    pub moving: Option<KiteMove>,
}

/// The kite drawn on its way from where it was (a point on the screen-facing plane,
/// height already taken off) to his arms or the ground, over `dur` seconds.
#[derive(Clone, Copy, Debug)]
pub struct KiteMove {
    pub t: f64,
    pub dur: f64,
    pub from: (f64, f64),
    /// it starts up in the air, flying (drawn as a kite on the wind at first)
    pub sky: bool,
    /// down onto the ground, rather than into his arms
    pub to_ground: bool,
}

/// 0..1 eased in and out.
pub fn smooth01(u: f64) -> f64 {
    smoothstep(0.0, 1.0, u.clamp(0.0, 1.0))
}

impl KiteMove {
    /// How far along, eased in and out (0..1).
    pub fn u(&self) -> f64 {
        smoothstep(0.0, 1.0, (self.t / self.dur).min(1.0))
    }
}

/// Where the other one is when he remembers them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Echo {
    /// lying in the grass beside him
    Beside,
    /// standing in a brook, where this stepping stone is missing
    Brook(usize),
    /// under the lone pine, looking up at the kite
    Pine,
}

/// Where a memory of the other one is, once it has come: it stays put when he gets up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    pub echo: Echo,
    /// where he lay when it came
    pub at: f64,
    /// which way he was facing when it came
    pub right: bool,
}

/// How to draw the remembered figure this frame.
pub struct GhostView {
    pub x: f64,
    pub y: f64,
    pub pose: crate::sprites::Pose,
    pub right: bool,
    /// standing in the brook
    pub wet: bool,
    /// which frame of the pose, when it matters (walking)
    pub frame: Option<usize>,
    /// drawn whole and see-through at this opacity, rather than thinned by the dither
    pub alpha: Option<f64>,
}

/// Wordless hints: small pictures over his head.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hint {
    /// both arrows: you can walk
    Walk,
    /// one arrow: this way
    Toward(i32),
    /// the rest key (C): lie down
    Rest,
    /// the pick up key (E): take it up
    Take,
    /// the put down key (E): set it down, or into the water
    Put,
    /// the jump key
    Jump,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Ground,
    Slot(usize),
    /// on top of a boulder (in the wood)
    Boulder(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StoneAt {
    Ground,
    Held,
    /// in the air from (x, y) to the target, t seconds in
    /// in the air from (x, y), z high, to the target, t seconds in
    Thrown { t: f64, fx: f64, fy: f64, fz: f64, to: Target, tx: f64, ty: f64 },
    Gone,
}

pub struct Stone {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub at: StoneAt,
    /// where it lay at first: a stone lost in the water turns up there again
    pub(crate) home: (f64, f64),
    /// set on top of this boulder (in the wood); z is then its height
    pub on: Option<usize>,
}

/// A stepping stone place in a brook.
pub struct Slot {
    pub x: f64,
    pub y: f64,
    pub filled: bool,
}

const THROW_TIME: f64 = 0.42;
/// From the water's edge a stone goes into a gap this far out, at most.
pub const PUT_REACH: f64 = 30.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Pending {
    None,
    PickUp(usize),
    PutDown,
    /// the kite, lying where he left it
    PickKite,
    /// a stepping stone, out of the creek
    Lift(usize),
}

pub struct Chapter {
    /// which chapter: 1 the meadow, 2 the wood
    pub num: u8,
    pub act: Act,
    /// the other one (only there in the past)
    pub companion: Player,
    together: f64,
    cut_t: f64,
    /// seconds he has walked in the past
    walked: f64,
    /// the other one has sat down to rest and waits for him
    pub resting: bool,
    /// on the hilltop the kite has gone up (before, the other one carries it)
    pub kite_up: bool,
    /// seconds into the kite being lifted and handed over on the hilltop
    pub launch: Option<f64>,
    /// seconds since it went up
    up_t: f64,
    /// on the way up, the other one has stopped to wait for him
    pub waiting: bool,
    /// the kite caught in the pine: the other one down on their hands and knees under
    /// it, to give him a boost
    pub boost: bool,
    /// seconds since he got it down
    pub(crate) after: f64,
    /// seconds since he sat down to cry over it
    pub cry: Option<f64>,
    /// seconds into the present, and whether he has moved yet
    pub(crate) present_t: f64,
    pub(crate) moved: bool,
    /// 0..1: how strongly he remembers right now (present only)
    pub memory: f64,
    pub(crate) lain: f64,
    /// how warm the light is (drops as soon as he gets up; the figure lingers)
    pub(crate) glow: f64,
    pub anchor: Option<Anchor>,
    /// seconds since he got up from a memory
    pub leaving: f64,
    pub kite: Kite,
    pub stones: Vec<Stone>,
    pub slots: Vec<Slot>,
    /// where the path runs into and out of the deep stream
    pub deep: (f64, f64),
    /// the rope swing over it
    pub swing: Option<crate::swing::Swing>,
    pub pine_xy: (f64, f64),
    /// wind strength 0..1: sways grass and trees, carries seeds and the kite
    pub gust: f64,
    pub(crate) gust_hold: f64,
    pub(crate) gust_peak: f64,
    /// how long he has lain still under the pine
    pub still: f64,
    pub(crate) pending: Pending,
    /// he set down the stone to lie down: lie down once it is down
    pub(crate) lie_after: bool,
    pub(crate) returning: Option<f64>, // walking back out of the water to this x
    pub(crate) last_dry: f64,
    /// seconds he has been up but not getting anywhere: standing about, or walking
    /// into a bank, a wall or the water's edge
    pub(crate) stalled: f64,
    /// the place an arrow is showing him the way to: it stays until he gets there
    pub(crate) guiding: std::cell::Cell<Option<(f64, f64)>>,
    /// 0 clear .. 1 black: the opening fade-in and the closing fade-out
    pub veil: f64,
    pub ended: bool,
    /// past here the picture fades out and the chapter ends
    pub end_x: f64,
    /// the wood's own things (chapter 2)
    pub wood: Option<crate::wood::Wood>,
    /// what he carries is the kite, not a stone
    pub held_kite: bool,
    pub(crate) t: f64,
    /// sounds this frame (stones landing, splashes)
    pub sounds: Vec<crate::sound::Sfx>,
}

impl Chapter {
    /// Chapter `num` (1 the meadow, 2 the wood) in its world, with the walker as he starts.
    pub fn new(num: u8, world: &World, player: &Player) -> Self {
        if num == 2 {
            return crate::wood::begin(world, player);
        }
        Self::meadow(world, player)
    }

    fn meadow(world: &World, player: &Player) -> Self {
        let mut ch = Self::blank(world, player);
        // three stepping stones in the brook; the first one is missing
        let (xa, xb) = crossing(world, STREAM_X);
        let slots = SLOT_AT
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let x = (xa + (xb - xa) * f).round();
                Slot { x, y: feet_y(world, x), filled: i != 0 }
            })
            .collect();
        let (x, y) = (START_STONE, feet_y(world, START_STONE) + 1.0);
        let stones = vec![Stone { x, y, z: 0.0, at: StoneAt::Ground, home: (x, y), on: None }];
        let pine = world.shape.as_ref().unwrap().extra_trees[0];
        ch.slots = slots;
        ch.stones = stones;
        ch.deep = crossing(world, DEEP_X);
        ch.swing = Some(crate::swing::Swing::new(world, ch.deep));
        ch.pine_xy = (pine.x as f64, pine.y as f64);
        ch
    }

    /// A chapter with nothing in it yet, starting in the past (the meadow's opening).
    /// Things a chapter has none of sit at NaN, where nothing is ever near them.
    pub(crate) fn blank(world: &World, player: &Player) -> Self {
        Chapter {
            num: 1,
            act: Act::Past,
            companion: Player::standing(player.x - 16.0, world),
            together: 0.0,
            cut_t: 0.0,
            walked: 0.0,
            resting: false,
            kite_up: false,
            launch: None,
            up_t: 0.0,
            waiting: false,
            boost: false,
            after: 0.0,
            cry: None,
            present_t: 0.0,
            moved: false,
            memory: 0.0,
            lain: 0.0,
            glow: 0.0,
            anchor: None,
            leaving: 0.0,
            kite: Kite {
                x: player.x + 30.0,
                y: player.y - 22.0,
                z: 52.0,
                state: KiteState::Held,
                leg: 0,
                flutter: 0.0,
                moving: None,
            },
            stones: Vec::new(),
            slots: Vec::new(),
            deep: (f64::NAN, f64::NAN),
            swing: None,
            pine_xy: (f64::NAN, f64::NAN),
            gust: 0.1,
            gust_hold: 0.0,
            gust_peak: 0.0,
            still: 0.0,
            pending: Pending::None,
            lie_after: false,
            returning: None,
            last_dry: player.x,
            stalled: 0.0,
            guiding: std::cell::Cell::new(None),
            veil: 1.0,
            ended: false,
            end_x: END_X,
            wood: None,
            held_kite: false,
            t: 0.0,
            sounds: Vec::new(),
        }
    }

    /// Solid ground at x: dry land, a stepping stone, or a boulder sunk level with a bank.
    fn ground(&self, world: &World, x: f64) -> bool {
        world.water(x, feet_y(world, x)) <= 0.0 || self.slots.iter().any(|s| s.filled && (x - s.x).abs() <= 3.5) || self.sunk_at(x)
    }


    /// Solid footing at x: dry ground, a stepping stone, or a sunk boulder.
    pub fn dry(&self, world: &World, x: f64) -> bool {
        self.ground(world, x)

    }

    /// Whether he can lie down where he is: on the ground (or a boulder sunk level with
    /// the bank), not on a stepping stone out in the water, a stone or a trunk.
    pub fn can_lie(&self, world: &World, player: &Player) -> bool {
        player.z < 0.5 && (world.water(player.x, feet_y(world, player.x)) <= 0.0 || self.sunk_at(player.x))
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
                let to = match (0..self.slots.len()).find(|&k| self.slots[k].filled && (self.slots[k].x - p).abs() <= 3.5) {
                    Some(k) => self.slots[k].x,
                    None => p + dir * 3.0,
                };
                return if (to - x).abs() <= HOP_REACH { Some(to) } else { None };
            }
            s += 0.5;
        }
        None
    }

    /// At take-off beside a brook, aim the hop at the next footing, if one is in reach.
    fn aim(&self, player: &mut Player, world: &World) {
        if self.num == 2 && (self.aim_at_log(player) || self.aim_at_boulder(player)) {
            return;
        }
        if self.aim_at_rope(player) {
            return;
        }
        if let Some((x0, x1, h)) = self.back() {
            if crate::wood::aim_onto(player, x0, x1, h) {
                return;
            }
        }
        // standing still at the water's edge, a jump goes over it the way he faces
        let facing = if player.facing_right { 1.0 } else { -1.0 };
        let dir = if player.vx.abs() >= 1.0 { player.vx.signum() } else { facing };
        if player.vx.abs() < 1.0 && self.dry(world, player.x + dir * 5.0) {
            return;
        }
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
    /// `lie` is the rest key: lie down, or get up again.
    pub fn input(&mut self, player: &Player, dx: i32, jump: bool, lie: bool) -> (i32, bool, bool) {
        if self.ended || self.veil > 0.0 && player.x > self.end_x {
            return (1, false, false); // walking on into the dark
        }
        let launching = self.launch.is_some() && !self.kite_up;
        let opening = self.act == Act::Past && (self.t < INTRO || launching || self.crying());
        if self.act == Act::Cut || opening || self.watching_kite_go() {
            return (0, false, false);
        }
        if let Some(keys) = self.swing_keys(dx, jump) {
            return keys; // hanging from the rope swing: the keys work the swing
        }
        match self.returning {
            Some(x) => (if x > player.x { 1 } else { -1 }, false, false),
            None => (dx, jump, lie),
        }
    }

    /// Everything the chapter does after the walker has moved this frame.
    /// `keys` are this frame's (pick up / put down, lie down) presses.
    pub fn update(&mut self, dt: f64, keys: (bool, bool), prev_x: f64, player: &mut Player, world: &World, flecks: &mut Flecks) {
        let (act, lie) = keys;
        self.t += dt;
        let t = self.t;
        self.sounds.clear();

        match self.act {
            Act::Past => self.update_past(dt, player, world, flecks),
            Act::Cut => {
                self.cut_t += dt;
                self.veil = (self.cut_t / CUT_DARK).min(1.0);
                self.update_kite(dt, player, world);
                if self.cut_t > CUT_DARK + CUT_HOLD {
                    self.begin_present(player, world);
                }
                return;
            }
            Act::Present => {
                if self.num == 1 {
                    self.update_swing(dt, player, world);
                }
                self.update_memory(dt, player, world);
                self.present_t += dt;
                if player.state != State::Lying {
                    self.moved = true;
                }
            }
        }
        if self.num == 2 {
            self.update_wood(dt, prev_x, player, world);
        }

        // ---- ground: the hilltop behind him, the brooks in front
        let (left, right) = match self.act {
            Act::Past if self.kite_up => (PAST_LEFT, PAST_RIGHT),
            Act::Past => (PAST_LEFT, PAST_START + 30.0),
            _ => (LEFT_WALL, f64::INFINITY),
        };
        if player.x < left || player.x > right {
            player.x = player.x.clamp(left, right);
            player.vx = 0.0;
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
                    // fell short, or let go of the swing too soon: a splash, and he
                    // wades back to where he last stood on the ground
                    let wy = feet_y(world, player.x);
                    flecks.burst_cols(player.x, wy, water_cols(world, player.x, wy), 14, 1.0);
                    self.sounds.push(crate::sound::Sfx::Splash);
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
        // to wade back to: the last place on a bank (never a stone out in the water,
        // which might leave him nowhere to go)
        if self.returning.is_none() && !airborne && world.water(player.x, feet_y(world, player.x)) <= 0.0 {
            self.last_dry = player.x;
        }
        if player.wade > 0.0 {
            // wading: little splashes instead of grass
            for &(x, y, _) in &player.steps {
                flecks.burst_cols(x, y, water_cols(world, x, y), 3, 0.4);
            }
        }

        // ---- picking up and putting down
        self.handle_stones(dt, act, lie, player, world, flecks);

        // ---- the kite
        if self.num == 2 {
            self.update_kite_wood(dt, player, world);
        } else {
            self.update_kite(dt, player, world);
        }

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
        if self.act == Act::Past {
            self.veil = (self.veil - dt / 3.0).max(0.0);
        } else if self.num == 1 && player.x > self.end_x + WALK_ON {
            self.ended = true; // on into the wood (no fade: the wood takes over)
        } else if self.num == 2 && player.x > self.end_x {
            self.veil = (self.veil + dt / 3.5).min(1.0);
            if self.veil >= 1.0 {
                self.ended = true;
            }
        } else {
            let fade_in = if self.num == 2 { 6.0 } else { 2.5 }; // the wood comes up slowly
            self.veil = (self.veil - dt / fade_in).max(0.0);
        }
        if self.num == 2 {
            player.platforms = self.platforms();
        } else {
            player.platforms = self.back().into_iter().collect();
        }
        let up = matches!(player.state, State::Standing | State::Walking) && player.jump.is_none() && player.kneel == 0.0;
        self.stalled = if up && (player.x - prev_x).abs() < 1e-3 { self.stalled + dt } else { 0.0 };
    }

    /// The past: the other one stays near him, and lies down when he does.
    fn update_past(&mut self, dt: f64, player: &mut Player, world: &World, flecks: &mut Flecks) {
        if self.t < INTRO || self.launch.is_some() && !self.kite_up {
            player.idle = 0.0; // watching
        }
        if player.state == State::Walking {
            self.walked += dt;
        }
        if self.kite_up {
            self.up_t += dt;
        }
        // after flying it a while (sooner if he keeps walking into the edge of the hilltop),
        // a gust takes it out of his hand and into the pine at the edge of the hilltop
        let at_edge = self.stalled > 0.4 && self.at_hill_edge(player);
        let played = (self.walked > PLAYED || self.up_t > REST_BY) && player.state != State::Walking;
        let flying = self.kite_up && self.kite.state == KiteState::Held;
        if flying && (played || at_edge && self.up_t > EDGE_PLAYED) {
            self.kite.state = KiteState::Flying;
            self.kite.leg = 4;
            self.gust(0.95, 2.5);
        }
        let snagged = matches!(self.kite.state, KiteState::Snagged) || self.kite.state == KiteState::Flying && self.kite.leg == 4;
        // got it down: a moment after he lands, they get up (and he slides off their back),
        // and in a while they sit and lie back in the grass
        let got_it = self.kite_up && matches!(self.kite.state, KiteState::Carried | KiteState::Dropped);
        if got_it {
            self.after += dt;
            if self.boost && self.after > 0.8 && player.jump.is_none() {
                self.boost = false;
            }
            // down on the grass with it, and it is torn: he sets it down, sits, and cries
            let down = !self.boost && player.z < 0.5 && player.jump.is_none() && player.kneel == 0.0;
            if down && self.cry.is_none() {
                self.cry = Some(0.0);
                // he turns away from them, to the kite, sets it down and sits
                player.facing_right = true;
                if self.held_kite {
                    self.drop_kite(player, world);
                }
            }
        }
        if let Some(ct) = self.cry {
            let ct = ct + dt;
            self.cry = Some(ct);
            if ct < CRY {
                player.idle = 0.0;
            }
            if ct > CRY + SIT_AFTER {
                self.resting = true; // and in a while they lie back in the grass
            }
        }
        let crying = self.crying();
        let comfort = self.comforting();
        player.pace = if self.kite_up { PLAY_PACE } else { STROLL };
        let c = &mut self.companion;
        c.pace = if self.kite_up { PLAY_PACE } else { STROLL * 0.9 };
        let walking = c.state == State::Walking;
        let dx = if !self.kite_up {
            // leading the way up the hill, waiting whenever he falls behind
            self.waiting = player.x - c.x > if self.waiting { LEAD - 14.0 } else { LEAD };
            if self.waiting || c.x <= HILLTOP || self.t < SET_OFF {
                0
            } else {
                -1
            }
        } else if snagged && !self.boost {
            // under the tree, to give him a boost
            let d = BOOST_X - c.x;
            if d.abs() < 1.0 {
                // (not right where he stands: they wait for him to step aside)
                let clear = (player.x - c.x).abs() > 7.0 && player.jump.is_none();
                if c.state != State::Walking && self.kite.state == KiteState::Snagged && clear {
                    self.boost = true; // down on their hands and knees
                    c.facing_right = true;
                }
                0
            } else {
                d.signum() as i32
            }
        } else if crying {
            // over to him, slowly, once he has sat down; then down on their knees by him
            let to = player.x - 7.0;
            if self.cry.is_some_and(|t| t < 1.2) || (to - c.x).abs() < 1.0 || comfort {
                0
            } else {
                (to - c.x).signum() as i32
            }
        } else if self.resting || self.boost {
            0
        } else {
            // a step behind him, a little uphill; they only move once he is a few steps off
            let off = player.x - 4.0 - c.x;
            if off.abs() > if walking { 2.0 } else { 9.0 } {
                off.signum() as i32
            } else {
                0
            }
        };
        let settling = matches!(player.state, State::Settling | State::Lying);
        if !self.resting && !settling || !self.kite_up {
            c.idle = 0.0; // standing with him while he plays
        }
        if comfort && (player.x - 7.0 - c.x).abs() < 1.5 {
            c.kneel = 0.2; // on their knees beside him
        }
        c.update(dt, dx, world, false);
        if crying && dx == 0 && c.state != State::Walking {
            c.facing_right = player.x >= c.x;
        }
        if dx == 0 && c.state != State::Walking && !self.boost {
            // waiting or resting, they look at him; under the tree, up at the kite;
            // otherwise the way he looks
            let at_top = !self.kite_up && c.x <= HILLTOP + 1.0;
            c.facing_right = if snagged {
                true
            } else if self.resting || self.waiting || at_top || got_it {
                player.x >= c.x
            } else {
                player.facing_right
            };
        }
        let (cx, cy) = (c.x, c.y);
        if !self.kite_up {
            let k = &mut self.kite;
            match self.launch {
                None => {
                    // the kite under their arm until the top of the hill, at their side
                    let side = if c.facing_right { -5.0 } else { 5.0 };
                    (k.x, k.y, k.z) = (cx + side, cy - BESIDE + 0.5, 8.0);
                    // on top, once he has come up beside them
                    if cx <= HILLTOP + 1.0 && c.state != State::Walking && (player.x - cx).abs() < 22.0 {
                        self.launch = Some(0.0);
                    }
                }
                Some(lt) => {
                    let lt = lt + dt;
                    self.launch = Some(lt);
                    // lifted over their head, held there into the wind
                    let u = smoothstep(0.0, RAISE, lt);
                    let side = if c.facing_right { -5.0 } else { 5.0 };
                    (k.x, k.y, k.z) = (cx + side * (1.0 - u), cy - BESIDE + 0.5, 8.0 + 20.0 * u + (lt * 3.0).sin() * u);
                    if lt > HANDED && self.gust_peak < 0.5 {
                        (self.gust_peak, self.gust_hold) = (0.55, 3.0); // the wind comes
                    }
                    if lt > RELEASE {
                        self.kite_up = true; // and they let it go
                        self.walked = 0.0;
                    }
                }
            }
        }
        // from their back, a jump reaches the end of its string
        if self.kite.state == KiteState::Snagged && player.jump == Some(Jump::Air) && !player.carrying {
            let (ex, ey) = self.string_end();
            if (player.x - ex).abs() < 7.0 && player.y - player.z - BOY_REACH <= ey {
                self.take_kite(player);
                self.sounds.push(crate::sound::Sfx::Stone);
            }
        }
        for &(x, y, d) in &self.companion.steps {
            flecks.kick(x, y - BESIDE, d, world.sun(x, y) > 0.35);
        }
        let c = &self.companion;
        let both = player.state == State::Lying && c.state == State::Lying && (player.x - c.x).abs() < NEAR;
        self.together = if both { self.together + dt } else { 0.0 };
        if self.together > TOGETHER || self.up_t > PAST_MAX {
            self.act = Act::Cut;
            self.cut_t = 0.0;
        }
    }

    /// The kite torn, he sits in the grass and cries.
    pub fn crying(&self) -> bool {
        self.act == Act::Past && self.cry.is_some_and(|t| t < CRY)
    }

    /// The other one down on their knees beside him, an arm round him.
    pub fn comforting(&self) -> bool {
        self.crying() && self.cry.is_some_and(|t| t > COMFORT_AT && t < CRY - 0.6)
    }

    /// Up against the edge of the hilltop, in the opening.
    fn at_hill_edge(&self, player: &Player) -> bool {
        self.kite_up && (player.x <= PAST_LEFT + 1.0 || player.x >= PAST_RIGHT - 1.0)
    }

    /// The other one's back, on their hands and knees under the tree: (from x, to x, height).
    pub fn back(&self) -> Option<(f64, f64, f64)> {
        let c = &self.companion;
        let (a, b) = if c.facing_right { (c.x - 6.0, c.x + 3.0) } else { (c.x - 3.0, c.x + 6.0) };
        self.boost.then_some((a, b, BACK_H))
    }

    /// Where the end of the kite's string hangs, snagged in the pine on the hilltop.
    pub fn string_end(&self) -> (f64, f64) {
        let k = &self.kite;
        (k.x + 1.0, k.y - k.z + STRING_DROP)
    }

    /// Afterwards: alone on the same hilltop, the kite far off on the wind.
    fn begin_present(&mut self, player: &mut Player, world: &World) {
        *player = Player::new(0.0, world);
        player.auto_rest = false;
        self.act = Act::Present;
        self.held_kite = false;
        self.boost = false;
        self.kite.moving = None;
        self.veil = 1.0;
        self.last_dry = player.x;
        let k = &mut self.kite;
        k.state = KiteState::Flying;
        k.leg = 0;
        k.x = 140.0;
        k.y = world.path_y(k.x) - 12.0;
        k.z = 66.0;
        self.gust(0.7, 3.0);
    }

    /// Lying still, he remembers. Less of it comes back the further down he is.
    fn update_memory(&mut self, dt: f64, player: &Player, world: &World) {
        let lying = player.state == State::Lying && player.z < 1.0; // not up on a trunk
        self.lain = if lying { self.lain + dt } else { 0.0 };
        let remembering = self.lain > REMEMBER_AFTER;
        let here = self.echo(player.x);
        let cap = match here {
            _ if self.num == 2 => crate::wood::memory_cap(here),
            _ => memory_cap(player.x),
        };
        let mut target = if remembering { cap } else { 0.0 };
        // somewhere else: what still lingers from the last place goes first
        let far = self.anchor.is_some_and(|a| a.echo != here || a.echo == Echo::Beside && (a.at - player.x).abs() > 12.0);
        if far {
            target = 0.0;
        }
        if lying {
            self.leaving = 0.0;
        } else if self.anchor.is_some() {
            self.leaving += dt;
        }
        let watch = WATCH;
        let down = if lying && far {
            1.6
        } else if lying {
            0.25
        } else if self.leaving < watch {
            0.0 // watching him go
        } else {
            WATCH_FADE
        };
        let rate = if target > self.memory { REMEMBER_RATE } else { down };
        self.memory += (target - self.memory).clamp(-rate * dt, rate * dt);
        if self.memory > 0.0 && self.anchor.is_none() {
            let (x, y) = match here {
                Echo::Beside => (player.x - 4.0, player.y - BESIDE),
                Echo::Brook(k) if self.num == 2 => (self.slots[k].x + 6.0, self.slots[k].y), // beside the stone
                Echo::Brook(k) => (self.slots[k].x, self.slots[k].y),
                Echo::Pine => {
                    let x = self.pine_xy.0 - 9.0;
                    (x, feet_y(world, x) - BESIDE)
                }
            };
            self.anchor = Some(Anchor { x, y, echo: here, at: player.x, right: player.facing_right });
        }
        if self.memory <= 0.0 {
            self.anchor = None;
            self.leaving = 0.0;
        }
        // the light: as warm as the memory while he lies there, cooling as soon as he is up
        let gt = if lying { self.memory } else { 0.0 };
        self.glow = if gt > self.glow { gt } else { (self.glow - 0.8 * dt).max(gt) };
    }

    /// The remembered figure as it should be drawn now, if it is there.
    pub fn ghost_view(&self, player: &Player) -> Option<GhostView> {
        use crate::sprites::Pose;
        let a = self.anchor?;
        let strength = self.ghost_strength();
        if strength <= 0.01 {
            return None;
        }
        let toward = player.x >= a.x;
        let mut pose = if a.echo == Echo::Beside { Pose::Lie } else { Pose::Stand };
        let mut right = match a.echo {
            Echo::Beside => a.right,
            Echo::Pine => true,
            _ => toward,
        };
        if self.leaving > 0.0 {
            // he is up and going: they turn to watch him
            right = toward;
            if a.echo == Echo::Beside {
                pose = if self.leaving < 0.5 { Pose::Recline } else { Pose::Sit };
            }
        }
        // whole and see-through, fading smoothly (a dither fading out steps, and the last
        // step looks like they vanish)
        let alpha = Some(strength);
        Some(GhostView { x: a.x, y: a.y, pose, right, wet: matches!(a.echo, Echo::Brook(_)), frame: None, alpha })
    }

    /// The other one as drawn this frame, and how much of them shows: a memory where he
    /// lay, or (in the wood) beside him while he holds the kite.
    pub fn ghost(&self, player: &Player) -> Option<(GhostView, u8)> {
        // in the wood, while they are with him (with the kite), they are the one beside him:
        // remembering does not put a second of them there
        let with_him = self.num == 2 && self.wood.as_ref().is_some_and(|w| w.company > 0.02);
        let beside = self.anchor.is_some_and(|a| a.echo == Echo::Beside);
        if !(with_him && beside) {
            if let Some(g) = self.ghost_view(player) {
                return Some((g, crate::sprites::GHOST_LEVELS));
            }
        }
        if self.num == 2 {
            return self.company_view(player);
        }
        None
    }

    /// A small wordless hint for what can be done right now, and where to show it.
    pub fn hint(&self, world: &World, player: &Player) -> Option<Cue> {
        if self.act == Act::Present {
            return self.present_cue(world, player);
        }
        let (hint, x, y) = self.past_hint(player)?;
        Some(Cue { hint, x, y, mark: None })
    }

    /// The hints in the opening, on the hill with the other one.
    fn past_hint(&self, player: &Player) -> Option<(Hint, f64, f64)> {
        let over = (player.x, player.y - 24.0); // above his head
        let up = matches!(player.state, State::Standing | State::Walking) && player.jump.is_none() && player.kneel == 0.0;
        let c = &self.companion;
        match self.act {
            Act::Cut => None,
            Act::Past => {
                if !self.kite_up {
                    if self.walked < 0.6 && self.t > INTRO {
                        return Some((Hint::Walk, over.0, over.1 - 8.0));
                    }
                    let at_top = c.x <= HILLTOP + 1.0 && self.launch.is_none();
                    if (self.waiting || at_top && (player.x - c.x).abs() > 22.0) && self.t > INTRO {
                        return Some((Hint::Toward(if c.x > player.x { 1 } else { -1 }), over.0, over.1 - 8.0));
                    }
                    return None;
                }
                if self.walked < 0.6 && self.up_t > 2.0 && !self.resting {
                    return Some((Hint::Walk, over.0, over.1 - 8.0));
                }
                // the kite in the pine: over to the other one, up onto their back, and up
                let snagged = self.kite.state == KiteState::Snagged || self.kite.state == KiteState::Flying && self.kite.leg == 4;
                if snagged {
                    let toward = |x: f64| Hint::Toward(if x > player.x { 1 } else { -1 });
                    if !self.boost {
                        let far = (player.x - BOOST_X).abs() > 26.0;
                        return (far && up).then_some((toward(BOOST_X), over.0, over.1 - 8.0));
                    }
                    let on_back = player.z > 5.0;
                    let by_them = (player.x - c.x).abs() < 13.0;
                    let ready = player.jump.is_none() && player.kneel == 0.0 && player.clamber == 0.0;
                    return match (on_back, by_them) {
                        (true, _) if ready => Some((Hint::Jump, over.0, over.1 - 8.0 - player.z)),
                        (false, true) if up => Some((Hint::Jump, over.0, over.1 - 8.0)),
                        (false, false) if up => Some((toward(c.x), over.0, over.1 - 8.0)),
                        _ => None,
                    };
                }
                let got_it = matches!(self.kite.state, KiteState::Carried | KiteState::Dropped);
                if !got_it && self.stalled > 0.8 && self.at_hill_edge(player) {
                    // no further this way: back across the hilltop with it
                    return Some((Hint::Toward(if player.x > 0.0 { -1 } else { 1 }), over.0, over.1 - 8.0));
                }
                // as soon as they sit down: over to them, and lie down beside them
                if self.resting {
                    let far = (player.x - c.x).abs() >= NEAR - 6.0;
                    if far && up {
                        return Some((Hint::Toward(if c.x > player.x { 1 } else { -1 }), over.0, over.1 - 8.0));
                    }
                    if !far && up {
                        return Some((Hint::Rest, over.0, over.1 - 8.0)); // lie down beside them
                    }
                }
                None
            }
            Act::Present => None,
        }
    }

    /// How warm the picture is: all of it in the past, as much as he remembers afterwards.
    pub fn warmth(&self) -> f64 {
        match self.act {
            Act::Past | Act::Cut => 1.0,
            Act::Present if self.num == 2 => (self.glow * 0.85).max(self.wood_warmth()),
            Act::Present => self.glow * 0.85,
        }
    }

    /// How much of the other one shows beside him (0 none .. GHOST_LEVELS).
    /// How much of a memory shows, smoothly (0 gone .. 1 as clear as they come).
    pub fn ghost_strength(&self) -> f64 {
        if self.act != Act::Present {
            return 0.0;
        }
        smoothstep(0.02, 0.9, self.memory) * 0.9
    }

    pub fn ghost_level(&self) -> u8 {
        if self.act != Act::Present {
            return 0;
        }
        ((self.memory - 0.15) / 0.75 * crate::sprites::GHOST_LEVELS as f64).ceil().clamp(0.0, crate::sprites::GHOST_LEVELS as f64) as u8
    }

    /// Where he remembers the other one, lying at x.
    pub fn echo(&self, x: f64) -> Echo {
        if self.num == 2 {
            return self.echo_wood(x);
        }
        if let Some(&k) = GAPS.iter().find(|&&k| !self.slots[k].filled && (x - self.slots[k].x).abs() < 50.0) {
            Echo::Brook(k)
        } else if self.kite.state == KiteState::Caught && (x - self.pine_xy.0).abs() < 90.0 {
            Echo::Pine
        } else {
            Echo::Beside
        }
    }

    fn handle_stones(&mut self, dt: f64, act: bool, lie: bool, player: &mut Player, world: &World, flecks: &mut Flecks) {
        let on_ground = player.jump.is_none() && self.returning.is_none() && matches!(player.state, State::Standing | State::Walking);
        let dir = if player.facing_right { 1.0 } else { -1.0 };
        // not up on the trunk (a boulder is low enough to reach onto, or stand on)
        let on_ground = on_ground && player.z < 14.0;
        // the wood's own: the kite, or a stepping stone lifted out of the creek
        let handled = self.num == 2 && act && player.kneel == 0.0 && self.pending == Pending::None && on_ground && self.wood_hands(player, world);
        if !handled && player.kneel == 0.0 && self.pending == Pending::None && on_ground {
            let rest = lie && player.carrying;
            if act && player.carrying || rest {
                // to rest, you have to put down what you carry
                self.lie_after = rest;
                self.pending = Pending::PutDown;
                player.kneel = KNEEL_TIME;
                player.vx = 0.0;
            } else if act && !player.carrying {
                let near = self
                    .stones
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.at == StoneAt::Ground && (s.x - player.x).abs() < 9.0 && (s.z - player.z).abs() < 13.0)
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
                    self.stones[i].on = None;
                    player.carrying = true;
                }
                Pending::PutDown if self.held_kite => self.drop_kite(player, world),
                Pending::PickKite => self.take_kite(player),
                Pending::Lift(k) => self.lift_slot(k, player, world),
                Pending::PutDown => {
                    let i = self.stones.iter().position(|s| s.at == StoneAt::Held).unwrap();
                    let (fx, fy, fz) = (player.x + dir * 4.0, player.y, player.z + 4.0);
                    let snug = if self.num == 2 { self.against_log(player.x, dir) } else { None };
                    let boulder = if self.num == 2 { self.onto_boulder(player, dir) } else { None };
                    let (to, tx, ty) = if let Some((bi, bx)) = boulder {
                        (Target::Boulder(bi), bx, feet_y(world, bx) + 1.0) // on top of the boulder, to climb higher
                    } else if let Some(sx) = snug {
                        (Target::Ground, sx, feet_y(world, sx) + 1.0) // set against the trunk, to step up on
                    } else if !self.dry(world, player.x + dir * 5.0) {
                        // at the water's edge: into the gap if there is one, else down on the bank
                        match self.slots.iter().position(|s| !s.filled && (s.x - player.x) * dir > 0.0 && (s.x - player.x).abs() < PUT_REACH) {
                            Some(k) => (Target::Slot(k), self.slots[k].x, self.slots[k].y + 1.0),
                            None => (Target::Ground, player.x, player.y + 1.0),
                        }
                    } else {
                        (Target::Ground, player.x + dir * 5.0, player.y + 1.0)
                    };
                    self.stones[i].at = StoneAt::Thrown { t: 0.0, fx, fy, fz, to, tx, ty };
                    player.carrying = false;
                }
                Pending::None => {}
            }
            self.pending = Pending::None;
        }
        if self.lie_after && player.kneel == 0.0 && self.pending == Pending::None {
            self.lie_after = false;
            if self.can_lie(world, player) {
                player.lie_down(); // the stone set down beside him, he lies down
            }
        }
        // stones in the air
        let tops: Vec<f64> = self.wood.as_ref().map_or(Vec::new(), |w| w.boulders.iter().map(|b| b.h).collect());
        for s in &mut self.stones {
            if let StoneAt::Thrown { t, fx, fy, fz, to, tx, ty } = s.at {
                let t = t + dt;
                let short = matches!(to, Target::Ground | Target::Boulder(_));
                let end_z = if let Target::Boulder(b) = to { tops[b] } else { 0.0 };
                let dur = if short { THROW_TIME * 0.5 } else { THROW_TIME };
                let u = (t / dur).min(1.0);
                s.x = fx + (tx - fx) * u;
                s.y = fy + (ty - fy) * u;
                let lift = if short { 2.0 } else { 9.0 };
                s.z = fz * (1.0 - u) + end_z * u + lift * (u * std::f64::consts::PI).sin();
                s.at = StoneAt::Thrown { t, fx, fy, fz, to, tx, ty };
                if u >= 1.0 {
                    s.z = end_z;
                    match to {
                        Target::Boulder(b) => {
                            s.at = StoneAt::Ground;
                            s.on = Some(b);
                            self.sounds.push(crate::sound::Sfx::Stone);
                        }
                        Target::Ground => {
                            s.at = StoneAt::Ground;
                            self.sounds.push(crate::sound::Sfx::Stone);
                        }
                        Target::Slot(k) => {
                            self.sounds.push(crate::sound::Sfx::Splash);
                            self.sounds.push(crate::sound::Sfx::Stone);
                            self.slots[k].filled = true;
                            s.at = StoneAt::Gone;
                            flecks.burst_cols(tx, ty, water_cols(world, tx, ty), 16, 0.9);
                        }
                    }
                }
            }
        }
        // a stone that ends up in the water (not in a gap): the stream brings it back to
        // where it lay
        for i in 0..self.stones.len() {
            let (x, y) = (self.stones[i].x, self.stones[i].y);
            if self.stones[i].at == StoneAt::Ground && !self.dry(world, x) {
                flecks.burst_cols(x, y, water_cols(world, x, y), 16, 1.0);
                self.sounds.push(crate::sound::Sfx::Splash);
                let s = &mut self.stones[i];
                (s.x, s.y) = s.home;
            }
        }
    }

    fn update_kite(&mut self, dt: f64, player: &mut Player, world: &World) {
        let t = self.t;
        let k = &mut self.kite;
        if let Some(m) = &mut k.moving {
            m.t += dt;
            if m.t >= m.dur {
                k.moving = None;
            }
        }
        k.flutter = (t * (3.0 + 5.0 * self.gust)).sin() * (0.4 + self.gust);
        match k.state {
            KiteState::Held if self.act == Act::Past && !self.kite_up => {} // in their hands, or fallen
            KiteState::Held => {
                // flying on its string, a little ahead and above
                let (tx, ty) = (player.x + 30.0 + (t * 0.7).sin() * 4.0, player.y - 22.0);
                let tz = 52.0 + (t * 1.3).sin() * 3.0;
                // just let go, it climbs slowly
                let rate = if self.act == Act::Past { 0.35 + 1.65 * smoothstep(0.0, 6.0, self.up_t) } else { 2.0 };
                let e = 1.0 - (-rate * dt).exp();
                k.x += (tx - k.x) * e;
                k.y += (ty - k.y) * e;
                k.z += (tz - k.z) * e;
            }
            KiteState::Flying => {
                let (tx, tz) = match k.leg {
                    0 => (KITE_REST, 0.0),
                    1 => (self.pine_xy.0, PINE_KITE_Z),
                    4 => (HILL_KITE_X, SNAG_Z),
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
                    4 => tz + 8.0 * smoothstep(0.0, 30.0, dist.abs()),
                    _ => tz + 6.0 * (t * 0.9).sin(),
                };
                k.z += (alt - k.z) * (1.0 - (-2.0 * dt).exp());
                if dist.abs() < 1.0 && k.leg < 2 && (k.z - tz).abs() < 2.0 {
                    k.state = if k.leg == 0 { KiteState::Resting } else { KiteState::Caught };
                }
                if dist.abs() < 1.0 && k.leg == 4 && (k.z - tz).abs() < 2.0 {
                    k.state = KiteState::Snagged; // in the branches, out of reach
                    (k.x, k.y, k.z) = (HILL_KITE_X, world.path_y(HILL_KITE_X) - 12.0, SNAG_Z);
                }
                if k.leg == 2 && k.x > KITE_AWAY + 400.0 {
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
            KiteState::Snagged => {
                k.z = SNAG_Z + (t * 1.1).sin() * 0.6;
            }
            KiteState::Carried => {
                (k.x, k.y, k.z) = (player.x, player.y, player.z);
            }
            _ => {}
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

/// The most he can remember at x: all of it on the hilltop, less by the forest.
fn memory_cap(x: f64) -> f64 {
    1.0 - 0.6 * smoothstep(0.0, END_X, x)
}

/// Splash colours for water at (x, y): bright in the sun, cool in the shade.
pub fn water_cols(world: &World, x: f64, y: f64) -> [Rgb; 3] {
    if world.sun(x, y) > 0.35 {
        [P::Y2, P::FLOWER, P::MIST]
    } else {
        [P::MIST, P::FLOWER, P::M1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The crossings are where the chapter needs them: the stone on dry ground before
    /// its brook, the gap too wide to jump, the deep stream too wide to jump.
    #[test]
    fn layout() {
        let world = World::shaped(SEED, shape(SEED));
        let player = start_player(&world);
        let ch = Chapter::new(1, &world, &player);
        let (b1, _) = crossing(&world, STREAM_X);
        let (ba, bb) = ch.deep;
        assert!(START_STONE < b1 - 10.0 && ch.ground(&world, START_STONE));
        assert!(bb - ba > HOP_REACH + 10.0, "the deep stream must be too wide to jump");
        assert!(bb < END_X - 100.0);
    }

    /// Left alone he stays on his feet; only the rest key lays him down.
    #[test]
    fn lies_down_only_when_asked() {
        let world = World::shaped(SEED, shape(SEED));
        let mut p = start_player(&world);
        for _ in 0..600 {
            p.update(1.0 / 60.0, 0, &world, false);
        }
        assert_eq!(p.state, State::Standing);
        p.lie_down();
        for _ in 0..120 {
            p.update(1.0 / 60.0, 0, &world, false);
        }
        assert_eq!(p.state, State::Lying);
    }
}
