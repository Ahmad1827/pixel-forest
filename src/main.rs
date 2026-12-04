//! Pixel Forest — Chapter 1, the Meadow.
//!
//! A/D or left/right arrows to walk, Space / W / Up to jump, E / S / Down to pick
//! something up or put it down. C lies down in the grass (and gets up again).
//! F11 fullscreen. F12 screenshot. M mutes. Esc quits. When the chapter has faded out, any
//! key starts it again.
//!
//! `pixel-forest [seed]`. Environment: PF_SCALE=n sets the starting window scale,
//! `--chapter 2` or PF_CHAPTER=2 starts in the wood,
//! PF_DEMO=1 plays the chapter by itself and saves screenshots to shots/.

use std::collections::HashMap;

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::prelude::*;

use pixel_forest::canvas::Canvas;
use pixel_forest::chapter;
use pixel_forest::demo::Autopilot;
use pixel_forest::palette as P;
use pixel_forest::render::{Draw, Game, Layer, Sprite, CH, CW};
use pixel_forest::sound::{self as S, Mix, Sfx};
use pixel_forest::world::{VIEW_H, VIEW_W};

fn start_scale() -> i32 {
    std::env::var("PF_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(2).max(1)
}

/// `--chapter 2` (or PF_CHAPTER=2) starts in the wood.
fn start_chapter() -> u8 {
    let args: Vec<String> = std::env::args().collect();
    let arg = args.iter().position(|a| a == "--chapter").and_then(|i| args.get(i + 1)).cloned();
    arg.or_else(|| std::env::var("PF_CHAPTER").ok()).and_then(|v| v.parse().ok()).filter(|&n| n == 1 || n == 2).unwrap_or(1)
}

fn window_conf() -> Conf {
    let s = start_scale();
    Conf {
        window_title: "Pixel Forest".to_owned(),
        window_width: VIEW_W * s,
        window_height: VIEW_H * s,
        window_resizable: true,
        high_dpi: true, // draw in physical pixels so the integer scaling stays exact
        ..Default::default()
    }
}

fn texture(c: &Canvas) -> Texture2D {
    let t = Texture2D::from_rgba8(c.w as u16, c.h as u16, c.bytes());
    t.set_filter(FilterMode::Nearest);
    t
}

fn rgba(c: P::Rgb, a: u8) -> Color {
    Color::from_rgba(c[0], c[1], c[2], a)
}

/// The game's sounds, made in code and handed to the mixer.
struct Sounds {
    wind: Sound,
    brook: Sound,
    music: Sound,
    steps: Vec<Sound>,
    birds: Vec<Sound>,
    land: Sound,
    wade: Sound,
    splash: Sound,
    stone: Sound,
}

impl Sounds {
    async fn new() -> Option<Self> {
        async fn load(s: Vec<f64>) -> Option<Sound> {
            load_sound_from_bytes(&S::wav(&s)).await.ok()
        }
        let mut steps = Vec::new();
        for v in 0..4 {
            steps.push(load(S::step(v)).await?);
        }
        let mut birds = Vec::new();
        for v in 0..4 {
            birds.push(load(S::bird(v)).await?);
        }
        let s = Sounds {
            wind: load(S::wind()).await?,
            brook: load(S::brook()).await?,
            music: load(S::music()).await?,
            steps,
            birds,
            land: load(S::land()).await?,
            wade: load(S::wade()).await?,
            splash: load(S::splash()).await?,
            stone: load(S::stone()).await?,
        };
        for l in [&s.wind, &s.brook, &s.music] {
            play_sound(l, PlaySoundParams { looped: true, volume: 0.0 });
        }
        Some(s)
    }

    fn play(&self, sfx: Sfx, volume: f64) {
        let s = match sfx {
            Sfx::Step(v) => &self.steps[v as usize % 4],
            Sfx::Bird(v) => &self.birds[v as usize % 4],
            Sfx::Land => &self.land,
            Sfx::Wade => &self.wade,
            Sfx::Splash => &self.splash,
            Sfx::Stone => &self.stone,
        };
        play_sound(s, PlaySoundParams { looped: false, volume: volume as f32 });
    }

    fn levels(&self, mix: &Mix, master: f64) {
        set_sound_volume(&self.wind, (mix.wind * master) as f32);
        set_sound_volume(&self.brook, (mix.brook * master) as f32);
        set_sound_volume(&self.music, (mix.music * master) as f32);
    }
}

/// The ground layer covers every pixel it is drawn on: drawing it without blending
/// saves the software renderer (WSL, VMs) a read and a mix per pixel.
fn opaque_material() -> Option<Material> {
    const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    varying lowp vec2 uv;
    uniform mat4 Model;
    uniform mat4 Projection;
    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        uv = texcoord;
    }"#;
    const FRAGMENT: &str = r#"#version 100
    varying lowp vec2 uv;
    uniform sampler2D Texture;
    void main() {
        gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
    }"#;
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT }, MaterialParams::default()).ok()
}

