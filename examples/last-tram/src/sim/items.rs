//! Things to pick up, swing and throw. Coins and snacks.
use super::*;

pub struct Item {
    pub k: Thing,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub spin: f32,
    /// thrown by a player, a foe, or nobody
    pub by: Option<bool>,
    stat: i32,
    /// blows left
    pub n: i32,
    hits: Vec<u32>,
}
impl Item {
    pub fn rest(k: Thing, x: f32, y: f32) -> Item {
        Item { k, x, y, z: 0.0, vx: 0.0, vz: 0.0, spin: 0.0, by: None, stat: 0, n: k.power().1, hits: vec![] }
    }
}

pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    /// cents, 0 = something to eat
    pub val: i32,
    pub t: i32,
}
impl Drop {
    pub fn snack(x: f32, y: f32) -> Drop {
        Drop { x, y, z: 6.0, vx: 0.0, vy: 0.0, vz: 120.0, val: 0, t: 0 }
    }
}
/// Steps before a drop is gone.
pub const DROP_LIFE: i32 = 60 * 14;

/// Something in front of the feet.
#[derive(Clone, Copy)]
pub(super) enum Grasp {
    Thing(usize),
    Body(usize),
}

impl World {
    /// What a grab would get hold of. Only players lift people.
    pub(super) fn within_grasp(&self, i: usize) -> Option<Grasp> {
        let a = &self.actors[i];
        let near = |x: f32, y: f32| {
            let dx = (x - a.x) * a.face;
            dx > -9.0 && dx < 24.0 && (y - a.y).abs() < 11.0
        };
        if let Some(t) = self.things.iter().position(|t| t.z <= 0.0 && t.vx.abs() < 20.0 && near(t.x, t.y)) {
            return Some(Grasp::Thing(t));
        }
        if !a.player() {
            return None;
        }
        self.actors.iter().position(|o| !o.player() && o.hp > 0 && matches!(o.st, St::Down | St::Dizzy) && o.t > 4 && near(o.x, o.y)).map(Grasp::Body)
    }
    pub(super) fn pick(&mut self, i: usize) {
        self.actors[i].vx = 0.0;
        self.actors[i].vy = 0.0;
        if self.actors[i].t == 7 {
            let x = self.actors[i].x;
            match self.within_grasp(i) {
                Some(Grasp::Thing(t)) => {
                    let t = self.things.remove(t);
                    self.actors[i].hold = Hold::Item(t.k, t.n);
                    self.snd(S::Grab, x);
                }
                Some(Grasp::Body(j)) => {
                    let id = self.actors[j].id;
                    self.actors[j].set(St::Held);
                    self.actors[i].hold = Hold::Body(id);
                    self.snd(S::Grab, x);
                }
                None => {}
            }
        } else if self.actors[i].t > 13 {
            self.actors[i].set(St::Free);
        }
    }
    pub(super) fn toss(&mut self, i: usize) {
        let a = &mut self.actors[i];
        a.vx *= 0.8;
        a.vy = 0.0;
        if a.t == 8 {
            let (x, y, f, me, s) = (a.x, a.y, a.face, a.player(), a.stats.get(Stat::Throw));
            let v = f * (205.0 + s as f32 * 2.2);
            match std::mem::replace(&mut a.hold, Hold::Nothing) {
                Hold::Item(k, n) => {
                    let mut t = Item::rest(k, x + f * 10.0, y);
                    (t.z, t.vx, t.vz, t.by, t.stat, t.n) = (if k.big() { 32.0 } else { 22.0 }, v, 50.0, Some(me), s, n);
                    self.things.push(t);
                }
                Hold::Body(id) => {
                    if let Some(j) = self.idx(id) {
                        let o = &mut self.actors[j];
                        o.set(St::Fly);
                        (o.vx, o.vz, o.thrown, o.face) = (v * 0.95, 95.0, Some(me), -f);
                        o.hits.clear();
                    }
                }
                Hold::Nothing => {}
            }
            self.snd(S::Woosh, x);
        } else if a.t > 20 {
            a.set(St::Free);
        }
    }

