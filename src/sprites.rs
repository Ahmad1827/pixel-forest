//! Procedural pixel sprites. Hard pixels only, colours from palette.

use std::collections::HashMap;

use crate::canvas::Canvas;
use crate::palette::{self as P, Rgb};

fn hash01(a: &[i64]) -> f64 {
    let mut h: u32 = 0x9E3779B9;
    for &v in a {
        h = (h ^ (v as u32)).wrapping_mul(0x85EBCA6B);
        h ^= h >> 13;
    }
    h = h.wrapping_mul(0xC2B2AE35);
    h ^= h >> 16;
    h as f64 / 4294967296.0
}

/// Smooth value noise in 0..1 (sprite build time only).
fn vnoise(seed: i64, x: f64, y: f64) -> f64 {
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i64, yf as i64);
    let (fx, fy) = (x - xf, y - yf);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (a, b) = (hash01(&[seed, xi, yi]), hash01(&[seed, xi + 1, yi]));
    let (c, d) = (hash01(&[seed, xi, yi + 1]), hash01(&[seed, xi + 1, yi + 1]));
    (a + (b - a) * fx) * (1.0 - fy) + (c + (d - c) * fx) * fy
}

/// Python's round(): halves go to the even neighbour.
#[inline]
fn pyround(v: f64) -> i32 {
    v.round_ties_even() as i32
}

// ---------------------------------------------------------------- trees
// Flat silhouette pines like the painting: a tall narrow spire with a
// sawtooth outline of drooping tiers, chevron needle dashes one shade
// lighter, the right side in shadow. Backlit trees get a bright rim.

/// A hand-painted-looking pine: irregular branch tiers (uneven spacing, each side
/// its own length), a slight lean, bulging foliage clumps, dark gaps under each
/// tier, chevron brush strokes and small light clusters, lit from the upper left.
pub fn pine(w: i32, h: i32, shades: [Rgb; 4], seed: i64, rim: Option<Rgb>, hl: Option<Rgb>) -> Canvas {
    let mut s = Canvas::new(w, h);
    let rnd = |a: &[i64]| {
        let mut v = vec![seed];
        v.extend_from_slice(a);
        hash01(&v)
    };
    let top = 3;
    // irregular tiers: (start row, length, left reach, right reach, centre wobble)
    let mut tiers: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
    let mut ty = top as f64;
    while ty < h as f64 {
        let yi = ty as i64;
        let ln = 5.5 + rnd(&[yi, 1]) * 5.5;
        tiers.push((ty, ln, 0.72 + rnd(&[yi, 2]) * 0.45, 0.72 + rnd(&[yi, 3]) * 0.45, (rnd(&[yi, 4]) - 0.5) * 1.6));
        ty += ln;
    }
    let lean = (rnd(&[9]) - 0.5) * 5.0;
    let mut ti = 0usize;
    for y in 0..h {
        let r = ((y - top) as f64 / (h - top) as f64).max(0.0);
        let cx = (w - 1) as f64 / 2.0 + lean * (1.0 - r).powi(2);
        if y < top {
            // crooked leader
            let nudge = if y == 0 && rnd(&[5]) > 0.5 { 1.0 } else { 0.0 };
            s.set(pyround(cx + nudge), y, shades[1]);
            continue;
        }
        while ti + 1 < tiers.len() && y as f64 >= tiers[ti + 1].0 {
            ti += 1;
        }
        let (y0, ln, kl, kr, wob) = tiers[ti];
        let yi = y as i64;
        let ph = ((y as f64 - y0) / ln).min(1.0);
        let cxt = cx + wob * ph;
        let env = (w as f64 / 2.0 - 0.5) * r.powf(0.88);
        let prof = 0.4 + 0.6 * ph.powf(1.4); // deep notch between tiers
        let bulge = (vnoise(seed, y as f64 / 3.0, 7.0) - 0.5) * 2.6; // lumpy outline
        let hl_ = env * prof * kl + bulge + (rnd(&[yi, 5]) - 0.5) * 1.2;
        let hr_ = env * prof * kr - bulge * 0.6 + (rnd(&[yi, 6]) - 0.5) * 1.2;
        let (lo, hi) = (pyround(cxt - hl_), pyround(cxt + hr_));
        // spiky twigs at the hem of each tier, uneven per side
        if ph > 0.65 {
            for (side, edge, k_) in [(-1i32, lo, kl), (1, hi, kr)] {
                let n_sp = ((ph - 0.65) / 0.35 * 4.0 * k_ * (env / 6.0).min(1.0)) as i32;
                for k in 1..=n_sp {
                    if rnd(&[yi, side as i64, k as i64]) < 0.7 {
                        let col = match rim {
                            Some(rc) if side < 0 => rc,
                            _ => {
                                if side < 0 {
                                    shades[1]
                                } else {
                                    shades[3]
                                }
                            }
                        };
                        s.set(edge + side * k, y + (k > 2) as i32, col);
                    }
                }
            }
        }
        for x in lo..=hi {
            let xi = x as i64;
            if y > h - 1 - (5.0 * rnd(&[xi.div_euclid(2), 11])) as i32 {
                continue; // ragged hanging skirt
            }
            let dx = x as f64 - cxt;
            let a = dx / (if dx < 0.0 { hl_ } else { hr_ }).max(1.0);
            // chevron brush strokes following each branch down and outward
            let band = ((y as f64 - y0 - dx.abs() * (0.45 + 0.2 * rnd(&[ti as i64, 8]))) / ln).rem_euclid(1.0);
            let mut v = 0.16 + 0.36 * a + 0.62 * band.powf(1.4) + 0.1 * r;
            v += (vnoise(seed, x as f64 / 3.0, y as f64 / 1.1) - 0.5) * 0.45; // clumpy strokes
            v += (vnoise(seed + 7, x as f64 / 1.6, y as f64 / 1.6) - 0.5) * 0.22; // fine needle detail
            if ph > 0.82 && a.abs() < 0.75 && rnd(&[xi, yi, 12]) < 0.55 {
                v += 0.35; // dark gap under the tier
            }
            let k = ((v * 3.0) as i64).clamp(0, 3) as usize;
            let mut col = shades[k];
            // small light clusters on the sunny upper-left of each tier
            if a < 0.1 && band < 0.3 && vnoise(seed + 3, x as f64 / 2.0, y as f64 / 2.0) > 0.68 {
                col = shades[0];
                if let (Some(hc), true) = (hl, band < 0.15) {
                    col = hc;
                }
            }
            if let Some(rc) = rim {
                if (x <= lo + 1 + (band < 0.35) as i32 && band < 0.6) || (x >= hi && band < 0.25) {
                    col = rc;
                }
            }
            s.set(x, y, col);
        }
    }
    s
}

