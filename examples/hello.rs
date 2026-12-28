//! The smallest complete game: walk through the dark with a torch and collect coins.
//!
//! cargo run --release --example hello
use cinderblit::app::{Cfg, Game};
use cinderblit::audio::{chan, Layer};
use cinderblit::canvas::rgb;
use cinderblit::fx::{Effects, Look};
use cinderblit::gfx::Post;
use cinderblit::input::Bindings;
use cinderblit::sdl3::{gamepad::Button, keyboard::Scancode as K};
use cinderblit::start::{Parts, Tool};
use cinderblit::synth::{bank, Patch, Sfx, Wave};
use cinderblit::{compose, AtlasBuilder, Audio, Canvas, Input, Renderer, Rng, Spr};

// Every action is one bit.
const LEFT: u32 = 1;
const RIGHT: u32 = 2;
const UP: u32 = 4;
const DOWN: u32 = 8;
const QUIT: u32 = 16;

// An enum `S` with these sounds, and `ALL` of them.
cinderblit::sounds!(Coin);

/// All pictures are painted by code when the game starts.
fn art() -> AtlasBuilder {
    let mut a = AtlasBuilder::new();
    let mut c = Canvas::new(12, 14);
    c.ball(6.0, 8.0, 5.0, 6.0, &[rgb(0x3a2350), rgb(0x9a4a78), rgb(0xf0a080)], 0.5);
    c.rect(4, 6, 1, 2, rgb(0x1a1020));
    c.rect(7, 6, 1, 2, rgb(0x1a1020));
    // the outline and the height, from which the light gets its direction
    a.stand("hero", c.finish(rgb(0x140c1c), 0.3, 4.0, 0.3));
    let mut c = Canvas::new(8, 8);
    c.ball(4.0, 4.0, 3.5, 3.5, &[rgb(0xa06010), rgb(0xf0b030), rgb(0xfff0a0)], 0.5);
    a.center("coin", c.finish(rgb(0x301808), 0.3, 2.0, 0.3));
    let mut c = Canvas::new(16, 16);
    c.rect(0, 0, 16, 16, rgb(0x55506a));
    c.noise(&mut Rng::new(3), 0.2, rgb(0x4c4760));
    c.frame(0, 0, 16, 16, rgb(0x3c3850));
    a.add("floor", c, 0.0, 0.0);
    // particles and glows
    cinderblit::fx::sprites(&mut a);
    a
}

const BELL: Patch = Patch::new(Wave::Fm(3.5, 1.5)).env(0.001, 0.5, 0.0, 0.3);
const PLUCK: Patch = Patch::new(Wave::Pluck).env(0.002, 0.4, 0.2, 0.1).fx(0.3, 0.3);

/// Sounds and music are made by code as well.
fn sounds() -> Vec<Vec<[f32; 2]>> {
    bank(ALL, |s| match s {
        S::Coin => Sfx::new(0.5).note(BELL, 0.0, 88.0, 0.05, 0.4, 0.0).note(BELL, 0.07, 93.0, 0.2, 0.4, 0.0),
    })
}
fn songs() -> Vec<cinderblit::audio::Song> {
    // one token is a 16th: note, `-` hold, `.` rest
    let tune = "a3 . e4 . c4 . e4 . a3 . e4 . c4 . e4 . | f3 . c4 . a3 . c4 . g3 . d4 . b3 . d4 .";
    vec![compose::song("Cave", 90.0, 0.0, 2, 0.6, vec![chan(PLUCK, 0.4, 0.0, Layer::Always, tune)])]
}

struct Hello {
    x: f32,
    y: f32,
    coin: (f32, f32),
    score: u32,
    time: f32,
    fx: Effects,
    rng: Rng,
    quit: bool,
}

