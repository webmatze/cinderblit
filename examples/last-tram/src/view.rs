//! Draws the street and everybody in it. Reads the world, never changes it.
use crate::art::people::{hands, Hands};
use crate::content::*;
use crate::sim::*;
use cinderblit::app::TICK as DT;
use cinderblit::camera::parallax;
use cinderblit::canvas::{rgb, unit};
use cinderblit::fx::{Effects, Look as Fx, Part};
use cinderblit::cut::How;
use cinderblit::gfx::Post;
use cinderblit::{Audio, Cut, Renderer, Spr};

/// Lower edge of the picture in the world.
pub const FLOOR: f32 = 250.0;

pub struct View {
    pub fx: Effects,
    pub time: f32,
    hands: Hands,
    /// change between two streets
    pub cut: Cut,
    pub banner: f32,
    pub boss_t: f32,
    pub cash: f32,
    white: f32,
    desat: f32,
}

/// Picture for what somebody is doing.
fn pose(a: &Actor, time: f32) -> &'static str {
    let big = match a.hold {
        Hold::Nothing => false,
        Hold::Item(t, _) => t.big(),
        Hold::Body(_) => true,
    };
    let two = |n: f32, p: [&'static str; 2]| p[(time * n) as usize % 2];
    match a.st {
        St::Free if big => ["carry0", "carry1"][a.walk as usize % 2],
        St::Free if a.walk > 0.0 && a.running => ["run0", "run1", "run2", "run3"][a.walk as usize % 4],
        St::Free if a.walk > 0.0 => ["walk0", "walk1", "walk2", "walk3"][a.walk as usize % 4],
        St::Free => two(2.2 + a.id as f32 % 3.0 * 0.15, ["idle0", "idle1"]),
        St::Act(m) => {
            let b = blow(m);
            let wind = b.wind + if a.player() || matches!(m, Mv::JumpKick | Mv::Ram | Mv::Slam) { 0 } else { FOE_WIND };
            let k = if a.t < wind { 0 } else if a.t < wind + b.hit + b.rest / 2 { 1 } else { 2 };
            match m {
                Mv::Jab => ["jab0", "jab1", "idle0"][k],
                Mv::Cross => ["jab0", "jab2", "idle0"][k],
                Mv::Upper => ["up0", "up1", "idle0"][k],
                Mv::Kick => ["kick0", "kick1", "idle0"][k],
                Mv::Heel => ["kick0", "kick2", "idle0"][k],
                Mv::Ram => ["ram", "ram", "idle1"][k],
                Mv::JumpKick => "jkick",
                Mv::Swing => if k == 0 { "sw0" } else if a.t < wind + 4 { "sw1" } else { "sw2" },
                Mv::Slam => if a.t < b.wind { "lift0" } else if a.t >= 190 { "rise" } else if a.vz > 0.0 { "cheer0" } else { "jump1" },
            }
        }
        St::Air => if a.vz > 0.0 { "jump0" } else { "jump1" },
        St::Pick => "lift0",
        St::Toss => if a.t < 8 { "toss0" } else { "toss1" },
        St::Hurt => ["hurt0", "hurt1"][a.stun as usize % 2],
        St::Dizzy => two(3.0, ["dizzy0", "dizzy1"]),
        St::Fly => "fly",
        St::Down | St::Held | St::Out => "down",
        St::Rise => "rise",
        St::Cheer => two(3.2, ["cheer0", "cheer1"]),
    }
}