fn save_shot(game: &Game, frame: &pixel_forest::render::Frame, w: i32, h: i32, path: &str) {
    let _ = std::fs::create_dir_all("shots");
    game.paint(frame, w, h).save_png(path);
}

#[macroquad::main(window_conf)]
async fn main() {
    let demo = std::env::var("PF_DEMO").as_deref() == Ok("1");
    let seed: i64 = std::env::args()
        .nth(1)
        .filter(|a| a != "--chapter")
        .and_then(|a| a.parse().ok())
        .unwrap_or(chapter::SEED);
    let mut game = Game::new(seed, start_chapter());
    let mut pilot = Autopilot::new();

    // every sprite drawn at screen resolution becomes a texture once
    let tex: HashMap<Sprite, Texture2D> = game.all_sprites().into_iter().map(|sp| (sp, texture(game.sprite(sp)))).collect();
    let back_tex = texture(&game.back);
    let front_tex = texture(&game.front);
    let veil_tex = texture(&game.veil);
    let vignette_tex = texture(&game.vignette);
    let dark_tex = texture(&game.dark);

    let opaque = opaque_material();
    let sounds = Sounds::new().await;
    let mut mix = Mix::new();
    let mut muted = false;

    let mut dt = 1.0 / 60.0;
    let mut fullscreen = false;
    // PF_FPS=1 prints the average and worst frame time every two seconds
    let fps = std::env::var("PF_FPS").as_deref() == Ok("1");
    let (mut fps_t, mut fps_n, mut fps_worst) = (0.0f64, 0u32, 0.0f64);
    loop {
        // smoothed frame time: raw frame times jitter, which would make motion uneven
        let raw = (get_frame_time() as f64).clamp(0.0, 0.05); // the clock can step backwards (e.g. on WSL)
        dt = if game.t == 0.0 { raw.max(1e-4) } else { dt + (raw - dt) * 0.1 };
        game.t += dt;
        let t = game.t;
        if fps {
            let raw = get_frame_time() as f64;
            fps_t += raw;
            fps_n += 1;
            fps_worst = fps_worst.max(raw);
            if fps_t > 2.0 {
                println!("frame: {:.1} ms average, {:.1} ms worst", fps_t * 1000.0 / fps_n as f64, fps_worst * 1000.0);
                (fps_t, fps_n, fps_worst) = (0.0, 0, 0.0);
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
            if !fullscreen {
                let s = start_scale() as f32;
                request_new_screen_size(VIEW_W as f32 * s, VIEW_H as f32 * s);
            }
        }
        if game.chapter.ended && game.chapter.num == 2 && !demo && get_last_key_pressed().is_some() {
            game.restart();
        }
        let (dx, jump, act, lie) = if demo {
            pilot.input(&game)
        } else {
            let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
            let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
            let jump = [KeyCode::Space, KeyCode::W, KeyCode::Up].iter().any(|k| is_key_pressed(*k));
            let act = [KeyCode::E, KeyCode::S, KeyCode::Down].iter().any(|k| is_key_pressed(*k));
            let lie = is_key_pressed(KeyCode::C);
            (right as i32 - left as i32, jump, act, lie)
        };

        // The camera eases after him. The world is drawn on its pixel grid and shifted by the
        // camera's fractional offset at screen resolution; the walker, grass, flecks and motes
        // are placed at exact screen positions. Nothing ever snaps in whole game pixels.
        game.step(dt, dx, jump, act, lie);
        if is_key_pressed(KeyCode::M) {
            muted = !muted;
        }
        let oneshots = mix.update(&game, dt);
        if let Some(snd) = &sounds {
            let master = if muted { 0.0 } else { 1.0 };
            snd.levels(&mix, master);
            if !muted {
                for (sfx, v) in oneshots {
                    snd.play(sfx, v);
                }
            }
        }
        game.render_layers();
        back_tex.update_from_bytes(CW as u32, CH as u32, game.back.bytes());
        front_tex.update_from_bytes(CW as u32, CH as u32, game.front.bytes());
        if game.chapter.veil > 0.0 {
            veil_tex.update_from_bytes(CW as u32, CH as u32, game.veil.bytes());
        }
        if game.chapter.wood.is_some() {
            dark_tex.update_from_bytes(CW as u32, CH as u32, game.dark.bytes());
        }
        if game.chapter.warmth() > 0.0 {
            vignette_tex.update_from_bytes(CW as u32, CH as u32, game.vignette.bytes());
        }

        // physical framebuffer pixels, so integer scaling stays exact on high-DPI screens
        let dpi = screen_dpi_scale();
        let (ww, wh) = ((screen_width() * dpi).round() as i32, (screen_height() * dpi).round() as i32);
        set_camera(&Camera2D {
            zoom: vec2(2.0 / ww as f32, 2.0 / wh as f32),
            target: vec2(ww as f32 / 2.0, wh as f32 / 2.0),
            ..Default::default()
        });
        let frame = game.compose(ww, wh);
        clear_background(rgba(P::INK, 255));
        for d in &frame.draws {
            match *d {
                Draw::Layer { layer, x, y, w, h, rows } => {
                    let t = match layer {
                        Layer::Back => &back_tex,
                        Layer::Front => &front_tex,
                        Layer::Veil => &veil_tex,
                        Layer::Vignette => &vignette_tex,
                        Layer::Dark => &dark_tex,
                    };
                    // only the band that has anything in it: the software renderer pays per pixel
                    let k = h as f32 / CH as f32;
                    let solid = layer == Layer::Back && opaque.is_some();
                    if solid {
                        gl_use_material(opaque.as_ref().unwrap());
                    }
                    draw_texture_ex(t, x as f32, y as f32 + rows.0 as f32 * k, WHITE, DrawTextureParams {
                        dest_size: Some(vec2(w as f32, rows.1 as f32 * k)),
                        source: Some(Rect::new(0.0, rows.0 as f32, CW as f32, rows.1 as f32)),
                        ..Default::default()
                    });
                    if solid {
                        gl_use_default_material();
                    }
                }
                Draw::Sprite { sprite, x, y, w, h, alpha } => {
                    draw_texture_ex(&tex[&sprite], x as f32, y as f32, Color::from_rgba(255, 255, 255, alpha), DrawTextureParams {
                        dest_size: Some(vec2(w as f32, h as f32)),
                        ..Default::default()
                    });
                }
                Draw::Rect { x, y, w, h, col } => draw_rectangle(x as f32, y as f32, w as f32, h as f32, rgba(col, 255)),
            }
        }
        // letterbox: everything outside the game view is ink (stands in for a clip rect)
        let (cx, cy, cw, chh) = frame.clip;
        let ink = rgba(P::INK, 255);
        let (wwf, whf) = (ww as f32, wh as f32);
        draw_rectangle(0.0, 0.0, wwf, cy as f32, ink);
        draw_rectangle(0.0, (cy + chh) as f32, wwf, whf - (cy + chh) as f32, ink);
        draw_rectangle(0.0, 0.0, cx as f32, whf, ink);
        draw_rectangle((cx + cw) as f32, 0.0, wwf - (cx + cw) as f32, whf, ink);

        if is_key_pressed(KeyCode::F12) {
            let stamp = macroquad::miniquad::date::now() as u64;
            save_shot(&game, &frame, ww, wh, &format!("shots/shot_{stamp}.png"));
        }
        if demo {
            if let Some(name) = pilot.shot.take() {
                save_shot(&game, &frame, ww, wh, &format!("shots/demo_{name}.png"));
            }
            if game.chapter.ended || t > 240.0 {
                break;
            }
        }
        next_frame().await;
    }
}
