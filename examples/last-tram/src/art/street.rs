//! Houses, pavement and sky. A house is one picture that stands on the line between wall and pavement.
use super::*;
use cinderblit::font;
use cinderblit::Rng;

fn ramp3(c: u32) -> [Rgb; 4] {
    let m = rgb(c);
    [mix(m, rgb(0x100c24), 0.55), mix(m, rgb(0x141030), 0.25), m, mix(m, rgb(0xffe8d0), 0.2)]
}
fn bricks(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, col: u32, rng: &mut Rng) {
    let r = ramp3(col);
    c.rect(x, y, w, h, r[0]);
    for row in 0..=(h / 4) {
        let mut bx = x - if row % 2 == 0 { 0 } else { 4 };
        while bx < x + w {
            let t = if rng.chance(0.12) { r[3] } else if rng.chance(0.25) { mix(r[1], r[2], 0.4) } else { r[2] };
            for yy in 0..3 {
                for xx in 0..7 {
                    let (px, py) = (bx + xx, y + row * 4 + yy);
                    if px >= x && px < x + w && py < y + h {
                        c.set(px, py, if yy == 0 { mix(t, r[3], 0.35) } else { t });
                    }
                }
            }
            bx += 8;
        }
    }
}
fn plaster(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, col: u32, seed: u32) {
    let r = ramp3(col);
    for yy in y..y + h {
        for xx in x..x + w {
            let n = fbm(xx as f32, yy as f32, 128.0, 9, seed);
            let t = 0.62 + (n - 0.5) * 0.7 - (yy - y) as f32 / h as f32 * 0.2;
            c.set(xx, yy, ramp(&r, t, xx, yy, 0.7));
        }
    }
}
fn metal(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, col: u32, step: i32) {
    let r = ramp3(col);
    for yy in y..y + h {
        for xx in x..x + w {
            let k = [r[3], r[2], r[2], r[1], r[0]][((xx - x) % step * 5 / step) as usize];
            let rust = fbm(xx as f32, yy as f32, 160.0, 12, 5) > 0.66;
            c.set(xx, yy, if rust { mix(k, rgb(0x7a4028), 0.5) } else { k });
        }
    }
}
fn window(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, rng: &mut Rng, frame: Rgb) {
    let lit = rng.chance(0.42);
    c.rect(x - 1, y - 1, w + 2, h + 2, mix(frame, [0; 3], 0.45));
    let warm = *rng.pick(&[0xffc868, 0xffe0a0, 0xf0a860, 0xa8d0e8]);
    let curtain = rng.chance(0.5);
    for yy in 0..h {
        for xx in 0..w {
            if lit {
                let e = curtain && (xx < 2 || xx >= w - 2);
                c.set(x + xx, y + yy, mix(rgb(if e { 0xb06040 } else { warm }), rgb(0x904830), yy as f32 / h as f32 * 0.45));
                c.set_glow(x + xx, y + yy, 190);
            } else {
                let g = (xx + yy) % 11 < 2;
                c.set(x + xx, y + yy, mix(rgb(0x1a2440), rgb(0x3c5078), if g { 0.8 } else { 0.15 }));
            }
        }
    }
    if lit && rng.chance(0.3) {
        // somebody is still up
        c.disc(x as f32 + w as f32 * 0.6, y as f32 + h as f32 - 6.0, 2.4, 2.6, rgb(0x6a3430));
        c.rect(x + w * 6 / 10 - 3, y + h - 4, 7, 4, rgb(0x6a3430));
    }
    c.rect(x + w / 2, y, 1, h, frame);
    c.rect(x, y + h / 3, w, 1, frame);
    c.rect(x - 2, y + h + 1, w + 4, 2, mix(frame, [255; 3], 0.2));
}
fn door(c: &mut Canvas, x: i32, base: i32, w: i32, h: i32, col: u32) {
    let r = ramp3(col);
    c.rect(x - 2, base - h - 2, w + 4, h + 2, r[0]);
    c.rect(x, base - h, w, h, r[2]);
    c.frame(x + 2, base - h + 3, w - 4, h / 3, r[1]);
    c.frame(x + 2, base - h / 2, w - 4, h / 2 - 3, r[1]);
    c.rect(x, base - h, 1, h, r[3]);
    c.rect(x + w - 4, base - h / 2 - 2, 2, 2, rgb(0xe8c060));
    c.rect(x - 3, base - 2, w + 6, 2, rgb(0x6a6a7a));
}
fn graffiti(c: &mut Canvas, x: i32, y: i32, s: &str, k: i32, col: u32) {
    let m = rgb(col);
    let w = font::width(s) * k;
    let mut t = Canvas::new(w + 4, 9 * k + 4);
    t.write(s, 2, 2, k, m, false);
    let src = t.clone();
    for yy in 0..t.h {
        for xx in 0..t.w {
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)].iter().any(|d| src.solid(xx + d.0, yy + d.1));
            let sl = (t.h - yy) / 5;
            let to = if src.solid(xx, yy) { Some(mix(m, [255; 3], (1.0 - yy as f32 / t.h as f32) * 0.5)) } else if near { Some(rgb(0x181024)) } else { None };
            if let Some(q) = to {
                if c.solid(x + xx + sl, y + yy) {
                    c.set(x + xx + sl, y + yy, q);
                }
            }
        }
    }
}
fn cornice(c: &mut Canvas, x: i32, y: i32, w: i32, col: u32) {
    let r = ramp3(col);
    c.rect(x, y, w, 2, r[3]);
    c.rect(x, y + 2, w, 3, r[2]);
    c.rect(x, y + 5, w, 1, r[0]);
}
/// Lit sign board, centred on x.
fn board(c: &mut Canvas, x: i32, y: i32, s: &str, k: i32, bg: u32, fg: u32) {
    let w = font::width(s) * k;
    let (x0, bw, bh) = (x - w / 2 - 4, w + 8, 7 * k + 6);
    c.rect(x0 - 1, y - 1, bw + 2, bh + 2, rgb(0x1c1428));
    c.rect(x0, y, bw, bh, rgb(bg));
    for yy in y..y + bh {
        for xx in x0..x0 + bw {
            c.set_glow(xx, yy, 70);
        }
    }
    c.write(s, x0 + 4, y + 3, k, rgb(fg), true);
}
/// Neon tubes: the outline of a word.
fn neon(c: &mut Canvas, x: i32, y: i32, s: &str, k: i32, col: u32) {
    let w = font::width(s) * k;
    c.write(s, x - w / 2 + 1, y + 1, k, rgb(0x181020), false);
    c.write(s, x - w / 2, y, k, rgb(col), true);
}