pub const TREE_SPECS: [(i32, i32, i64); 6] = [(25, 56, 1), (29, 66, 2), (33, 76, 3), (39, 88, 4), (43, 100, 5), (49, 112, 6)];
pub const NUM_TONES: i32 = P::TONES.len() as i32;
pub const SHAPES: i32 = 3;

/// (size variant, shape, tone, rim)
pub type TreeKey = (i32, i32, i32, i32);

/// trees[(size, shape, tone, rim)]. Each size has SHAPES different trees so neighbours
/// never look stamped. rim: 0 none, 1 backlit (dark body, bright rim).
pub fn build_trees() -> HashMap<TreeKey, Canvas> {
    let mut out = HashMap::new();
    for (v, &(w, h, sd)) in TREE_SPECS.iter().enumerate() {
        let v = v as i32;
        for sh in 0..SHAPES {
            let seed = sd + sh as i64 * 101;
            for t in 1..NUM_TONES {
                let hl = if t == NUM_TONES - 1 { Some(P::Y2) } else { None };
                out.insert((v, sh, t, 0), pine(w, h, P::TONES[t as usize], seed, None, hl));
            }
            out.insert((v, sh, 1, 1), pine(w, h, P::TONES[0], seed + 50, Some(P::Y1), None));
            out.insert((v, sh, 2, 1), pine(w, h, P::TONES[1], seed + 60, Some(P::Y1), None));
        }
    }
    out
}

/// Shadow triangle (relative to the trunk base) cast toward the lower right.
pub fn tree_shadow(w: i32, h: i32) -> [(f64, f64); 3] {
    let b = w as f64 * 0.3;
    [(-b, -1.0), (b, -1.0), (h as f64 * 0.5, h as f64 * 0.22)]
}

pub fn tree_shadows() -> Vec<[(f64, f64); 3]> {
    TREE_SPECS.iter().map(|&(w, h, _)| tree_shadow(w, h)).collect()
}

pub fn build_foreground() -> Vec<Canvas> {
    [(61, 130, 11), (67, 146, 12), (73, 162, 13), (63, 138, 14)]
        .iter()
        .map(|&(w, h, sd)| pine(w, h, P::FG_TONE, sd, None, None))
        .collect()
}

// --------------------------------------------------------------- lighting
// Figures and objects are drawn with key colours (palette::material) and then lit the
// way the trees are: sun from the upper left. An edge open to the upper left steps up
// its ramp, an edge open to the right steps down, and the whole ramp sinks a step for
// each level of shade. Unknown colours are left as they are.

/// How much light falls on a figure: 0 sun, 1 open meadow, 2 shade.
pub const LIGHTS: usize = 3;

pub fn lit(src: &Canvas, light: i32) -> Canvas {
    let mut out = src.clone();
    let solid = |x: i32, y: i32| x >= 0 && y >= 0 && x < src.w && y < src.h && src.get(x, y)[3] != 0;
    for y in 0..src.h {
        for x in 0..src.w {
            let p = src.get(x, y);
            if p[3] == 0 {
                continue;
            }
            let Some((ramp, base)) = P::material([p[0], p[1], p[2]]) else { continue };
            let mut i = base + light;
            if light < 2 && (!solid(x - 1, y) || !solid(x, y - 1)) {
                i -= 1; // catching the sun
            }
            if !solid(x + 1, y) {
                i += 1; // turned away from it
            }
            out.set(x, y, ramp[i.clamp(0, 4) as usize]);
        }
    }
    out
}

// ---------------------------------------------------------------- figures
// All frames of a figure share one canvas anchored at the feet (x=8, bottom row), so
// switching poses never shifts it. Facing right; left is a mirror around x=8.
pub const BOY_W: i32 = 17;
pub const BOY_H: i32 = 17;
pub const ANCHOR: (f64, f64) = (8.0, 16.0); // feet: bottom-centre of every frame
/// The other one: taller, in a long coat. Who they are is left to the player.
pub const ADULT_H: i32 = 22;
pub const ADULT_ANCHOR: (f64, f64) = (8.0, 21.0);
const OLD_DY: i32 = 3; // the boy's resting poses are drawn on a 17x14 grid and dropped into the 17x17 frame

/// Proportions and key colours of a standing figure.
struct Body {
    h: i32,
    head: i32,
    shoulder: i32,
    hip: i32,
    /// rows of coat hanging below the hip
    coat: i32,
    long_hair: bool,
    top: Rgb,
    top_dark: Rgb,
    hair: Rgb,
}

