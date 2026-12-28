//! Screens around the fight: title, story, pause, ending. Input, options and saving.
use crate::bot::Bot;
use crate::content::*;
use crate::hud::{self, *};
use crate::music::{M, STREET};
use crate::sfx::S;
use crate::sim::*;
use crate::view::{self, View, FLOOR};
use cinderblit::app::TICK as DT;
use cinderblit::canvas::rgb;
use cinderblit::gfx::Post;
use cinderblit::{ui, Audio, Input, Options, Renderer, Rng, Spr, Store};

/// One bit for each action. The second player has the same ones, `P2` bits further up.
pub mod key {
    pub const L: u32 = 1;
    pub const R: u32 = 2;
    pub const U: u32 = 4;
    pub const D: u32 = 8;
    pub const PUNCH: u32 = 16;
    pub const KICK: u32 = 32;
    pub const JUMP: u32 = 64;
    pub const RUN: u32 = 128;
    pub const P2: u32 = 8;
    pub const OK: u32 = 1 << 16;
    pub const BACK: u32 = 1 << 17;
    pub const PAUSE: u32 = 1 << 18;
    pub const FULL: u32 = 1 << 19;
}
use key::*;

const STORY: &[&str] = &[
    "23:58, Mole 9. You run. You wave.",
    "The last tram of line 13 does not stop.",
    "In the driver's seat: a man in a peaked cap, laughing.",
    "",
    "Six stops to walk. Five gangs in between.",
    "And at the depot, a word with that man.",
];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Title,
    Story,
    Play,
    Pause,
    End,
}
pub struct App {
    mode: Mode,
    t: f32,
    sel: usize,
    w: World,
    v: View,
    o: Options,
    store: Store,
    /// pictures only: nothing is read or written
    headless: bool,
    pad: bool,
    quit: bool,
    saved: Option<String>,
    bots: Option<[Bot; 2]>,
}

/// What a player wants, from their eight bits.
pub fn ctl(down: u32, hit: u32) -> Ctl {
    let ax = |a: u32, b: u32| (down & b != 0) as i32 as f32 - (down & a != 0) as i32 as f32;
    Ctl { dx: ax(L, R), dy: ax(U, D), run: down & RUN != 0, punch: hit & PUNCH != 0, kick: hit & KICK != 0, jump: hit & JUMP != 0, enter: hit & U != 0 }
}

impl App {
    pub fn new(full: bool, headless: bool) -> App {
        let store = Store::new("last-tram", "LAST_TRAM_DIR");
        let (mut o, mut saved) = (Options::default(), None);
        if !headless {
            o = Options::load(&store);
            saved = store.get("run").filter(|s| World::load(s, 0).is_some());
        }
        // only on and off here
        o.shake = if o.shake > 0 { 2 } else { 0 };
        o.full |= full;
        App { mode: Mode::Title, t: 0.0, sel: 0, w: World::new(1, false), v: View::new(), o, store, headless, pad: false, quit: false, saved, bots: None }
    }

    fn save(&mut self) {
        let s = self.w.save();
        if !self.headless {
            if let Err(e) = self.store.put("run", &s) {
                eprintln!("could not save: {e}");
            }
        }
        self.saved = Some(s);
    }
    fn save_opts(&self) {
        if !self.headless {
            self.o.save(&self.store);
        }
    }
    fn go(&mut self, m: Mode) {
        (self.mode, self.t, self.sel) = (m, 0.0, 0);
    }
    fn begin(&mut self, w: World) {
        self.w = w;
        self.v = View::new();
        self.v.cash = self.w.cash as f32;
    }

    fn title_items(&self) -> Vec<String> {
        let mut v = vec!["One player".to_string(), "Two players".into()];
        if self.saved.is_some() {
            v.insert(0, "Continue".into());
        }
        v.push("Quit".into());
        v
    }
    fn pause_items(&self) -> Vec<String> {
        let on = |b: bool| if b { "on" } else { "off" };
        vec![
            "Carry on".into(),
            format!("Music  {}", self.o.music),
            format!("Sound  {}", self.o.sfx),
            format!("Shaking  {}", on(self.o.shake > 0)),
            format!("Old TV  {}", on(self.o.crt)),
            "Save and leave".into(),
        ]
    }
    fn heat(&self) -> f32 {
        if self.w.foes().any(|f| f.up()) { 1.0 } else { 0.0 }
    }