fn flat(seed: u64, col: u32, brick: bool) -> Canvas {
    let mut g = Rng::new(seed);
    let mut c = Canvas::new(112, 128);
    if brick { bricks(&mut c, 0, 6, 112, 122, col, &mut g) } else { plaster(&mut c, 0, 6, 112, 122, col, seed as u32) }
    cornice(&mut c, 0, 2, 112, 0xa09888);
    let fr = rgb(0xc8c0b0);
    for r in 0..2 {
        for i in 0..4 {
            window(&mut c, 9 + i * 26, 16 + r * 34, 15, 21, &mut g, fr);
        }
    }
    cornice(&mut c, 0, 78, 112, 0x8a8478);
    window(&mut c, 9, 90, 20, 20, &mut g, fr);
    window(&mut c, 83, 90, 20, 20, &mut g, fr);
    door(&mut c, 47, 128, 18, 36, *g.pick(&[0x4a6a50, 0x7a3c34, 0x3c4c74]));
    c.rect(0, 122, 45, 6, rgb(0x4a4656));
    c.rect(67, 122, 45, 6, rgb(0x4a4656));
    // drain pipe
    c.rect(108, 8, 2, 120, rgb(0x585468));
    c
}

/// Shops have their door in the middle.
fn shop(seed: u64, wall: u32, sign: &str, bg: u32, fg: u32, aw: [u32; 2], wares: &[u32]) -> Canvas {
    let mut g = Rng::new(seed);
    let mut c = Canvas::new(120, 126);
    bricks(&mut c, 0, 6, 120, 120, wall, &mut g);
    cornice(&mut c, 0, 2, 120, 0x9a9080);
    for i in 0..4 {
        window(&mut c, 11 + i * 28, 14, 15, 18, &mut g, rgb(0xc8c0b0));
    }
    // front
    c.rect(4, 60, 112, 66, rgb(0x2c2438));
    for (x, w) in [(8, 36), (76, 36)] {
        for yy in 0..42 {
            for xx in 0..w {
                c.set(x + xx, 72 + yy, mix(rgb(0xffe8b0), rgb(0xd88848), yy as f32 / 42.0));
                c.set_glow(x + xx, 72 + yy, 200);
            }
        }
        // shelves
        for s in 0..3 {
            let y = 84 + s * 11;
            c.rect(x, y, w, 2, rgb(0x7a4a30));
            let mut xx = x + 1;
            while xx < x + w - 4 {
                let (pw, ph) = (g.range(2, 5), g.range(4, 8));
                let q = rgb(*g.pick(wares));
                c.rect(xx, y - ph, pw, ph, q);
                c.rect(xx, y - ph, 1, ph, mix(q, [255; 3], 0.4));
                xx += pw + 1;
            }
        }
        c.frame(x - 1, 71, w + 2, 44, rgb(0x54485c));
    }
    // open door with light inside
    for yy in 0..52 {
        for xx in 0..24 {
            c.set(48 + xx, 74 + yy, mix(rgb(0xfff0c8), rgb(0xc87840), yy as f32 / 52.0));
            c.set_glow(48 + xx, 74 + yy, 225);
        }
    }
    c.rect(52, 100, 16, 2, rgb(0x8a5030));
    c.rect(52, 102, 16, 12, rgb(0xa86840));
    c.frame(47, 73, 26, 53, rgb(0x54485c));
    // awning
    for xx in 0..116 {
        let q = rgb(aw[(xx / 8 % 2) as usize]);
        for yy in 0..11 + (xx % 8 != 0 && xx % 8 != 7) as i32 {
            c.set(2 + xx, 58 + yy, mix(q, [0; 3], yy as f32 / 24.0));
        }
    }
    board(&mut c, 60, 38, sign, 2, bg, fg);
    c
}

