//! Everyone in the street. One skeleton, many clothes: a pose says where hands and feet are, elbows
//! and knees follow, and limbs are painted as shaded tubes. Heads are ASCII.
use super::*;
use std::collections::HashMap;

type P = (f32, f32);

#[derive(Clone, Copy)]
pub struct Pose {
    hip: P,
    chest: P,
    head: P,
    /// near, far
    hands: [P; 2],
    feet: [P; 2],
    face: Face,
    /// lying on the back
    flat: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Calm,
    Shout,
    Ouch,
    Out,
}
use Face::*;

const fn p(hip: P, chest: P, head: P, near: P, far: P, fnear: P, ffar: P, face: Face) -> Pose {
    Pose { hip, chest, head, hands: [near, far], feet: [fnear, ffar], face, flat: false }
}
const fn flat(mut a: Pose) -> Pose {
    a.flat = true;
    a
}

/// x = forward, y = up from the ground.
pub const POSES: &[(&str, Pose)] = &[
    ("idle0", p((0., 13.), (0.5, 22.), (2., 32.), (6., 20.), (9., 23.), (-4., 2.), (5., 2.), Calm)),
    ("idle1", p((0., 12.4), (0.5, 21.2), (2., 31.), (6., 19.), (9., 22.), (-4., 2.), (5., 2.), Calm)),
    ("walk0", p((0., 13.), (0.8, 22.), (2., 32.), (-3., 15.), (7., 17.), (5., 2.), (-5., 3.), Calm)),
    ("walk1", p((0., 13.8), (0.8, 23.), (2., 33.), (1., 14.), (3., 15.), (0., 2.), (0., 5.), Calm)),
    ("walk2", p((0., 13.), (0.8, 22.), (2., 32.), (6., 17.), (-3., 15.), (-5., 3.), (5., 2.), Calm)),
    ("walk3", p((0., 13.8), (0.8, 23.), (2., 33.), (3., 14.), (1., 15.), (0., 5.), (0., 2.), Calm)),
    ("run0", p((0., 13.), (4., 21.5), (7., 31.), (-4., 19.), (12., 22.), (9., 5.), (-9., 6.), Shout)),
    ("run1", p((0., 12.), (4., 20.5), (7., 30.), (1., 15.), (7., 18.), (2., 2.), (-4., 8.), Shout)),
    ("run2", p((0., 13.), (4., 21.5), (7., 31.), (12., 22.), (-4., 19.), (-9., 6.), (9., 5.), Shout)),
    ("run3", p((0., 12.), (4., 20.5), (7., 30.), (7., 18.), (1., 15.), (-4., 8.), (2., 2.), Shout)),
    ("jab0", p((-0.5, 12.5), (-0.5, 21.5), (0.5, 31.5), (-9., 16.), (7., 23.), (-5., 2.), (5., 2.), Calm)),
    ("jab1", p((1.5, 12.5), (3., 21.5), (4., 31.5), (2., 20.), (15., 23.5), (-5., 2.), (6., 2.), Shout)),
    ("jab2", p((2., 12.2), (5., 21.), (5., 31.), (17., 23.), (4., 20.), (-6., 2.), (7., 2.), Shout)),
    ("up0", p((0., 10.), (2., 18.5), (4., 28.), (3., 12.), (8., 20.), (-5., 2.), (6., 2.), Calm)),
    ("up1", p((2., 15.), (3., 24.5), (2.5, 34.), (10., 38.), (1., 19.), (-3., 4.), (5., 2.), Shout)),
    ("kick0", p((0., 13.), (-1.5, 22.), (0., 32.), (3., 20.), (5., 22.), (4., 9.), (-1., 2.), Calm)),
    ("kick1", p((1., 13.5), (-4., 21.), (-4., 31.), (-8., 18.), (2., 20.), (15., 18.), (-1., 2.), Shout)),
    ("kick2", p((1., 13.5), (-6., 19.5), (-8., 29.), (-11., 16.), (-1., 17.), (13., 26.), (-1., 2.), Shout)),
    ("ram", p((2., 12.), (9., 19.), (14., 27.), (14., 14.), (7., 13.), (-9., 5.), (4., 2.), Shout)),
    ("jump0", p((0., 15.), (1.5, 24.), (3., 34.), (8., 27.), (-5., 24.), (4., 8.), (-4., 4.), Calm)),
    ("jump1", p((0., 15.), (0.5, 24.), (2., 34.), (8., 31.), (-7., 30.), (-4., 6.), (5., 7.), Calm)),
    ("jkick", p((-1., 15.), (-5., 23.), (-4., 33.), (-9., 21.), (1., 21.), (13., 12.), (0., 9.), Shout)),
    ("hurt0", p((0., 13.), (-3., 21.5), (-4., 31.), (3., 17.), (5., 25.), (-4., 2.), (6., 2.), Ouch)),
    ("hurt1", p((-1., 12.), (3., 19.), (7., 27.), (5., 13.), (7., 14.), (-5., 2.), (4., 2.), Ouch)),
    ("dizzy0", p((0., 12.), (-1.5, 20.5), (-2., 30.), (-3., 11.), (3., 11.), (-4., 2.), (5., 2.), Out)),
    ("dizzy1", p((0., 12.), (2., 20.5), (4., 29.5), (3., 11.), (6., 11.), (-4., 2.), (5., 2.), Out)),
    ("fly", flat(p((0., 13.), (-1., 22.), (-2.5, 31.), (6., 29.), (9., 26.), (7., 4.), (4., 1.), Ouch))),
    ("down", flat(p((0., 13.), (0., 22.), (0.5, 31.), (0., 13.), (4., 30.), (0., 1.), (4., 2.), Out))),
    ("rise", p((-3., 7.), (1., 14.), (4., 23.), (7., 3.), (6., 9.), (-6., 2.), (4., 2.), Ouch)),
    ("lift0", p((-1., 9.), (4., 16.), (7., 24.5), (10., 5.), (11., 6.), (-5., 2.), (4., 2.), Calm)),
    ("carry0", p((0., 13.), (0., 22.), (1.5, 31.), (-4., 37.), (6., 38.), (4., 2.), (-4., 2.), Shout)),
    ("carry1", p((0., 13.8), (0., 23.), (1.5, 32.), (-4., 38.), (6., 39.), (-1., 2.), (1., 4.), Shout)),
    ("toss0", p((-1., 12.), (-4., 20.5), (-4., 30.), (-9., 34.), (-2., 36.), (-5., 2.), (5., 2.), Calm)),
    ("toss1", p((2., 12.), (6., 20.), (8., 29.), (17., 22.), (15., 24.), (-6., 2.), (7., 2.), Shout)),
    ("sw0", p((-1., 12.5), (-2., 21.5), (-1., 31.5), (-8., 29.), (-3., 27.), (-5., 2.), (5., 2.), Calm)),
    ("sw1", p((2., 12.), (5., 20.5), (6., 30.), (16., 21.), (12., 20.), (-6., 2.), (7., 2.), Shout)),
    ("sw2", p((2., 11.), (6., 18.5), (8., 28.), (11., 9.), (9., 11.), (-6., 2.), (7., 2.), Shout)),
    ("cheer0", p((0., 13.), (0., 22.5), (1., 32.5), (6., 38.), (-4., 17.), (-4., 2.), (4., 2.), Shout)),
    ("cheer1", p((0., 15.), (0., 24.5), (1., 34.5), (7., 41.), (-5., 19.), (-3., 4.), (4., 4.), Shout)),
    ("sit", p((0., 8.), (-1., 17.), (0., 27.), (6., 10.), (7., 11.), (9., 2.), (7., 2.), Calm)),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Hair {
    Quiff,
    Bun,
    Beanie,
    Cap,
    Mohawk,
    Hood,
    Helmet,
    Bald,
    Curls,
    Peak,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Top {
    /// open jacket over a shirt
    Jacket,
    Plain,
    /// bib and straps
    Overall,
    /// safety vest with reflector stripes
    Vest,
    Stripes,
    /// reaches the knees
    Coat,
}
#[derive(Clone, Copy)]
pub struct Look {
    pub name: &'static str,
    pub skin: u8,
    pub hair: Hair,
    pub hair_c: u32,
    pub top: Top,
    pub top_c: u32,
    pub under: u32,
    pub legs: u32,
    pub shoes: u32,
    pub sleeves: bool,
    /// width and height
    pub bulk: f32,
    pub tall: f32,
    pub beard: bool,
}

const FACE: &str = "
....ssssss....
...sSSSSSSs...
..sSSSSSSSSs..
..sSSSSSSSSS..
..sSSSSSSSSS..
.dsSSSkkSSkk..
.ddSSSwkSSwk..
..dsSSwkSSwk..
..dsSSSSSSSSS.
..dsSSSSSSSSS.
...dsSSSkkSS..
...ddsSSSSSs..
.....ddsss....";

fn hair(h: Hair) -> &'static str {
    match h {
        Hair::Quiff => "
........hhhhh...
.....hhhHHHHHh..
...hhHHHHHHHHHh.
..hHHHHHHHHHHHh.
..hHHHHHHHhhhh..
.hHHHHhhhh......
.hHHHh..........
.hhhh...........
..hhh...........
..hh............",
        Hair::Bun => "
.hhh............
hHHHhhhhhhh.....
hHHhHHHHHHHhh...
hhhHHHHHHHHHHh..
..hHHHHHHHHHHHh.
..hHHHHHHhhHHhh.
.hHHHHhh...hHh..
.hHHHh......hh..
.hHHh...........
.hHHh...........
..hHh...........
..hh............",
        Hair::Beanie => "
......hHHh......
....hhHHHHhh....
...hHHHHHHHHh...
..hHHHHHHHHHHh..
..hHHHHHHHHHHh..
..hhhhhhhhhhhhh.
..hHhHhHhHhHhHh.
..hhhhhhhhhhhhh.",
        Hair::Cap => "
................
....hhhhhhhh....
...hHHHHHHHHh...
..hHHHHHHHHHHh..
..hHHHHHHHHHHh..
..hhhhhhhhhhhhhh
..hh....hhhhhhhh
..kk............
..kk............
..k.............",
        Hair::Mohawk => "
...hhHhhHhhHh...
..hHHHHHHHHHHh..
...hHHHHHHHHHh..
....hhhhhhhhh...
................
................",
        Hair::Hood => "
.....hhhhhh.....
...hhHHHHHHhh...
..hHHHHHHHHHHh..
.hHHHHhhhhhhhhh.
.hHHhhhhhhhhhhh.
.hHHhh......hhh.
hHHHh.........h.
hHHHh...........
hHHHh...........
hHHHh...........
.hHHHh..........
.hHHHh..........
..hHHHhh........
...hhHHHhhhh....
.....hhhhhh.....",
        Hair::Helmet => "
......hHHhh.....
....hhHHHHhhh...
...hHHHHHHHHhh..
..hHHHHHHHHHHhh.
..hHHHHHHHHHHhh.
..hHHHHHHHHHHhh.
.hhhhhhhhhhhhhhh
..k.............
..k.............
..k.............",
        Hair::Bald => "
................
................
................
................
......ww........
.....w..........",
        Hair::Curls => "
....hhHhhHhh....
..hHHhHHhHHhHh..
.hHhHHhHHhHHhHh.
.hHHhHHhHHhHHhh.
hHhHHhHHhHhhHHh.
hHHhHHhh....hhh.
hhHHhHh......h..
hHhHHh..........
hHHhHh..........
.hHHh...........
.hhh............",
        Hair::Peak => "
...hhhhhhhhhh...
..hHHHHHHHHHHh..
.hHHHHHHHHHHHHh.
.hHHHHHyyHHHHHh.
..hhhhhyyhhhhhh.
..yyyyyyyyyyyyy.
..kkkkkkkkkkkkkk
........kkkkkkkk
................",
    }
}

const SKIN: [[u32; 3]; 4] = [[0xb8694a, 0xe0986c, 0xf6c79c], [0x8a4a34, 0xb97450, 0xd99a6c], [0x5c3326, 0x86503a, 0xab6e4e], [0xa8766a, 0xd4a294, 0xf4d0bc]];

/// dark, middle, light of a cloth colour
fn cloth(c: u32) -> [Rgb; 3] {
    let m = rgb(c);
    [mix(m, rgb(0x141030), 0.42), m, mix(m, rgb(0xfff0d8), 0.26)]
}

struct Pen {
    c: Canvas,
    ox: f32,
    oy: f32,
}
impl Pen {
    fn at(&self, p: P) -> P {
        (self.ox + p.0, self.oy - p.1)
    }
    /// Shaded tube between two points.
    fn tube(&mut self, a: P, b: P, ra: f32, rb: f32, r: &[Rgb; 3]) {
        let (a, b) = (self.at(a), self.at(b));
        let m = ra.max(rb) + 1.0;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (dx * dx + dy * dy).max(0.001);
        for y in (a.1.min(b.1) - m) as i32..=(a.1.max(b.1) + m) as i32 {
            for x in (a.0.min(b.0) - m) as i32..=(a.0.max(b.0) + m) as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = (((px - a.0) * dx + (py - a.1) * dy) / l2).clamp(0.0, 1.0);
                let w = ra + (rb - ra) * t;
                let (nx, ny) = ((px - a.0 - dx * t) / w, (py - a.1 - dy * t) / w);
                if nx * nx + ny * ny <= 1.0 {
                    let l = -nx * 0.5 - ny * 0.75;
                    self.c.set(x, y, if l > 0.42 { r[2] } else if l > -0.38 { r[1] } else { r[0] });
                }
            }
        }
    }
    fn dot(&mut self, p: P, c: Rgb) {
        let (x, y) = self.at(p);
        if self.c.solid(x.floor() as i32, y.floor() as i32) {
            self.c.set(x.floor() as i32, y.floor() as i32, c);
        }
    }
}

