//! Every sound in the game, made in code at start-up (no files): the wind in the
//! grass and the pines, the brook, birds, his footsteps, splashes, stones, and a slow
//! melancholy piece that plays in the past and comes back when he remembers.
//!
//! Loops are rendered circularly (what runs past the end wraps round to the start)
//! so they repeat without a seam. Everything is mono 16-bit WAV; `main.rs` loads the
//! bytes with macroquad and sets the volumes `Mix` asks for each frame.

use std::f64::consts::TAU;

use crate::chapter::Act;
use crate::render::Game;
use crate::world::smoothstep;

pub const RATE: usize = 44_100;

/// One-shot sounds the game asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    /// a footstep in the grass (variant 0..4)
    Step(u8),
    /// landing from a jump
    Land,
    /// a step in the water
    Wade,
    /// something falling into the brook
    Splash,
    /// a stone set down in a brook or in the grass
    Stone,
    /// a bird somewhere in the meadow (variant 0..3)
    Bird(u8),
}

/// A small fast deterministic noise source.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn noise(&mut self) -> f64 {
        self.next() * 2.0 - 1.0
    }
}

/// Samples as a 16-bit mono WAV file.
pub fn wav(samples: &[f64]) -> Vec<u8> {
    let n = samples.len() as u32;
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    let u32le = |b: &mut Vec<u8>, v: u32| b.extend_from_slice(&v.to_le_bytes());
    let u16le = |b: &mut Vec<u8>, v: u16| b.extend_from_slice(&v.to_le_bytes());
    b.extend_from_slice(b"RIFF");
    u32le(&mut b, 36 + n * 2);
    b.extend_from_slice(b"WAVEfmt ");
    u32le(&mut b, 16);
    u16le(&mut b, 1); // PCM
    u16le(&mut b, 1); // mono
    u32le(&mut b, RATE as u32);
    u32le(&mut b, RATE as u32 * 2);
    u16le(&mut b, 2);
    u16le(&mut b, 16);
    b.extend_from_slice(b"data");
    u32le(&mut b, n * 2);
    for &s in samples {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    b
}

/// Scale so the loudest sample sits at `peak`.
fn normalize(s: &mut [f64], peak: f64) {
    let m = s.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if m > 0.0 {
        s.iter_mut().for_each(|v| *v *= peak / m);
    }
}

/// A one-pole low-pass filter.
struct Lp {
    a: f64,
    y: f64,
}

impl Lp {
    fn new(cutoff: f64) -> Self {
        Lp { a: 1.0 - (-TAU * cutoff / RATE as f64).exp(), y: 0.0 }
    }
    fn run(&mut self, x: f64) -> f64 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

/// Filtered noise for a loop of `secs`, run once round first so the filters have
/// settled, then cross-faded at the seam.
fn noise_loop(secs: f64, seed: u64, mut f: impl FnMut(&mut Rng, f64) -> f64) -> Vec<f64> {
    let n = (secs * RATE as f64) as usize;
    let fade = RATE / 2;
    let mut rng = Rng(seed);
    let mut raw = Vec::with_capacity(n + fade);
    for i in 0..n + fade {
        raw.push(f(&mut rng, i as f64 / RATE as f64));
    }
    let mut out: Vec<f64> = raw[..n].to_vec();
    for i in 0..fade {
        let u = i as f64 / fade as f64;
        out[i] = raw[n + i] * (1.0 - u) + raw[i] * u;
    }
    out
}

/// Wind through grass and pine needles: low rushing air that swells and settles.
pub fn wind() -> Vec<f64> {
    let (mut lo, mut lo2, mut hi) = (Lp::new(380.0), Lp::new(90.0), Lp::new(2400.0));
    let mut hi2 = Lp::new(900.0);
    let secs = 12.0;
    let mut s = noise_loop(secs, 17, |r, t| {
        let w = r.noise();
        let swell = 0.55 + 0.25 * (TAU * t / secs).sin() + 0.2 * (TAU * 3.0 * t / secs + 1.3).sin();
        let body = lo.run(w) - lo2.run(w) * 0.6;
        // the hiss of needles, coming and going in the gusts
        let hiss = (hi.run(w) - hi2.run(w)) * (0.3 + 0.7 * swell * swell);
        body * swell * 1.4 + hiss * 0.35
    });
    normalize(&mut s, 0.7);
    s
}

/// The brook: a bright wash with little bubbles and clucks in it.
pub fn brook() -> Vec<f64> {
    let secs = 6.0;
    let (mut a, mut b) = (Lp::new(3200.0), Lp::new(700.0));
    let mut s = noise_loop(secs, 29, |r, _| {
        let w = r.noise();
        (a.run(w) - b.run(w)) * 0.5
    });
    let n = s.len();
    let mut r = Rng(31);
    for _ in 0..(secs * 30.0) as usize {
        // a bubble: a short rising sine, wrapped round the loop
        let at = (r.next() * n as f64) as usize;
        let f0 = 500.0 + r.next() * 1300.0;
        let len = (0.02 + r.next() * 0.05) * RATE as f64;
        let amp = 0.08 + r.next() * 0.12;
        let mut ph = 0.0;
        for i in 0..len as usize {
            let u = i as f64 / len;
            ph += TAU * f0 * (1.0 + u * 0.8) / RATE as f64;
            s[(at + i) % n] += ph.sin() * amp * (1.0 - u) * (u * 12.0).min(1.0);
        }
    }
    normalize(&mut s, 0.6);
    s
}

/// A bird: a few chirps, each a quick bent whistle.
pub fn bird(variant: u8) -> Vec<f64> {
    let mut r = Rng(101 + variant as u64 * 7);
    let notes = 2 + (r.next() * 4.0) as usize;
    let base = 2600.0 + variant as f64 * 450.0 + r.next() * 300.0;
    let mut out = Vec::new();
    for k in 0..notes {
        let len = (0.05 + r.next() * 0.08) * RATE as f64;
        let (f0, f1) = (base * (0.85 + r.next() * 0.3), base * (1.05 + r.next() * 0.5));
        let mut ph = 0.0;
        for i in 0..len as usize {
            let u = i as f64 / len;
            let f = f0 + (f1 - f0) * (u * TAU * 0.5).sin() + 90.0 * (u * TAU * 6.0).sin();
            ph += TAU * f / RATE as f64;
            out.push(ph.sin() * (u * std::f64::consts::PI).sin().powf(1.5) * 0.5);
        }
        let gap = if k + 1 == notes { 0.05 } else { 0.03 + r.next() * 0.09 };
        out.extend(std::iter::repeat_n(0.0, (gap * RATE as f64) as usize));
    }
    out
}

/// A decaying burst of filtered noise.
fn burst(secs: f64, seed: u64, cut: f64, decay: f64, body_hz: f64, body: f64) -> Vec<f64> {
    let mut r = Rng(seed);
    let (mut lp, mut hp) = (Lp::new(cut), Lp::new(cut * 0.15));
    let n = (secs * RATE as f64) as usize;
    (0..n)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            let w = r.noise();
            let e = (-t * decay).exp() * (t * 900.0).min(1.0);
            (lp.run(w) - hp.run(w)) * e + (TAU * body_hz * t).sin() * body * (-t * decay * 1.5).exp()
        })
        .collect()
}