    fn play(&mut self, i: &Input, a: &Audio) {
        if self.v.cut.busy() {
            return;
        }
        let two = self.w.two;
        let side = |v: u32, p: u32| if p == 0 { v & 0xff | if two { 0 } else { v >> P2 & 0xff } } else { v >> P2 & 0xff };
        let mut c = [0, 1].map(|p| ctl(side(i.down, p), side(i.pressed, p)));
        if self.w.visit.is_some() {
            // inside, sticks work in steps
            for (p, c) in c.iter_mut().enumerate() {
                let h = side(i.pressed, p as u32);
                c.run = h & D != 0;
                c.punch |= i.hit(OK) && h & JUMP == 0;
                c.kick |= i.hit(BACK);
            }
        }
        if let Some(b) = &mut self.bots {
            c = [b[0].play(&self.w, 0), b[1].play(&self.w, 1)];
        }
        let (before, shop) = (self.w.stage, self.w.visit.is_some());
        self.w.tick(c);
        if self.w.stage != before || (shop && self.w.visit.is_none()) {
            self.save();
        }
        if self.w.won.is_some_and(|t| t > 330) {
            self.saved = None;
            if !self.headless {
                let _ = self.store.remove("run");
            }
            self.go(Mode::End);
            a.play(S::Tram as usize, 1.0, 1.0, 0.0);
        }
    }

    // ------------------------------------------------------------ drawing

    /// Night ride: the street rushes by behind the tram.
    fn ride(&mut self, g: &mut Renderer, x: f32, speed: f32, crew: bool) {
        let d = &STAGES[1];
        let (vw, vh) = (g.vw as f32, g.vh as f32);
        let run = (d.len() - vw).max(1.0);
        let s = self.v.time * speed;
        // there and back would show; far apart enough to start over
        g.cam = (((s % run) + run) % run, FLOOR - vh);
        g.cam.0 = g.cam.0.floor();
        g.post = Post { ambient: d.ambient, bloom: 0.6, vignette: 0.4, crt: self.o.crt, time: self.v.time, ..Post::default() };
        view::street(g, d, self.v.time);
        let t = g.spr("tram");
        let jig = if speed != 0.0 { ((self.v.time * 9.0).sin() * 0.7).round() } else { 0.0 };
        let (wx, wy) = (g.cam.0 + x, 212.0);
        g.world(wy, Spr::new(t, wx, wy + jig).stand(wy));
        g.light(wx + 150.0, wy + 6.0, 14.0, 110.0, [1.0, 0.95, 0.7], 0.7, false);
        g.light(wx, wy + 10.0, 30.0, 150.0, [1.0, 0.8, 0.5], 0.6, false);
        if crew {
            for (i, n) in ["mika", "juno"].iter().take(1 + self.w.two as usize).enumerate() {
                let s = g.spr(&format!("{n}_face"));
                g.world(wy + 0.5, Spr::new(s, wx - 24.0 + i as f32 * 27.0, wy - 50.0 + jig).stand(wy).emis(0.4));
            }
        }
    }
    fn title(&mut self, g: &mut Renderer) {
        let (vw, vh) = (g.vw as f32, g.vh as f32);
        // the tram passes every few seconds
        let x = (self.t * 95.0) % (vw * 2.4 + 300.0) - 160.0;
        self.ride(g, x, 0.0, false);
        let s = g.spr("mika_idle0");
        let q = g.cam.0;
        g.world(170.0, Spr::new(s, q + 84.0, 170.0).stand(170.0));
        let s = g.spr("juno_idle1");
        g.world(168.0, Spr::new(s, q + 114.0, 168.0).flip(true).stand(168.0));
        g.ui_rect(0.0, 0.0, vw, 52.0, rgb(0x0c0818), 0.72);
        g.ui_rect(0.0, 52.0, vw, 1.0, GOLD, 1.0);
        let (l, r) = ("LAST TRAM ", "HOME");
        let (a, b) = (g.text_w(l) * 4.0, g.text_w(r) * 4.0);
        let x = ((vw - a - b) / 2.0).round();
        g.text_k(l, x, 7.0, GOLD, 1.0, 0.0, 4.0);
        g.text_k(r, x + a, 7.0, rgb(0xff7060), 1.0, 0.0, 4.0);
        let v = self.title_items();
        let h = v.len() as f32 * 14.0 + 12.0;
        let y = vh - h - 8.0;
        g.ui_rect(vw / 2.0 - 62.0, y, 124.0, h, rgb(0x140e24), 0.8);
        hud::menu(g, &v, self.sel, y + 9.0, self.t);
    }
    fn story(&mut self, g: &mut Renderer) {
        let (vw, vh) = (g.vw as f32, g.vh as f32);
        self.ride(g, 60.0 + self.t * self.t * 28.0, 0.0, false);
        let s = g.spr(["mika_run0", "mika_run1", "mika_run2", "mika_run3"][(self.t * 8.0) as usize % 4]);
        let q = g.cam.0;
        let x = (self.t * 60.0 - 70.0).min(vw * 0.35);
        let s = if x >= vw * 0.35 { g.spr("mika_hurt1") } else { s };
        g.world(230.0, Spr::new(s, q + x, 230.0).stand(230.0));
        g.ui_rect(0.0, 0.0, vw, 86.0, rgb(0x0c0818), 0.72);
        let mut left = (self.t * 34.0) as usize;
        for (i, l) in STORY.iter().enumerate() {
            let s: String = l.chars().take(left).collect();
            left = left.saturating_sub(l.len() + 8);
            let w = g.text_w(l);
            g.text(&s, (vw - w) / 2.0, 9.0 + i as f32 * 12.0, if i == 5 { GOLD } else { PALE }, 1.0, 0.0);
        }
        if self.t > 2.0 {
            g.text("Punch to start", vw / 2.0, vh - 16.0, DIM, 0.6 + 0.4 * (self.t * 4.0).sin(), 0.5);
        }
    }
    fn end(&mut self, g: &mut Renderer) {
        let (vw, vh) = (g.vw as f32, g.vh as f32);
        self.ride(g, vw / 2.0, 70.0, true);
        g.ui_rect(0.0, 0.0, vw, 92.0, rgb(0x0c0818), 0.72);
        g.text_k("Line 13 runs again", vw / 2.0, 8.0, GOLD, 1.0, 0.5, 2.0);
        g.text("The Dispatcher sweeps the depot now.", vw / 2.0, 30.0, PALE, 1.0, 0.5);
        g.text("You get the seat by the window.", vw / 2.0, 42.0, PALE, 1.0, 0.5);
        let t = self.w.time / 60;
        let s = format!("Time {}:{:02}     Knocked out {}     Pocket money {}", t / 60, t % 60, self.w.kos, money(self.w.cash));
        g.text(&s, vw / 2.0, 66.0, rgb(0x90d8ff), 1.0, 0.5);
        if self.t > 4.0 {
            g.text("Thank you for riding.", vw / 2.0, vh - 16.0, DIM, 1.0, 0.5);
        }
    }
}