const BOY: Body = Body { h: BOY_H, head: 2, shoulder: 6, hip: 11, coat: 0, long_hair: false, top: P::SHIRT, top_dark: P::SHIRT_DARK, hair: P::HAIR };
const ADULT: Body = Body { h: ADULT_H, head: 3, shoulder: 7, hip: 13, coat: 3, long_hair: true, top: P::COAT, top_dark: P::COAT_DARK, hair: P::HAIR_LIGHT };

fn rect(s: &mut Canvas, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            s.set(xx, yy, c);
        }
    }
}

fn line(s: &mut Canvas, a: (i32, i32), b: (i32, i32), col: Rgb) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
    for i in 0..=n {
        let px = a.0 as f64 + ((b.0 - a.0) * i) as f64 / n as f64;
        let py = a.1 as f64 + ((b.1 - a.1) * i) as f64 / n as f64;
        s.set(pyround(px), pyround(py), col);
    }
}

/// 3x3 head, top-left at (x, y), facing right: hair over the back and top, a tuft of
/// fringe; long hair falls to the shoulder.
fn head(s: &mut Canvas, x: i32, y: i32, hair: Rgb, long: bool) {
    rect(s, x, y, 3, 3, P::SKIN);
    rect(s, x, y, 3, 1, hair);
    rect(s, x, y + 1, 1, 2, hair);
    s.set(x + 3, y, hair);
    if long {
        s.set(x - 1, y + 1, hair);
        s.set(x - 1, y + 2, hair);
        s.set(x - 1, y + 3, hair);
        s.set(x, y + 3, hair);
    }
}

/// One leg: (knee dx, ankle dx, foot lift, extra knee raise).
type Leg = (i32, i32, i32, i32);

/// Articulated side-view figure facing right, feet on the bottom row.
/// Hands are (dx, dy) from the shoulder. dy shifts the upper body (positive = lower,
/// for weight and crouches).
fn figure(b: &Body, dy: i32, near: Leg, far: Leg, near_hand: (i32, i32), far_hand: (i32, i32), breathe: i32) -> Canvas {
    let mut s = Canvas::new(BOY_W, b.h);
    let cx = 8;
    let hip = (cx, b.hip + dy);
    let shoulder = (cx, b.shoulder + dy);
    let foot = b.h - 1;

    let leg = |s: &mut Canvas, spec: Leg, col: Rgb| {
        let (kdx, adx, lift, kup) = spec;
        let ankle = (cx + adx, foot - 1 - lift);
        let knee = (cx + kdx, (hip.1 + ankle.1).div_euclid(2) - kup);
        line(s, hip, knee, col);
        line(s, knee, ankle, col);
        s.set(ankle.0, ankle.1 + 1, P::SHOE);
        s.set(ankle.0 + 1, ankle.1 + 1, P::SHOE);
    };
    let arm = |s: &mut Canvas, hand: (i32, i32), col: Rgb| {
        let end = (shoulder.0 + hand.0, shoulder.1 + hand.1 - breathe);
        line(s, shoulder, end, col);
        s.set(end.0, end.1, P::SKIN);
    };

    arm(&mut s, far_hand, b.top_dark); // far side first, half hidden by the body
    leg(&mut s, far, P::PANTS_DARK);
    rect(&mut s, cx - 1, shoulder.1 - 1, 3, b.hip - b.shoulder, b.top);
    rect(&mut s, cx - 1, hip.1 - 1, 3, 1, b.top_dark);
    rect(&mut s, cx - 1, hip.1, 3, 1, P::PANTS);
    head(&mut s, cx - 1, b.head + dy, b.hair, b.long_hair);
    leg(&mut s, near, P::PANTS);
    if b.coat > 0 {
        // the coat hangs over the thighs and flares a little behind
        rect(&mut s, cx - 1, hip.1 - 1, 3, b.coat, b.top);
        rect(&mut s, cx - 1, hip.1 - 1 + b.coat, 3, 1, b.top_dark);
        s.set(cx - 2, hip.1 - 1 + b.coat, b.top_dark);
    }
    arm(&mut s, near_hand, b.top_dark);
    s
}

/// One leg through a step: (knee dx, ankle dx, lift, knee raise).
const STEP: [Leg; 8] = [
    (1, 2, 0, 0),   // heel strike, leg reaching forward
    (1, 1, 0, 0),   // loading: weight comes onto it
    (0, 0, 0, 0),   // mid-stance: straight under the body
    (0, -1, 0, 0),  // pushing back
    (-1, -2, 0, 0), // toe-off, leg trailing
    (0, -1, 1, 0),  // foot leaves the ground, knee bends
    (1, 0, 2, 1),   // passing: knee forward, foot tucked up
    (1, 2, 1, 0),   // swinging through to reach again
];
/// The longer stride of longer legs.
const STEP_LONG: [Leg; 8] = [(1, 3, 0, 0), (1, 1, 0, 0), (0, 0, 0, 0), (0, -1, 0, 0), (-1, -3, 0, 0), (0, -2, 1, 0), (1, 0, 2, 1), (1, 2, 1, 0)];

/// Leaning into something heavy and pushing it: the upper body tilted forward from the
/// hips, arms straight out in front at chest height, short driving steps with the back
/// leg pushing off.
fn push_frames(b: &Body) -> Vec<Canvas> {
    const DRIVE: [Leg; 4] = [(1, 1, 0, 0), (0, -1, 0, 0), (-1, -3, 0, 0), (0, -1, 1, 1)];
    (0..8)
        .map(|i| {
            let (near, far) = (DRIVE[i / 2], DRIVE[(i / 2 + 2) % 4]);
            let dip = if i % 4 == 1 { 2 } else { 1 };
            let reach = if b.h > BOY_H { 4 } else { 3 };
            let upright = figure(b, dip, near, far, (reach, 1), (reach, 2), 0);
            lean(&upright, b.hip + dip, 0.35)
        })
        .collect()
}

