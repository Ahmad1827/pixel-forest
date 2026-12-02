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

// ------------------------------------------------------------------ boy
// All frames share one 17x17 canvas anchored at the feet (x=8, bottom row), so
// switching poses never shifts him. Facing right; left is a mirror around x=8.
pub const BOY_W: i32 = 17;
pub const BOY_H: i32 = 17;
pub const ANCHOR: (f64, f64) = (8.0, 16.0); // feet: bottom-centre of every frame
const OLD_DY: i32 = 3; // resting poses are drawn on a 17x14 grid and dropped into the 17x17 frame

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

/// 3x3 head, top-left at (x, y), facing right: black hair over the back and top.
fn head(s: &mut Canvas, x: i32, y: i32) {
    rect(s, x, y, 3, 3, P::SKIN);
    rect(s, x, y, 3, 1, P::HAIR);
    rect(s, x, y + 1, 1, 2, P::HAIR);
    s.set(x + 3, y, P::HAIR); // a tuft of fringe
}

/// One leg: (knee dx, ankle dx, foot lift, extra knee raise).
type Leg = (i32, i32, i32, i32);

/// Articulated side-view figure facing right, feet on row 16.
/// Hands are (dx, dy) from the shoulder. dy shifts the upper body (positive = lower,
/// for weight and crouches).
fn figure(dy: i32, near: Leg, far: Leg, near_hand: (i32, i32), far_hand: (i32, i32), breathe: i32) -> Canvas {
    let mut s = Canvas::new(BOY_W, BOY_H);
    let cx = 8;
    let hip = (cx, 11 + dy);
    let shoulder = (cx, 6 + dy);

    let leg = |s: &mut Canvas, spec: Leg, col: Rgb| {
        let (kdx, adx, lift, kup) = spec;
        let ankle = (cx + adx, 15 - lift);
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

    arm(&mut s, far_hand, P::SHIRT_DARK); // far side first, half hidden by the body
    leg(&mut s, far, P::PANTS_DARK);
    rect(&mut s, cx - 1, 5 + dy, 3, 5, P::SHIRT);
    rect(&mut s, cx - 1, 10 + dy, 3, 1, P::SHIRT_DARK);
    rect(&mut s, cx - 1, 11 + dy, 3, 1, P::PANTS);
    head(&mut s, cx - 1, 2 + dy);
    leg(&mut s, near, P::PANTS);
    arm(&mut s, near_hand, P::SHIRT_DARK);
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

fn walk_frames() -> Vec<Canvas> {
    (0..8)
        .map(|i| {
            let (near, far) = (STEP[i], STEP[(i + 4) % 8]);
            let dip = if i == 1 || i == 5 { 1 } else { 0 }; // body sinks a pixel as weight lands
            let hand_n = ((-near.1).clamp(-2, 2), 3); // arms counter-swing against the legs
            let hand_f = ((-far.1).clamp(-2, 2), 3);
            figure(dip, near, far, hand_n, hand_f, 0)
        })
        .collect()
}

fn stand(breathe: i32) -> Canvas {
    figure(0, (0, 0, 0, 0), (0, -1, 0, 0), (0, 3), (-1, 3), breathe)
}

fn drop(old: Canvas) -> Canvas {
    let mut s = Canvas::new(BOY_W, BOY_H);
    s.blit(&old, 0, OLD_DY);
    s
}

fn crouch() -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    head(&mut s, 8, 4);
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
    head(&mut s, 6, 6);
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

fn recline() -> Canvas {
    let mut s = Canvas::new(BOY_W, 14);
    head(&mut s, 3, 9);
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
}

pub const POSES: [Pose; 10] = [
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
];

/// Frames for one facing direction: pose -> list of 17x17 canvases (feet at ANCHOR).
pub type BoyFrames = HashMap<Pose, Vec<Canvas>>;

/// [right, left]
pub fn build_boy() -> [BoyFrames; 2] {
    let mut right: BoyFrames = HashMap::new();
    right.insert(Pose::Walk, walk_frames());
    right.insert(Pose::Stand, vec![stand(0), stand(1)]);
    right.insert(Pose::Crouch, vec![drop(crouch())]);
    right.insert(Pose::Sit, vec![drop(sit())]);
    right.insert(Pose::Recline, vec![drop(recline())]);
    right.insert(Pose::Lie, vec![drop(lie(0)), drop(lie(1))]);
    // anticipation: knees bend, arms swing back
    right.insert(Pose::JumpCrouch, vec![figure(2, (2, 0, 0, 0), (1, -1, 0, 0), (-2, 2), (-3, 2), 0)]);
    // take-off / rising: body stretched, arms thrown up, back leg trailing
    right.insert(Pose::JumpRise, vec![figure(-1, (0, 1, 1, 0), (-1, -2, 2, 0), (1, -4), (-1, -3), 0)]);
    // top of the arc and falling: knees tucked, arms out for balance
    right.insert(Pose::JumpFall, vec![figure(0, (2, 1, 2, 1), (1, -1, 2, 1), (2, -1), (-2, -1), 0)]);
    // landing squash: knees absorb it, arms forward
    right.insert(Pose::JumpLand, vec![figure(2, (2, 1, 0, 0), (1, -1, 0, 0), (2, 2), (1, 2), 0)]);
    let left = right.iter().map(|(k, v)| (*k, v.iter().map(Canvas::flipped_h).collect())).collect();
    [right, left]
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
/// lower right because the sun is in the upper left. [stand, lie]
pub fn build_shadows() -> [Canvas; 2] {
    [(11, 4), (20, 5)].map(|(w, h)| {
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