impl cinderblit::app::Game for App {
    fn tick(&mut self, i: &Input, a: &Audio) {
        self.t += DT;
        // menus listen to both players
        let hit = i.pressed | i.pressed >> P2 & 0xff;
        let ok = hit & (PUNCH | JUMP) != 0 || i.hit(OK);
        let back = i.hit(BACK) || (hit & KICK != 0 && !i.hit(OK));
        if i.hit(FULL) {
            self.o.full = !self.o.full;
            self.save_opts();
        }
        self.o.volumes(a);
        a.muffle(if self.mode == Mode::Pause { 0.7 } else { 0.0 });
        let n = match self.mode {
            Mode::Title => self.title_items().len(),
            Mode::Pause => self.pause_items().len(),
            _ => 0,
        };
        if ui::step(&mut self.sel, n, hit & U != 0, hit & D != 0) {
            a.play(S::Blip as usize, 0.6, 1.0, 0.0);
        }
        match self.mode {
            Mode::Title => {
                a.music(M::Title as usize);
                self.v.time += DT;
                if ok && self.t > 0.3 {
                    let name = self.title_items()[self.sel].clone();
                    let seed = if self.headless { 7 } else { Rng::entropy_seed() };
                    a.play(S::Start as usize, 0.8, 1.0, 0.0);
                    match name.as_str() {
                        "Continue" => {
                            if let Some(w) = self.saved.as_deref().and_then(|s| World::load(s, seed)) {
                                self.begin(w);
                                self.go(Mode::Play);
                            }
                        }
                        "Quit" => self.quit = true,
                        n => {
                            self.begin(World::new(seed, n == "Two players"));
                            self.go(Mode::Story);
                            a.play(S::Tram as usize, 0.9, 1.0, 0.3);
                        }
                    }
                }
            }
            Mode::Story => {
                self.v.time += DT;
                if (ok || back) && self.t > 0.5 {
                    self.go(Mode::Play);
                }
            }
            Mode::Play => {
                let w = &self.w;
                let boss = w.boss_out && w.boss_waits();
                a.music(if w.visit.is_some() { M::Shop } else if w.won.is_some() { M::Win } else if boss { M::Boss } else { STREET[w.stage] } as usize);
                a.heat(self.heat());
                let inside = self.w.visit.is_some();
                if i.hit(PAUSE) && !inside && self.w.won.is_none() {
                    self.go(Mode::Pause);
                    a.play(S::Blip as usize, 0.8, 0.8, 0.0);
                    return;
                }
                self.play(i, a);
                self.v.events(&mut self.w, a);
                self.v.tick(&self.w);
            }
            Mode::Pause => {
                self.v.time += DT;
                let step = (hit & R != 0) as i32 - (hit & L != 0) as i32;
                let turn = if ok { 1 } else { step };
                match self.sel {
                    1 => self.o.music = ui::turn(self.o.music, 10, step, false),
                    2 => self.o.sfx = ui::turn(self.o.sfx, 10, step, false),
                    3 if turn != 0 => self.o.shake = 2 - self.o.shake,
                    4 if turn != 0 => self.o.crt = !self.o.crt,
                    5 if ok => {
                        self.save();
                        self.save_opts();
                        return self.go(Mode::Title);
                    }
                    _ => {}
                }
                if step != 0 {
                    a.play(S::Blip as usize, 0.8, 1.2, 0.0);
                }
                if i.hit(PAUSE) || back || (ok && self.sel == 0) {
                    self.save_opts();
                    self.go(Mode::Play);
                }
            }
            Mode::End => {
                a.music(M::Win as usize);
                self.v.time += DT;
                if (ok || back) && self.t > 4.0 {
                    self.go(Mode::Title);
                }
            }
        }
    }