pub fn step(variant: u8) -> Vec<f64> {
    let mut s = burst(0.11, 7 + variant as u64, 1400.0 + variant as f64 * 260.0, 38.0, 80.0, 0.25);
    normalize(&mut s, 0.5);
    s
}

pub fn land() -> Vec<f64> {
    let mut s = burst(0.22, 77, 1100.0, 20.0, 65.0, 0.5);
    normalize(&mut s, 0.6);
    s
}

pub fn wade() -> Vec<f64> {
    let mut s = burst(0.25, 41, 2600.0, 14.0, 0.0, 0.0);
    normalize(&mut s, 0.45);
    s
}

pub fn splash() -> Vec<f64> {
    let mut s = burst(0.7, 43, 3000.0, 6.0, 0.0, 0.0);
    let mut r = Rng(44);
    let n = s.len();
    for _ in 0..14 {
        let at = (r.next() * n as f64 * 0.7) as usize;
        let f0 = 400.0 + r.next() * 900.0;
        let len = 0.04 * RATE as f64;
        for i in 0..len as usize {
            let u = i as f64 / len;
            if at + i < n {
                s[at + i] += (TAU * f0 * (1.0 + u) * i as f64 / RATE as f64).sin() * 0.25 * (1.0 - u);
            }
        }
    }
    normalize(&mut s, 0.6);
    s
}

