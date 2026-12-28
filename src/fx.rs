//! Particles, floating text, shake and other short-lived eye candy.
//!
//! The game keeps one `Effects`, calls `tick` once per step and `draw` once per frame. The sprites
//! used here come from `sprites`, which has to run while the atlas is built.
use crate::app::TICK;
use crate::canvas::{bayer, fbm, mix, rgb, unit, Canvas, Rgb};
use crate::{AtlasBuilder, Renderer, Rng, Spr};

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    /// lit square
    Px(f32),
    /// self-lit square
    Hot(f32),
    Puff,
    Boom,
    Star,
    Glint,
    /// fading silhouette of a sprite: name, flipped
    Ghost(&'static str, bool),
}
#[derive(Clone, Copy)]
pub struct Part {
    pub l: Look,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub g: f32,
    pub drag: f32,
    pub t: f32,
    pub life: f32,
    pub c0: Rgb,
    pub c1: Rgb,
    pub k: f32,
}
impl Part {
    pub fn new(l: Look, x: f32, y: f32, life: f32, c0: Rgb) -> Part {
        Part { l, x, y, z: 0.0, vx: 0.0, vy: 0.0, vz: 0.0, g: 0.0, drag: 1.0, t: 0.0, life, c0, c1: c0, k: 1.0 }
    }
}
pub struct Float {
    pub s: String,
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub c: Rgb,
}
impl Float {
    /// Long lines stay long enough to read.
    fn life(&self) -> f32 {
        2.1 + (self.s.len() as f32 - 20.0).max(0.0) * 0.05
    }
}

/// Most waves one frame can show.
const WAVES: usize = 6;

pub struct Effects {
    pub parts: Vec<Part>,
    pub floats: Vec<Float>,
    pub shake: f32,
    pub flash: f32,
    /// 1 when hit, runs back to 0
    pub hurt: f32,
    /// shock waves: x, y, radius, strength
    pub waves: Vec<[f32; 4]>,
    pub rng: Rng,
    /// short flashes of light: x, y, radius, colour, time, life
    pub lamps: Vec<(f32, f32, f32, [f32; 3], f32, f32)>,
}

impl Default for Effects {
    fn default() -> Self {
        Self::new()
    }
}

impl Effects {
    pub fn new() -> Effects {
        Effects { parts: vec![], floats: vec![], shake: 0.0, flash: 0.0, hurt: 0.0, waves: vec![], rng: Rng::new(77), lamps: vec![] }
    }
    pub fn clear(&mut self) {
        self.parts.clear();
        self.floats.clear();
        self.waves.clear();
        self.lamps.clear();
        self.hurt = 0.0;
    }
    /// `n` pieces flying off in all directions. Ranges are (min, max): seconds to live, speed over
    /// the floor, speed upwards. `g` pulls down, colours fade from one of `cols` to `c1`.
    #[allow(clippy::too_many_arguments)]
    pub fn many(&mut self, n: usize, x: f32, y: f32, l: Look, life: (f32, f32), sp: (f32, f32), up: (f32, f32), g: f32, cols: &[Rgb], c1: Rgb) {
        self.many_at(n, (x, y, 0.0), l, life, sp, up, g, cols, c1);
    }
    /// `many` from a point above the ground: x, y, height.
    #[allow(clippy::too_many_arguments)]
    pub fn many_at(&mut self, n: usize, (x, y, z): (f32, f32, f32), l: Look, life: (f32, f32), sp: (f32, f32), up: (f32, f32), g: f32, cols: &[Rgb], c1: Rgb) {
        for _ in 0..n {
            let a = self.rng.f() * std::f32::consts::TAU;
            let v = self.rng.fr(sp.0, sp.1);
            let mut p = Part::new(l, x, y, self.rng.fr(life.0, life.1), *self.rng.pick(cols));
            p.vx = a.cos() * v;
            p.vy = a.sin() * v * 0.7;
            p.vz = self.rng.fr(up.0, up.1);
            p.z = self.rng.fr(0.0, 5.0) + z;
            p.g = g;
            p.drag = 0.94;
            p.c1 = c1;
            self.parts.push(p);
        }
    }
    /// A flash of light that fades within `life` seconds.
    pub fn lamp(&mut self, x: f32, y: f32, r: f32, col: u32, life: f32) {
        self.lamps.push((x, y, r, unit(col), 0.0, life));
    }
    /// Shock wave from a point in the world. Ignored when too many are running.
    pub fn wave(&mut self, x: f32, y: f32, k: f32) {
        if self.waves.len() < WAVES {
            self.waves.push([x, y, 4.0, k]);
        }
    }
    /// Floating text. The same text starts over, others nearby are stacked instead of overlapping.
    pub fn say(&mut self, s: String, x: f32, y: f32, c: Rgb) {
        self.floats.retain(|f| f.s != s);
        let y = y - self.floats.iter().filter(|f| f.t < 0.8 && (f.x - x).abs() < 60.0).count() as f32 * 11.0;
        self.floats.push(Float { s, x, y, t: 0.0, c });
    }