/// Middle joint of a two-part limb. `side` picks which way it bends.
fn joint(a: P, b: P, l1: f32, l2: f32, side: f32) -> P {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy).clamp(0.01, l1 + l2 - 0.01);
    let k = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
    let h = (l1 * l1 - k * k).max(0.0).sqrt() * side;
    let (ux, uy) = (dx / dx.hypot(dy).max(0.01), dy / dx.hypot(dy).max(0.01));
    (a.0 + ux * k - uy * h, a.1 + uy * k + ux * h)
}
/// Pull a target into reach.
fn reach(a: P, b: P, l: f32) -> P {
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    if d <= l { b } else { (a.0 + (b.0 - a.0) * l / d, a.1 + (b.1 - a.1) * l / d) }
}

fn head(l: &Look, f: Face) -> Canvas {
    let s = SKIN[l.skin as usize].map(rgb);
    let hc = cloth(l.hair_c);
    let col = |c: char| {
        Some(match c {
            'd' => s[0],
            's' => s[1],
            'S' => s[2],
            'h' => mix(hc[0], hc[1], 0.35),
            'H' => hc[1],
            'k' => rgb(0x1c1226),
            'w' => rgb(0xffffff),
            'y' => rgb(0xf0b840),
            _ => return None,
        })
    };
    let mut c = Canvas::new(16, 17);
    c.blit(&Canvas::ascii(FACE, &col, ""), 1, 3);
    // eyes sit in columns 7-8 and 11-12, rows 8-10, the mouth in row 13
    let (k, w) = (rgb(0x1c1226), rgb(0xffffff));
    match f {
        Calm => {}
        Shout => {
            c.rect(8, 12, 4, 3, k);
            c.rect(9, 12, 2, 1, w);
        }
        Ouch | Out => {
            for x in [7, 11] {
                c.rect(x, 8, 2, 3, s[2]);
                if f == Out {
                    c.set(x - 1, 8, k);
                    c.set(x + 1, 8, k);
                    c.set(x, 9, k);
                    c.set(x - 1, 10, k);
                    c.set(x + 1, 10, k);
                } else {
                    c.set(x, 8, k);
                    c.set(x + 1, 9, k);
                    c.set(x, 10, k);
                }
            }
            c.rect(8, 13, 4, 2, k);
        }
    }
    if l.beard {
        for (x, y, n) in [(4, 11, 2), (4, 12, 3), (5, 13, 2), (5, 14, 8), (6, 15, 6)] {
            c.rect(x, y, n, 1, hc[1]);
        }
        c.rect(7, 12, 6, 1, hc[1]);
    }
    c.blit(&Canvas::ascii(hair(l.hair), &col, ""), 0, 0);
    // light from above
    for x in 0..16 {
        if let Some(y) = (0..17).find(|y| c.solid(x, *y)) {
            if let Some(q) = c.get(x, y) {
                if l.hair != Hair::Bald && q == hc[1] {
                    c.set(x, y, hc[2]);
                }
            }
        }
    }
    c
}