fn warehouse() -> Canvas {
    let mut c = Canvas::new(168, 108);
    metal(&mut c, 0, 10, 168, 98, 0x5c7284, 6);
    cornice(&mut c, 0, 6, 168, 0x7c8894);
    metal(&mut c, 34, 40, 72, 68, 0x9a5038, 9);
    c.frame(33, 39, 74, 69, rgb(0x2a2030));
    c.rect(69, 40, 2, 68, rgb(0x2a2030));
    c.write("9", 44, 52, 4, rgb(0xe8dcc0), false);
    graffiti(&mut c, 112, 78, "RUST", 2, 0xf07040);
    for x in [118, 140] {
        c.rect(x - 1, 27, 16, 12, rgb(0x20202c));
        for y in 0..10 {
            for xx in 0..14 {
                c.set(x + xx, 28 + y, mix(rgb(0xffd890), rgb(0xb07040), y as f32 / 12.0));
                c.set_glow(x + xx, 28 + y, 170);
            }
        }
        c.rect(x + 6, 28, 1, 10, rgb(0x20202c));
    }
    c
}
fn containers() -> Canvas {
    let mut c = Canvas::new(128, 84);
    for (x, y, w, col) in [(0, 42, 62, 0xb84838), (64, 42, 62, 0x3a78a0), (22, 2, 62, 0xc89038)] {
        metal(&mut c, x, y, w, 40, col, 5);
        let r = ramp3(col);
        c.frame(x, y, w, 40, r[0]);
        c.rect(x, y, w, 2, r[3]);
        c.rect(x + 1, y + 37, w - 2, 2, r[1]);
    }
    c.write("MOLE", 74, 54, 2, rgb(0xe0ecf0), false);
    c
}
fn garage() -> Canvas {
    let mut g = Rng::new(9);
    let mut c = Canvas::new(104, 86);
    bricks(&mut c, 0, 6, 104, 80, 0x7c5a54, &mut g);
    cornice(&mut c, 0, 2, 104, 0x8a8478);
    for y in 0..58 {
        let k = [0xa0a8b4, 0x8890a0, 0x6c7488, 0x50566c][(y % 4) as usize];
        c.rect(12, 28 + y, 80, 1, rgb(k));
    }
    c.frame(11, 27, 82, 59, rgb(0x241c30));
    graffiti(&mut c, 18, 44, "LATE!", 3, 0x58d8c0);
    c
}
fn low_wall() -> Canvas {
    let mut g = Rng::new(4);
    let mut c = Canvas::new(96, 46);
    bricks(&mut c, 0, 4, 96, 42, 0x8c5c50, &mut g);
    c.rect(0, 0, 96, 3, rgb(0xa8a090));
    c.rect(0, 3, 96, 2, rgb(0x5a5058));
    graffiti(&mut c, 6, 18, "13", 2, 0xf0d040);
    for (x, q) in [(40, 0xe8e0d0), (58, 0xd8e4a0), (76, 0xf0b8a0)] {
        c.rect(x, 14, 14, 19, rgb(q));
        c.rect(x + 2, 16, 10, 6, mix(rgb(q), rgb(0x803050), 0.7));
        for i in 0..3 {
            c.rect(x + 2, 24 + i * 3, 10 - i * 2, 1, rgb(0x584858));
        }
    }
    c
}
fn fence() -> Canvas {
    let mut c = Canvas::new(96, 52);
    for y in 4..50 {
        for x in 0..96 {
            if (x + y) % 6 == 0 || (x + 600 - y) % 6 == 0 {
                c.set(x, y, rgb(0x707c90));
            }
        }
    }
    for x in [0, 47, 93] {
        c.rect(x, 0, 3, 52, rgb(0x8c98a8));
        c.rect(x + 2, 0, 1, 52, rgb(0x4c5468));
    }
    c.rect(0, 3, 96, 2, rgb(0xa0acbc));
    c.rect(0, 49, 96, 3, rgb(0x5a5a68));
    c.rect(20, 18, 26, 14, rgb(0xf0c838));
    c.frame(20, 18, 26, 14, rgb(0x2c2028));
    c.write("NO!", 26, 21, 1, rgb(0x2c2028), false);
    c
}
fn brewery() -> Canvas {
    let mut g = Rng::new(21);
    let mut c = Canvas::new(160, 130);
    bricks(&mut c, 0, 14, 160, 116, 0x9c4c3c, &mut g);
    for i in 0..10 {
        c.rect(i * 16, 6, 10, 8, rgb(0x8a4236));
        c.rect(i * 16, 6, 10, 2, rgb(0xb87868));
    }
    cornice(&mut c, 0, 14, 160, 0xb8a080);
    for i in 0..3 {
        // arched windows with a copper kettle behind
        let x = 12 + i * 50;
        for y in 0..56 {
            for xx in 0..34 {
                let (dx, dy) = (xx as f32 - 16.5, y as f32 - 17.0);
                if y < 17 && dx.hypot(dy) > 17.0 {
                    continue;
                }
                let mut q = mix(rgb(0xf8c870), rgb(0x8c4a30), y as f32 / 60.0);
                let kd = ((xx as f32 - 17.0) / 13.0).hypot((y as f32 - 44.0) / 22.0);
                if kd < 1.0 {
                    q = ramp(&[rgb(0x6a2c20), rgb(0xb8602c), rgb(0xe89848), rgb(0xffd890)], 0.9 - kd * 0.6 - (xx as f32 - 10.0) / 40.0, xx, y, 0.6);
                }
                c.set(x + xx, 36 + y, q);
                c.set_glow(x + xx, 36 + y, 150);
                if xx % 11 == 0 || y % 14 == 13 {
                    c.set(x + xx, 36 + y, rgb(0x33222c));
                }
            }
        }
    }
    board(&mut c, 80, 98, "HOPFEN & SONS", 1, 0x284030, 0xf0e0a0);
    c.rect(0, 122, 160, 8, rgb(0x54404a));
    c
}
fn underpass() -> Canvas {
    let mut c = Canvas::new(144, 134);
    plaster(&mut c, 0, 0, 144, 134, 0x6c7080, 31);
    c.rect(0, 0, 144, 14, rgb(0x3c4054));
    c.rect(0, 14, 144, 3, rgb(0x20202e));
    for i in 0..12 {
        let q = if i % 2 == 0 { 0xe8c040 } else { 0x2c2830 };
        c.rect(i * 12, 9, 12, 5, rgb(q));
    }
    // tiled lower half
    for y in 0..9 {
        for x in 0..18 {
            let q = mix(rgb(0x5c8c94), rgb(0x365c70), tnoise(x as f32 * 3.0, y as f32 * 3.0, 64.0, 20, 3));
            c.rect(x * 8, 62 + y * 8, 7, 7, q);
            c.rect(x * 8, 62 + y * 8, 7, 1, mix(q, [255; 3], 0.25));
        }
    }
    for (x, dark) in [(0, false), (18, true)] {
        c.rect(x, 17, if dark { 3 } else { 18 }, 117, rgb(if dark { 0x2a2c3c } else { 0x868a98 }));
    }
    graffiti(&mut c, 30, 72, "SING", 4, 0xc868e8);
    graffiti(&mut c, 62, 32, "OR RUN", 2, 0x80e060);
    // strip light
    c.rect(62, 22, 40, 4, rgb(0x2a2c3c));
    for x in 64..100 {
        c.lit(x, 24, rgb(0xd8fff0));
        c.lit(x, 25, rgb(0xb0e8d8));
    }
    c
}
fn club() -> Canvas {
    let mut g = Rng::new(77);
    let mut c = Canvas::new(120, 122);
    plaster(&mut c, 0, 6, 120, 116, 0x4c3c64, 12);
    cornice(&mut c, 0, 2, 120, 0x6c5c84);
    for i in 0..3 {
        window(&mut c, 14 + i * 36, 14, 18, 16, &mut g, rgb(0x8878a0));
    }
    neon(&mut c, 60, 44, "NACHT", 3, 0xff58b8);
    for x in 14..106 {
        c.lit(x, 70, rgb(0x48e8f0));
        c.lit(x, 72, rgb(0x48e8f0));
    }
    door(&mut c, 48, 122, 24, 42, 0x802848);
    for x in [16, 84] {
        c.rect(x, 82, 20, 30, rgb(0x201828));
        c.rect(x + 1, 83, 18, 28, rgb(0xc84878));
        c.disc(x as f32 + 10.0, 94.0, 6.0, 7.0, rgb(0xf8d060));
        c.rect(x + 3, 104, 14, 2, rgb(0xf8f0e0));
    }
    c
}
fn depot() -> Canvas {
    let mut g = Rng::new(50);
    let mut c = Canvas::new(208, 132);
    bricks(&mut c, 0, 24, 208, 108, 0x8c5a48, &mut g);
    for y in 0..24 {
        let w = 208 - (24 - y) * 5;
        c.rect((208 - w) / 2, y, w, 1, mix(rgb(0x4c5468), rgb(0x343a50), y as f32 / 24.0));
    }
    cornice(&mut c, 0, 24, 208, 0xb0a088);
    for (x, open) in [(12, true), (112, false)] {
        c.rect(x - 3, 52, 90, 80, rgb(0x4c3438));
        for y in 0..77 {
            for xx in 0..84 {
                let q = if open {
                    mix(rgb(0x2c2438), rgb(0x100c1c), y as f32 / 77.0)
                } else {
                    let k = [0x4c8068, 0x44745e, 0x3a6450, 0x2a4c40][(xx % 14 * 4 / 14) as usize];
                    mix(rgb(k), rgb(0x203030), (y % 26 < 2) as i32 as f32 * 0.6)
                };
                c.set(x + xx, 55 + y, q);
            }
        }
        for i in 0..3 {
            if !open {
                c.rect(x + 8 + i * 26, 64, 16, 16, rgb(0xe8c878));
                for p in 0..256 {
                    c.set_glow(x + 8 + i * 26 + p % 16, 64 + p / 16, 150);
                }
            }
        }
    }
    // nose of the stolen tram
    let t = tram();
    c.blit(&t.sub(t.w - 70, 0, 70, t.h), 14, 132 - t.h);
    board(&mut c, 104, 33, "DEPOT", 2, 0x20304c, 0xf8e8b0);
    c
}

