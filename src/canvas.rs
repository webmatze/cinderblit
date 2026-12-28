//! CPU pixel canvas and noise. All game art is painted with this at startup.
use crate::font;
use crate::rng::Rng;

pub type Rgb = [u8; 3];

pub const fn rgb(h: u32) -> Rgb {
    [(h >> 16) as u8, (h >> 8) as u8, h as u8]
}
/// Colour of light: 0..1 per channel.
pub fn unit(h: u32) -> [f32; 3] {
    rgb(h).map(|v| v as f32 / 255.0)
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [f(0), f(1), f(2)]
}
pub fn lum(c: Rgb) -> f32 {
    (c[0] as f32 * 0.3 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11) / 255.0
}

const BAYER: [[f32; 4]; 4] = [[0., 8., 2., 10.], [12., 4., 14., 6.], [3., 11., 1., 9.], [15., 7., 13., 5.]];
pub fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0
}
/// Pick from a colour ramp with ordered dithering. `t` in 0..1.
pub fn ramp(r: &[Rgb], t: f32, x: i32, y: i32, dither: f32) -> Rgb {
    let n = r.len() as f32 - 1.0;
    let v = t.clamp(0.0, 1.0) * n + (bayer(x, y) - 0.5) * dither;
    r[(v + 0.5).floor().clamp(0.0, n) as usize]
}