    fn draw(&mut self, g: &mut Renderer) {
        match self.mode {
            Mode::Title => self.title(g),
            Mode::Story => self.story(g),
            Mode::End => self.end(g),
            Mode::Play | Mode::Pause => {
                self.v.world(g, &self.w, self.o.shaking(), self.o.crt);
                if self.mode == Mode::Pause {
                    let v = self.pause_items();
                    hud::pause(g, &self.w, &v, self.sel, self.t, self.pad);
                } else if let Some(v) = &self.w.visit {
                    hud::shop(g, &self.w, v, self.pad);
                } else {
                    hud::play(g, &self.w, &self.v);
                }
            }
        }
    }
    fn quit(&self) -> bool {
        self.quit
    }
    fn fullscreen(&self) -> bool {
        self.o.full
    }
    fn focus_lost(&mut self) {
        if self.mode == Mode::Play && self.w.visit.is_none() {
            self.go(Mode::Pause);
        }
    }
    fn closing(&mut self) {
        if matches!(self.mode, Mode::Play | Mode::Pause) && self.w.won.is_none() {
            self.save();
        }
        self.save_opts();
    }
    fn using_pad(&mut self, p: bool) {
        self.pad = p;
    }

    /// For screenshots: `stage 3`, `at 0.5`, `foe rust 60`, `cash 900`, `shop 1`, `bot`, `two`, `end`.
    fn command(&mut self, s: &str) {
        let p: Vec<&str> = s.split_whitespace().collect();
        let n = |i: usize| p.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let l = self.w.def().len();
        match p[0] {
            "stage" | "two" => {
                self.begin(World::new(7, p[0] == "two"));
                self.w.enter(n(1) as usize, true);
                self.go(Mode::Play);
            }
            "at" => {
                for a in &mut self.w.actors {
                    a.x = n(1) * l;
                }
                self.w.cam.jump(n(1) * l, 0.0);
            }
            "calm" => self.w.skip_groups(),
            "foe" => {
                let k = [Kind::Rust, Kind::Rat, Kind::Hop, Kind::Choir, Kind::Switch, Kind::Olga, Kind::Bolt, Kind::Boss];
                let x = self.w.actors[0].x;
                self.w.spawn(k[n(1) as usize], n(3) > 0.0, x + n(2));
            }
            "cash" => self.w.cash = n(1) as i32,
            "shop" => self.w.visit = Some(Visit { shop: n(1) as usize, who: 0, sel: 1, t: 0, say: SHOPS[n(1) as usize].hello }),
            "bot" => self.bots = Some([Bot::new(n(1) as u64), Bot::new(n(1) as u64 + 1)]),
            "end" => self.go(Mode::End),
            o => panic!("no command {o}"),
        }
    }
}
