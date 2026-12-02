//! A plain RGBA pixel buffer: sprites are painted into these, and the per-frame
//! world layers are composited here before going to the GPU.

use crate::palette::Rgb;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}

impl Canvas {
    /// A fully transparent canvas.
    pub fn new(w: i32, h: i32) -> Self {
        Canvas { w, h, px: vec![[0, 0, 0, 0]; (w * h) as usize] }
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }

    /// Set an opaque pixel; anything outside the canvas is ignored.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        self.set_rgba(x, y, [c[0], c[1], c[2], 255]);
    }

    #[inline]
    pub fn set_rgba(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x >= 0 && x < self.w && y >= 0 && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    pub fn fill(&mut self, c: [u8; 4]) {
        self.px.fill(c);
    }

    /// Copy `src` with its top-left at (dx, dy). Sprites use hard alpha only (0 or 255),
    /// so opaque pixels replace and transparent ones are skipped.
    pub fn blit(&mut self, src: &Canvas, dx: i32, dy: i32) {
        let x0 = dx.max(0);
        let y0 = dy.max(0);
        let x1 = (dx + src.w).min(self.w);
        let y1 = (dy + src.h).min(self.h);
        for y in y0..y1 {
            let srow = ((y - dy) * src.w) as usize;
            let drow = (y * self.w) as usize;
            for x in x0..x1 {
                let p = src.px[srow + (x - dx) as usize];
                if p[3] != 0 {
                    self.px[drow + x as usize] = p;
                }
            }
        }
    }

    /// Like `blit`, but each row is pushed sideways: by `top` pixels at the top row,
    /// easing to nothing at the bottom (a tree swaying from its base).
    pub fn blit_sway(&mut self, src: &Canvas, dx: i32, dy: i32, top: f64) {
        for y in 0..src.h {
            let ty = dy + y;
            if ty < 0 || ty >= self.h {
                continue;
            }
            let k = 1.0 - y as f64 / src.h as f64;
            let off = (top * k * k).round_ties_even() as i32;
            let srow = (y * src.w) as usize;
            let drow = (ty * self.w) as usize;
            for x in 0..src.w {
                let tx = dx + off + x;
                if tx < 0 || tx >= self.w {
                    continue;
                }
                let p = src.px[srow + x as usize];
                if p[3] != 0 {
                    self.px[drow + tx as usize] = p;
                }
            }
        }
    }

    pub fn flipped_h(&self) -> Canvas {
        let mut out = Canvas::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.px[(y * self.w + x) as usize] = self.get(self.w - 1 - x, y);
            }
        }
        out
    }

    pub fn bytes(&self) -> &[u8] {
        // [u8; 4] is laid out contiguously, so the pixel vector is a flat RGBA8 buffer
        unsafe { std::slice::from_raw_parts(self.px.as_ptr() as *const u8, self.px.len() * 4) }
    }

    /// Horizontal span from x1 to x2 inclusive (either order), clipped.
    fn hline(&mut self, x1: i32, y: i32, x2: i32, c: [u8; 4]) {
        if y < 0 || y >= self.h {
            return;
        }
        let (a, b) = if x2 < x1 { (x2, x1) } else { (x1, x2) };
        let a = a.max(0);
        let b = b.min(self.w - 1);
        for x in a..=b {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    /// Filled triangle with exactly the rasterization rules of pygame-ce's draw.polygon
    /// for three points (float coordinates truncate toward zero, as pygame does).
    pub fn fill_triangle(&mut self, pts: [(f64, f64); 3], c: [u8; 4]) {
        let (mut p0x, mut p0y) = (pts[0].0 as i32, pts[0].1 as i32);
        let (mut p1x, mut p1y) = (pts[1].0 as i32, pts[1].1 as i32);
        let (mut p2x, mut p2y) = (pts[2].0 as i32, pts[2].1 as i32);
        if p1y < p0y {
            std::mem::swap(&mut p1x, &mut p0x);
            std::mem::swap(&mut p1y, &mut p0y);
        }
        if p2y < p1y {
            std::mem::swap(&mut p1x, &mut p2x);
            std::mem::swap(&mut p1y, &mut p2y);
            if p1y < p0y {
                std::mem::swap(&mut p1x, &mut p0x);
                std::mem::swap(&mut p1y, &mut p0y);
            }
        }
        if p0y == p1y && p1y == p2y && p0x == p1x && p1x != p2x {
            std::mem::swap(&mut p1x, &mut p2x);
            std::mem::swap(&mut p1y, &mut p2y);
        }
        let d1 = ((p2x - p0x) as f64 / ((p2y - p0y) as f64 + 1e-17)) as f32;
        let d2 = ((p1x - p0x) as f64 / ((p1y - p0y) as f64 + 1e-17)) as f32;
        let d3 = ((p2x - p1x) as f64 / ((p2y - p1y) as f64 + 1e-17)) as f32;
        for y in p0y..=p2y {
            let x1 = p0x + (((y - p0y) as f32) * d1) as i32;
            let x2 = if y < p1y {
                p0x + (((y - p0y) as f32) * d2) as i32
            } else {
                p1x + (((y - p1y) as f32) * d3) as i32
            };
            self.hline(x1, y, x2, c);
        }
    }
}

impl Canvas {
    /// Write the canvas as a PNG. (macroquad's exporter expects bottom-up rows, so
    /// the rows are handed over reversed.)
    pub fn save_png(&self, path: &str) {
        let row = self.w as usize * 4;
        let mut bytes = Vec::with_capacity(self.px.len() * 4);
        for chunk in self.bytes().chunks(row).rev() {
            bytes.extend_from_slice(chunk);
        }
        macroquad::texture::Image { bytes, width: self.w as u16, height: self.h as u16 }.export_png(path);
    }

    /// Scale up by an integer factor with hard pixels.
    pub fn scaled(&self, k: i32) -> Canvas {
        let mut out = Canvas::new(self.w * k, self.h * k);
        for y in 0..out.h {
            for x in 0..out.w {
                out.px[(y * out.w + x) as usize] = self.get(x / k, y / k);
            }
        }
        out
    }
}
