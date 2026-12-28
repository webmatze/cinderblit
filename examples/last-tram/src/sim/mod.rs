//! The rules. Knows nothing about pictures or sound: what happened is told in `evs`.
//!
//! x runs along the street, y into it (down = closer), z is the height above the ground.
//! Players and foes are the same `Actor` and obey the same rules, a foe just gets its wishes from `ai`.
mod ai;
mod items;
mod moves;

use crate::content::*;
use crate::sfx::S;
use cinderblit::app::TICK as DT;
use cinderblit::{Camera, Rng};
pub use ai::Ai;
pub use items::*;
pub use moves::*;

/// What somebody wants to do in this step.
#[derive(Clone, Copy, Default, Debug)]
pub struct Ctl {
    pub dx: f32,
    pub dy: f32,
    pub run: bool,
    pub punch: bool,
    pub kick: bool,
    pub jump: bool,
    /// step through a door, up was just pressed
    pub enter: bool,
}

pub enum Ev {
    Snd(S, f32),
    /// x, y, z, hard
    Hit(f32, f32, f32, bool),
    Dust(f32, f32, usize),
    Break(Thing, f32, f32, f32),
    Say(String, f32, f32, u32),
    Shake(f32),
    Wave(f32, f32, f32),
    Entered,
    Lost,
    BossIn,
    BossDown,
    Won,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    Player(usize),
    Foe(Kind),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    Free,
    Act(Mv),
    Air,
    /// picking something up
    Pick,
    Toss,
    Hurt,
    Dizzy,
    /// knocked off the feet
    Fly,
    Down,
    Rise,
    /// carried by somebody else
    Held,
    /// out cold, about to vanish
    Out,
    Cheer,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold {
    Nothing,
    /// with blows left
    Item(Thing, i32),
    Body(u32),
}

pub struct Actor {
    pub id: u32,
    pub who: Who,
    pub look: usize,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    /// 1 = looks right, -1 = left
    pub face: f32,
    pub st: St,
    /// steps in this state
    pub t: i32,
    pub hp: i32,
    pub stats: Stats,
    pub hold: Hold,
    pub inv: i32,
    pub flash: i32,
    pub walk: f32,
    pub moving: bool,
    pub running: bool,
    /// blows taken in a row, and until when they count
    pub stun: i32,
    stun_t: i32,
    /// already hit by the current blow
    hits: Vec<u32>,
    landed: bool,
    next: Option<Mv>,
    /// flying as a missile thrown by a player (true) or a foe
    thrown: Option<bool>,
    tap: (f32, i32),
    pub ai: Ai,
    pub gone: bool,
}
impl Actor {
    fn new(id: u32, who: Who, look: usize, name: &'static str, stats: Stats, x: f32, y: f32, face: f32) -> Actor {
        Actor {
            id, who, look, name, x, y, z: 0.0, vx: 0.0, vy: 0.0, vz: 0.0, face, st: St::Free, t: 0, hp: stats.get(Stat::Max), stats, hold: Hold::Nothing,
            inv: 0, flash: 0, walk: 0.0, moving: false, running: false, stun: 0, stun_t: 0, hits: vec![], landed: false, next: None, thrown: None, tap: (0.0, 99), ai: Ai::default(), gone: false,
        }
    }
    pub fn player(&self) -> bool {
        matches!(self.who, Who::Player(_))
    }
    pub fn boss(&self) -> bool {
        matches!(self.who, Who::Foe(k) if foe(k).boss)
    }
    pub fn max(&self) -> i32 {
        self.stats.get(Stat::Max)
    }
    /// Still in the fight.
    pub fn up(&self) -> bool {
        self.hp > 0 && self.st != St::Out
    }
    /// Can be struck right now.
    fn open(&self) -> bool {
        self.inv <= 0 && self.hp > 0 && !matches!(self.st, St::Down | St::Rise | St::Fly | St::Held | St::Out | St::Cheer)
    }
    pub fn set(&mut self, st: St) {
        self.st = st;
        self.t = 0;
    }
    /// Height of the body.
    pub fn tall(&self) -> f32 {
        38.0 * LOOKS[self.look].tall
    }
}

/// An open shop.
pub struct Visit {
    pub shop: usize,
    /// index of the player
    pub who: usize,
    pub sel: usize,
    pub t: i32,
    pub say: &'static str,
}

pub struct World {
    pub stage: usize,
    pub actors: Vec<Actor>,
    pub things: Vec<Item>,
    pub drops: Vec<Drop>,
    pub cam: Camera,
    pub cash: i32,
    pub techs: u32,
    /// one bit per stage whose boss is beaten
    pub beaten: u32,
    pub two: bool,
    /// what the players take from street to street
    pub team: [(Stats, i32); 2],
    pub visit: Option<Visit>,
    pub evs: Vec<Ev>,
    /// steps in this street, in the whole game
    pub t: i32,
    pub time: u32,
    pub kos: u32,
    /// the world stands still for a moment after a good hit
    pub stop: i32,
    groups: usize,
    waiting: Vec<(Kind, bool, i32)>,
    pub boss_out: bool,
    /// steps since everybody was knocked out or the last boss fell
    pub lost: Option<i32>,
    pub won: Option<i32>,
    /// last one hit, for the display
    pub seen: Option<(u32, i32)>,
    pub rng: Rng,
    ids: u32,
}

impl World {
    pub fn new(seed: u64, two: bool) -> World {
        let s = Stats::START;
        let mut w = World {
            stage: 0, actors: vec![], things: vec![], drops: vec![], cam: Camera::new(0.0, 0.0), cash: 200, techs: 0, beaten: 0, two, team: [(s, s.get(Stat::Max)); 2],
            visit: None, evs: vec![], t: 0, time: 0, kos: 0, stop: 0, groups: 0, waiting: vec![], boss_out: false, lost: None, won: None, seen: None, rng: Rng::new(seed), ids: 0,
        };
        w.enter(0, true);
        w
    }
    pub fn def(&self) -> &'static Stage {
        &STAGES[self.stage]
    }
    pub fn knows(&self, t: Tech) -> bool {
        self.techs & (1 << t as u32) != 0
    }
    pub fn snd(&mut self, s: S, x: f32) {
        self.evs.push(Ev::Snd(s, x));
    }
    pub fn idx(&self, id: u32) -> Option<usize> {
        self.actors.iter().position(|a| a.id == id)
    }
    pub fn players(&self) -> impl Iterator<Item = &Actor> {
        self.actors.iter().filter(|a| a.player())
    }
    pub fn foes(&self) -> impl Iterator<Item = &Actor> {
        self.actors.iter().filter(|a| !a.player())
    }
    /// Nobody left to fight and nobody on the way.
    pub fn quiet(&self) -> bool {
        self.waiting.is_empty() && !self.foes().any(|f| f.up())
    }
    pub fn boss_waits(&self) -> bool {
        self.def().boss.is_some() && self.beaten & (1 << self.stage) == 0
    }
    /// How far to the right people get.
    pub fn end(&self) -> f32 {
        let l = self.def().len();
        if self.boss_waits() || self.stage + 1 == STAGES.len() { l - 40.0 } else { l + 6.0 }
    }