/// Line 13.
pub fn tram() -> Canvas {
    let (w, h) = (236, 66);
    let mut c = Canvas::new(w, h);
    for y in 6..58 {
        let s = if y < 12 { (12 - y) / 2 } else { 0 };
        for x in 2 + s..w - 2 - s {
            let q = if y < 10 { 0x787888 } else if y < 36 { 0xf0e4c8 } else if y < 39 { 0xf8d058 } else if y < 54 { 0xc83038 } else { 0x40303c };
            c.set(x, y, mix(rgb(q), rgb(0x201838), ((y - 6) % 26) as f32 / 90.0));
        }
    }
    for i in 0..8 {
        let x = 10 + i * 27;
        let is_door = i % 3 == 1;
        let (hh, ww) = if is_door { (40, 20) } else { (18, 22) };
        c.rect(x - 1, 13, ww + 2, hh + 2, rgb(0x302838));
        for y in 0..hh {
            for xx in 0..ww {
                if is_door && xx == ww / 2 {
                    continue;
                }
                c.set(x + xx, 14 + y, mix(rgb(0xffeab0), rgb(0xd89858), y as f32 / hh as f32));
                c.set_glow(x + xx, 14 + y, 210);
            }
        }
        if !is_door {
            c.rect(x + 4, 26, 6, 6, rgb(0x8a5040));
            c.rect(x + 14, 26, 6, 6, rgb(0x8a5040));
        }
    }
    // front
    for y in 13..34 {
        for x in w - 12..w - 3 {
            c.set(x, y, mix(rgb(0x88b8d0), rgb(0x30506c), (y - 13) as f32 / 21.0));
        }
    }
    for y in 42..48 {
        for x in w - 7..w - 2 {
            c.lit(x, y, rgb(0xfffae0));
        }
    }
    c.rect(w - 62, 1, 40, 11, rgb(0x181420));
    c.write("13", w - 48, 3, 1, rgb(0xffb030), true);
    for x in [26, 48, 180, 202] {
        c.disc(x as f32 + 4.0, 59.0, 6.5, 6.5, rgb(0x282430));
        c.disc(x as f32 + 4.0, 59.0, 3.0, 3.0, rgb(0x7c7888));
    }
    // pantograph
    c.line(100, 6, 112, 1, rgb(0x505060));
    c.line(112, 1, 124, 6, rgb(0x505060));
    c.rect(104, 0, 16, 1, rgb(0x707080));
    c
}

