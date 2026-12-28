//! Everything glued to the screen: bars, money, signs, shop and menus.
use crate::content::*;
use crate::sim::*;
use crate::view::View;
use cinderblit::canvas::{rgb, Rgb};
use cinderblit::ui::{icon, keys, panel, Bar};
use cinderblit::{Renderer, Spr};

pub const GOLD: Rgb = rgb(0xffe070);
pub const PALE: Rgb = rgb(0xe8e0f0);
pub const DIM: Rgb = rgb(0x9890b0);

pub fn money(c: i32) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}
fn coin(g: &mut Renderer, x: f32, y: f32) {
    let s = g.spr("coin2_0");
    g.ui(Spr::new(s, x + 5.0, y + 10.0));
}
/// Bar that stays readable on any background.
fn bar(g: &mut Renderer, x: f32, y: f32, w: f32, h: f32, k: f32, c: Rgb) {
    g.ui_rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, rgb(0x0c0818), 0.9);
    Bar::new(rgb(0x3c2840), c).draw(g, x, y, w, h, k);
}
fn health(k: f32) -> Rgb {
    if k > 0.5 { rgb(0x60d060) } else if k > 0.25 { rgb(0xf0c040) } else { rgb(0xf05048) }
}

pub fn play(g: &mut Renderer, w: &World, v: &View) {
    let (vw, vh) = (g.vw as f32, g.vh as f32);
    for a in w.players() {
        let Who::Player(p) = a.who else { continue };
        let x = if p == 0 { 6.0 } else { vw - 124.0 };
        g.ui_rect(x, 5.0, 118.0, 23.0, rgb(0x140e24), 0.6);
        icon(g, &format!("{}_face", LOOKS[a.look].name), x + 2.0, 7.0, 1.0);
        g.text(a.name, x + 23.0, 7.0, PALE, 1.0, 0.0);
        let k = a.hp as f32 / a.max() as f32;
        bar(g, x + 23.0, 18.0, 90.0, 6.0, k, health(k));
        let s = if a.up() { format!("{}", a.hp.max(0)) } else { format!("up in {}", (10 - a.t / 60).max(0)) };
        g.text(&s, x + 113.0, 7.0, DIM, 1.0, 1.0);
    }
    coin(g, 8.0, 31.0);
    g.text(&money(v.cash.round() as i32), 21.0, 32.0, GOLD, 1.0, 0.0);
    // who was hit last, a boss stays on
    let boss = w.foes().find(|f| f.boss() && f.up());
    let seen = w.seen.filter(|s| s.1 < 150).and_then(|s| w.idx(s.0)).map(|i| &w.actors[i]);
    if let Some(b) = boss {
        let bw = 200.0f32.min(vw - 60.0);
        let x = (vw - bw) / 2.0;
        g.text(b.name, vw / 2.0, vh - 26.0, GOLD, 1.0, 0.5);
        bar(g, x, vh - 13.0, bw, 6.0, b.hp as f32 / b.max() as f32, rgb(0xe84858));
    } else if let Some(f) = seen {
        let x = vw / 2.0 - 45.0;
        g.text(f.name, vw / 2.0, vh - 24.0, PALE, 1.0, 0.5);
        bar(g, x, vh - 12.0, 90.0, 5.0, f.hp as f32 / f.max() as f32, rgb(0xf08048));
    }
    if w.quiet() && w.t > 200 && !w.boss_waits() && w.stage + 1 < STAGES.len() && (v.time * 2.5) as i32 % 2 == 0 {
        let s = g.spr("go");
        g.ui(Spr::new(s, vw - 20.0, vh / 2.0));
        g.ui(Spr::new(s, vw - 32.0, vh / 2.0));
    }
    if v.banner < 3.4 && v.boss_t > 2.4 {
        banner(g, w, v.banner);
    }
    if v.boss_t < 2.4 {
        let n = foe(w.def().boss.unwrap_or(Kind::Boss)).names[0];
        let a = (v.boss_t * 4.0).min(1.0).min((2.4 - v.boss_t) * 3.0);
        g.ui_rect(0.0, vh * 0.36, vw, 32.0, rgb(0x6c1424), a * 0.8);
        g.text_k(n, vw / 2.0, vh * 0.36 + 9.0, GOLD, a, 0.5, 2.0);
    }
    if let Some(t) = w.lost {
        let a = (t as f32 / 40.0).min(1.0);
        g.ui_rect(0.0, vh * 0.36, vw, 46.0, rgb(0x100818), a * 0.75);
        g.text_k("Lights out", vw / 2.0, vh * 0.36 + 6.0, rgb(0xff7868), a, 0.5, 2.0);
        g.text("Somebody emptied half your pockets.", vw / 2.0, vh * 0.36 + 29.0, PALE, a, 0.5);
    }
}