/// Seamless value noise, `n` cells over `size` px.
pub fn tnoise(x: f32, y: f32, size: f32, n: i32, seed: u32) -> f32 {
    let h = |x: i32, y: i32| {
        let mut v = (x.rem_euclid(n) as u32).wrapping_mul(374761393) ^ (y.rem_euclid(n) as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
        v = (v ^ (v >> 13)).wrapping_mul(1274126177);
        ((v ^ (v >> 16)) & 0xffff) as f32 / 65535.0
    };
    let (u, v) = (x / size * n as f32, y / size * n as f32);
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (s(u - u.floor()), s(v - v.floor()));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(h(i, j), h(i + 1, j), fx), l(h(i, j + 1), h(i + 1, j + 1), fx), fy)
}
/// Three octaves of `tnoise`.
pub fn fbm(x: f32, y: f32, size: f32, n: i32, seed: u32) -> f32 {
    tnoise(x, y, size, n, seed) * 0.55 + tnoise(x, y, size, n * 2, seed + 7) * 0.3 + tnoise(x, y, size, n * 4, seed + 13) * 0.15
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
    /// surface height for normal generation (0 = unset)
    pub hgt: Vec<f32>,
    /// self illumination 0..255
    pub glow: Vec<u8>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        let n = (w * h) as usize;
        Canvas { w, h, px: vec![[0; 4]; n], hgt: vec![0.0; n], glow: vec![0; n] }
    }
    /// Paint from ASCII rows; `pal` maps chars to colours, chars in `glow` are self-lit.
    pub fn ascii(art: &str, pal: &dyn Fn(char) -> Option<Rgb>, glow: &str) -> Self {
        let rows: Vec<&str> = art.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(1) as i32;
        let mut c = Canvas::new(w, rows.len() as i32);
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.chars().enumerate() {
                if let Some(p) = pal(ch) {
                    c.set(x as i32, y as i32, p);
                    if glow.contains(ch) {
                        c.set_glow(x as i32, y as i32, 255);
                    }
                }
            }
        }
        c
    }
    fn i(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }
    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if let Some(i) = self.i(x, y) {
            self.px[i] = [c[0], c[1], c[2], 255];
            self.glow[i] = 0;
        }
    }
    pub fn seta(&mut self, x: i32, y: i32, c: Rgb, a: u8) {
        if let Some(i) = self.i(x, y) {
            self.px[i] = [c[0], c[1], c[2], a];
        }
    }
    pub fn set_glow(&mut self, x: i32, y: i32, g: u8) {
        if let Some(i) = self.i(x, y) {
            self.glow[i] = g;
        }
    }
    /// Colour + glow
    pub fn lit(&mut self, x: i32, y: i32, c: Rgb) {
        self.set(x, y, c);
        self.set_glow(x, y, 255);
    }
    pub fn clear(&mut self, x: i32, y: i32) {
        if let Some(i) = self.i(x, y) {
            self.px[i] = [0; 4];
            self.glow[i] = 0;
        }
    }
    pub fn set_h(&mut self, x: i32, y: i32, h: f32) {
        if let Some(i) = self.i(x, y) {
            self.hgt[i] = h;
        }
    }
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        self.i(x, y).and_then(|i| (self.px[i][3] > 0).then(|| [self.px[i][0], self.px[i][1], self.px[i][2]]))
    }
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.i(x, y).map_or(false, |i| self.px[i][3] > 0)
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let (mut x, mut y, mut e) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x += sx;
            }
            if e2 <= dx {
                e += dx;
                y += sy;
            }
        }
    }
    /// Filled ellipse shaded as a lit ball using a dark->light ramp. Light from top-left.
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, r: &[Rgb], dither: f32) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (nx, ny) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let d = nx * nx + ny * ny;
                if d > 1.0 {
                    continue;
                }
                let nz = (1.0 - d).sqrt();
                let l = (-nx * 0.45 - ny * 0.65 + nz * 0.62).clamp(-0.2, 1.0);
                self.set(x, y, ramp(r, (l + 0.2) / 1.15, x, y, dither));
                self.set_h(x, y, 1.0 + nz * rx.min(ry));
            }
        }
    }
    pub fn disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (nx, ny) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if nx * nx + ny * ny <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub fn blit(&mut self, o: &Canvas, x: i32, y: i32) {
        for yy in 0..o.h {
            for xx in 0..o.w {
                let j = (yy * o.w + xx) as usize;
                if o.px[j][3] > 0 {
                    if let Some(i) = self.i(x + xx, y + yy) {
                        self.px[i] = o.px[j];
                        self.hgt[i] = o.hgt[j];
                        self.glow[i] = o.glow[j];
                    }
                }
            }
        }
    }
    pub fn sub(&self, x: i32, y: i32, w: i32, h: i32) -> Canvas {
        let mut c = Canvas::new(w, h);
        for yy in 0..h {
            for xx in 0..w {
                if let (Some(j), Some(i)) = (self.i(x + xx, y + yy), c.i(xx, yy)) {
                    c.px[i] = self.px[j];
                    c.hgt[i] = self.hgt[j];
                    c.glow[i] = self.glow[j];
                }
            }
        }
        c
    }
    fn remap(&self, w: i32, h: i32, f: impl Fn(i32, i32) -> (i32, i32)) -> Canvas {
        let mut c = Canvas::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = f(x, y);
                if let (Some(j), Some(i)) = (self.i(sx, sy), c.i(x, y)) {
                    c.px[i] = self.px[j];
                    c.hgt[i] = self.hgt[j];
                    c.glow[i] = self.glow[j];
                }
            }
        }
        c
    }
    pub fn flip_h(&self) -> Canvas {
        self.remap(self.w, self.h, |x, y| (self.w - 1 - x, y))
    }
    pub fn flip_v(&self) -> Canvas {
        self.remap(self.w, self.h, |x, y| (x, self.h - 1 - y))
    }
    /// Rotate 90 degrees clockwise.
    pub fn rot(&self) -> Canvas {
        self.remap(self.h, self.w, |x, y| (y, self.h - 1 - x))
    }
    /// Mirror the left half: input is the left half, output is twice as wide.
    pub fn mirror(&self) -> Canvas {
        let w = self.w;
        self.remap(w * 2, self.h, |x, y| (if x < w { x } else { 2 * w - 1 - x }, y))
    }
    pub fn pad(&self, l: i32, t: i32, r: i32, b: i32) -> Canvas {
        let mut c = Canvas::new(self.w + l + r, self.h + t + b);
        c.blit(self, l, t);
        c
    }
    pub fn scale(&self, k: i32) -> Canvas {
        self.remap(self.w * k, self.h * k, |x, y| (x / k, y / k))
    }
    /// Nearest-neighbour resize, used for squash and stretch frames.
    pub fn resize(&self, w: i32, h: i32) -> Canvas {
        self.remap(w, h, |x, y| ((x * 2 + 1) * self.w / (2 * w), (y * 2 + 1) * self.h / (2 * h)))
    }
    pub fn swap(&mut self, from: Rgb, to: Rgb) {
        for p in &mut self.px {
            if p[3] > 0 && [p[0], p[1], p[2]] == from {
                *p = [to[0], to[1], to[2], p[3]];
            }
        }
    }
    pub fn map(&mut self, f: impl Fn(Rgb) -> Rgb) {
        for p in &mut self.px {
            if p[3] > 0 {
                let c = f([p[0], p[1], p[2]]);
                *p = [c[0], c[1], c[2], p[3]];
            }
        }
    }
    /// Selective outline: transparent pixels next to the shape get a very dark version of
    /// the neighbouring colour mixed with `ink`. The canvas must have a free border.
    pub fn outline(&mut self, ink: Rgb, tint: f32) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if src.solid(x, y) {
                    continue;
                }
                let mut best: Option<Rgb> = None;
                for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    if let Some(c) = src.get(x + dx, y + dy) {
                        if best.map_or(true, |b| lum(c) < lum(b)) {
                            best = Some(c);
                        }
                    }
                }
                if let Some(c) = best {
                    self.set(x, y, mix(ink, mix(c, [0, 0, 0], 0.55), tint));
                }
            }
        }
    }
    /// Ready for the atlas: a pixel of room, `outline`, then `auto_height`.
    pub fn finish(&self, ink: Rgb, tint: f32, radius: f32, relief: f32) -> Canvas {
        let mut o = self.pad(1, 1, 1, 1);
        o.outline(ink, tint);
        o.auto_height(radius, relief);
        o
    }
    /// Cut off empty borders. Also returns what was cut on the left and on top.
    pub fn trim(&self) -> (Canvas, i32, i32) {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, 0, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.solid(x, y) {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        if x1 <= x0 {
            return (Canvas::new(1, 1), 0, 0);
        }
        (self.sub(x0, y0, x1 - x0, y1 - y0), x0, y0)
    }
    /// Write with the engine's font, `k` times as large. Returns the width, see also `font::width`.
    pub fn write(&mut self, s: &str, x: i32, y: i32, k: i32, col: Rgb, lit: bool) -> i32 {
        for (gx, p) in font::layout(s) {
            for yy in 0..p.h * k {
                for xx in 0..p.w * k {
                    if p.solid(xx / k, yy / k) {
                        self.set(x + gx * k + xx, y + yy, col);
                        if lit {
                            self.set_glow(x + gx * k + xx, y + yy, 255);
                        }
                    }
                }
            }
        }
        font::width(s) * k
    }
    pub fn noise(&mut self, rng: &mut Rng, p: f32, c: Rgb) {
        for y in 0..self.h {
            for x in 0..self.w {
                if self.solid(x, y) && rng.chance(p) {
                    self.set(x, y, c);
                }
            }
        }
    }
    /// Inflate the silhouette into a height field and add brightness as relief.
    pub fn auto_height(&mut self, radius: f32, relief: f32) {
        let r = radius.ceil() as i32 + 1;
        let mut out = self.hgt.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let i = (y * self.w + x) as usize;
                if self.px[i][3] == 0 || self.hgt[i] != 0.0 {
                    continue;
                }
                let mut d = radius;
                for dy in -r..=r {
                    for dx in -r..=r {
                        if !self.solid(x + dx, y + dy) {
                            d = d.min(((dx * dx + dy * dy) as f32).sqrt());
                        }
                    }
                }
                let c = [self.px[i][0], self.px[i][1], self.px[i][2]];
                let t = d / radius;
                out[i] = 1.0 + radius * (1.0 - (1.0 - t) * (1.0 - t)).sqrt() + lum(c) * relief;
            }
        }
        self.hgt = out;
    }
    /// Encoded screen-space normal (x right, y up) at a pixel.
    pub fn normal(&self, x: i32, y: i32) -> [u8; 2] {
        let me = self.i(x, y).map(|i| self.hgt[i]).unwrap_or(0.0);
        if me == 0.0 {
            return [128, 128];
        }
        let h = |x: i32, y: i32| self.i(x, y).map(|i| if self.hgt[i] == 0.0 { me } else { self.hgt[i] }).unwrap_or(me);
        let dx = (h(x + 1, y) - h(x - 1, y)) * 0.5;
        let dy = (h(x, y + 1) - h(x, y - 1)) * 0.5;
        let l = (dx * dx + dy * dy + 1.0).sqrt();
        let e = |v: f32| (128.0 + v * 127.0).clamp(0.0, 255.0) as u8;
        [e(-dx / l), e(dy / l)]
    }
}

impl Canvas {
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        save_png(path, self.w as u32, self.h as u32, &self.rgba())
    }
    pub fn rgba(&self) -> Vec<u8> {
        self.px.iter().flatten().copied().collect()
    }
}

pub fn save_png(path: &str, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(d) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(d)?;
    }
    let f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut e = png::Encoder::new(f, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut wr = e.write_header().map_err(std::io::Error::other)?;
    wr.write_image_data(rgba).map_err(std::io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_to_the_picture() {
        let mut c = Canvas::new(9, 7);
        c.rect(2, 3, 4, 2, [255; 3]);
        let (t, x, y) = c.trim();
        assert_eq!((t.w, t.h, x, y), (4, 2, 2, 3));
        assert_eq!(Canvas::new(5, 5).trim().0.w, 1);
    }
    #[test]
    fn writing_is_as_wide_as_it_says() {
        for (s, k) in [("Shop 24", 1), ("MOLE", 3), ("a", 2)] {
            let mut c = Canvas::new(200, 60);
            let w = c.write(s, 0, 0, k, [255; 3], false);
            let (t, x, _) = c.trim();
            assert!(x + t.w <= w && x + t.w > w - 3 * k, "{s}: {w}, painted {}", x + t.w);
        }
    }
}