fn shelter() -> Canvas {
    let mut c = Canvas::new(84, 64);
    c.rect(0, 4, 72, 4, rgb(0x505c74));
    c.rect(0, 4, 72, 1, rgb(0x9cacc4));
    for x in [2, 35, 67] {
        c.rect(x, 8, 3, 56, rgb(0x5c6880));
        c.rect(x, 8, 1, 56, rgb(0x98a8c0));
    }
    for y in 14..46 {
        for x in 5..67 {
            if x == 35 || x == 36 || x == 37 {
                continue;
            }
            if (x + y) % 23 < 3 {
                c.set(x, y, rgb(0x7c9cb8));
            } else if (x + y) % 2 == 0 {
                c.set(x, y, rgb(0x42566e));
            }
        }
    }
    c.rect(8, 48, 54, 3, rgb(0xb07848));
    c.rect(8, 51, 54, 1, rgb(0x6a4430));
    for x in [12, 56] {
        c.rect(x, 52, 2, 12, rgb(0x40485c));
    }
    // sign
    c.rect(77, 14, 2, 50, rgb(0x8894a8));
    c.disc(78.0, 9.0, 6.0, 8.0, rgb(0xf0c838));
    c.disc(78.0, 9.0, 4.5, 6.5, rgb(0x2c6c48));
    for yy in 1..17 {
        for xx in 72..84 {
            c.set_glow(xx, yy, 130);
        }
    }
    c.write("T", 76, 6, 1, rgb(0xf8f0d0), true);
    c
}
fn tree() -> Canvas {
    let mut c = Canvas::new(56, 84);
    let bark = [rgb(0x2c1c24), rgb(0x54382c), rgb(0x7a5440)];
    c.rect(25, 46, 6, 38, bark[1]);
    c.rect(25, 46, 2, 38, bark[2]);
    c.rect(30, 46, 1, 38, bark[0]);
    let leaf = [rgb(0x14302c), rgb(0x1f4a38), rgb(0x34703e), rgb(0x5c9848)];
    for (x, y, r) in [(28., 20., 18.), (14., 32., 13.), (42., 32., 13.), (28., 38., 15.), (20., 16., 11.), (38., 17., 11.)] {
        c.ball(x, y, r, r * 0.86, &leaf, 1.4);
    }
    let s = c.clone();
    for y in 0..56 {
        for x in 0..56 {
            if s.solid(x, y) && fbm(x as f32, y as f32, 56.0, 14, 8) < 0.33 {
                c.set(x, y, leaf[0]);
            }
        }
    }
    c.rect(18, 81, 20, 3, rgb(0x4c4854));
    c
}

