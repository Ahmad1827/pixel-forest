//! Pixel Forest — Chapter 1, the Meadow.
//!
//! A/D or left/right arrows to walk, Space / W / Up to jump, E / S / Down to pick
//! something up or put it down. Stand still and he sits, then lies down in the grass.
//! F11 fullscreen. F12 screenshot. Esc quits. When the chapter has faded out, any
//! key starts it again.
//!
//! `pixel-forest [seed]`. Environment: PF_SCALE=n sets the starting window scale,
//! PF_DEMO=1 plays the chapter by itself and saves screenshots to shots/.

use std::collections::HashMap;

use macroquad::prelude::*;

use pixel_forest::canvas::Canvas;
use pixel_forest::chapter;
use pixel_forest::demo::Autopilot;
use pixel_forest::palette as P;
use pixel_forest::render::{Draw, Game, Layer, Sprite, CH, CW};
use pixel_forest::world::{VIEW_H, VIEW_W};

fn start_scale() -> i32 {
    std::env::var("PF_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(3).max(1)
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

fn save_shot(game: &Game, frame: &pixel_forest::render::Frame, w: i32, h: i32, path: &str) {
    let _ = std::fs::create_dir_all("shots");
    game.paint(frame, w, h).save_png(path);
}

#[macroquad::main(window_conf)]
async fn main() {
    let demo = std::env::var("PF_DEMO").as_deref() == Ok("1");
    let seed: i64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(chapter::SEED);
    let mut game = Game::new(seed);
    let mut pilot = Autopilot::new();

    // every sprite drawn at screen resolution becomes a texture once
    let tex: HashMap<Sprite, Texture2D> = game.all_sprites().into_iter().map(|sp| (sp, texture(game.sprite(sp)))).collect();
    let back_tex = texture(&game.back);
    let front_tex = texture(&game.front);
    let veil_tex = texture(&game.veil);
    let vignette_tex = texture(&game.vignette);

    let mut dt = 1.0 / 60.0;
    let mut fullscreen = false;
    loop {
        // smoothed frame time: raw frame times jitter, which would make motion uneven
        let raw = (get_frame_time() as f64).clamp(0.0, 0.05); // the clock can step backwards (e.g. on WSL)
        dt = if game.t == 0.0 { raw.max(1e-4) } else { dt + (raw - dt) * 0.1 };
        game.t += dt;
        let t = game.t;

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
        if game.chapter.ended && !demo && get_last_key_pressed().is_some() {
            game.restart();
        }
        let (dx, jump, act) = if demo {
            pilot.input(&game)
        } else {
            let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
            let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
            let jump = [KeyCode::Space, KeyCode::W, KeyCode::Up].iter().any(|k| is_key_pressed(*k));
            let act = [KeyCode::E, KeyCode::S, KeyCode::Down].iter().any(|k| is_key_pressed(*k));
            (right as i32 - left as i32, jump, act)
        };

        // The camera eases after him. The world is drawn on its pixel grid and shifted by the
        // camera's fractional offset at screen resolution; the walker, grass, flecks and motes
        // are placed at exact screen positions. Nothing ever snaps in whole game pixels.
        game.step(dt, dx, jump, act);
        game.render_layers();
        back_tex.update_from_bytes(CW as u32, CH as u32, game.back.bytes());
        front_tex.update_from_bytes(CW as u32, CH as u32, game.front.bytes());
        if game.chapter.veil > 0.0 {
            veil_tex.update_from_bytes(CW as u32, CH as u32, game.veil.bytes());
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
                Draw::Layer { layer, x, y, w, h } => {
                    let t = match layer {
                        Layer::Back => &back_tex,
                        Layer::Front => &front_tex,
                        Layer::Veil => &veil_tex,
                        Layer::Vignette => &vignette_tex,
                    };
                    draw_texture_ex(t, x as f32, y as f32, WHITE, DrawTextureParams {
                        dest_size: Some(vec2(w as f32, h as f32)),
                        ..Default::default()
                    });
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
