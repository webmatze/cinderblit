//! What lies, stands and flies around: weapons, coins, food, lamps, signs.
use super::*;

fn col(c: char) -> Option<Rgb> {
    Some(rgb(match c {
        'k' => 0x241828,
        'w' => 0xffffff,
        'W' => 0xe8dcc8,
        'r' => 0xa82830,
        'R' => 0xe84848,
        'o' => 0xd87028,
        'O' => 0xf8a840,
        'y' => 0xf8dc60,
        'g' => 0x2c7048,
        'G' => 0x60b850,
        'b' => 0x28508c,
        'B' => 0x50a0e0,
        'd' => 0x5c3424,
        'D' => 0x8c5434,
        'm' => 0xb87848,
        'M' => 0xe0a868,
        's' => 0x606880,
        'S' => 0xa8b4c8,
        'p' => 0x7c3c90,
        'P' => 0xe878b0,
        _ => return None,
    }))
}
fn art(s: &str) -> Canvas {
    Canvas::ascii(s, &col, "")
}

const ICONS: &[(&str, &str)] = &[
    ("pretzel", "
...mmmm...mmmm...
..mMMMMm.mMMMMm..
.mMm..mMmMm..mMm.
.mMm...mMm...mMm.
.mMm..mMwMm..mMm.
..mMm.Mm.mM.mMm..
...mMMm...mMMm...
...mMwMm.mMwMm...
..mMm.mMMMm.mMm..
..mm...mmm...mm.."),
    ("sausage", "
.................
...rR..rR...rR...
..rRRryRRRyrRRr..
..rRRyyRRyyrRRr..
.yRRryRRRryRRRry.
.oRRRoRRRoRRRooo.
WWoooWoooWWoooWWW
wWWWWWWWWWWWWWWww
.wwwwwwwwwwwwwww.
..WWWWWWWWWWWWW.."),
    ("soup", "
.....S....S......
....S....S.......
.....S....S......
.................
.wwwwwwwwwwwwwww.
wOyOOGOOyOOOGOOOw
bwwwwwwwwwwwwwwwb
.bBBBBBBBBBBBBBb.
..bBBBBBBBBBBBb..
...bbbbbbbbbbb..."),
    ("kebab", "
..........MM.....
.....GGRwMMMMm...
...GRGwGMMMMMMm..
..GwRGMMMMMMMMm..
.RGGMMMMMMMMMMm..
.GRMMMMMMMMMMm...
..MMMMMMMMMMm....
..mMMMMMMMm......
...mmMMMm........
.....mmm........."),
    ("fries", "
...y..yy.y.y.....
...y.yOy.yOy.y...
..yOyyOyyyOyyO...
..yOyyOyOyOyyO...
..RRRRRRRRRRRR...
..RRwRRwRRwRRR...
..rRRwRRwRRwRr...
...RRRRRRRRRR....
...rRRRRRRRRr....
....rrrrrrrr....."),
    ("lemonade", "
.......RR........
......wRw........
.....SyyyS.......
.....SyyyS.......
....SyyyyyS......
....SyyyyyS......
....SwwwwwS......
....SgGGGgS......
....SyyyyyS......
.....SSSSS......."),
    ("coffee", "
.....S...S.......
......S...S......
.....S...S.......
..wwwwwwwwww.....
..wddddddddwww...
..WwwwwwwwwW.w...
..WWWWWWWWWW.w...
..WWWWWWWWWWww...
...WWWWWWWW......
....WWWWWW......."),
    ("cake", "
.........RR......
........RRRR.....
......wwwwwww....
....wwPPPPPPPw...
..wwPPPPPPPPPPw..
.wwwwwwwwwwwwww..
.mMMMMMMMMMMMMm..
.PPPPPPPPPPPPPP..
.mMMMMMMMMMMMMm..
.mmmmmmmmmmmmmm.."),
    ("dinner", "
......mMMMm......
....mMMOMMMMm....
...mMOMMMMOMMm.w.
..mMMMMMOMMMMMwww
..mMMMMMMMMMMmww.
.GmmMMMMMMMmmG...
GGGGGGmmmGGGGGG..
wwwwwwwwwwwwwwwww
.SwwwwwwwwwwwwwS.
...SSSSSSSSSSS..."),
    ("book", "
..............r..
...rrrrrrrrrrrR..
..rRRRRRRRRRRRR..
..rRyyyyyyyyRRR..
..rRRRRRRRRRRRR..
..rRyyyyyRRRRRR..
..rRRRRRRRRRRRR..
..rwwwwwwwwwwwR..
..rWWWWWWWWWWWR..
...rrrrrrrrrrrr.."),
    ("shoes", "
.................
....BBB..........
....BBBBw........
....BBBwBB.......
....BBBBwBBB.....
...bBBBBBBBBBBB..
...bbBBBBBBBBBBB.
...wwwwwwwwwwwww.
...SSSSSSSSSSSSS.
................."),
    ("gloves", "
....RRRRRR.......
...RRRRRRRRR.....
..RRRwwRRRRRR....
..RRRwRRRRRRRR...
..RRRRRRRRRRRR...
..rRRRRRRRRRRr...
...rRRRRRRRRr....
...wwwwwwwww.....
...WWWWWWWWW.....
....WWWWWWW......"),
    ("jacket", "
....ggg...ggg....
..ggGGGgkgGGGgg..
.gGGGGGGkGGGGGGg.
gGGgGGGGkGGGGgGGg
gGg.GGGGkGGGG.gGg
gGg.GGGGkGGGG.gGg
.w..GGGGkGGGG..w.
....GGGGkGGGG....
....gggggggggg...
................."),
    ("heart", "
..RRR.RRR..
.RwwRRRRRr.
.RwRRRRRRr.
.RRRRRRRRr.
..RRRRRRr..
...RRRRr...
....RRr....
.....r....."),
];

/// Pictures that shops use, 17 wide.
fn icons(a: &mut AtlasBuilder) {
    for (n, s) in ICONS {
        a.add(format!("i_{n}"), finish(&art(s)), 0.0, 0.0);
    }
}

fn weapons(a: &mut AtlasBuilder) {
    // held by the left end, pointing right
    let held = |a: &mut AtlasBuilder, n: &str, c: Canvas, grip: f32| {
        let c = finish(&c);
        let h = c.h as f32;
        a.add(n, c, grip + 1.0, (h / 2.0).floor());
    };
    let mut c = Canvas::new(25, 4);
    c.rect(0, 0, 25, 3, rgb(0x8894a8));
    c.rect(0, 0, 25, 1, rgb(0xd4dcec));
    c.rect(0, 2, 25, 1, rgb(0x545c74));
    c.rect(21, 0, 4, 4, rgb(0x7c4830));
    held(a, "w_pipe", c, 4.0);
    let mut c = Canvas::new(26, 6);
    for x in 0..26 {
        let h = if x < 9 { 2 } else if x < 14 { 4 } else { 6 };
        for y in 0..h {
            c.set(x, 3 - h / 2 + y, rgb(if x < 7 { 0x3a3040 } else if y == 0 { 0xf0c888 } else if y == h - 1 { 0x8c5c38 } else { 0xc88c50 }));
        }
    }
    held(a, "w_bat", c, 4.0);
    held(a, "w_bottle", art("
..........GGG...
wGGGGGgGGGGGGG..
wGwwwwgGwyyyGGG.
.ggggggGGyyyGGg.
..........ggg..."), 3.0);
    // big things are carried overhead with both hands
    let mut c = Canvas::new(20, 18);
    c.rect(0, 0, 20, 18, rgb(0xb8824c));
    for y in [5, 11] {
        c.rect(0, y, 20, 1, rgb(0x6a4028));
    }
    for i in 0..18 {
        c.set(1 + i, i, rgb(0xd8a868));
        c.set(2 + i, i, rgb(0xd8a868));
    }
    c.frame(0, 0, 20, 18, rgb(0x8c5c38));
    c.rect(0, 0, 20, 2, rgb(0xe0b478));
    a.stand("w_crate", finish(&c));
    let mut c = Canvas::new(18, 24);
    for y in 5..24 {
        for x in 1..17 {
            c.set(x, y, rgb([0xb0bccc, 0x8c98ac, 0x8c98ac, 0x68748c, 0x4c5670][(x as usize - 1) * 5 / 16]));
        }
    }
    for y in [9, 15, 21] {
        c.rect(1, y, 16, 1, rgb(0x545e78));
    }
    c.disc(9.0, 5.0, 9.0, 3.2, rgb(0xa0acc0));
    c.disc(9.0, 4.0, 7.5, 2.2, rgb(0xd0d8e4));
    c.rect(7, 0, 4, 2, rgb(0x68748c));
    a.stand("w_bin", finish(&c));
    let mut c = Canvas::new(20, 20);
    for y in 0..20 {
        for x in 0..20 {
            let d = (x as f32 - 9.5).hypot(y as f32 - 9.5);
            if d < 10.0 && d > 5.2 {
                c.set(x, y, rgb(if d > 8.6 { if (x + y) % 3 == 0 { 0x2c2834 } else { 0x4c4858 } } else if y < 8 { 0x605c70 } else { 0x3a3644 }));
            }
        }
    }
    a.stand("w_tire", finish(&c));
}

pub fn build(a: &mut AtlasBuilder) {
    icons(a);
    weapons(a);
    // coins, four steps of a turn, copper / silver / gold
    for (n, q) in [("coin0", 0xc87848), ("coin1", 0xc0ccdc), ("coin2", 0xf8c838)] {
        for f in 0..4 {
            let rx = [4.0, 3.0, 1.2, 3.0][f];
            let mut c = Canvas::new(9, 9);
            c.disc(4.5, 4.5, rx, 4.0, rgb(q));
            c.disc(4.5 - rx * 0.25, 4.0, rx * 0.5, 2.4, mix(rgb(q), [255; 3], 0.55));
            for p in 0..81 {
                c.set_glow(p % 9, p / 9, 90);
            }
            let c = c.pad(1, 1, 1, 1);
            let mut c = c;
            c.outline(INK, 0.3);
            a.stand(format!("{n}_{f}"), c);
        }
    }
    // lamp post with an arm to the right
    let mut c = Canvas::new(30, 104);
    c.rect(3, 6, 3, 98, rgb(0x58607c));
    c.rect(3, 6, 1, 98, rgb(0x9ca4c0));
    c.rect(1, 94, 7, 10, rgb(0x444c64));
    c.rect(1, 94, 7, 1, rgb(0x8c94b0));
    c.rect(3, 4, 20, 3, rgb(0x58607c));
    c.rect(3, 4, 20, 1, rgb(0x9ca4c0));
    c.rect(18, 3, 11, 4, rgb(0x3c4460));
    for x in 19..28 {
        c.lit(x, 7, rgb(0xfff4c8));
        c.lit(x, 8, rgb(0xffe098));
    }
    a.add("lamp", finish(&c), 6.0, 105.0);
    // cone of light
    let mut c = Canvas::new(90, 100);
    for y in 0..100 {
        for x in 0..90 {
            let w = 6.0 + y as f32 * 0.38;
            let d = (x as f32 - 45.0).abs() / w;
            if d < 1.0 {
                let v = (1.0 - d * d) * (1.0 - y as f32 / 108.0);
                let q = (v * 7.0 + bayer(x, y)).floor() / 7.0;
                c.seta(x, y, [255; 3], (q * 255.0).clamp(0.0, 255.0) as u8);
            }
        }
    }
    a.add("cone", c, 45.0, 0.0);
    // reflection on wet ground
    let mut c = Canvas::new(26, 60);
    for y in 0..60 {
        for x in 0..26 {
            let wob = (tnoise(0.5, y as f32, 60.0, 16, 4) - 0.5) * 7.0;
            let d = (x as f32 - 13.0 + wob).abs() / 11.0;
            if d < 1.0 {
                let v = (1.0 - d) * (1.0 - y as f32 / 60.0) * (0.5 + tnoise(x as f32, y as f32 * 2.0, 60.0, 22, 9) * 0.8);
                let q = (v * 8.0 + bayer(x, y)).floor() / 8.0;
                c.seta(x, y, [255; 3], (q * 255.0).clamp(0.0, 255.0) as u8);
            }
        }
    }
    a.add("wet", c, 13.0, 0.0);
    for (n, rx) in [("shade0", 6.0), ("shade1", 11.0), ("shade2", 15.0)] {
        let mut c = Canvas::new(rx as i32 * 2 + 2, 9);
        c.disc(rx + 1.0, 4.5, rx, rx * 0.36, rgb(0x080612));
        a.center(n, c);
    }
    // little stars around the head
    let mut c = Canvas::new(5, 5);
    for (x, y) in [(2, 0), (2, 1), (0, 2), (1, 2), (2, 2), (3, 2), (4, 2), (2, 3), (1, 4), (3, 4)] {
        c.lit(x, y, rgb(0xffe860));
    }
    a.center("dizzy", c);
    a.stand("bench", finish(&art("
DDDDDDDDDDDDDDDDDDDDDDDDDDDDDD
MMMMMMMMMMMMMMMMMMMMMMMMMMMMMM
mmmmmmmmmmmmmmmmmmmmmmmmmmmmmm
..ss......................ss..
DDDDDDDDDDDDDDDDDDDDDDDDDDDDDD
MMMMMMMMMMMMMMMMMMMMMMMMMMMMMM
mmmmmmmmmmmmmmmmmmmmmmmmmmmmmm
..ss......................ss..
MMMMMMMMMMMMMMMMMMMMMMMMMMMMMM
mmmmmmmmmmmmmmmmmmmmmmmmmmmmmm
.sSs......................sSs.
.sSs......................sSs.
.sSs......................sSs.")));
    a.stand("bollard", finish(&art("
.sSSs.
sSwSSs
sSSSSs
.RRRR.
.wwww.
.RRRR.
.sSSs.
.sSSs.
.sSSs.
.sSSs.
sSSSSs
ssssss")));
    // road block, 60 wide
    let mut c = Canvas::new(12, 74);
    for y in 0..74 {
        c.rect(3, y, 6, 1, rgb(if y / 8 % 2 == 0 { 0xe84040 } else { 0xf4ece0 }));
        c.set(3, y, rgb(if y / 8 % 2 == 0 { 0xff8070 } else { 0xffffff }));
    }
    a.add("barrier", finish(&c), 6.0, 0.0);
    let mut c = Canvas::new(13, 11);
    for i in 0..6 {
        c.rect(5 + i, i, 2, 1, rgb(0xffe060));
        c.rect(5 + i, 10 - i, 2, 1, rgb(0xffe060));
        c.rect(1 + i, i, 3, 1, rgb(0xf8a840));
        c.rect(1 + i, 10 - i, 3, 1, rgb(0xf8a840));
    }
    a.center("go", c);
    // menu frame, 18x18 for nine slices
    let mut c = Canvas::new(18, 18);
    c.rect(0, 0, 18, 18, rgb(0x1a1430));
    c.frame(0, 0, 18, 18, rgb(0x0c0818));
    c.frame(1, 1, 16, 16, rgb(0xf0b848));
    c.frame(2, 2, 14, 14, rgb(0x8c4c30));
    for (x, y) in [(0, 0), (17, 0), (0, 17), (17, 17)] {
        c.clear(x, y);
    }
    cinderblit::ui::add_panel(a, "panel", &c);
}
