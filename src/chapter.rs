//! Chapter 1, the Meadow: what is behind him.
//!
//! It opens in the past, late and golden, with someone taller beside him. Who they are
//! is never said. They walk up the hill together and launch the red kite together: they
//! hold it up over their head while he walks out with the string until it is tight and
//! waits for the wind; when it comes they let go, and he runs. Pulled before the wind,
//! or not run with, it falls, and they fetch it and hold it up again. They fly it a
//! while; then the wind dies and it comes down in the grass. They lie back, he lies down
//! beside them, and lying still together the wind comes back and lifts it over them.
//! The picture goes dark.
//!
//! It comes back cooler. He lies on the same hilltop alone, holding a short end of
//! broken string; the kite, faded and torn, is far off downhill on the wind.
//! Following it he meets:
//!
//! * a brook with one stepping stone missing: carry a stone to it and let it go;
//! * the lone pine the kite is caught in: no jump reaches it. Lying still brings the
//!   wind that frees it, and the wind takes it on downhill. It is not his to keep;
//! * a deep stream where a footbridge used to be: only the posts are left. Lie down by
//!   it and he remembers it whole, with the other one standing on it. When he gets
//!   up they stay and watch him, and the bridge stays as long as they do: cross on it
//!   before it goes;
//! * a last brook with a stepping stone missing and no stone anywhere on that side.
//!   The only one is back across the stream, by the posts. He cannot lie down with
//!   it in his arms, so he sets it down, remembers, gets up, takes it up again and
//!   carries it over while the bridge lasts (slowly: it is heavy).
//!
//! Wherever he lies still for a while, he remembers: the light warms and the other
//! one is there again, until he gets up. Where they are depends on where he lies:
//! beside him in the grass, or standing in a brook where a stone is missing, under
//! the pine looking up, on the bridge. The places remember what was done there.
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
/// The deep stream with the old footbridge: too wide to jump.
pub const BRIDGE_X: f64 = 715.0;
const BRIDGE_HALF: f64 = 30.0;
/// The last brook.
pub const BROOK2_X: f64 = 885.0;
const BROOK2_HALF: f64 = 25.0;
/// stepping stones, as fractions of the way across; the first is missing
const SLOT_AT: [f64; 3] = [0.2, 0.66, 0.86];
/// the slots with no stone in them at first: the first of each brook
pub const GAPS: [usize; 2] = [0, 3];
/// the longest hop that will carry him onto a stone (the missing one makes the gap longer)
const HOP_REACH: f64 = 32.0;
const STREAM_LEAN: f64 = 0.3;
/// The stone for the first brook, a little way up from it.
pub const START_STONE: f64 = 252.0;
/// The stone by the bridge posts, on the near side: the only one for the last brook.
pub const BRIDGE_STONE: f64 = 664.0;
pub const KITE_REST: f64 = 405.0; // it comes down in the grass across the brook
pub const PINE_X: f64 = 560.0;
pub const END_X: f64 = 1000.0;
/// Past the last brook he walks on (about fifteen seconds) while the meadow closes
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
const STROLL: f64 = 0.8;
/// On the hilltop: the other one lifts the kite over their head, hands him the
/// string, and when the wind comes lets it go (seconds into that).
const RAISE: f64 = 1.0;
pub const HANDED: f64 = 1.5;
/// Launching it together: he walks out downhill with the string until it is this long
/// and tight, and waits there for the wind; when it comes they let go, and he runs.
pub const TAUT: f64 = 34.0;
/// The wind comes this long after the string goes tight (and again after this, if not
/// taken), and they let go once it blows this hard.
const WIND_AFTER: f64 = 2.2;
const WIND_AGAIN: f64 = 5.0;
pub const LET_GO_AT: f64 = 0.45;
/// Pulling on the tight string this long with no wind, he tugs it out of their hands.
const YANK: f64 = 0.8;
/// Let go into the wind, it climbs while he runs and sinks while he does not: up at this
/// height it has caught the wind for good; down at this one it falls.
const AIR_UP: f64 = 44.0;
const AIR_DOWN: f64 = 12.0;
/// The past begins lower down the meadow: they walk up to the hilltop together, the
/// other one leading and carrying the kite.
pub const PAST_START: f64 = 120.0;
/// Where the other one stops on the hilltop and the kite goes up.
const HILLTOP: f64 = 10.0;
/// The other one waits for him if he falls this far behind.
const LEAD: f64 = 42.0;
/// After this much walking about with the kite (or this long after it went up), the
/// other one stops, sits down in the grass and lies back, and waits for him.
const PLAYED: f64 = 7.0;
const REST_BY: f64 = 14.0;
/// Then the wind dies, and the kite comes down into the grass (0 blowing .. 1 still).
const LULL_RATE: f64 = 0.25;
/// Walking into the edge of the hilltop with the kite up, the wind dies after this long.
const EDGE_PLAYED: f64 = 6.0;
/// Lying still together this long, the wind comes back for them, and lifts the kite.
const CALL_BACK: f64 = 1.2;
/// How close he has to lie to them.
const NEAR: f64 = 26.0;
/// Seconds lying there together before the picture goes dark.
const TOGETHER: f64 = 7.5;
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
/// On the bridge they wait longer: until he is over, if he does not dawdle.
pub const WATCH_BRIDGE: f64 = 4.6;
const WATCH_FADE: f64 = 0.3;
/// However far down, the bridge comes back at least this clearly.
const BRIDGE_CAP: f64 = 0.7;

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
    let stream = |x: f64, half: f64| Stream { x0: x, y0: feet_y(&plain, x), half, lean: STREAM_LEAN };
    Shape {
        open_from: -40.0,
        close_at: CLOSE_AT,
        close_over: CLOSE_OVER,
        streams: vec![stream(STREAM_X, STREAM_HALF), stream(BRIDGE_X, BRIDGE_HALF), stream(BROOK2_X, BROOK2_HALF)],
        extra_trees: vec![Tree { x: PINE_X as i32, y: pine_y as i32, v: 5, tone: 5, rim: 0 }],
        clear: vec![(PINE_X, pine_y, 20.0)],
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
    pub(crate) leg: usize, // 0: to the grass past the brook, 1: into the pine, 2: away (3: the wood)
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
    /// halfway over the footbridge that is no longer there
    Bridge,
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
    /// the wind: wait for it
    Wind,
}