    pub(super) fn fly_things(&mut self) {
        let len = self.end().min(self.def().len());
        let mut k = 0;
        while k < self.things.len() {
            let t = &mut self.things[k];
            let mut broken = false;
            if t.z > 0.0 || t.vz > 0.0 || t.vx != 0.0 {
                t.x += t.vx * DT;
                t.vz -= 420.0 * DT;
                t.z += t.vz * DT;
                t.spin += t.vx * DT * 0.09;
                if t.x < 12.0 || t.x > len - 12.0 {
                    t.x = t.x.clamp(12.0, len - 12.0);
                    t.vx *= -0.4;
                }
                if t.z <= 0.0 {
                    let x = t.x;
                    t.z = 0.0;
                    let loud = t.vz < -60.0;
                    if t.by.is_some() && (matches!(t.k, Thing::Crate | Thing::Bottle) || t.n <= 0) {
                        broken = true;
                    } else if t.k == Thing::Tire && t.vx.abs() > 30.0 {
                        // rolls on and stays dangerous
                        t.vz = -t.vz * 0.45;
                        t.vx *= 0.93;
                    } else {
                        t.vz = if loud { -t.vz * 0.3 } else { 0.0 };
                        t.vx *= 0.5;
                        if !loud || t.vx.abs() < 14.0 {
                            (t.vx, t.vz, t.by, t.spin) = (0.0, 0.0, None, 0.0);
                            t.hits.clear();
                        }
                    }
                    if loud && !broken {
                        self.snd(if self.things[k].k == Thing::Tire { S::Land } else { S::Clank }, x);
                    }
                }
            }
            let t = &self.things[k];
            if let Some(by) = t.by.filter(|_| t.vx.abs() > 40.0) {
                let (x, y, z, v, kind, stat) = (t.x, t.y, t.z, t.vx, t.k, t.stat);
                let hit = self.actors.iter().position(|o| o.player() != by && o.open() && !t.hits.contains(&o.id) && (o.x - x).abs() < 15.0 && (o.y - y).abs() < 12.0 && z < o.z + o.tall() && z + 14.0 > o.z);
                if let Some(j) = hit {
                    let (d, id) = (damage(kind.power().0, stat, self.actors[j].stats.get(Stat::Guard)), self.actors[j].id);
                    self.hurt(j, d, Force::Launch, v.signum(), (x, y, z + 6.0), 0);
                    let t = &mut self.things[k];
                    t.hits.push(id);
                    t.n -= 1;
                    if kind != Thing::Tire {
                        t.vx *= -0.25;
                        t.vz = 90.0;
                    }
                    broken |= t.n <= 0;
                }
            }
            if broken {
                let t = self.things.remove(k);
                self.evs.push(Ev::Break(t.k, t.x, t.y, t.z + 6.0));
                self.snd(if t.k == Thing::Bottle { S::Glass } else { S::Crack }, t.x);
                if t.k == Thing::Crate {
                    if self.rng.chance(0.4) { self.drops.push(Drop::snack(t.x, t.y)) } else { self.scatter(t.x, t.y, 60) }
                }
            } else {
                k += 1;
            }
        }
    }

    /// Money on the ground.
    pub(super) fn scatter(&mut self, x: f32, y: f32, mut cash: i32) {
        while cash > 0 {
            let v = if cash >= 400 { 200 } else if cash >= 100 { 50 } else { 10 }.min(cash.max(5));
            cash -= v;
            let r = &mut self.rng;
            self.drops.push(Drop { x, y, z: 8.0, vx: r.fr(-60.0, 60.0), vy: r.fr(-32.0, 32.0), vz: r.fr(90.0, 180.0), val: v, t: 0 });
        }
    }
    pub(super) fn collect(&mut self) {
        let len = self.def().len();
        let who: Vec<(usize, f32, f32)> = self.actors.iter().enumerate().filter(|(_, a)| a.player() && a.up() && a.z < 20.0).map(|(i, a)| (i, a.x, a.y)).collect();
        let mut got = vec![];
        for (k, d) in self.drops.iter_mut().enumerate() {
            d.t += 1;
            d.x = (d.x + d.vx * DT).clamp(8.0, len - 44.0);
            d.y = (d.y + d.vy * DT).clamp(WALK.0, WALK.1);
            d.vz -= 420.0 * DT;
            d.z += d.vz * DT;
            if d.z <= 0.0 {
                d.z = 0.0;
                d.vz = if d.vz < -50.0 { -d.vz * 0.45 } else { 0.0 };
                d.vx *= 0.6;
                d.vy *= 0.6;
            }
            if d.t > 22 {
                if let Some(p) = who.iter().find(|p| (p.1 - d.x).abs() < 14.0 && (p.2 - d.y).abs() < 11.0) {
                    got.push((k, p.0));
                }
            }
        }
        for (k, i) in got.into_iter().rev() {
            let d = self.drops.remove(k);
            if d.val > 0 {
                self.cash = (self.cash + d.val).min(99_999);
                self.snd(S::Coin, d.x);
            } else {
                let a = &mut self.actors[i];
                a.hp = (a.hp + 20).min(a.max());
                self.evs.push(Ev::Say("+20".into(), d.x, d.y - 40.0, 0x80f080));
                self.snd(S::Eat, d.x);
            }
        }
        self.drops.retain(|d| d.t < DROP_LIFE);
    }
}