    pub fn tick(&mut self) {
        let dt = TICK;
        for p in &mut self.parts {
            p.t += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.z += p.vz * dt;
            p.vz -= p.g * dt;
            p.vx *= p.drag;
            p.vy *= p.drag;
            if p.z < 0.0 && p.g > 0.0 {
                p.z = 0.0;
                p.vz = -p.vz * 0.4;
                p.vx *= 0.6;
                p.vy *= 0.6;
            }
        }
        self.parts.retain(|p| p.t < p.life);
        if self.parts.len() > 1400 {
            let n = self.parts.len() - 1400;
            self.parts.drain(..n);
        }
        for f in &mut self.floats {
            f.t += dt;
        }
        self.floats.retain(|f| f.t < f.life());
        for l in &mut self.lamps {
            l.4 += dt;
        }
        self.lamps.retain(|l| l.4 < l.5);
        for q in &mut self.waves {
            q[2] += 170.0 * dt;
            q[3] *= 0.93;
        }
        self.waves.retain(|q| q[3] > 0.25);
        self.shake *= 0.88;
        if self.shake < 0.15 {
            self.shake = 0.0;
        }
        self.flash = (self.flash - dt * 2.2).max(0.0);
        self.hurt = (self.hurt - dt * 1.6).max(0.0);
    }

    /// How far the shake moves the camera at this time. `k` = 0..1 from the player's options.
    pub fn jolt(&self, time: f32, k: f32) -> (f32, f32) {
        let k = self.shake * k;
        ((time * 71.0).sin() * k, (time * 93.0).cos() * k)
    }
    /// Shock waves as `Post::waves` wants them.
    pub fn waves_on_screen(&self, cam: (f32, f32)) -> Vec<[f32; 4]> {
        self.waves.iter().map(|q| [q[0] - cam.0, q[1] - cam.1, q[2], q[3]]).collect()
    }

    /// Call before `Renderer::flush`, with the camera already set. `flash` and `hurt` are only
    /// numbers: the game mixes them into its `Post`.
    pub fn draw(&self, r: &mut Renderer) {
        for p in &self.parts {
            let u = p.t / p.life;
            let col = mix(p.c0, p.c1, u);
            let f = |v: u8| v as f32 / 255.0;
            let (sx, sy) = (p.x.round(), (p.y - p.z).round());
            match p.l {
                Look::Px(k) => {
                    let a = if u > 0.75 && ((p.t * 60.0) as i32) % 2 == 0 { 0.0 } else { 1.0 };
                    if a > 0.0 {
                        let s = r.px(sx, sy, k, k, col, 1.0).stand(p.y + 2.0);
                        r.world(p.y + 2.0, s);
                    }
                }
                Look::Hot(k) => {
                    let k = if u > 0.6 { (k - 1.0).max(1.0) } else { k };
                    let s = r.px(sx, sy, k, k, col, 1.0 - u * u);
                    r.glow(s);
                    let q = r.spr("soft8");
                    r.glow(Spr::new(q, sx, sy).scale(0.6, 0.6).col([f(col[0]), f(col[1]), f(col[2])]).a(0.3 * (1.0 - u)));
                }
                Look::Puff => {
                    let q = r.spr(&format!("puff_{}", ((u * 5.0) as usize).min(4)));
                    let s = Spr::new(q, sx, sy).scale(p.k, p.k).col([f(col[0]), f(col[1]), f(col[2])]).stand(p.y + 4.0);
                    r.world(p.y + 6.0, s);
                }
                Look::Boom => {
                    let q = r.spr(&format!("boom_{}", ((u * 7.0) as usize).min(6)));
                    r.over(Spr::new(q, sx, sy).a(if u > 0.8 { 0.6 } else { 1.0 }));
                    let q = r.spr("soft64");
                    r.glow(Spr::new(q, sx, sy).col([1.0, 0.55, 0.2]).a((1.0 - u) * 0.8));
                }
                Look::Star => {
                    let q = r.spr(&format!("star_{}", ((u * 4.0) as usize).min(3)));
                    r.glow(Spr::new(q, sx, sy).col([f(p.c0[0]), f(p.c0[1]), f(p.c0[2])]));
                }
                Look::Glint => {
                    let k = if u < 0.2 || u > 0.75 { 0 } else if u < 0.5 { 1 } else { 2 };
                    let q = r.spr(&format!("glint_{k}"));
                    r.glow(Spr::new(q, sx, sy).col([f(col[0]), f(col[1]), f(col[2])]).a(1.0 - u * 0.5));
                }
                Look::Ghost(name, flip) => {
                    let q = r.spr(name);
                    r.over(Spr::new(q, sx, sy).flip(flip).flash(1.0).col([f(p.c0[0]), f(p.c0[1]), f(p.c0[2])]).a(0.45 * (1.0 - u)));
                }
            }
        }
        for l in &self.lamps {
            let k = 1.0 - l.4 / l.5;
            r.light(l.0, l.1, 14.0, l.2, l.3, k * 1.6, false);
        }
        for f in &self.floats {
            let a = (f.life() - f.t).min(1.0);
            let y = f.y - (f.t * 3.0).min(1.0) * 6.0 - f.t * 3.0;
            let half = r.text_w(&f.s) / 2.0;
            let x = f.x.clamp(r.cam.0 + half + 4.0, r.cam.0 + r.vw as f32 - half - 4.0);
            r.label(&f.s, x, y, f.c, a);
        }
    }
}