fn skyline(seed: u64, port: bool) -> Canvas {
    let mut g = Rng::new(seed);
    let mut c = Canvas::new(384, 110);
    let mut x = 0;
    while x < 384 {
        let w = g.range(18, 40).min(384 - x);
        let h = g.range(24, if port { 48 } else { 92 });
        let q = mix(rgb(0x2a2a50), rgb(0x3a3560), g.f());
        c.rect(x, 110 - h, w, h, q);
        c.rect(x, 110 - h, w, 1, mix(q, rgb(0x9080b0), 0.4));
        if g.chance(0.3) {
            c.rect(x + w / 2, 110 - h - 9, 1, 9, q);
        }
        for wy in 0..h / 6 {
            for wx in 0..w / 5 {
                if g.chance(0.2) {
                    let (px, py) = (x + 2 + wx * 5, 110 - h + 4 + wy * 6);
                    if px < x + w - 2 {
                        c.rect(px, py, 2, 3, rgb(*g.pick(&[0xf0b860, 0xf8d890, 0x90a8d8])));
                    }
                }
            }
        }
        x += w;
    }
    if port {
        for x in [40, 170, 290] {
            // cranes
            let q = rgb(0x343058);
            c.rect(x, 20, 5, 90, q);
            c.rect(x + 24, 20, 5, 90, q);
            c.rect(x - 34, 18, 96, 5, q);
            for i in 0..14 {
                c.line(x + 2, 4, x - 34 + i * 7, 18, if i % 7 == 0 { q } else { continue });
            }
            c.rect(x, 4, 5, 16, q);
            c.rect(x - 20, 23, 1, 24, q);
            c.lit(x + 2, 3, rgb(0xff5040));
        }
    }
    c
}