/// Name of the stop and the way still ahead.
fn banner(g: &mut Renderer, w: &World, t: f32) {
    let (vw, vh) = (g.vw as f32, g.vh as f32);
    let a = ((t - 0.4) * 4.0).clamp(0.0, 1.0).min((3.4 - t) * 2.5).max(0.0);
    let y = vh * 0.3;
    g.ui_rect(0.0, y, vw, 62.0, rgb(0x140e24), a * 0.78);
    g.ui_rect(0.0, y, vw, 1.0, GOLD, a);
    g.ui_rect(0.0, y + 61.0, vw, 1.0, GOLD, a);
    g.text_k(w.def().name, vw / 2.0, y + 7.0, GOLD, a, 0.5, 2.0);
    g.text(&format!("Turf of the {}", w.def().gang), vw / 2.0, y + 27.0, PALE, a, 0.5);
    let n = STAGES.len();
    let x0 = vw / 2.0 - (n - 1) as f32 * 14.0;
    g.ui_rect(x0, y + 47.0, (n - 1) as f32 * 28.0, 2.0, rgb(0xe84848), a);
    for i in 0..n {
        let x = x0 + i as f32 * 28.0;
        let here = i == w.stage;
        let r = if here { 5.0 } else { 3.0 };
        g.ui_rect(x - r, y + 48.0 - r, r * 2.0, r * 2.0, if here { GOLD } else { PALE }, a);
        if w.beaten & (1 << i) == 0 && !here {
            g.ui_rect(x - 1.0, y + 47.0, 2.0, 2.0, rgb(0x140e24), a);
        }
    }
}

fn stats(g: &mut Renderer, w: &World, a: &Actor, x: f32, y: f32, gains: &[(Stat, i32)]) {
    g.text(a.name, x, y, GOLD, 1.0, 0.0);
    g.text(&format!("{}/{}", a.hp.max(0), a.max()), x + 96.0, y, PALE, 1.0, 1.0);
    for (i, (s, n)) in STATS.iter().enumerate() {
        let yy = y + 14.0 + i as f32 * 11.0;
        let up: i32 = gains.iter().filter(|q| q.0 == *s).map(|q| q.1).sum();
        g.text(n, x, yy, DIM, 1.0, 0.0);
        g.text(&a.stats.get(*s).to_string(), x + 74.0, yy, PALE, 1.0, 1.0);
        if up > 0 {
            g.text(&format!("+{up}"), x + 96.0, yy, rgb(0x80f080), 1.0, 1.0);
        }
    }
    for (i, t) in TECHS.iter().filter(|t| w.knows(**t)).enumerate() {
        let n = SHOPS.iter().flat_map(|s| s.goods).find(|q| q.tech == Some(*t)).map_or("", |q| q.name);
        g.text(n, x, y + 94.0 + i as f32 * 10.0, rgb(0x80c8ff), 1.0, 0.0);
    }
}