/// The figure leaned forward from the hip row: each row above it shifted forward (to
/// the right) by `k` pixels a row, the legs left as they are.
fn lean(c: &Canvas, hip: i32, k: f64) -> Canvas {
    let mut s = Canvas::new(c.w, c.h);
    for y in 0..c.h {
        let dx = if y < hip { ((hip - y) as f64 * k).round() as i32 } else { 0 };
        for x in 0..c.w {
            let p = c.get(x, y);
            if p[3] > 0 && x + dx < c.w {
                s.set_rgba(x + dx, y, p);
            }
        }
    }
    s
}

fn walk_frames(b: &Body, steps: &[Leg; 8], arm: i32) -> Vec<Canvas> {
    (0..8)
        .map(|i| {
            let (near, far) = (steps[i], steps[(i + 4) % 8]);
            let dip = if i == 1 || i == 5 { 1 } else { 0 }; // body sinks a pixel as weight lands
            let hand_n = ((-near.1).clamp(-2, 2), arm); // arms counter-swing against the legs
            let hand_f = ((-far.1).clamp(-2, 2), arm);
            figure(b, dip, near, far, hand_n, hand_f, 0)
        })
        .collect()
}

fn stand(breathe: i32) -> Canvas {
    figure(&BOY, 0, (0, 0, 0, 0), (0, -1, 0, 0), (0, 3), (-1, 3), breathe)
}

fn drop(old: Canvas) -> Canvas {
    let mut s = Canvas::new(BOY_W, BOY_H);
    s.blit(&old, 0, OLD_DY);
    s
}

fn crouch() -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    head(&mut s, 8, 4, P::HAIR, false);
    rect(&mut s, 8, 7, 3, 4, P::SHIRT);
    rect(&mut s, 8, 10, 3, 1, P::SHIRT_DARK);
    rect(&mut s, 9, 11, 3, 1, P::PANTS); // thighs forward
    rect(&mut s, 11, 12, 1, 1, P::PANTS);
    s.set(8, 11, P::PANTS_DARK);
    s.set(8, 12, P::PANTS_DARK);
    rect(&mut s, 8, 13, 2, 1, P::SHOE);
    rect(&mut s, 11, 13, 2, 1, P::SHOE);
    s.set(10, 9, P::SKIN); // hand on knee
    s
}

fn sit() -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    head(&mut s, 6, 6, P::HAIR, false);
    rect(&mut s, 6, 9, 3, 4, P::SHIRT);
    rect(&mut s, 6, 12, 3, 1, P::SHIRT_DARK);
    rect(&mut s, 9, 12, 5, 1, P::PANTS); // legs stretched out on the grass
    rect(&mut s, 9, 13, 5, 1, P::PANTS_DARK);
    s.set(14, 12, P::SHOE);
    s.set(14, 13, P::SHOE);
    s.set(5, 10, P::SHIRT_DARK); // arm propped behind
    s.set(5, 11, P::SHIRT_DARK);
    s.set(5, 12, P::SKIN);
    s
}

/// Sitting with his knees drawn up and his head down on them, hands at his face;
/// `sob` drops his head and shoulders a pixel.
fn cry(sob: i32) -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    let d = sob;
    // knees drawn up in front of him, feet flat on the grass
    line(&mut s, (7, 12), (10, 9), P::PANTS);
    line(&mut s, (10, 9), (11, 12), P::PANTS_DARK);
    rect(&mut s, 6, 12, 3, 1, P::PANTS);
    rect(&mut s, 6, 13, 3, 1, P::PANTS_DARK);
    rect(&mut s, 11, 13, 2, 1, P::SHOE);
    // his back, rounded forward over them
    rect(&mut s, 5, 9 + d, 2, 3 - d, P::SHIRT);
    rect(&mut s, 6, 8 + d, 2, 1, P::SHIRT);
    s.set(4, 11, P::SHIRT_DARK);
    rect(&mut s, 5, 12, 2, 1, P::SHIRT_DARK);
    // his head bowed down onto his knees, face hidden in his hands
    rect(&mut s, 8, 6 + d, 3, 3, P::SKIN);
    rect(&mut s, 7, 6 + d, 3, 1, P::HAIR);
    rect(&mut s, 7, 7 + d, 1, 2, P::HAIR);
    s.set(10, 6 + d, P::HAIR);
    line(&mut s, (7, 9 + d), (10, 8 + d), P::SHIRT_DARK); // arms up to his face
    rect(&mut s, 10, 8 + d, 1, 2, P::SKIN); // hands over his eyes
    s
}

fn recline() -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    head(&mut s, 3, 9, P::HAIR, false);
    rect(&mut s, 5, 10, 2, 3, P::SHIRT);
    rect(&mut s, 7, 11, 2, 2, P::SHIRT);
    rect(&mut s, 5, 12, 4, 1, P::SHIRT_DARK);
    rect(&mut s, 9, 12, 5, 1, P::PANTS);
    rect(&mut s, 9, 13, 5, 1, P::PANTS_DARK);
    s.set(14, 12, P::SHOE);
    s.set(14, 13, P::SHOE);
    s.set(4, 13, P::SHIRT_DARK); // elbow in the grass
    s
}

/// Lying in the grass like the painting: head on the left, feet to the right.
fn lie(breathe: i32) -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    let y = 9;
    rect(&mut s, 0, y + 1, 2, 2, P::HAIR);
    s.set(1, y, P::HAIR);
    rect(&mut s, 2, y + 1, 1, 2, P::SKIN);
    rect(&mut s, 3, y + 1 - breathe, 5, 3 + breathe, P::SHIRT);
    rect(&mut s, 3, y + 3, 5, 1, P::SHIRT_DARK);
    s.set(5, y + 1 - breathe, P::SKIN); // hand resting on his chest
    rect(&mut s, 8, y + 2, 4, 2, P::PANTS);
    rect(&mut s, 12, y + 3, 2, 2, P::PANTS);
    rect(&mut s, 9, y + 3, 3, 1, P::PANTS_DARK);
    s.set(14, y + 3, P::SHOE);
    s.set(14, y + 4, P::SHOE);
    s
}