impl Game for Hello {
    /// Rules: exactly 60 times per second.
    fn tick(&mut self, i: &Input, a: &Audio) {
        a.music(0);
        self.time += cinderblit::app::TICK;
        let axis = |minus, plus| i.held(plus) as i32 as f32 - i.held(minus) as i32 as f32;
        self.x = (self.x + axis(LEFT, RIGHT) * 1.5).clamp(8.0, 312.0);
        self.y = (self.y + axis(UP, DOWN) * 1.5).clamp(16.0, 176.0);
        if (self.x - self.coin.0).hypot(self.y - 6.0 - self.coin.1) < 11.0 {
            self.score += 1;
            a.play(S::Coin as usize, 0.8, 1.0, 0.0);
            let gold = [rgb(0xffe080), rgb(0xf0a030)];
            self.fx.many(14, self.coin.0, self.coin.1, Look::Hot(2.0), (0.3, 0.7), (20.0, 70.0), (30.0, 80.0), 200.0, &gold, rgb(0x803010));
            self.coin = (self.rng.fr(20.0, 300.0), self.rng.fr(24.0, 164.0));
        }
        self.fx.tick();
        self.quit |= i.hit(QUIT);
    }

    /// Pictures: once per frame, and without changing the rules.
    fn draw(&mut self, r: &mut Renderer) {
        // the room is 320 x 180, centred in whatever the window shows
        r.cam = (((320 - r.vw) / 2) as f32, ((180 - r.vh) / 2) as f32);
        let (floor, hero, coin) = (r.spr("floor"), r.spr("hero"), r.spr("coin"));
        for y in 0..12 {
            for x in 0..20 {
                // the first number sorts: lower is further back
                r.world(-1000.0, Spr::new(floor, x as f32 * 16.0, y as f32 * 16.0 - 6.0));
            }
        }
        r.world(self.coin.1, Spr::new(coin, self.coin.0, self.coin.1).emis(0.4));
        r.world(self.y, Spr::new(hero, self.x.round(), self.y.round()).stand(self.y));
        let flicker = 1.0 + (self.time * 9.0).sin() * 0.05;
        r.light(self.x, self.y - 8.0, 20.0, 110.0, [1.0, 0.75, 0.45], 1.6 * flicker, false);
        r.light(self.coin.0, self.coin.1, 10.0, 34.0, [1.0, 0.8, 0.3], 0.8, false);
        self.fx.draw(r);
        r.text(&format!("Coins: {}", self.score), 8.0, 8.0, rgb(0xffe8b0), 1.0, 0.0);
        r.post = Post { ambient: [0.12, 0.12, 0.2], time: self.time, ..Default::default() };
    }

    fn quit(&self) -> bool {
        self.quit
    }
}

fn main() -> Result<(), String> {
    let parts = Parts {
        art,
        sounds,
        names: || ALL.iter().map(|s| format!("{s:?}")).collect(),
        songs,
        keys: &[("left", LEFT), ("right", RIGHT), ("up", UP), ("down", DOWN)],
        paper: rgb(0x46566a),
    };
    // `wav`, `sheet` and `shots` come with the engine
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (win, script) = match parts.tool(&args)? {
        Tool::Done => return Ok(()),
        Tool::Shots(size, script) => (size, Some(script)),
        Tool::No => ((1280, 720), None),
    };
    let bindings = Bindings {
        keys: vec![
            (K::Left, LEFT), (K::Right, RIGHT), (K::Up, UP), (K::Down, DOWN),
            (K::A, LEFT), (K::D, RIGHT), (K::W, UP), (K::S, DOWN), (K::Escape, QUIT),
        ],
        pads: vec![(Button::DPadLeft, LEFT), (Button::DPadRight, RIGHT), (Button::DPadUp, UP), (Button::DPadDown, DOWN)],
        stick: [LEFT, RIGHT, UP, DOWN],
        ..Default::default()
    };
    let cfg = Cfg { title: "Hello".into(), app_id: "cinderblit-hello".into(), win, min_view: (320, 180), bindings, fullscreen: false, script };
    parts.run(cfg, |_| Hello { x: 160.0, y: 100.0, coin: (230.0, 80.0), score: 0, time: 0.0, fx: Effects::new(), rng: Rng::new(1), quit: false })
}