/// Soft round glow of radius `r`; a higher `p` falls off faster.
pub fn soft(r: i32, p: f32) -> Canvas {
    let mut cv = Canvas::new(r * 2, r * 2);
    for y in 0..r * 2 {
        for x in 0..r * 2 {
            let d = ((x as f32 + 0.5 - r as f32).powi(2) + (y as f32 + 0.5 - r as f32).powi(2)).sqrt() / r as f32;
            if d < 1.0 {
                let v = (1.0 - d).powf(p);
                let q = ((v * 10.0 + bayer(x, y)).floor() / 10.0).clamp(0.0, 1.0);
                cv.seta(x, y, [255; 3], (q * 255.0) as u8);
            }
        }
    }
    cv
}

/// Add the sprites that `Effects::draw` needs: soft8..soft64, puff_*, boom_*, star_*, glint_*.
pub fn sprites(a: &mut AtlasBuilder) {
    a.center("soft8", soft(8, 1.6));
    a.center("soft16", soft(16, 1.8));
    a.center("soft32", soft(32, 2.0));
    a.center("soft64", soft(64, 2.2));
    // round puffs, hard-edged and dithered
    for f in 0..5 {
        let r = [3.0, 5.0, 6.5, 7.0, 7.0][f];
        let mut cv = Canvas::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
                let n = (fbm(x as f32, y as f32, 16.0, 3, 5 + f as u32) - 0.5) * 3.5;
                let d = dx.hypot(dy) + n;
                let inner = [0.0, 0.0, 1.5, 4.0, 5.6][f];
                if d < r && dx.hypot(dy + 1.5) - n > inner {
                    let t = (-dx * 0.4 - dy * 0.7) / r;
                    cv.set(x, y, if t > 0.25 { [255; 3] } else if t > -0.25 { [214; 3] } else { [160; 3] });
                }
            }
        }
        a.center(format!("puff_{f}"), cv);
    }
    for f in 0..7 {
        // blast: white core, fire, then torn smoke
        let mut cv = Canvas::new(56, 56);
        let r = [12.0, 20.0, 25.0, 27.0, 27.5, 27.5, 27.5][f];
        let hole = [0.0, 0.0, 3.0, 10.0, 16.0, 20.0, 24.0][f];
        for y in 0..56 {
            for x in 0..56 {
                let (dx, dy) = (x as f32 - 27.5, y as f32 - 27.5);
                let n = (fbm(x as f32, y as f32, 56.0, 6, 40 + f as u32) - 0.5) * 16.0;
                let d = dx.hypot(dy) + n;
                if d < r && d - n * 1.7 > hole {
                    let t = d / r + f as f32 * 0.13;
                    let k = if t < 0.45 { 0xffffff } else if t < 0.68 { 0xfee761 } else if t < 0.9 { 0xfeae34 } else if t < 1.12 { 0xf77622 } else if t < 1.3 { 0xa22633 } else { 0x3a2a3c };
                    cv.set(x, y, rgb(k));
                    cv.set_glow(x, y, if t < 1.2 { 255 } else { 40 });
                }
            }
        }
        a.center(format!("boom_{f}"), cv);
    }
    for f in 0..4 {
        // impact star
        let mut cv = Canvas::new(24, 24);
        let l = [5, 9, 11, 11][f];
        let i0 = [0, 1, 4, 8][f];
        for k in i0..l {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                cv.set(12 + dx * k, 12 + dy * k, if k < l / 2 { [255; 3] } else { rgb(0xfee761) });
                if k < l * 2 / 3 && f < 2 {
                    cv.set(12 + dx * k + dy, 12 + dy * k + dx, [255; 3]);
                    cv.set(12 + dx * k - dy, 12 + dy * k - dx, [255; 3]);
                }
            }
            if k < l * 2 / 3 {
                for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    cv.set(12 + dx * k, 12 + dy * k, if f < 2 { [255; 3] } else { rgb(0xfeae34) });
                }
            }
        }
        a.center(format!("star_{f}"), cv);
    }
    // sparkle
    for f in 0..3 {
        let mut cv = Canvas::new(7, 7);
        for k in 0..=[1, 3, 2][f] {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                cv.set(3 + dx * k, 3 + dy * k, [255; 3]);
            }
        }
        a.center(format!("glint_{f}"), cv);
    }
}