fn pavement(seed: u32) -> Canvas {
    let mut c = Canvas::new(128, 30);
    let r = ramp3(0x7a7888);
    for y in 0..30 {
        for x in 0..128 {
            let (sx, sy) = ((x + if y / 9 % 2 == 0 { 0 } else { 10 }) % 128 / 16, y / 9);
            let edge = (x + if y / 9 % 2 == 0 { 0 } else { 10 }) % 16 == 0 || y % 9 == 0;
            let n = tnoise(sx as f32 * 4.0 + 1.0, sy as f32 * 4.0 + 1.0, 128.0, 32, seed);
            let k = fbm(x as f32, y as f32, 128.0, 16, seed + 3);
            let q = ramp(&r, if edge { 0.12 } else { 0.42 + n * 0.25 + (k - 0.5) * 0.4 }, x, y, 0.5);
            c.set(x, y, q);
        }
    }
    c.rect(0, 25, 128, 2, rgb(0xa8a4ac));
    c.rect(0, 27, 128, 3, rgb(0x403c50));
    c
}
/// Rail heads, rows of the road picture.
const RAILS: [i32; 2] = [20, 44];
fn road(cobble: bool, seed: u32) -> Canvas {
    let mut c = Canvas::new(128, 72);
    let r = if cobble { ramp3(0x5c5864) } else { ramp3(0x4a4a5a) };
    for y in 0..72 {
        for x in 0..128 {
            let n = fbm(x as f32, y as f32, 128.0, 12, seed);
            let track = (RAILS[0] - 5..RAILS[1] + 7).contains(&y);
            let q = if cobble || track {
                let ox = if y / 6 % 2 == 0 { 0 } else { 4 };
                let edge = (x + ox) % 8 == 0 || y % 6 == 0;
                let t = tnoise(((x + ox) / 8) as f32 + 0.5, (y / 6) as f32 + 0.5, 16.0, 16, seed + 2);
                ramp(&r, if edge { 0.1 } else { 0.4 + t * 0.35 + (n - 0.5) * 0.3 + (y % 6 == 1) as i32 as f32 * 0.2 }, x, y, 0.4)
            } else {
                ramp(&r, 0.45 + (n - 0.5) * 0.9, x, y, 0.8)
            };
            c.set(x, y, q);
        }
    }
    for y in RAILS {
        c.rect(0, y - 1, 128, 1, rgb(0x1c1826));
        c.rect(0, y, 128, 1, rgb(0xb8c4d4));
        c.rect(0, y + 1, 128, 1, rgb(0x6c7488));
        c.rect(0, y + 2, 128, 1, rgb(0x1c1826));
    }
    // sewer lid
    c.disc(100.0, 60.0, 9.0, 4.0, rgb(0x2a2834));
    c.disc(100.0, 60.0, 7.5, 3.0, rgb(0x585868));
    for i in 0..4 {
        c.rect(95 + i * 3, 58, 1, 4, rgb(0x2a2834));
    }
    c
}