/// Walking with a stone held against his chest: the same legs, the body a pixel lower
/// under the weight, both arms wrapped round the stone.
fn carry(dip: i32, near: Leg, far: Leg, breathe: i32) -> Canvas {
    let dy = dip + 1;
    let mut s = figure(&BOY, dy, near, far, (1, 3), (2, 3), breathe);
    // the stone, hugged against his belly (lit with him)
    let y = 8 + dy - breathe;
    for (x, yy, c) in [
        (9, y, P::STONE),
        (10, y, P::STONE),
        (8, y + 1, P::STONE),
        (9, y + 1, P::STONE),
        (10, y + 1, P::STONE),
        (11, y + 1, P::STONE_DARK),
        (8, y + 2, P::STONE),
        (9, y + 2, P::MOSS),
        (10, y + 2, P::STONE_DARK),
        (11, y + 2, P::STONE_DARK),
        (9, y + 3, P::STONE_DARK),
        (10, y + 3, P::STONE_DARK),
    ] {
        s.set(x, yy, c);
    }
    s.set(11, y, P::SKIN); // fingers over the top
    s.set(8, y + 3, P::SKIN); // the other hand underneath
    s
}

/// Holding something light against his chest: arms forward and a little up, no stone.
fn hold(dip: i32, near: Leg, far: Leg, breathe: i32) -> Canvas {
    figure(&BOY, dip, near, far, (2, 1), (1, 2), breathe)
}

fn hold_walk_frames() -> Vec<Canvas> {
    (0..8)
        .map(|i| {
            let dip = if i == 1 || i == 5 { 1 } else { 0 };
            hold(dip, STEP[i], STEP[(i + 4) % 8], 0)
        })
        .collect()
}

fn carry_walk_frames() -> Vec<Canvas> {
    (0..8)
        .map(|i| {
            let dip = if i == 1 || i == 5 { 1 } else { 0 };
            carry(dip, STEP[i], STEP[(i + 4) % 8], 0)
        })
        .collect()
}

// the other one's resting poses, on the full 17x22 canvas (ground is row 21)
fn adult_crouch() -> Canvas {
    let mut s = Canvas::new(BOY_W, ADULT_H);
    head(&mut s, 8, 8, P::HAIR_LIGHT, true);
    rect(&mut s, 8, 11, 3, 6, P::COAT);
    rect(&mut s, 8, 17, 4, 1, P::COAT_DARK);
    rect(&mut s, 10, 18, 3, 1, P::PANTS); // thighs forward
    rect(&mut s, 12, 19, 1, 2, P::PANTS);
    rect(&mut s, 8, 18, 1, 3, P::PANTS_DARK);
    rect(&mut s, 8, 21, 2, 1, P::SHOE);
    rect(&mut s, 12, 21, 2, 1, P::SHOE);
    s.set(11, 15, P::SKIN); // hand on knee
    s
}

/// On hands and knees, facing right: the back flat and level, eight rows above the
/// ground, for him to stand on.
fn adult_stoop() -> Canvas {
    let mut s = Canvas::new(BOY_W, ADULT_H);
    rect(&mut s, 2, 13, 10, 1, P::COAT); // the back, flat
    rect(&mut s, 2, 14, 11, 2, P::COAT_DARK);
    rect(&mut s, 2, 14, 3, 2, P::PANTS); // the hips
    rect(&mut s, 11, 12, 2, 2, P::COAT); // the shoulders, a little higher
    // the head hanging forward and low, below the shoulders, looking at the grass
    rect(&mut s, 13, 14, 3, 3, P::SKIN);
    rect(&mut s, 13, 13, 3, 1, P::HAIR_LIGHT);
    rect(&mut s, 13, 14, 1, 3, P::HAIR_LIGHT);
    s.set(16, 15, P::HAIR_LIGHT); // hair falling forward
    rect(&mut s, 12, 16, 1, 5, P::COAT_DARK); // arm, straight down
    rect(&mut s, 12, 21, 2, 1, P::SKIN); // hand flat on the grass
    rect(&mut s, 2, 16, 2, 3, P::PANTS); // thigh, down to the knee
    rect(&mut s, 2, 19, 2, 2, P::PANTS_DARK);
    rect(&mut s, 0, 21, 4, 1, P::PANTS_DARK); // shin along the ground
    s.set(0, 20, P::SHOE);
    s
}

/// Kneeling on one knee beside him (he sits to the right), leaning in, the near arm
/// round his back; `b` breathes.
fn adult_hold(b: i32) -> Canvas {
    let mut s = Canvas::new(BOY_W, ADULT_H);
    // the knee down on the grass, the shin back along it; the other foot flat in front
    rect(&mut s, 2, 21, 6, 1, P::PANTS_DARK);
    rect(&mut s, 6, 18, 2, 3, P::PANTS);
    rect(&mut s, 8, 17, 3, 1, P::PANTS); // the thigh, forward to the raised knee
    rect(&mut s, 10, 18, 1, 3, P::PANTS_DARK);
    rect(&mut s, 10, 21, 2, 1, P::SHOE);
    s.set(1, 21, P::SHOE);
    // the coat, leaning in toward him
    rect(&mut s, 6, 12 + b, 3, 6 - b, P::COAT);
    rect(&mut s, 7, 10 + b, 3, 2, P::COAT);
    rect(&mut s, 5, 16, 2, 2, P::COAT_DARK);
    head(&mut s, 9, 7 + b, P::HAIR_LIGHT, true); // head bent toward him
    // the arm, round his back: down from the shoulder and across it, the hand resting
    // on him
    line(&mut s, (9, 11 + b), (12, 15), P::COAT_DARK);
    line(&mut s, (12, 15), (13, 17), P::COAT_DARK);
    rect(&mut s, 13, 17, 2, 1, P::SKIN);
    s
}