pub fn stone() -> Vec<f64> {
    let mut s = burst(0.3, 53, 900.0, 22.0, 140.0, 0.9);
    normalize(&mut s, 0.65);
    s
}

fn midi(n: f64) -> f64 {
    440.0 * 2f64.powf((n - 69.0) / 12.0)
}

/// The music: four slow chords (A minor, F, C, E minor) held like breath, a soft
/// low note under them, and a few music-box notes picked out above, sparse and
/// unhurried. 32 seconds, looping.
pub fn music() -> Vec<f64> {
    let bar = 8.0;
    let chords: [[f64; 4]; 4] = [[57.0, 60.0, 64.0, 45.0], [53.0, 57.0, 60.0, 41.0], [55.0, 60.0, 64.0, 48.0], [55.0, 59.0, 64.0, 40.0]];
    let secs = bar * chords.len() as f64;
    let n = (secs * RATE as f64) as usize;
    let mut s = vec![0.0; n];
    let mut add = |at: f64, len: f64, f: f64, amp: f64, attack: f64, release: f64, pluck: bool| {
        let (a0, total) = ((at * RATE as f64) as usize, ((len + release) * RATE as f64) as usize);
        for i in 0..total {
            let t = i as f64 / RATE as f64;
            let env = if pluck {
                (t * 200.0).min(1.0) * (-t * 1.6).exp()
            } else if t < attack {
                (t / attack).powi(2)
            } else if t < len {
                1.0
            } else {
                (1.0 - (t - len) / release).max(0.0).powi(2)
            };
            // a warm tone: a little detuned pair and a soft octave above
            let v = (TAU * f * t).sin() + 0.6 * (TAU * f * 1.003 * t).sin() + 0.18 * (TAU * f * 2.0 * t).sin();
            let trem = if pluck { 1.0 } else { 0.85 + 0.15 * (TAU * 0.25 * t).sin() };
            s[(a0 + i) % n] += v * env * amp * trem;
        }
    };
    for (k, c) in chords.iter().enumerate() {
        let at = k as f64 * bar;
        for &note in &c[..3] {
            add(at, bar - 1.0, midi(note), 0.1, 2.5, 3.0, false);
        }
        add(at, bar - 0.5, midi(c[3]), 0.12, 1.5, 3.0, false);
    }
    // the melody: a few notes, falling more than rising
    let tune: [(f64, f64); 10] = [
        (1.0, 76.0),
        (3.0, 74.0),
        (4.5, 72.0),
        (9.0, 72.0),
        (11.0, 69.0),
        (17.0, 67.0),
        (19.0, 72.0),
        (20.5, 71.0),
        (25.0, 71.0),
        (27.5, 64.0),
    ];
    for (at, note) in tune {
        add(at, 0.0, midi(note), 0.16, 0.0, 3.5, true);
    }
    // a gentle low-pass so nothing is sharp
    let mut lp = Lp::new(2200.0);
    for _ in 0..2 {
        for v in s.iter_mut() {
            *v = lp.run(*v);
        }
    }
    normalize(&mut s, 0.6);
    s
}

