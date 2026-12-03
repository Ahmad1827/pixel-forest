//! Render every sprite, enlarged, to tools/sprite_sheet.png:
//! `cargo run --release --bin sprite_sheet [out.png]`.

use pixel_forest::canvas::Canvas;
use pixel_forest::palette as P;
use pixel_forest::sprites::{self, POSES};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "tools/sprite_sheet.png".into());
    let trees = sprites::build_trees();
    let boy = sprites::build_boy();
    let adult = sprites::build_adult();
    let fg = sprites::build_foreground();
    let tufts = sprites::build_tufts();
    let mut sheet = Canvas::new(1400, 2000);
    sheet.fill([P::BG[0], P::BG[1], P::BG[2], 255]);

    // two rows of trees: every tone and rim of one shape, a small and a big size
    let mut y = 6;
    for (v, sh) in [(2, 0), (5, 1)] {
        let mut keys: Vec<_> = trees.keys().filter(|k| k.0 == v && k.1 == sh).copied().collect();
        keys.sort();
        let (mut x, mut row_h) = (6, 0);
        for k in keys {
            let img = trees[&k].scaled(3);
            sheet.blit(&img, x, y);
            x += img.w + 6;
            row_h = row_h.max(img.h);
        }
        y += row_h + 8;
    }
    // the walker facing right in sun, meadow and shade, then left in the sun;
    // the other one the same way
    for (set, poses, h) in [(&boy, &POSES[..], sprites::BOY_H), (&adult, &sprites::ADULT_POSES[..], sprites::ADULT_H)] {
        for (right, light) in [(true, 0), (true, 1), (true, 2), (false, 0)] {
            let frames = &set[sprites::lit_index(right, light)];
            let mut x = 6;
            for &pose in poses {
                for f in &frames[&pose] {
                    if x + f.w * 4 > sheet.w {
                        x = 6;
                        y += h * 4 + 6;
                    }
                    sheet.blit(&f.scaled(4), x, y);
                    x += f.w * 4 + 6;
                }
            }
            y += h * 4 + 6;
        }
    }
    // the chapter's things: stones, the cairn as it grows, the kite
    let mut props = vec![sprites::rock(5, 3), sprites::stepping_stone()];
    props.extend((0..=sprites::CAIRN_MAX).map(sprites::cairn));
    props.extend((-1..=1).map(|t| sprites::kite(t, false)));
    props.extend((-1..=1).map(|t| sprites::kite(t, true)));
    props.extend([sprites::kite_flat(), sprites::kite_shadow()]);
    let mut x = 6;
    for p in &props {
        sheet.blit(&p.scaled(5), x, y);
        x += p.w * 5 + 8;
    }
    y += 22 * 5 + 10;
    // grass tufts (tone, bend, variant)
    let mut keys: Vec<_> = tufts.keys().copied().collect();
    keys.sort();
    let mut x = 6;
    for k in keys {
        sheet.blit(&tufts[&k].scaled(5), x, y);
        x += 7 * 5 + 6;
    }
    y += 6 * 5 + 10;
    // foreground silhouettes on a lighter band so they read
    for py in y..sheet.h {
        for px in 0..sheet.w {
            sheet.set(px, py, P::M1);
        }
    }
    let mut x = 6;
    for f in &fg {
        sheet.blit(&f.scaled(2), x, y + 6);
        x += f.w * 2 + 10;
    }
    sheet.save_png(&out);
    println!("wrote {out}");
}