fn adult_sit() -> Canvas {
    let mut s = Canvas::new(BOY_W, ADULT_H);
    head(&mut s, 6, 10, P::HAIR_LIGHT, true);
    rect(&mut s, 6, 13, 3, 6, P::COAT);
    rect(&mut s, 6, 19, 5, 1, P::COAT_DARK); // the coat spread on the grass
    rect(&mut s, 9, 20, 7, 1, P::PANTS);
    rect(&mut s, 9, 21, 7, 1, P::PANTS_DARK);
    s.set(16, 20, P::SHOE);
    s.set(16, 21, P::SHOE);
    for y in 14..=17 {
        s.set(5, y, P::COAT_DARK); // arm propped behind
    }
    s.set(4, 18, P::COAT_DARK);
    s.set(4, 19, P::SKIN);
    s
}

fn adult_recline() -> Canvas {
    let mut s = Canvas::new(BOY_W, ADULT_H);
    head(&mut s, 3, 15, P::HAIR_LIGHT, true);
    rect(&mut s, 5, 16, 3, 4, P::COAT);
    rect(&mut s, 8, 17, 3, 3, P::COAT);
    rect(&mut s, 5, 20, 6, 1, P::COAT_DARK);
    rect(&mut s, 11, 20, 5, 1, P::PANTS);
    rect(&mut s, 11, 21, 5, 1, P::PANTS_DARK);
    s.set(16, 20, P::SHOE);
    s.set(16, 21, P::SHOE);
    s.set(3, 20, P::COAT_DARK); // elbow in the grass
    s.set(3, 21, P::SKIN);
    s
}

fn adult_lie(breathe: i32) -> Canvas {
    let mut s = Canvas::new(BOY_W, ADULT_H);
    let y = 17;
    rect(&mut s, 0, y + 1, 2, 3, P::HAIR_LIGHT); // hair spread in the grass
    s.set(1, y, P::HAIR_LIGHT);
    rect(&mut s, 2, y + 1, 1, 2, P::SKIN);
    rect(&mut s, 3, y + 1 - breathe, 7, 3 + breathe, P::COAT);
    rect(&mut s, 3, y + 3, 7, 1, P::COAT_DARK);
    s.set(6, y + 1 - breathe, P::SKIN); // a hand on the chest
    rect(&mut s, 10, y + 2, 4, 2, P::PANTS);
    rect(&mut s, 14, y + 3, 2, 2, P::PANTS);
    rect(&mut s, 11, y + 3, 3, 1, P::PANTS_DARK);
    s.set(16, y + 3, P::SHOE);
    s.set(16, y + 4, P::SHOE);
    s
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    Walk,
    Stand,
    Crouch,
    Sit,
    Recline,
    Lie,
    JumpCrouch,
    JumpRise,
    JumpFall,
    JumpLand,
    CarryWalk,
    CarryStand,
    /// holding the kite against him, arms round it (the kite is drawn on its own)
    HoldWalk,
    HoldStand,
    /// on tiptoe, both arms stretched up after something
    Reach,
    /// (the other one) down on hands and knees, back flat, for him to climb on
    Stoop,
    /// leaning into a boulder, both hands on it, pushing
    Push,
    /// (the boy) sitting hunched over his knees, head down, crying
    Cry,
    /// (the other one) kneeling beside him, leaning in, an arm round his back
    Hold,
}

pub const POSES: [Pose; 17] = [
    Pose::Walk,
    Pose::Stand,
    Pose::Crouch,
    Pose::Sit,
    Pose::Recline,
    Pose::Lie,
    Pose::JumpCrouch,
    Pose::JumpRise,
    Pose::JumpFall,
    Pose::JumpLand,
    Pose::CarryWalk,
    Pose::CarryStand,
    Pose::HoldWalk,
    Pose::HoldStand,
    Pose::Reach,
    Pose::Push,
    Pose::Cry,
];
/// The poses the other one has.
pub const ADULT_POSES: [Pose; 9] =
    [Pose::Walk, Pose::Stand, Pose::Crouch, Pose::Sit, Pose::Recline, Pose::Lie, Pose::Stoop, Pose::Push, Pose::Hold];

/// Frames for one facing direction and light: pose -> list of canvases (feet at the anchor).
pub type BoyFrames = HashMap<Pose, Vec<Canvas>>;

/// Index into a lit frame set.
pub fn lit_index(right: bool, light: u8) -> usize {
    (!right) as usize * LIGHTS + light as usize
}

/// Mirror the right-facing key frames, then light both sides at every light level
/// (after mirroring: the sun stays in the upper left whichever way he faces).
fn lit_set(right: BoyFrames) -> Vec<BoyFrames> {
    let left: BoyFrames = right.iter().map(|(k, v)| (*k, v.iter().map(Canvas::flipped_h).collect())).collect();
    let mut out = Vec::new();
    for side in [&right, &left] {
        for l in 0..LIGHTS {
            out.push(side.iter().map(|(k, v)| (*k, v.iter().map(|c| lit(c, l as i32)).collect())).collect());
        }
    }
    out
}