/// Paint one pose. Returns the picture, its anchor and the near hand with the direction of the forearm.
fn paint(l: &Look, q: &Pose) -> (Canvas, P, (P, f32)) {
    let (b, k) = (l.bulk, l.tall);
    let turn = |p: P| {
        let p = (p.0 * k, p.1 * k);
        // on the back: head to the rear, face up; lying this low the hip is one body radius up
        if q.flat { (-(p.1 - 13.0 * k), p.0 + 5.0 * b) } else { p }
    };
    let mut c = Pen { c: Canvas::new(120, 100), ox: 60.0, oy: 88.0 };
    let skin = SKIN[l.skin as usize].map(rgb);
    let dim = |r: [Rgb; 3]| r.map(|x| mix(x, rgb(0x141030), 0.30));
    let (top, under, legs, shoes) = (cloth(l.top_c), cloth(l.under), cloth(l.legs), cloth(l.shoes));
    let arm_c = match l.top {
        Top::Vest | Top::Overall => under,
        _ => top,
    };
    let (hip, chest) = (turn(q.hip), turn(q.chest));
    let up = {
        let d = (chest.0 - hip.0, chest.1 - hip.1);
        let n = d.0.hypot(d.1).max(0.01);
        (d.0 / n, d.1 / n)
    };
    let fw = (up.1, -up.0);
    let off = |p: P, f: f32, u: f32| (p.0 + fw.0 * f + up.0 * u, p.1 + fw.1 * f + up.1 * u);
    let mut out = ((0.0, 0.0), 0.0);

    let leg = |c: &mut Pen, i: usize| {
        let h = off(hip, if i == 0 { -1.2 } else { 1.4 } * b, 0.0);
        let foot = reach(h, turn(q.feet[i]), 13.6 * k);
        let knee = joint(h, foot, 6.8 * k, 7.0 * k, 1.0);
        let r = if i == 1 { dim(legs) } else { legs };
        c.tube(h, knee, 3.5 * b, 2.9 * b, &r);
        c.tube(knee, foot, 2.9 * b, 2.4 * b, &r);
        let (dx, dy) = (foot.0 - knee.0, foot.1 - knee.1);
        let n = dx.hypot(dy).max(0.01);
        let toe = if q.flat { (0.25, 0.97) } else if q.feet[i].1 < 4.0 { (1.0, 0.0) } else { (-dy / n, dx / n) };
        let s = if i == 1 { dim(shoes) } else { shoes };
        let sole = (foot.0 - toe.0 * 0.6, foot.1 - toe.1 * 0.6);
        c.tube(sole, (foot.0 + toe.0 * 4.2, foot.1 + toe.1 * 4.2 - if q.flat { 0.0 } else { 0.3 }), 2.4, 2.0, &s);
    };
    let mut arm = |c: &mut Pen, i: usize| {
        let s = off(chest, if i == 0 { -2.6 } else { 2.8 } * b, -0.3);
        let hand = reach(s, turn(q.hands[i]), 13.0 * k);
        let elbow = joint(s, hand, 6.0 * k, 6.6 * k, if q.flat { 1.0 } else { -1.0 });
        let d = |r: [Rgb; 3]| if i == 1 { dim(r) } else { r };
        c.tube(s, elbow, 3.0 * b, 2.5 * b, &d(arm_c));
        c.tube(elbow, hand, 2.4 * b, 2.0 * b, &d(if l.sleeves { arm_c } else { skin }));
        c.tube(hand, hand, 2.5 * b.min(1.25), 2.5 * b.min(1.25), &d(skin));
        if i == 0 {
            out = (hand, (hand.1 - elbow.1).atan2(hand.0 - elbow.0));
        }
    };

    arm(&mut c, 1);
    leg(&mut c, 1);
    leg(&mut c, 0);
    // torso
    let r = if l.top == Top::Overall { legs } else { top };
    c.tube(off(hip, 0.0, 0.8), off(chest, 0.0, -1.5), 4.7 * b, 5.7 * b, &r);
    let h = (chest.0 - hip.0).hypot(chest.1 - hip.1);
    let n = (h + 5.0) as i32 * 2;
    for s in 0..=n {
        let u = -1.5 + s as f32 * 0.5;
        let mut line = |a: f32, b_: f32, col: Rgb| {
            let mut f = a * b;
            while f <= b_ * b {
                c.dot(off(hip, f, u), col);
                f += 0.5;
            }
        };
        let belt = (0.0..1.5).contains(&u);
        match l.top {
            Top::Jacket => {
                line(1.6, 4.4, under[1]);
                line(1.0, 1.4, top[0]);
                if belt {
                    line(-6.0, 6.0, top[0]);
                }
            }
            Top::Overall => {
                if u > h - 2.5 {
                    line(-6.0, 6.0, under[1]);
                    line(-2.0, -0.6, legs[1]);
                    line(3.0, 4.4, legs[1]);
                }
            }
            Top::Vest => {
                if (h - 5.5..h - 3.5).contains(&u) || (1.5..3.0).contains(&u) {
                    line(-6.0, 6.0, rgb(0xe8f0e0));
                }
                line(1.4, 2.0, top[0]);
            }
            Top::Stripes => {
                if (u.max(0.0) as i32 / 2) % 2 == 0 {
                    line(-6.0, 6.0, under[1]);
                }
            }
            Top::Plain => {
                if belt {
                    line(-6.0, 6.0, rgb(0x2a2030));
                    line(2.0, 3.4, rgb(0xe8c060));
                }
            }
            Top::Coat => {
                line(1.4, 2.0, top[0]);
                if (u as i32) % 3 == 0 {
                    line(3.0, 3.8, rgb(0xf0c850));
                }
            }
        }
    }
    if l.top == Top::Coat {
        // skirts of the coat over the thighs
        for i in [1, 0] {
            let h0 = off(hip, if i == 0 { -1.6 } else { 1.6 } * b, 1.0);
            let foot = turn(q.feet[i]);
            let e = (h0.0 + (foot.0 - h0.0) * 0.62, h0.1 + (foot.1 - h0.1) * 0.62);
            c.tube(h0, e, 4.0 * b, 4.6 * b, &if i == 1 { dim(top) } else { top });
        }
    }
    // head
    let mut hd = head(l, q.face);
    let hp = turn((q.head.0, q.head.1));
    if q.flat {
        hd = hd.rot().rot().rot();
    }
    let at = c.at(hp);
    let lift = if q.flat { (-4.0 * (k - 1.0), 0.0) } else { (0.0, 0.0) };
    c.c.blit(&hd, (at.0 + lift.0 - hd.w as f32 / 2.0).round() as i32, (at.1 - hd.h as f32 / 2.0 + 0.5).round() as i32);
    arm(&mut c, 0);

    let (pic, x, y) = c.c.trim();
    (finish(&pic), (60.0 - x as f32 + 1.0, 88.0 - y as f32 + 1.0), out)
}

/// Where the near hand is in each pose: x forward, y up, angle of the forearm.
pub type Hands = HashMap<&'static str, (f32, f32, f32)>;

/// Hands of somebody of ordinary height.
pub fn hands() -> Hands {
    let l = &crate::content::LOOKS[0];
    POSES.iter().map(|(n, q)| {
        let h = paint(l, q).2;
        (*n, (h.0 .0, h.0 .1, h.1))
    }).collect()
}

pub fn build(a: &mut AtlasBuilder) {
    // painting is slow enough to share the work
    let all: Vec<_> = std::thread::scope(|s| {
        let t: Vec<_> = crate::content::LOOKS.iter().map(|l| {
            s.spawn(move || POSES.iter().map(|(n, q)| (format!("{}_{n}", l.name), paint(l, q))).collect::<Vec<_>>())
        }).collect();
        t.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    for (n, (c, o, _)) in all {
        a.add(n, c, o.0, o.1);
    }
    for l in crate::content::LOOKS {
        let mut h = head(l, Calm).pad(1, 1, 1, 1);
        h.outline(INK, 0.35);
        a.add(format!("{}_face", l.name), h, 0.0, 0.0);
    }
}