/// The kite fallen in the launch, and the other one fetching it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fetch {
    /// coming down (seconds since)
    Falling(f64),
    /// they walk over to it
    Going,
    /// and kneel to pick it up
    Picking,
    /// and carry it back up to the top, to hold it up again
    Back,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Ground,
    Slot(usize),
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
    /// where it lay at first: a stone lost in the water turns up there again
    pub(crate) home: (f64, f64),
}

/// A stepping stone place in a brook.
pub struct Slot {
    pub x: f64,
    pub y: f64,
    pub filled: bool,
}

const THROW_TIME: f64 = 0.42;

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
    /// the launch: they have let go into the wind (seconds since), and he has to run
    pub air: Option<f64>,
    /// the launch failed: the kite came down in the grass, and they fetch it
    pub fetch: Option<Fetch>,
    pub(crate) yank: f64,
    pub(crate) wind_wait: f64,
    /// he has had the string handed to him once (after that he is never held still)
    pub(crate) handed: bool,
    /// the wind dying at the end of the opening (0 blowing .. 1 still)
    pub lull: f64,
    pub(crate) lull_on: bool,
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
    pub bridge: (f64, f64),
    /// he has come to the last brook and seen the gap
    pub seen_last_brook: bool,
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
        // three stepping stones in each brook; the first one is missing
        let mut slots = Vec::new();
        for x0 in [STREAM_X, BROOK2_X] {
            let (xa, xb) = crossing(world, x0);
            for (i, f) in SLOT_AT.iter().enumerate() {
                let x = (xa + (xb - xa) * f).round();
                slots.push(Slot { x, y: feet_y(world, x), filled: i != 0 });
            }
        }
        let stones = [START_STONE, BRIDGE_STONE]
            .iter()
            .map(|&x| {
                let y = feet_y(world, x) + 1.0;
                Stone { x, y, z: 0.0, at: StoneAt::Ground, home: (x, y) }
            })
            .collect();
        let pine = world.shape.as_ref().unwrap().extra_trees[0];
        ch.slots = slots;
        ch.stones = stones;
        ch.bridge = crossing(world, BRIDGE_X);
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
            air: None,
            fetch: None,
            yank: 0.0,
            wind_wait: 0.0,
            handed: false,
            lull: 0.0,
            lull_on: false,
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
            bridge: (f64::NAN, f64::NAN),
            seen_last_brook: false,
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

    /// Solid ground at x without the remembered bridge: dry land, or a stepping stone.
    fn ground(&self, world: &World, x: f64) -> bool {
        world.water(x, feet_y(world, x)) <= 0.0 || self.slots.iter().any(|s| s.filled && (x - s.x).abs() <= 3.5)
    }

    /// Whether the footbridge is there now: while he remembers it clearly enough.
    pub fn bridge_up(&self) -> bool {
        self.anchor.is_some_and(|a| a.echo == Echo::Bridge) && self.ghost_level() > 0
    }

    /// Solid footing at x: dry ground, a stepping stone, a remembered stone, or the
    /// bridge while it lasts.
    pub fn dry(&self, world: &World, x: f64) -> bool {
        self.ground(world, x)
            || self.bridge_up() && x > self.bridge.0 - 3.0 && x < self.bridge.1 + 3.0
            || self.remembered_slot().is_some_and(|k| (x - self.slots[k].x).abs() <= 3.5)
    }

    /// Whether he can lie down where he is: on the ground, not on a stepping stone out
    /// in the water, a stone or a trunk.
    pub fn can_lie(&self, world: &World, player: &Player) -> bool {
        player.z < 0.5 && world.water(player.x, feet_y(world, player.x)) <= 0.0
    }

    /// In the wood a missing stepping stone comes back while he remembers it.
    pub fn remembered_slot(&self) -> Option<usize> {
        match self.anchor {
            Some(Anchor { echo: Echo::Brook(k), .. }) if self.num == 2 && self.ghost_level() > 0 => Some(k),
            _ => None,
        }
    }

    /// A stepping stone is under foot at slot k: really, or remembered.
    pub fn slot_solid(&self, k: usize) -> bool {
        self.slots[k].filled || self.remembered_slot() == Some(k)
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
                let to = match (0..self.slots.len()).find(|&k| self.slot_solid(k) && (self.slots[k].x - p).abs() <= 3.5) {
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
        if self.num == 2 && self.aim_at_log(player) {
            return;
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
        let launching = self.launch.is_some_and(|lt| lt < HANDED) && !self.kite_up && !self.handed;
        let opening = self.act == Act::Past && (self.t < INTRO || launching);
        if self.act == Act::Cut || opening || self.watching_kite_go() {
            return (0, false, false);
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
                self.update_memory(dt, player, world);
                self.present_t += dt;
                if player.state != State::Lying {
                    self.moved = true;
                }
                if self.num == 1 && player.x > self.slots[GAPS[1]].x - 40.0 {
                    self.seen_last_brook = true;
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
                    // fell short, or the bridge went from under him: a splash, and he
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
        let breeze = (0.1 + 0.06 * (t * 0.21).sin()) * (1.0 - 0.9 * self.lull);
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
        }
        let up = matches!(player.state, State::Standing | State::Walking) && player.jump.is_none() && player.kneel == 0.0;
        self.stalled = if up && (player.x - prev_x).abs() < 1e-3 { self.stalled + dt } else { 0.0 };
    }

    /// The past: the other one stays near him, and lies down when he does.
    fn update_past(&mut self, dt: f64, player: &mut Player, world: &World, flecks: &mut Flecks) {
        if self.t < INTRO || self.launch.is_some_and(|lt| lt < HANDED) && !self.kite_up && !self.handed {
            player.idle = 0.0; // watching
        }
        if player.state == State::Walking {
            self.walked += dt;
        }
        if self.kite_up {
            self.up_t += dt;
        }
        // after flying it a while (sooner if he keeps walking into the edge of the hilltop),
        // the wind dies
        let at_edge = self.stalled > 0.4 && self.at_hill_edge(player);
        let played = (self.walked > PLAYED || self.up_t > REST_BY) && player.state != State::Walking;
        if self.kite_up && !self.lull_on && (played || at_edge && self.up_t > EDGE_PLAYED) {
            self.lull_on = true;
        }
        // lying still together, it comes back for them
        if self.together > CALL_BACK {
            self.lull = (self.lull - 0.35 * dt).max(0.0);
            self.gust(0.6, 0.6);
        } else if self.lull_on {
            self.lull = (self.lull + LULL_RATE * dt).min(1.0);
        }
        if self.lull > 0.5 && !self.resting {
            self.resting = true; // the other one sits down in the grass, and lies back
        }
        player.pace = if self.kite_up { 1.0 } else { STROLL };
        let fetch = self.fetch;
        let kite_x = self.kite.x;
        let c = &mut self.companion;
        c.pace = if self.kite_up { 1.0 } else { STROLL * 0.9 };
        let walking = c.state == State::Walking;
        let toward = |to: f64, from: f64| if (to - from).abs() < 1.0 { 0 } else if to > from { 1 } else { -1 };
        let dx = if !self.kite_up {
            match fetch {
                // after the fallen kite, and back up to the top with it
                Some(Fetch::Going) => toward(kite_x - 4.0, c.x),
                Some(Fetch::Back) => toward(HILLTOP, c.x),
                Some(_) => 0,
                None => {
                    // leading the way up the hill, waiting whenever he falls behind
                    self.waiting = self.launch.is_none() && player.x - c.x > if self.waiting { LEAD - 14.0 } else { LEAD };
                    if self.waiting || c.x <= HILLTOP || self.t < SET_OFF {
                        0
                    } else {
                        -1
                    }
                }
            }
        } else if self.resting {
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
        c.update(dt, dx, world, false);
        if dx == 0 && c.state != State::Walking {
            // waiting or resting, they look at him; otherwise the way he looks
            let at_top = !self.kite_up && c.x <= HILLTOP + 1.0;
            c.facing_right = if self.resting || self.waiting || at_top { player.x >= c.x } else { player.facing_right };
            if fetch == Some(Fetch::Going) {
                c.facing_right = kite_x >= c.x; // to the kite
            }
        }
        if !self.kite_up {
            self.update_launch(dt, player);
        }
        let c = &self.companion;
        for &(x, y, d) in &c.steps {
            flecks.kick(x, y - BESIDE, d, world.sun(x, y) > 0.35);
        }
        let both = player.state == State::Lying && c.state == State::Lying && (player.x - c.x).abs() < NEAR;
        self.together = if both { self.together + dt } else { 0.0 };
        if self.together > TOGETHER || self.up_t > PAST_MAX {
            self.act = Act::Cut;
            self.cut_t = 0.0;
        }
    }

    /// Up against the edge of the hilltop, in the opening.
    fn at_hill_edge(&self, player: &Player) -> bool {
        self.kite_up && (player.x <= PAST_LEFT + 1.0 || player.x >= PAST_RIGHT - 1.0)
    }

    /// At the launch, the string pulled tight between him and the kite in their hands.
    pub fn string_taut(&self, player: &Player) -> bool {
        self.act == Act::Past
            && self.handed
            && !self.kite_up
            && self.air.is_none()
            && self.fetch.is_none()
            && player.x >= self.kite.x + TAUT - 2.0
    }

    /// Up the hill and the launch: the kite under their arm, then held up over their head
    /// while he walks out with the string, let go into the wind, and fetched if it falls.
    fn update_launch(&mut self, dt: f64, player: &mut Player) {
        let c = &mut self.companion;
        let (cx, cy) = (c.x, c.y);
        let side = if c.facing_right { -5.0 } else { 5.0 };
        let gust = self.gust;
        let k = &mut self.kite;
        // fetching it after a fall
        match self.fetch {
            Some(Fetch::Falling(ft)) => {
                let ft = ft + dt;
                k.z = (k.z - (10.0 + 40.0 * ft) * dt).max(0.0);
                k.x += 6.0 * dt; // drifting a little downwind as it comes down
                self.fetch = Some(if k.z <= 0.0 && ft > 0.6 { Fetch::Going } else { Fetch::Falling(ft) });
                return;
            }
            Some(Fetch::Going) => {
                if (cx - (k.x - 4.0)).abs() < 1.5 && c.state != State::Walking {
                    c.kneel = KNEEL_TIME * 2.0; // down to pick it up
                    self.fetch = Some(Fetch::Picking);
                }
                return;
            }
            Some(Fetch::Picking) => {
                if c.kneel < KNEEL_TIME {
                    (k.x, k.y, k.z) = (cx + side, cy - BESIDE + 0.5, 8.0); // in their hands
                }
                if c.kneel == 0.0 {
                    self.fetch = Some(Fetch::Back);
                }
                return;
            }
            Some(Fetch::Back) => {
                (k.x, k.y, k.z) = (cx + side, cy - BESIDE + 0.5, 8.0); // under their arm again
                if cx <= HILLTOP + 1.0 && c.state != State::Walking {
                    self.fetch = None;
                    self.launch = Some(0.0); // and up over their head again
                    self.wind_wait = 0.0;
                }
                return;
            }
            None => {}
        }
        let Some(lt) = self.launch else {
            // the kite under their arm until the top of the hill, at their side
            (k.x, k.y, k.z) = (cx + side, cy - BESIDE + 0.5, 8.0);
            // on top, once he has come up beside them
            if cx <= HILLTOP + 1.0 && c.state != State::Walking && (player.x - cx).abs() < 22.0 {
                self.launch = Some(0.0);
            }
            return;
        };
        let lt = lt + dt;
        self.launch = Some(lt);
        if lt > HANDED {
            self.handed = true;
        }
        if let Some(at) = self.air {
            // let go into the wind: it climbs while he runs with it, and sinks if he does not
            let at = at + dt;
            self.air = Some(at);
            let running = player.vx > 8.0;
            k.z += if running { 18.0 } else { -9.0 } * dt;
            let tx = (cx + player.x) / 2.0 + 10.0;
            k.x += (tx - k.x) * (1.0 - (-1.2 * dt).exp());
            if k.z >= AIR_UP {
                self.air = None;
                self.kite_up = true; // up on the wind, his
                self.walked = 0.0;
                k.state = KiteState::Held;
            } else if k.z <= AIR_DOWN || at > 5.0 {
                self.air = None;
                self.fetch = Some(Fetch::Falling(0.0));
            }
            return;
        }
        // lifted over their head, and held there
        let u = smoothstep(0.0, RAISE, lt);
        (k.x, k.y, k.z) = (cx + side * (1.0 - u), cy - BESIDE + 0.5, 8.0 + 20.0 * u + (lt * 3.0).sin() * u);
        if !self.handed {
            return;
        }
        // the string, as long as it is, holds him
        let reach = k.x + TAUT + 1.0;
        if player.x > reach {
            player.x = reach;
            player.vx = player.vx.min(0.0);
        }
        let taut = player.x >= reach - 3.0;
        // the string tight, the wind comes in a while
        if taut {
            self.wind_wait += dt;
            if self.wind_wait > WIND_AFTER {
                self.gust_peak = self.gust_peak.max(0.7);
                self.gust_hold = self.gust_hold.max(2.4);
                self.wind_wait = WIND_AFTER - WIND_AGAIN;
            }
        }
        // pulling on it with no wind tugs it out of their hands; with the wind, they let go
        let pulling = taut && player.want_dir() > 0;
        self.yank = if pulling && gust < LET_GO_AT { self.yank + dt } else { (self.yank - dt).max(0.0) };
        if self.yank > YANK {
            self.yank = 0.0;
            self.fetch = Some(Fetch::Falling(0.0));
        } else if taut && gust >= LET_GO_AT {
            self.air = Some(0.0);
        }
    }

    /// Afterwards: alone on the same hilltop, the kite far off on the wind.
    fn begin_present(&mut self, player: &mut Player, world: &World) {
        *player = Player::new(0.0, world);
        player.auto_rest = false;
        self.act = Act::Present;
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
            Echo::Bridge => memory_cap(player.x).max(BRIDGE_CAP),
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
        let watch = match self.anchor.map(|a| a.echo) {
            Some(Echo::Bridge) => WATCH_BRIDGE,
            Some(Echo::Brook(_)) if self.num == 2 => crate::wood::WATCH_STONE,
            _ => WATCH,
        };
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
                Echo::Bridge => {
                    let x = (self.bridge.0 + self.bridge.1) / 2.0;
                    (x, feet_y(world, x) - 1.0)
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
        if self.ghost_level() == 0 {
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
        Some(GhostView { x: a.x, y: a.y, pose, right, wet: matches!(a.echo, Echo::Brook(_)), frame: None, alpha: None })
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
                return Some((g, self.ghost_level()));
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
                if !self.kite_up && self.handed {
                    // the launch: out with the string until it is tight, wait for the wind,
                    // and when they let go, run
                    if self.fetch.is_some() {
                        return None;
                    }
                    if self.air.is_some() {
                        return Some((Hint::Toward(1), over.0, over.1 - 8.0));
                    }
                    if !self.string_taut(player) {
                        return Some((Hint::Toward(1), over.0, over.1 - 8.0));
                    }
                    return Some((Hint::Wind, over.0, over.1 - 8.0));
                }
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
                if !self.lull_on && self.stalled > 0.8 && self.at_hill_edge(player) {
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
        } else if x > self.bridge.0 - 50.0 && x < self.bridge.1 + 40.0 {
            Echo::Bridge
        } else {
            Echo::Beside
        }
    }

    fn handle_stones(&mut self, dt: f64, act: bool, lie: bool, player: &mut Player, world: &World, flecks: &mut Flecks) {
        let on_ground = player.jump.is_none() && self.returning.is_none() && matches!(player.state, State::Standing | State::Walking);
        let dir = if player.facing_right { 1.0 } else { -1.0 };
        let on_ground = on_ground && player.z < crate::wood::STONE_H + 1.0; // not up on a trunk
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
                Pending::PutDown if self.held_kite => self.drop_kite(player, world),
                Pending::PickKite => self.take_kite(player),
                Pending::Lift(k) => self.lift_slot(k, player, world),
                Pending::PutDown => {
                    let i = self.stones.iter().position(|s| s.at == StoneAt::Held).unwrap();
                    let (fx, fy) = (player.x + dir * 4.0, player.y);
                    let snug = if self.num == 2 { self.against_log(player.x, dir) } else { None };
                    let (to, tx, ty) = if let Some(sx) = snug {
                        (Target::Ground, sx, feet_y(world, sx) + 1.0) // set against the trunk, to step up on
                    } else if !self.dry(world, player.x + dir * 5.0) {
                        // at the water's edge: into the gap if there is one, else down on the bank
                        match self.slots.iter().position(|s| !s.filled && (s.x - player.x) * dir > 0.0 && (s.x - player.x).abs() < 26.0) {
                            Some(k) => (Target::Slot(k), self.slots[k].x, self.slots[k].y + 1.0),
                            None => (Target::Ground, player.x, player.y + 1.0),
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
        if self.lie_after && player.kneel == 0.0 && self.pending == Pending::None {
            self.lie_after = false;
            if self.can_lie(world, player) {
                player.lie_down(); // the stone set down beside him, he lies down
            }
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
                let lift = if short { 2.0 } else { 9.0 };
                s.z = 4.0 * (1.0 - u) + lift * (u * std::f64::consts::PI).sin();
                s.at = StoneAt::Thrown { t, fx, fy, to, tx, ty };
                if u >= 1.0 {
                    s.z = 0.0;
                    match to {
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
        // a stone left on the bridge goes into the water with it, and the stream
        // brings it back to where it lay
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
        k.flutter = (t * (3.0 + 5.0 * self.gust)).sin() * (0.4 + self.gust);
        match k.state {
            KiteState::Held if self.act == Act::Past && !self.kite_up => {} // in their hands, or fallen
            KiteState::Held => {
                // flying on its string, a little ahead and above
                // as the wind dies at the end of the opening, it comes down in the grass
                let low = self.lull;
                let (tx, ty) = (player.x + 30.0 - 10.0 * low + (t * 0.7).sin() * 4.0 * (1.0 - low), player.y - 22.0 * (1.0 - low));
                let tz = (52.0 + (t * 1.3).sin() * 3.0) * (1.0 - low);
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

    /// The crossings are where the chapter needs them: stones on dry ground before
    /// their brooks, the gaps too wide to jump, the deep stream too wide to jump.
    #[test]
    fn layout() {
        let world = World::shaped(SEED, shape(SEED));
        let player = start_player(&world);
        let ch = Chapter::new(1, &world, &player);
        let (b1, _) = crossing(&world, STREAM_X);
        let (ba, bb) = ch.bridge;
        let (c1, c2) = crossing(&world, BROOK2_X);
        println!("brook {b1:.1}, bridge {ba:.1}..{bb:.1}, last brook {c1:.1}..{c2:.1}");
        assert!(START_STONE < b1 - 10.0 && ch.ground(&world, START_STONE));
        assert!(BRIDGE_STONE < ba - 8.0 && BRIDGE_STONE > ba - 30.0 && ch.ground(&world, BRIDGE_STONE));
        assert!(bb - ba > HOP_REACH + 10.0, "the deep stream must be too wide to jump");
        assert!(bb + 40.0 < ch.slots[GAPS[1]].x - 50.0, "bridge and last brook memories overlap");
        assert!(c2 < END_X - 40.0);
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