/// The boy's frames, indexed by `lit_index`.
pub fn build_boy() -> Vec<BoyFrames> {
    let mut right: BoyFrames = HashMap::new();
    right.insert(Pose::Walk, walk_frames(&BOY, &STEP, 3));
    right.insert(Pose::Stand, vec![stand(0), stand(1)]);
    right.insert(Pose::Crouch, vec![drop(crouch())]);
    right.insert(Pose::Sit, vec![drop(sit())]);
    right.insert(Pose::Recline, vec![drop(recline())]);
    right.insert(Pose::Lie, vec![drop(lie(0)), drop(lie(1))]);
    // anticipation: knees bend, arms swing back
    right.insert(Pose::JumpCrouch, vec![figure(&BOY, 2, (2, 0, 0, 0), (1, -1, 0, 0), (-2, 2), (-3, 2), 0)]);
    // take-off / rising: body stretched, arms thrown up, back leg trailing
    right.insert(Pose::JumpRise, vec![figure(&BOY, -1, (0, 1, 1, 0), (-1, -2, 2, 0), (1, -4), (-1, -3), 0)]);
    // top of the arc and falling: knees tucked, arms out for balance
    right.insert(Pose::JumpFall, vec![figure(&BOY, 0, (2, 1, 2, 1), (1, -1, 2, 1), (2, -1), (-2, -1), 0)]);
    // landing squash: knees absorb it, arms forward
    right.insert(Pose::JumpLand, vec![figure(&BOY, 2, (2, 1, 0, 0), (1, -1, 0, 0), (2, 2), (1, 2), 0)]);
    right.insert(Pose::CarryWalk, carry_walk_frames());
    let still = (0, 0, 0, 0);
    right.insert(Pose::CarryStand, vec![carry(0, still, (0, -1, 0, 0), 0), carry(0, still, (0, -1, 0, 0), 1)]);
    right.insert(Pose::HoldWalk, hold_walk_frames());
    right.insert(Pose::HoldStand, vec![hold(0, still, (0, -1, 0, 0), 0), hold(0, still, (0, -1, 0, 0), 1)]);
    // reaching after something: up on his toes, arms high (two frames: stretch, strain)
    right.insert(
        Pose::Reach,
        vec![
            figure(&BOY, -1, (0, 0, 1, 0), (0, -1, 1, 0), (1, -5), (2, -5), 0),
            figure(&BOY, -1, (0, 0, 1, 0), (0, -1, 1, 0), (2, -5), (1, -5), 0),
        ],
    );
    right.insert(Pose::Push, push_frames(&BOY));
    // crying: hunched over his knees, head down, his shoulders heaving (two frames)
    right.insert(Pose::Cry, vec![drop(cry(0)), drop(cry(1))]);
    lit_set(right)
}

/// The other one's frames, indexed by `lit_index`.
pub fn build_adult() -> Vec<BoyFrames> {
    let mut right: BoyFrames = HashMap::new();
    right.insert(Pose::Walk, walk_frames(&ADULT, &STEP_LONG, 5));
    let stand = |b| figure(&ADULT, 0, (0, 0, 0, 0), (0, -1, 0, 0), (0, 5), (-1, 5), b);
    right.insert(Pose::Stand, vec![stand(0), stand(1)]);
    right.insert(Pose::Crouch, vec![adult_crouch()]);
    right.insert(Pose::Stoop, vec![adult_stoop()]);
    right.insert(Pose::Push, push_frames(&ADULT));
    right.insert(Pose::Hold, vec![adult_hold(0), adult_hold(1)]);
    right.insert(Pose::Sit, vec![adult_sit()]);
    right.insert(Pose::Recline, vec![adult_recline()]);
    right.insert(Pose::Lie, vec![adult_lie(0), adult_lie(1)]);
    lit_set(right)
}

/// How much of a remembered figure shows.
pub const GHOST_LEVELS: u8 = 4;

/// The poses the other one is remembered in.
pub const GHOST_POSES: [Pose; 7] = [Pose::Lie, Pose::Stand, Pose::Crouch, Pose::Sit, Pose::Recline, Pose::Walk, Pose::Push];

/// The other one as he remembers them: in the sun, with only `level` quarters of the
/// pixels there (ordered dither). [(facing right, level, pose, frame)]
pub fn build_ghosts(adult: &[BoyFrames]) -> HashMap<(bool, u8, Pose, usize), Canvas> {
    let mut out = HashMap::new();
    for right in [true, false] {
        for pose in GHOST_POSES {
        for (i, c) in adult[lit_index(right, 0)][&pose].iter().enumerate() {
            for level in 1..=GHOST_LEVELS {
                let mut g = c.clone();
                for y in 0..g.h {
                    for x in 0..g.w {
                        if crate::lighting::bayer(x as i64, y as i64) >= level as f32 / GHOST_LEVELS as f32 {
                            g.set_rgba(x, y, [0, 0, 0, 0]);
                        }
                    }
                }
                out.insert((right, level, pose, i), g);
            }
        }
        }
    }
    out
}

// --------------------------------------------------------------- grass tufts
/// A small clump of 3 grass blades (7x6). bend -1/0/1 tilts the blade tips.
fn tuft(cols: (Rgb, Rgb), bend: i32, seed: i32) -> Canvas {
    let mut s = Canvas::new(7, 6);
    let blades = [(1, 4 + seed % 2), (3, 5 + (seed % 3 == 0) as i32), (5, 3 + seed % 2)];
    for (bx, hgt) in blades {
        for k in 0..hgt {
            let mut lean = if k >= hgt - 2 { bend } else { 0 };
            if k == hgt - 1 && bend != 0 {
                lean = if hgt > 4 { bend * 2 } else { bend };
            }
            let col = if k >= hgt - 2 { cols.0 } else { cols.1 };
            s.set(bx + lean, 5 - k, col);
        }
    }
    s
}