impl View {
    pub fn new() -> View {
        View { fx: Effects::new(), time: 0.0, hands: hands(), cut: Cut::default(), banner: 99.0, boss_t: 99.0, cash: 0.0, white: 0.0, desat: 0.0 }
    }
    pub fn events(&mut self, w: &mut World, a: &Audio) {
        for e in std::mem::take(&mut w.evs) {
            match e {
                Ev::Snd(s, x) => {
                    let p = self.fx.rng.vary(s.vary());
                    let pan = if w.visit.is_some() { 0.0 } else { (x - w.cam.x) / 260.0 };
                    a.play(s as usize, 0.9, p, pan);
                }
                Ev::Hit(x, y, z, hard) => {
                    let mut p = Part::new(Fx::Star, x, y + 1.0, if hard { 0.22 } else { 0.14 }, if hard { rgb(0xffe080) } else { rgb(0xffffff) });
                    p.z = z;
                    self.fx.parts.push(p);
                    self.fx.many_at(if hard { 7 } else { 3 }, (x, y, z), Fx::Hot(2.0), (0.12, 0.3), (40.0, 130.0), (20.0, 110.0), 260.0, &[rgb(0xfff0a0), rgb(0xffb040)], rgb(0xe04020));
                    if hard {
                        self.fx.lamp(x, y, 60.0, 0xffd080, 0.16);
                    }
                }
                Ev::Dust(x, y, n) => self.fx.many(n, x, y, Fx::Puff, (0.2, 0.5), (12.0, 46.0), (0.0, 12.0), 0.0, &[rgb(0xa8a0b0), rgb(0x888098)], rgb(0x605870)),
                Ev::Break(t, x, y, z) => {
                    let cols: &[u32] = match t {
                        Thing::Crate | Thing::Bat => &[0xd8a868, 0xb8824c, 0x8c5c38],
                        Thing::Bottle => &[0x60b850, 0x2c7048, 0xe0f8e0],
                        _ => &[0xa8b4c8, 0x606880, 0x4c5670],
                    };
                    let cols: Vec<_> = cols.iter().map(|c| rgb(*c)).collect();
                    self.fx.many_at(18, (x, y, z), Fx::Px(2.0), (0.4, 0.9), (20.0, 110.0), (40.0, 160.0), 420.0, &cols, cols[2]);
                }
                Ev::Say(s, x, y, c) => self.fx.say(s, x, y, rgb(c)),
                Ev::Shake(k) => self.fx.shake = self.fx.shake.max(k),
                Ev::Wave(x, y, k) => self.fx.wave(x, y, k),
                Ev::Entered => {
                    self.cut.start(How::Iris);
                    self.fx.clear();
                    self.banner = 0.0;
                    self.boss_t = 99.0;
                }
                Ev::BossIn => self.boss_t = 0.0,
                Ev::BossDown => self.white = 0.7,
                Ev::Lost => a.duck(0.1),
                Ev::Won => self.white = 1.0,
            }
        }
    }

    pub fn tick(&mut self, w: &World) {
        self.time += DT;
        if w.stop <= 0 && w.visit.is_none() {
            self.fx.tick();
        }
        self.banner += DT;
        self.boss_t += DT;
        self.white = (self.white - DT * 0.8).max(0.0);
        self.cash += (w.cash as f32 - self.cash) * 0.2;
        self.desat += (if w.lost.is_some() { 0.9 } else { 0.0 } - self.desat) * 0.05;
        self.cut.tick();
    }