pub fn shop(g: &mut Renderer, w: &World, v: &Visit, pad: bool) {
    let (vw, vh) = (g.vw as f32, g.vh as f32);
    let s = &SHOPS[v.shop];
    g.ui_rect(0.0, 0.0, vw, vh, rgb(0x0c0818), 0.6);
    let (x, y) = (((vw - 360.0) / 2.0).round(), ((vh - 200.0) / 2.0).round());
    panel(g, "panel", x, y, 236.0, 200.0, 0.97);
    panel(g, "panel", x + 240.0, y, 120.0, 200.0, 0.97);
    g.text_k(s.name, x + 12.0, y + 9.0, GOLD, 1.0, 0.0, 2.0);
    let cw = g.text_w(&money(w.cash));
    coin(g, x + 211.0 - cw, y + 10.0);
    g.text(&money(w.cash), x + 226.0, y + 11.0, GOLD, 1.0, 1.0);
    g.text(&format!("\"{}\"", v.say), x + 12.0, y + 30.0, PALE, 1.0, 0.0);
    for (i, q) in s.goods.iter().enumerate() {
        let yy = y + 46.0 + i as f32 * 22.0;
        let on = i == v.sel;
        if on {
            g.ui_rect(x + 8.0, yy - 2.0, 220.0, 21.0, rgb(0x4c3470), 1.0);
            g.ui_rect(x + 8.0, yy - 2.0, 2.0, 21.0, GOLD, 1.0);
        }
        let known = q.tech.is_some_and(|t| w.knows(t));
        let k = g.spr(q.icon);
        // everything fits the same little window
        let mut k = k;
        (k.ox, k.oy) = ((k.w / 2.0).floor(), (k.h / 2.0).floor());
        g.ui(Spr::new(k, x + 24.0, yy + 8.0).a(if known { 0.4 } else { 1.0 }));
        g.text(q.name, x + 40.0, yy + 4.0, if known { DIM } else if on { rgb(0xffffff) } else { PALE }, 1.0, 0.0);
        if known {
            g.text("known", x + 222.0, yy + 4.0, DIM, 1.0, 1.0);
        } else {
            g.text(&money(q.price), x + 222.0, yy + 4.0, if q.price <= w.cash { GOLD } else { rgb(0xf06058) }, 1.0, 1.0);
        }
    }
    let q = &s.goods[v.sel];
    let note = if q.heal > 0 { format!("{} Heals {}.", q.note, q.heal) } else { q.note.to_string() };
    g.text(&note, x + 12.0, y + 164.0, rgb(0xc8b8e0), 1.0, 0.0);
    let k = if pad { [("X", "buy"), ("B", "leave")] } else { [("J", "buy"), ("K", "leave")] };
    keys(g, &k, x + 118.0, y + 181.0, DIM, 1.0);
    if let Some(a) = w.players().find(|a| a.who == Who::Player(v.who)) {
        stats(g, w, a, x + 252.0, y + 12.0, q.gains);
    }
}

/// Column of choices, centred.
pub fn menu(g: &mut Renderer, v: &[String], sel: usize, y: f32, t: f32) {
    let vw = g.vw as f32;
    for (i, s) in v.iter().enumerate() {
        let on = i == sel;
        let yy = y + i as f32 * 14.0;
        if on {
            let w = g.text_w(s);
            let o = 10.0 + (t * 6.0).sin().round();
            g.text(">", vw / 2.0 - w / 2.0 - o, yy, GOLD, 1.0, 0.5);
            g.text("<", vw / 2.0 + w / 2.0 + o, yy, GOLD, 1.0, 0.5);
        }
        g.text(s, vw / 2.0, yy, if on { GOLD } else { PALE }, 1.0, 0.5);
    }
}
pub fn pause(g: &mut Renderer, w: &World, items: &[String], sel: usize, t: f32, pad: bool) {
    let (vw, vh) = (g.vw as f32, g.vh as f32);
    g.ui_rect(0.0, 0.0, vw, vh, rgb(0x0c0818), 0.6);
    let y = ((vh - 204.0) / 2.0).round();
    let n = 1 + w.two as usize;
    panel(g, "panel", vw / 2.0 - 90.0, y, 180.0, 204.0, 0.96);
    g.text_k("Pause", vw / 2.0, y + 10.0, GOLD, 1.0, 0.5, 2.0);
    menu(g, items, sel, y + 36.0, t);
    let k: [&[(&str, &str)]; 3] = if pad {
        [&[("X", "punch, grab"), ("Y", "kick, throw")], &[("A", "jump"), ("RB", "run")], &[("up", "through a door")]]
    } else {
        [&[("J", "punch, grab"), ("K", "kick, throw")], &[("Space", "jump"), ("Shift", "run")], &[("W", "through a door")]]
    };
    for (i, k) in k.iter().enumerate() {
        keys(g, k, vw / 2.0, y + 132.0 + i as f32 * 15.0, DIM, 1.0);
    }
    g.text("Run and hit for heavy attacks.", vw / 2.0, y + 182.0, DIM, 1.0, 0.5);
    if vw > 396.0 || n == 1 {
        for (p, a) in w.players().enumerate().take(n) {
            let x = if p == 0 { vw / 2.0 + 94.0 } else { vw / 2.0 - 202.0 };
            if x >= 0.0 && x + 108.0 <= vw + 6.0 {
                g.ui_rect(x, y + 4.0, 106.0, 142.0, rgb(0x140e24), 0.85);
                stats(g, w, a, x + 5.0, y + 10.0, &[]);
            }
        }
    }
}