    fn keep_team(&mut self) {
        for a in &self.actors {
            if let Who::Player(p) = a.who {
                self.team[p] = (a.stats, a.hp.max(a.max() / 3));
            }
        }
    }
    /// Walk into a street, from its left or right end.
    pub fn enter(&mut self, stage: usize, left: bool) {
        self.keep_team();
        self.stage = stage;
        self.actors.clear();
        self.things.clear();
        self.drops.clear();
        self.waiting.clear();
        (self.t, self.groups, self.boss_out, self.lost, self.visit, self.seen) = (0, 0, false, None, None, None);
        let d = self.def();
        let l = d.len();
        let (x, f) = if left { (34.0, 1.0) } else { (l - 34.0, -1.0) };
        for p in 0..1 + self.two as usize {
            let (s, hp) = self.team[p];
            let id = self.id();
            let mut a = Actor::new(id, Who::Player(p), p, ["Mika", "Juno"][p], s, x - p as f32 * 16.0 * f, 196.0 + p as f32 * 22.0, f);
            a.hp = hp.clamp(1, a.max());
            self.actors.push(a);
        }
        for (k, at) in d.things {
            let y = self.rng.fr(WALK.0 + 6.0, WALK.0 + 44.0);
            self.things.push(Item::rest(*k, at * l, y));
        }
        self.cam.jump(x + 40.0 * f, 0.0);
        self.evs.push(Ev::Entered);
    }
    fn id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }

    /// Send somebody in from beside the picture.
    pub fn spawn(&mut self, k: Kind, tough: bool, x: f32) {
        let d = foe(k);
        let mut s = d.stats;
        // later streets and two players make everybody a little harder
        let up = 1.0 + self.stage as f32 * 0.06 + if tough { 0.25 } else { 0.0 } + if self.two && d.boss { 0.4 } else { 0.0 };
        for v in &mut s.0 {
            *v = (*v as f32 * up).round() as i32;
        }
        let n = *self.rng.pick(d.names);
        let y = self.rng.fr(WALK.0 + 10.0, WALK.1 - 6.0);
        let id = self.id();
        let f = if x > self.cam.x { -1.0 } else { 1.0 };
        let mut a = Actor::new(id, Who::Foe(k), d.looks[tough as usize], n, s, x, y, f);
        a.ai.rest = self.rng.range(20, 70);
        // some bring their own tools
        if !d.boss && self.rng.range(0, 100) < d.style.fetch / 4 {
            let t = *self.rng.pick(&[Thing::Pipe, Thing::Bat, Thing::Bottle]);
            a.hold = Hold::Item(t, t.power().1);
        }
        self.actors.push(a);
    }
    /// Nobody but the boss comes out any more. For tests.
    pub fn skip_groups(&mut self) {
        self.groups = self.def().groups.len();
    }
    fn crowd(&mut self) {
        let d = self.def();
        let l = d.len();
        let far = self.players().map(|p| p.x).fold(0.0, f32::max);
        while let Some((at, who)) = d.groups.get(self.groups) {
            if far < at * l {
                break;
            }
            for (i, k) in who.iter().enumerate() {
                let tough = self.rng.chance(0.12 + self.stage as f32 * 0.07);
                self.waiting.push((*k, tough, 20 + i as i32 * 45));
            }
            if self.two {
                self.waiting.push((who[0], false, 200));
            }
            self.groups += 1;
        }
        if self.boss_waits() && !self.boss_out && far > l - 330.0 {
            self.boss_out = true;
            self.waiting.push((d.boss.unwrap(), false, 50));
            self.evs.push(Ev::BossIn);
        }
        let room = self.foes().filter(|f| f.up()).count() < 5 + self.two as usize * 2;
        for w in &mut self.waiting {
            w.2 -= 1;
        }
        if room {
            if let Some(i) = self.waiting.iter().position(|w| w.2 <= 0) {
                let (k, tough, _) = self.waiting.remove(i);
                let boss = foe(k).boss;
                let right = boss || self.rng.chance(0.65);
                let x = if right { self.cam.x + 250.0 } else { self.cam.x - 250.0 };
                self.spawn(k, tough, if boss { l - 60.0 } else { x.clamp(-40.0, l + 40.0) });
            }
        }
    }

    pub fn tick(&mut self, ctl: [Ctl; 2]) {
        if self.visit.is_some() {
            self.shopping(ctl);
            return;
        }
        self.time += 1;
        if self.stop > 0 {
            self.stop -= 1;
            // what is pressed now still counts
            for i in 0..self.actors.len() {
                if let Who::Player(p) = self.actors[i].who {
                    self.queue(i, &ctl[p]);
                }
            }
            return;
        }
        self.t += 1;
        if self.lost.is_none() && self.won.is_none() {
            self.crowd();
        }
        for i in 0..self.actors.len() {
            let c = match self.actors[i].who {
                Who::Player(p) => {
                    let mut c = ctl[p];
                    if self.lost.is_some() || self.won.is_some() {
                        c = Ctl::default();
                    }
                    self.double_tap(i, &mut c);
                    c
                }
                Who::Foe(_) => self.think(i),
            };
            self.step(i, c);
        }
        self.fly_things();
        self.collect();
        self.spread();
        self.actors.retain(|a| !a.gone);
        if let Some(s) = &mut self.seen {
            s.1 += 1;
        }
        // everybody who can still stand decides where the camera looks
        let v: Vec<f32> = self.players().filter(|p| p.up()).map(|p| p.x + p.face * 26.0).collect();
        if !v.is_empty() {
            self.cam.follow(v.iter().sum::<f32>() / v.len() as f32, 0.0);
        }
        self.revive();
        self.ends();
    }

    /// Two quick taps in one direction start a run.
    fn double_tap(&mut self, i: usize, c: &mut Ctl) {
        let a = &mut self.actors[i];
        let d = if c.dx == 0.0 { 0.0 } else { c.dx.signum() };
        a.tap.1 += 1;
        if d != 0.0 && !a.moving {
            if a.tap.0 == d && a.tap.1 < 17 {
                a.running = true;
            }
            a.tap = (d, 0);
        }
        if d == 0.0 || d != a.tap.0 {
            a.running = false;
        }
        a.moving = d != 0.0;
        c.run |= a.running;
    }

    /// A partner who is down gets up again after a while.
    fn revive(&mut self) {
        let alive = self.players().any(|p| p.up());
        for i in 0..self.actors.len() {
            let a = &mut self.actors[i];
            if a.player() && a.st == St::Out && alive && a.t > 60 * 10 {
                a.hp = a.max() / 3;
                a.set(St::Rise);
                let x = a.x;
                self.snd(S::Eat, x);
            }
        }
        if !alive && self.lost.is_none() && self.won.is_none() && self.players().all(|p| p.st == St::Out) {
            self.lost = Some(0);
            self.evs.push(Ev::Lost);
        }
    }
    fn ends(&mut self) {
        if let Some(t) = &mut self.lost {
            *t += 1;
            if *t > 200 {
                // wake up at the stop, lighter by half the money
                self.cash /= 2;
                for p in &mut self.actors {
                    if p.player() {
                        p.hp = p.max();
                    }
                }
                let s = self.stage;
                self.enter(s, true);
            }
            return;
        }
        if let Some(t) = &mut self.won {
            *t += 1;
            return;
        }
        let l = self.def().len();
        let up: Vec<f32> = self.players().filter(|p| p.up() && p.st == St::Free).map(|p| p.x).collect();
        if up.is_empty() {
            return;
        }
        if self.stage > 0 && up.iter().all(|x| *x < 8.0) {
            self.enter(self.stage - 1, false);
        } else if self.stage + 1 < STAGES.len() && up.iter().all(|x| *x > l - 8.0) {
            // a deep breath between two stops
            for a in &mut self.actors {
                a.hp = (a.hp + a.max() / 4).min(a.max());
            }
            self.enter(self.stage + 1, true);
        }
    }

    // ------------------------------------------------------------ shops

    fn shopping(&mut self, ctl: [Ctl; 2]) {
        let Some(v) = &mut self.visit else { return };
        v.t += 1;
        let (c, n) = (ctl[v.who], SHOPS[v.shop].goods.len());
        if v.t < 8 {
            return;
        }
        // in here the stick arrives as single presses: enter = up, run = down
        if c.enter {
            v.sel = (v.sel + n - 1) % n;
            self.snd(S::Blip, 0.0);
        } else if c.run {
            v.sel = (v.sel + 1) % n;
            self.snd(S::Blip, 0.0);
        } else if c.punch {
            self.buy();
        } else if c.kick || c.jump {
            self.visit = None;
            self.snd(S::Door, 0.0);
        }
    }
    /// True when the money is gone and the goods are eaten.
    pub fn buy(&mut self) -> bool {
        let Some(v) = &mut self.visit else { return false };
        let g = &SHOPS[v.shop].goods[v.sel];
        if g.tech.is_some_and(|t| self.techs & (1 << t as u32) != 0) {
            v.say = "You know that one by heart.";
            self.snd(S::Deny, 0.0);
            return false;
        }
        if self.cash < g.price {
            v.say = "Money first.";
            self.snd(S::Deny, 0.0);
            return false;
        }
        v.say = ["Good choice.", "Anything else?", "Mind how you go.", "Keep the bag."][self.rng.below(4)];
        let who = v.who;
        self.cash -= g.price;
        if let Some(t) = g.tech {
            self.techs |= 1 << t as u32;
        }
        if let Some(a) = self.actors.iter_mut().find(|a| a.who == Who::Player(who)) {
            for (s, n) in g.gains {
                a.stats.add(*s, *n);
            }
            a.hp = (a.hp + g.heal).min(a.max());
        }
        self.snd(if g.heal > 0 { S::Eat } else { S::Buy }, 0.0);
        true
    }

    // ------------------------------------------------------------ saving

    pub fn save(&self) -> String {
        let mut team = self.team;
        for a in &self.actors {
            if let Who::Player(p) = a.who {
                team[p] = (a.stats, a.hp.max(a.max() / 3));
            }
        }
        let mut v: Vec<i64> = vec![1, self.stage as i64, self.cash as i64, self.techs as i64, self.beaten as i64, self.two as i64, self.time as i64, self.kos as i64];
        for (s, hp) in team {
            v.extend(s.0.iter().map(|x| *x as i64));
            v.push(hp as i64);
        }
        v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
    }
    pub fn load(s: &str, seed: u64) -> Option<World> {
        let v: Vec<i64> = s.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
        if v.len() != 24 || v[0] != 1 || !(0..STAGES.len() as i64).contains(&v[1]) || v[8..].iter().any(|x| !(0..=160).contains(x)) || v[2] < 0 {
            return None;
        }
        let mut w = World::new(seed, v[5] != 0);
        // the newcomers of `new` must not overwrite the saved ones
        w.actors.clear();
        (w.cash, w.techs, w.beaten, w.time, w.kos) = (v[2] as i32, v[3] as u32, v[4] as u32, v[6] as u32, v[7] as u32);
        for p in 0..2 {
            let q = &v[8 + p * 8..16 + p * 8];
            w.team[p] = (Stats(std::array::from_fn(|i| q[i] as i32)), q[7] as i32);
        }
        w.evs.clear();
        w.enter(v[1] as usize, true);
        Some(w)
    }
}