    pub fn world(&mut self, g: &mut Renderer, w: &World, shake: f32, crt: bool) {
        let d = w.def();
        let (vw, vh) = (g.vw as f32, g.vh as f32);
        g.cam = w.cam.corner((vw, vh), (0.0, FLOOR - vh, d.len(), FLOOR));
        let (sx, sy) = self.fx.jolt(self.time, shake);
        g.cam = (g.cam.0 + sx.round(), g.cam.1 + (sy * 0.7).round());
        let (x, y) = w.players().next().map_or((w.cam.x, 160.0), |p| (p.x, p.y - 18.0));
        let trans = self.cut.draw(g, x, y);
        let k = self.white;
        g.post = Post {
            ambient: d.ambient,
            bloom: 0.6,
            vignette: 0.35,
            tint: [1.0 + k, 1.0 + k, 1.0 + k],
            desat: self.desat,
            crt,
            waves: self.fx.waves_on_screen(g.cam),
            time: self.time,
            trans,
            ..Post::default()
        };
        street(g, d, self.time);
        if w.boss_waits() {
            let s = g.spr("barrier");
            g.world(WALK.1, Spr::new(s, d.len() - 30.0, 168.0).stand(WALK.1));
            g.light(d.len() - 30.0, 200.0, 40.0, 70.0, [1.0, 0.25, 0.15], 0.6 + 0.4 * (self.time * 5.0).sin(), false);
        }
        for t in &w.things {
            item(g, t.k, t.x, t.y, t.z, t.spin, t.vx < 0.0);
        }
        for q in &w.drops {
            if q.t > DROP_LIFE - 180 && q.t / 5 % 2 == 0 {
                continue;
            }
            shade(g, 0, q.x, q.y);
            let s = if q.val == 0 { g.spr("i_pretzel") } else { g.spr(&format!("coin{}_{}", if q.val >= 200 { 2 } else if q.val >= 50 { 1 } else { 0 }, (self.time * 9.0 + q.x * 0.1) as usize % 4)) };
            let off = if q.val == 0 { (-9.0, -12.0) } else { (0.0, 0.0) };
            g.world(q.y, Spr::new(s, q.x.round() + off.0, (q.y - q.z).round() + off.1).stand(q.y));
        }
        for a in &w.actors {
            self.actor(g, w, a);
        }
        // doors say how to get in
        if let Some(p) = w.players().find(|p| p.st == St::Free) {
            if let Some(q) = d.doors().iter().find(|q| (q.0 - p.x).abs() < 26.0 && p.y < WALK.0 + 22.0) {
                let y = WALL - 60.0 + ((self.time * 5.0).sin() * 1.5).round();
                g.label("up: go in", q.0, y, rgb(0xffe880), 1.0);
            }
        }
        self.fx.draw(g);
    }