/// tufts[(tone, bend, variant)]; tone 0 sunlit, 1 shade.
pub type TuftKey = (i32, i32, i32);

pub fn build_tufts() -> HashMap<TuftKey, Canvas> {
    let tones = [(P::Y1, P::M2), (P::M2, P::M1)];
    let mut out = HashMap::new();
    for t in 0..2 {
        for b in -1..=1 {
            for v in 0..3 {
                out.insert((t, b, v), tuft(tones[t as usize], b, v));
            }
        }
    }
    out
}

/// Soft two-tone contact shadows (game-pixel ellipses), stretched toward the
/// lower right because the sun is in the upper left. [stand, lie, the other one lying]
pub fn build_shadows() -> [Canvas; 3] {
    [(11, 4), (20, 5), (23, 5)].map(|(w, h)| {
        let mut s = Canvas::new(w, h);
        let (wf, hf) = (w as f64, h as f64);
        for y in 0..h {
            for x in 0..w {
                let d = ((x as f64 - wf / 2.0 + 0.5 - wf * 0.08) / (wf / 2.0)).powi(2)
                    + ((y as f64 - hf / 2.0 + 0.5) / (hf / 2.0)).powi(2);
                if d <= 0.45 {
                    s.set_rgba(x, y, [P::BG0[0], P::BG0[1], P::BG0[2], 150]);
                } else if d <= 1.0 {
                    s.set_rgba(x, y, [P::BG0[0], P::BG0[1], P::BG0[2], 80]);
                }
            }
        }
        s
    })
}

// ------------------------------------------------------------------ stones
/// A weathered stone lit from the upper left: rounded, moss on its sunny shoulder,
/// darker underneath and on the right.
pub fn rock(w: i32, h: i32) -> Canvas {
    let mut s = Canvas::new(w, h);
    for y in 0..h {
        let (l, r) = match y {
            0 if w >= 4 => (1, 1 + (w >= 6) as i32),
            _ if y == h - 1 && w >= 5 => (1, 0),
            _ => (0, 0),
        };
        for x in l..w - r {
            let col = if y == h - 1 || (x == w - 1 - r && y > 0) {
                P::STONE_DARK
            } else if y == 0 && w >= 5 && x < l + (w + 2) / 4 {
                P::MOSS
            } else {
                P::STONE
            };
            s.set(x, y, col);
        }
    }
    lit(&s, 1)
}

/// The flat stepping stone in the brook (wet underside).
pub fn stepping_stone() -> Canvas {
    let mut s = rock(7, 4);
    for x in 1..7 {
        s.set(x, 3, P::D1);
    }
    s
}

// --------------------------------------------------------------------- kite
/// The kite, 11x12, leaning -1/0/1 with the wind: the same red as his shirt, lit half
/// left, shaded half right. Worn: years later, faded, with a tear in the shaded half.
pub fn kite(tilt: i32, worn: bool) -> Canvas {
    let mut s = Canvas::new(11, 12);
    for r in 0..12 {
        let half = if r <= 4 { r as f64 } else { 4.0 - (r - 4) as f64 * 4.0 / 7.5 };
        let half = half.round_ties_even() as i32;
        let shift = ((tilt * (r - 5)) as f64 / 4.0).round_ties_even() as i32;
        let c = 5 - shift;
        for x in c - half..=c + half {
            let col = if x < c || (x == c && r < 5) { P::SHIRT } else { P::SHIRT_DARK };
            s.set(x, r, col);
        }
        if worn && (4..=6).contains(&r) {
            // the tear: a ragged notch, the spar showing through
            let notch = c + half - (r == 5) as i32;
            s.set_rgba(notch, r, [0, 0, 0, 0]);
            if r == 5 {
                s.set_rgba(notch + 1, r, [0, 0, 0, 0]);
                s.set(notch - 1, r, P::SHOE);
            }
        }
    }
    lit(&s, if worn { 1 } else { 0 })
}

/// The worn kite held in his arms, upright and a little turned (7x9).
pub fn kite_held() -> Canvas {
    let mut s = Canvas::new(7, 9);
    let rows: [(i32, i32); 9] = [(3, 3), (2, 4), (1, 5), (0, 6), (0, 6), (1, 5), (2, 4), (2, 4), (3, 3)];
    for (r, &(a, b)) in rows.iter().enumerate() {
        for x in a..=b {
            let col = if x < 3 || (x == 3 && r < 3) { P::SHIRT } else { P::SHIRT_DARK };
            s.set(x, r as i32, col);
        }
    }
    s.set(3, 3, P::SHOE); // where the spars cross
    s.set_rgba(5, 4, [0, 0, 0, 0]); // the tear
    s.set(4, 4, P::SHOE);
    lit(&s, 1)
}

/// The kite lying in the grass, seen from above at a slant (only ever the worn one).
pub fn kite_flat() -> Canvas {
    let mut s = Canvas::new(9, 3);
    for x in 3..6 {
        s.set(x, 0, P::SHIRT);
    }
    for x in 0..9 {
        s.set(x, 1, if x == 3 { P::SHOE } else if x < 3 { P::SHIRT } else { P::SHIRT_DARK });
    }
    for x in 3..7 {
        s.set(x, 2, P::SHIRT_DARK);
    }
    s.set_rgba(6, 1, [0, 0, 0, 0]); // the tear
    lit(&s, 1)
}

/// Its shadow on the ground.
pub fn kite_shadow() -> Canvas {
    let mut s = Canvas::new(5, 3);
    let c = [P::BG0[0], P::BG0[1], P::BG0[2], 255];
    s.set_rgba(2, 0, c);
    for x in 0..5 {
        s.set_rgba(x, 1, c);
    }
    s.set_rgba(2, 2, c);
    s
}