/// The loops' volumes for this frame and the one-shots to play.
#[derive(Default)]
pub struct Mix {
    pub wind: f64,
    pub brook: f64,
    pub music: f64,
    bird_in: f64,
    bird_n: u64,
    step_n: u64,
}

impl Mix {
    pub fn new() -> Self {
        Mix { bird_in: 2.0, ..Default::default() }
    }

    /// Work out the mix from the game, after it has stepped by dt. Returns the
    /// one-shots to start, each with a volume.
    pub fn update(&mut self, g: &Game, dt: f64) -> Vec<(Sfx, f64)> {
        let mut out = Vec::new();
        let ch = &g.chapter;
        let p = &g.player;
        let seen = 1.0 - ch.veil; // sound comes and goes with the picture
        let ease = |cur: &mut f64, to: f64, rate: f64| *cur += (to - *cur) * (1.0 - (-rate * dt).exp());

        let day = g.world.daylight(p.x);
        ease(&mut self.wind, (0.18 + 0.7 * ch.gust) * (0.4 + 0.6 * seen), 3.0);
        let streams = g.world.shape.as_ref().map(|s| s.streams.as_slice()).unwrap_or_default();
        let nearest = streams.iter().map(|st| (p.x - st.x0).abs()).fold(f64::INFINITY, f64::min);
        let near_brook = 1.0 - smoothstep(30.0, 300.0, nearest);
        ease(&mut self.brook, near_brook * 0.75 * seen, 2.0);
        let music = match ch.act {
            Act::Past => 0.65 * seen,
            Act::Cut => 0.65 * (1.0 - ch.veil),
            Act::Present => (ch.warmth() / 0.85).min(1.0) * 0.8 * seen,
        };
        let rate = if music > self.music { 0.7 } else { 0.5 };
        ease(&mut self.music, music, rate);

        // birds in the open meadow, fewer as the wood closes in, none in the dark
        self.bird_in -= dt * day;
        if self.bird_in <= 0.0 && ch.act != Act::Cut {
            self.bird_n += 1;
            let v = (self.bird_n * 2654435761) % 1000;
            self.bird_in = 2.5 + v as f64 / 1000.0 * 7.0;
            out.push((Sfx::Bird((v % 4) as u8), (0.12 + 0.2 * (v % 7) as f64 / 7.0) * day * seen));
        }

        // his feet
        if p.wade > 0.0 {
            for _ in &p.steps {
                out.push((Sfx::Wade, 0.5));
            }
        } else {
            for _ in &p.steps {
                self.step_n += 1;
                out.push((Sfx::Step((self.step_n % 4) as u8), 0.32 + 0.08 * (self.step_n % 3) as f64));
            }
        }
        for e in &p.events {
            if e.kind == crate::player::EventKind::Land && ch.dry(&g.world, e.x) {
                out.push((Sfx::Land, 0.4 + (e.v / 160.0).min(1.0) * 0.3));
            }
        }
        for &s in &ch.sounds {
            out.push((s, 0.8));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sound is finite and within range, and the loops join without a click.
    #[test]
    fn sounds_are_clean() {
        let loops = [("wind", wind()), ("brook", brook()), ("music", music())];
        for (name, s) in &loops {
            assert!(s.iter().all(|v| v.is_finite() && v.abs() <= 1.0), "{name}");
            let jump = (s[0] - s[s.len() - 1]).abs();
            let typical = s.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / s.len() as f64;
            assert!(jump < typical * 8.0 + 0.01, "{name} clicks at the seam: {jump} vs {typical}");
        }
        for s in [step(0), step(3), land(), wade(), splash(), stone(), bird(0), bird(3)] {
            assert!(!s.is_empty() && s.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        }
        let w = wav(&[0.0, 0.5, -0.5]);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(w.len(), 44 + 6);
    }
}