    fn actor(&self, g: &mut Renderer, w: &World, a: &Actor) {
        let blink = (a.st == St::Out && !a.player() && a.t > 35) || (a.inv > 0 && a.st == St::Free && a.player());
        if a.st != St::Held {
            shade(g, if matches!(a.st, St::Down | St::Out | St::Fly) { 2 } else { 1 }, a.x, a.y);
        }
        if blink && (self.time * 20.0) as i32 % 2 == 0 {
            return;
        }
        let l = &LOOKS[a.look];
        let p = pose(a, self.time);
        let left = a.face < 0.0;
        // a shiver while the blow sinks in
        let jolt = if w.stop > 0 && a.flash > 0 { if w.stop % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
        let (x, y) = (a.x.round() + jolt, (a.y - a.z).round());
        let s = g.spr(&format!("{}_{p}", l.name));
        g.world(a.y, Spr::new(s, x, y).flip(left).stand(a.y).flash(if a.flash > 2 { 0.65 } else { 0.0 }));
        if let Hold::Item(t, _) = a.hold {
            let (hx, hy, an) = self.hands.get(p).copied().unwrap_or((4.0, 20.0, 0.0));
            let s = g.spr(t.sprite());
            if t.big() {
                let top = if p == "lift0" { 8.0 } else { 38.0 * l.tall };
                g.world(a.y + 0.2, Spr::new(s, x + a.face * if p == "toss1" { 14.0 } else { 1.0 }, y - top + if p == "toss1" { 12.0 } else { 0.0 }).flip(left).stand(a.y));
            } else {
                let an = if p.starts_with("sw") { an } else { an + 1.0 };
                let s = Spr::new(s, x + a.face * hx * l.tall, y - hy * l.tall).flip(left).rot(-an * a.face).stand(a.y);
                g.world(a.y + 0.2, s);
            }
        }
        if a.st == St::Dizzy || (a.st == St::Down && a.hp > 0 && !a.player()) {
            let top = if a.st == St::Dizzy { a.tall() + 2.0 } else { 14.0 };
            let q = g.spr("dizzy");
            for i in 0..3 {
                let r = self.time * 5.0 + i as f32 * 2.1;
                g.over(Spr::new(q, x + (r.cos() * 9.0).round() - if a.st == St::Down { a.face * 14.0 } else { 0.0 }, y - top + (r.sin() * 3.0).round()));
            }
        }
        if w.two && a.player() && a.up() {
            let Who::Player(p) = a.who else { return };
            g.label(["1", "2"][p], x, y - a.tall() - 13.0, rgb([0xff8078, 0x70f0d8][p]), 0.9);
        }
    }
}

fn shade(g: &mut Renderer, k: usize, x: f32, y: f32) {
    let s = g.spr(["shade0", "shade1", "shade2"][k]);
    g.world(145.0, Spr::new(s, x.round(), y.round()).a(0.5));
}
fn item(g: &mut Renderer, k: Thing, x: f32, y: f32, z: f32, spin: f32, left: bool) {
    shade(g, if k.big() { 1 } else { 0 }, x, y);
    let s = g.spr(k.sprite());
    let (x, y0) = (x.round(), (y - z).round());
    if k.big() {
        // turns about its middle
        let mut s = s;
        let h = s.h;
        s.oy = h / 2.0;
        let r = if k == Thing::Tire || z > 0.0 { spin } else { 0.0 };
        g.world(y, Spr::new(s, x, y0 - h / 2.0 + 1.0).rot(r).stand(y));
    } else {
        let mut s = s;
        s.ox = s.w / 2.0;
        g.world(y, Spr::new(s, x, y0 - 2.0).rot(if z > 0.0 { spin * 3.0 } else { 0.12 }).flip(left).stand(y));
    }
}

/// Sky, houses, pavement and lamps.
pub fn street(g: &mut Renderer, d: &Stage, time: f32) {
    let (cx, cy, vw) = (g.cam.0, g.cam.1, g.vw as f32);
    let sky = g.spr("sky");
    let top = WALL - 206.0;
    if cy < top {
        let s = g.px(cx - 8.0, cy - 8.0, vw + 16.0, top - cy + 9.0, rgb(0x0e1030), 1.0);
        g.world(-300.0, s.emis(0.8));
    }
    for i in 0..=(vw as i32 / 32 + 1) {
        g.world(-300.0, Spr::new(sky, cx - 8.0 + i as f32 * 32.0, top).emis(0.8));
    }
    let m = g.spr("moon");
    g.world(-290.0, Spr::new(m, parallax(300.0, cx, 0.03), 14.0).emis(0.9));
    let far = g.spr(if d.port { "skyline0" } else { "skyline1" });
    let mut x = 0.0;
    while x < d.len() {
        let sx = parallax(x, cx, 0.35);
        if sx < cx + vw && sx + far.w > cx {
            g.world(-280.0, Spr::new(far, sx, WALL + 1.0).emis(0.75));
        }
        x += far.w;
    }
    let vis = |x: f32, w: f32| x < cx + vw + 70.0 && x + w > cx - 70.0;
    let wet = if d.rain { 0.6 } else { 0.22 };
    // ground, continued beyond both ends
    let (pave, road) = (g.spr(if d.cobble { "pave0" } else { "pave1" }), g.spr(if d.cobble { "road0" } else { "road1" }));
    let i0 = (cx / 128.0).floor() as i32 - 1;
    for i in i0..=i0 + vw as i32 / 128 + 3 {
        let x = i as f32 * 128.0;
        g.world(50.0, Spr::new(pave, x, WALL));
        g.world(50.0, Spr::new(road, x, WALL + 30.0));
    }
    let mut x = 0.0;
    for h in d.houses {
        let w = house_w(h);
        if *h != "gap" && vis(x, w) {
            let s = g.spr(h);
            g.world(140.0, Spr::new(s, x, WALL).stand(WALL));
            // what shines in the front shines on the street
            let mid = x + w / 2.0;
            let glow: Option<(u32, f32, f32)> = match *h {
                "kiosk" => Some((0x80b8ff, 1.0, 104.0)),
                "grill" => Some((0xff7850, 1.0, 104.0)),
                "books" => Some((0xb0ffb0, 0.8, 104.0)),
                "sport" => Some((0x70ffe0, 0.9, 104.0)),
                "club" => Some((0xff50b0, 0.75, 120.0)),
                "brew" => Some((0xffa850, 0.9, 110.0)),
                "under" => Some((0xb0ffe8, 0.9 + 0.1 * (time * 23.0).sin() * ((time * 0.7).sin() > 0.93) as i32 as f32 * 6.0, 120.0)),
                _ => None,
            };
            if let Some((c, k, r)) = glow {
                let c = unit(c);
                g.light(mid, WALL + 14.0, 40.0, r, c, k, false);
                let s = g.spr("wet");
                for o in [-22.0, 0.0, 22.0] {
                    g.glow(Spr::new(s, mid + o, WALL + 8.0).scale(1.0, 1.2).col(c).a(wet * 0.5 * k));
                }
            }
        } else if *h == "gap" && vis(x, w) {
            let s = g.spr("tree");
            g.world(WALL + 3.0, Spr::new(s, x + w / 2.0, WALL + 4.0).stand(WALL + 4.0));
        }
        x += w;
    }
    // the stop you start from
    if vis(20.0, 90.0) {
        let s = g.spr("shelter");
        g.world(WALL + 5.0, Spr::new(s, 62.0, WALL + 6.0).stand(WALL + 6.0));
    }
    // lamps stand between houses, so they hide no sign
    let (mut edge, mut last) = (0.0, 0.0);
    let mut lamps = vec![];
    for h in d.houses {
        if edge - last > 125.0 {
            lamps.push(edge);
            last = edge;
        }
        edge += house_w(h);
    }
    for (i, x) in lamps.into_iter().enumerate() {
        if vis(x - 60.0, 140.0) {
            let s = g.spr("lamp");
            g.world(WALL + 7.0, Spr::new(s, x, WALL + 8.0).stand(WALL + 8.0));
            let c = [1.0, 0.82, 0.55];
            g.light(x + 17.0, WALL + 34.0, 62.0, 128.0, c, 1.05, false);
            let s = g.spr("cone");
            g.glow(Spr::new(s, x + 17.0, WALL - 87.0).scale(1.0, 1.15).col(c).a(0.13));
            let s = g.spr("wet");
            g.glow(Spr::new(s, x + 17.0, WALL + 34.0).scale(1.3, 1.0).col(c).a(wet * 0.55));
            if i % 3 == 1 && d.doors().iter().all(|q| (q.0 - x - 58.0).abs() > 40.0) {
                let s = g.spr("bench");
                g.world(WALL + 6.0, Spr::new(s, x + 58.0, WALL + 7.0).stand(WALL + 7.0));
            }
        }
        if vis(x + 90.0, 10.0) {
            let s = g.spr("bollard");
            g.world(WALL + 28.0, Spr::new(s, x + 92.0, WALL + 28.0).stand(WALL + 28.0));
        }
    }
    if d.rain {
        for i in 0..90 {
            let k = i as f32;
            let fall = (time * (1.5 + k % 7.0 * 0.05) + k * 0.377).fract();
            let x = cx + (k * 47.3 + (cx * 0.8) - fall * 30.0).rem_euclid(vw + 30.0);
            let y = cy + fall * (g.vh as f32 + 20.0) - 10.0;
            let s = g.px(x.floor(), y.floor(), 1.0, 7.0, rgb(0x88a8d8), 0.22);
            g.glow(s);
            if i % 3 == 0 {
                let p = (time * 2.3 + k * 0.61).fract();
                let gx = ((k * 83.7).rem_euclid(vw + 60.0) + cx - (cx % (vw + 60.0)) * 0.0).floor();
                let s = g.px(gx, WALL + 12.0 + (k * 31.7) % 86.0, 1.0 + (p * 4.0).floor(), 1.0, rgb(0x98b8e8), 0.3 * (1.0 - p));
                g.glow(s);
            }
        }
    }
}