pub fn build(a: &mut AtlasBuilder) {
    let mut house = |n: &str, mut c: Canvas| {
        c.auto_height(2.5, 2.2);
        a.add(n, c.clone(), 0.0, c.h as f32);
    };
    house("flat0", flat(3, 0xa86850, true));
    house("flat1", flat(8, 0x9c9470, false));
    house("flat2", flat(14, 0x607c90, false));
    house("flat3", flat(19, 0x84506c, true));
    house("kiosk", shop(31, 0x8c7058, "KIOSK 24", 0x1c4878, 0xffe060, [0x2868a8, 0xf0ece0], &[0xe04040, 0x40a0e0, 0xf0d040, 0x50b060, 0xf0f0f0]));
    house("grill", shop(32, 0x78504c, "OMAS GRILL", 0x8c1c24, 0xfff0c0, [0xd03838, 0xf8e8c8], &[0xc86830, 0xe8b050, 0x8c3c28, 0xf0e8d8]));
    house("books", shop(33, 0x5c6c5c, "OLD BOOKS", 0x244830, 0xf8e8b0, [0x38684c, 0xe0d0a0], &[0x903c3c, 0x3c5c90, 0x4c7c4c, 0xb08c40, 0x6c4880]));
    house("sport", shop(34, 0x646480, "SPORT-ECK", 0x282848, 0x70f0d0, [0xf08030, 0x303050], &[0xf08030, 0xf0f0f0, 0x40c0b0, 0xe04870]));
    house("ware", warehouse());
    house("boxes", containers());
    house("garage", garage());
    house("wall", low_wall());
    house("fence", fence());
    house("brew", brewery());
    house("under", underpass());
    house("club", club());
    house("depot", depot());
    a.stand("shelter", finish(&shelter()));
    a.stand("tree", finish(&tree()));
    a.stand("tram", finish(&tram()));
    a.add("skyline0", skyline(5, true), 0.0, 110.0);
    a.add("skyline1", skyline(6, false), 0.0, 110.0);
    for (n, mut c) in [("pave0", pavement(3)), ("pave1", pavement(9)), ("road0", road(true, 5)), ("road1", road(false, 6))] {
        c.auto_height(1.0, 1.8);
        a.add(n, c, 0.0, 0.0);
    }
    let mut sky = Canvas::new(32, 220);
    let r = [rgb(0x0e1030), rgb(0x1a1848), rgb(0x2e2460), rgb(0x503070), rgb(0x84406c), rgb(0xb8605c)];
    for y in 0..220 {
        for x in 0..32 {
            sky.set(x, y, ramp(&r, (y as f32 / 200.0).powf(1.5), x, y, 1.0));
        }
    }
    a.add("sky", sky, 0.0, 0.0);
    let mut m = Canvas::new(30, 30);
    m.disc(15.0, 15.0, 13.0, 13.0, rgb(0xf8ecc8));
    for (x, y, q) in [(10., 11., 3.), (19., 17., 4.), (13., 21., 2.), (20., 8., 2.)] {
        m.disc(x, y, q, q, rgb(0xdcc8a4));
    }
    a.center("moon", m);
}
