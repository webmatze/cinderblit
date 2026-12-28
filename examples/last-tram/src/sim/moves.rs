//! Walking, blows and what they do to people.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mv {
    Jab,
    Cross,
    Upper,
    Kick,
    Heel,
    Ram,
    JumpKick,
    Swing,
    /// jump up and come down on the street with both feet
    Slam,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Force {
    Light,
    Hard,
    Launch,
}
pub struct Blow {
    /// steps until it lands, how long it stays dangerous, and until the next move
    pub wind: i32,
    pub hit: i32,
    pub rest: i32,
    pub reach: f32,
    /// heights above the feet
    pub z: (f32, f32),
    pub dmg: f32,
    pub stat: Stat,
    pub force: Force,
}
pub fn blow(m: Mv) -> Blow {
    let b = |wind, hit, rest, reach, z, dmg, stat, force| Blow { wind, hit, rest, reach, z, dmg, stat, force };
    use Force::*;
    match m {
        Mv::Jab => b(4, 3, 8, 22.0, (14.0, 30.0), 5.0, Stat::Punch, Light),
        Mv::Cross => b(4, 3, 9, 24.0, (14.0, 30.0), 6.0, Stat::Punch, Light),
        Mv::Upper => b(7, 5, 16, 22.0, (10.0, 44.0), 10.0, Stat::Punch, Launch),
        Mv::Kick => b(7, 4, 12, 27.0, (6.0, 30.0), 8.0, Stat::Kick, Hard),
        Mv::Heel => b(6, 5, 16, 27.0, (8.0, 38.0), 9.0, Stat::Kick, Launch),
        Mv::Ram => b(3, 18, 14, 18.0, (6.0, 32.0), 9.0, Stat::Punch, Launch),
        Mv::JumpKick => b(2, 60, 0, 22.0, (0.0, 26.0), 8.0, Stat::Kick, Launch),
        Mv::Swing => b(8, 5, 13, 38.0, (4.0, 40.0), 9.0, Stat::Arms, Hard),
        Mv::Slam => b(24, 0, 20, 58.0, (0.0, 10.0), 10.0, Stat::Kick, Launch),
    }
}
/// How close in depth two people have to be for a blow to land.
pub const LANE: f32 = 10.0;
/// Share of a blow that a player feels.
const MERCY: f32 = 0.55;
pub const FOE_WIND: i32 = 6;
const GRAVITY: f32 = 520.0;
const CARRY_Z: f32 = 40.0;

pub fn damage(base: f32, stat: i32, guard: i32) -> i32 {
    (base * (0.62 + stat as f32 * 0.038) * 48.0 / (38.0 + guard as f32)).round().max(1.0) as i32
}

impl World {
    /// Remember a press that comes a little early.
    pub(super) fn queue(&mut self, i: usize, c: &Ctl) {
        let a = &mut self.actors[i];
        if let St::Act(_) = a.st {
            if c.punch {
                a.next = Some(Mv::Jab);
            } else if c.kick {
                a.next = Some(Mv::Kick);
            }
        }
    }

    fn start(&mut self, i: usize, m: Mv) {
        let a = &mut self.actors[i];
        a.set(St::Act(m));
        a.hits.clear();
        a.landed = false;
        a.next = None;
        let x = a.x;
        match m {
            Mv::Ram => a.vx = a.face * 185.0,
            Mv::Slam => {}
            Mv::JumpKick => {
                a.vx = if a.vx.abs() > 60.0 { a.face * 170.0 } else { a.face * 95.0 };
                if a.z <= 0.0 {
                    a.vz = 130.0;
                    a.z = 0.1;
                }
            }
            _ => a.vx = a.face * 30.0,
        }
        self.snd(if m == Mv::Swing { S::Woosh } else { S::Swing }, x);
    }

    pub(super) fn step(&mut self, i: usize, c: Ctl) {
        let (two, camx, end, len) = (self.two, self.cam.x, self.end(), self.def().len());
        self.actors[i].t += 1;
        {
            let a = &mut self.actors[i];
            a.inv -= 1;
            a.flash -= 1;
            a.stun_t -= 1;
            if a.stun_t <= 0 {
                a.stun = 0;
            }
        }
        self.queue(i, &c);
        match self.actors[i].st {
            St::Free => self.free(i, c),
            St::Act(m) => self.act(i, m, c),
            St::Air => {
                let a = &mut self.actors[i];
                if c.dx != 0.0 {
                    a.vx += (c.dx * 100.0 - a.vx) * 0.06;
                }
                if (c.punch || c.kick) && a.hold == Hold::Nothing {
                    self.start(i, Mv::JumpKick);
                }
            }
            St::Pick => self.pick(i),
            St::Toss => self.toss(i),
            St::Hurt => {
                let a = &mut self.actors[i];
                a.vx *= 0.86;
                if a.t > 17 {
                    a.set(St::Free);
                }
            }
            St::Dizzy => {
                let a = &mut self.actors[i];
                a.vx *= 0.8;
                if a.t > 110 {
                    a.stun = 0;
                    a.set(St::Free);
                }
            }
            St::Fly => self.tumble(i),
            St::Down => {
                let a = &mut self.actors[i];
                a.vx *= 0.8;
                a.thrown = None;
                if a.hp <= 0 {
                    if a.t > 24 {
                        self.knocked_out(i);
                    }
                } else if a.t > if a.player() { 26 } else { 58 } {
                    a.set(St::Rise);
                }
            }
            St::Rise => {
                let a = &mut self.actors[i];
                a.vx = 0.0;
                if a.t > 16 {
                    a.inv = if a.player() { 70 } else { 18 };
                    a.stun = 0;
                    a.set(St::Free);
                }
            }
            St::Held => {
                let a = &mut self.actors[i];
                a.vx = 0.0;
                let (id, t, boss) = (a.id, a.t, a.boss());
                let by = self.actors.iter().position(|h| h.hold == Hold::Body(id));
                match by {
                    Some(h) if t < if boss { 60 } else { 200 } => {
                        let (x, y, z, f) = (self.actors[h].x, self.actors[h].y, self.actors[h].z, self.actors[h].face);
                        let a = &mut self.actors[i];
                        (a.x, a.y, a.z, a.face) = (x, y + 0.1, z + CARRY_Z, f);
                    }
                    _ => {
                        if let Some(h) = by {
                            self.actors[h].hold = Hold::Nothing;
                        }
                        self.actors[i].set(St::Fly);
                    }
                }
            }
            St::Out => {
                let a = &mut self.actors[i];
                a.vx = 0.0;
                if !a.player() && a.t > 70 {
                    a.gone = true;
                }
            }
            St::Cheer => self.actors[i].vx = 0.0,
        }
        // move
        let a = &mut self.actors[i];
        if a.st == St::Held {
            return;
        }
        a.x += a.vx * DT;
        a.y = (a.y + a.vy * DT).clamp(WALK.0, WALK.1);
        if a.z > 0.0 || a.vz > 0.0 {
            a.vz -= GRAVITY * DT;
            a.z += a.vz * DT;
            if a.z <= 0.0 {
                (a.z, a.vz) = (0.0, 0.0);
                self.touch_down(i);
            }
        }
        let a = &mut self.actors[i];
        if a.player() {
            a.x = a.x.clamp(4.0, end);
            if two {
                a.x = a.x.clamp(camx - 190.0, camx + 190.0);
            }
        } else {
            // nobody hides behind the barrier, newcomers still walk in from there
            if a.x > end && a.vx > 0.0 {
                a.x = (a.x - a.vx * DT).max(end);
            }
            if a.st == St::Fly {
                a.x = a.x.clamp(10.0, end.min(len - 10.0));
            }
        }
    }

    fn free(&mut self, i: usize, c: Ctl) {
        let walk_speed = {
            let a = &self.actors[i];
            let heavy = match a.hold {
                Hold::Body(_) => 0.62,
                Hold::Item(t, _) if t.big() => 0.75,
                _ => 1.0,
            };
            (58.0 + a.stats.get(Stat::Speed) as f32 * 0.7) * heavy
        };
        let a = &mut self.actors[i];
        let run = c.run && c.dx != 0.0;
        a.running = run;
        let v = walk_speed * if run { 2.0 } else { 1.0 };
        let n = if c.dx != 0.0 && c.dy != 0.0 { 0.8 } else { 1.0 };
        a.vx = c.dx * v * n;
        a.vy = c.dy * walk_speed * 0.72 * n;
        if c.dx != 0.0 {
            a.face = c.dx.signum();
        }
        let before = a.walk;
        a.walk = if c.dx != 0.0 || c.dy != 0.0 { a.walk + a.vx.hypot(a.vy).max(20.0) * DT / if run { 15.0 } else { 9.0 } } else { 0.0 };
        a.moving = c.dx != 0.0;
        let (x, y, hold, player) = (a.x, a.y, a.hold, a.player());
        if player && a.walk > 0.0 && (before / 2.0) as i32 != (a.walk / 2.0) as i32 {
            self.snd(S::Step, x);
            if run {
                self.evs.push(Ev::Dust(x, y, 1));
            }
        }
        if player && c.enter && y < WALK.0 + 9.0 {
            if let Some(d) = self.def().doors().iter().find(|d| (d.0 - x).abs() < 14.0) {
                let Who::Player(who) = self.actors[i].who else { return };
                self.visit = Some(Visit { shop: d.1, who, sel: 0, t: 0, say: SHOPS[d.1].hello });
                self.snd(S::Bell, x);
                return;
            }
        }
        let big = match hold {
            Hold::Nothing => false,
            Hold::Item(t, _) => t.big(),
            Hold::Body(_) => true,
        };
        if c.punch || c.kick {
            if big || (hold != Hold::Nothing && c.kick) {
                self.actors[i].set(St::Toss);
            } else if hold != Hold::Nothing {
                self.start(i, Mv::Swing);
            } else if run {
                self.start(i, if c.punch { Mv::Ram } else { Mv::JumpKick });
            } else if c.punch && self.within_grasp(i).is_some() {
                self.actors[i].set(St::Pick);
            } else {
                self.start(i, if c.punch { Mv::Jab } else { Mv::Kick });
            }
        } else if c.jump && !big {
            let a = &mut self.actors[i];
            a.set(St::Air);
            a.vz = 186.0;
            a.z = 0.1;
            a.vy *= 0.5;
            self.snd(S::Jump, x);
        }
    }

    fn act(&mut self, i: usize, m: Mv, c: Ctl) {
        let mut b = blow(m);
        if !self.actors[i].player() && !matches!(m, Mv::JumpKick | Mv::Ram | Mv::Slam) {
            // foes take their time, so that a watchful player is faster
            b.wind += FOE_WIND;
        }
        let rapid = self.actors[i].player() && self.knows(Tech::Rapid) && matches!(m, Mv::Jab | Mv::Cross);
        let express = self.actors[i].player() && self.knows(Tech::Express) && m == Mv::Ram;
        let a = &mut self.actors[i];
        if rapid {
            a.t += 1;
        }
        a.vy = 0.0;
        match m {
            Mv::JumpKick => {}
            Mv::Ram => {
                if a.t > b.wind + b.hit {
                    a.vx *= 0.8;
                }
            }
            Mv::Slam => {
                a.vx *= 0.9;
                if a.t == b.wind {
                    a.vz = 215.0;
                    a.z = 0.1;
                    // towards whoever it is meant for
                    let to = a.ai.goal.0 - a.x;
                    a.vx = to.clamp(-110.0, 110.0) * 1.2;
                } else if a.t > b.wind {
                    a.vx /= 0.9;
                }
                if a.t > b.wind + 8 && a.z <= 0.0 && a.t > 200 {
                    a.set(St::Free);
                }
                return;
            }
            _ => a.vx *= 0.82,
        }
        if a.t >= b.wind && a.t < b.wind + b.hit {
            self.strike(i, m, &b, express);
        }
        let a = &self.actors[i];
        if a.t >= b.wind + b.hit + b.rest && m != Mv::JumpKick {
            // blows that landed lead to the next one
            let next = match (m, a.next, a.landed) {
                (Mv::Jab, Some(Mv::Jab), _) => Some(Mv::Cross),
                (Mv::Cross, Some(Mv::Jab), true) => Some(Mv::Upper),
                (Mv::Cross, Some(Mv::Jab), false) => Some(Mv::Jab),
                (Mv::Jab | Mv::Cross, Some(Mv::Kick), _) => Some(Mv::Kick),
                (Mv::Kick, Some(_), true) if a.player() && self.knows(Tech::Double) => Some(Mv::Heel),
                (Mv::Swing, Some(_), _) if matches!(a.hold, Hold::Item(..)) => Some(Mv::Swing),
                _ => None,
            };
            let a = &mut self.actors[i];
            if c.dx != 0.0 {
                a.face = c.dx.signum();
            }
            a.set(St::Free);
            if let Some(n) = next {
                self.start(i, n);
            }
        }
    }

    /// Everybody in reach takes the blow, each only once.
    fn strike(&mut self, i: usize, m: Mv, b: &Blow, express: bool) {
        let a = &self.actors[i];
        let around = m == Mv::Swing && a.player() && self.knows(Tech::Circle);
        let (mut base, mut reach) = (b.dmg, b.reach * LOOKS[a.look].tall);
        if let (Mv::Swing, Hold::Item(t, _)) = (m, a.hold) {
            base = t.power().0;
            if t == Thing::Bottle {
                reach -= 9.0;
            }
        }
        if express {
            base *= 1.8;
        }
        let (x, y, z, f, me, id) = (a.x, a.y, a.z, a.face, a.player(), a.id);
        let mut got = vec![];
        for (j, o) in self.actors.iter().enumerate() {
            if o.player() == me || !o.open() || a.hits.contains(&o.id) {
                continue;
            }
            let dx = (o.x - x) * f;
            let near = if around { dx.abs() < reach + 6.0 } else { dx > -6.0 && dx < reach + 6.0 };
            let high = z + b.z.1 > o.z && z + b.z.0 < o.z + o.tall();
            if near && high && (o.y - y).abs() <= LANE {
                got.push(j);
            }
        }
        let stat = a.stats.get(b.stat);
        for j in &got {
            let o = &self.actors[*j];
            let d = damage(base, stat, o.stats.get(Stat::Guard));
            let dir = if around { (o.x - x).signum() } else { f };
            let oid = o.id;
            let at = (o.x - dir * 6.0, o.y, (z + (b.z.0 + b.z.1) / 2.0).max(8.0));
            self.actors[i].hits.push(oid);
            self.hurt(*j, d, b.force, dir, at, id);
        }
        if got.is_empty() {
            return;
        }
        self.actors[i].landed = true;
        if m == Mv::Ram && !express {
            self.actors[i].vx *= 0.3;
            let a = &mut self.actors[i];
            a.t = a.t.max(b.wind + b.hit);
        }
        if let (Mv::Swing, Hold::Item(t, n)) = (m, self.actors[i].hold) {
            self.actors[i].hold = if n > 1 { Hold::Item(t, n - 1) } else { Hold::Nothing };
            if n <= 1 {
                self.evs.push(Ev::Break(t, x + f * 22.0, y, 22.0));
                self.snd(if t == Thing::Bottle { S::Glass } else { S::Crack }, x);
            }
        }
    }

    /// Take a blow from the side `-dir`.
    pub(super) fn hurt(&mut self, j: usize, dmg: i32, force: Force, dir: f32, at: (f32, f32, f32), by: u32) {
        let thirds = |hp: i32, max: i32| (hp * 3 + max - 1) / max.max(1);
        let a = &mut self.actors[j];
        let (player, boss) = (a.player(), a.boss());
        let stage0 = thirds(a.hp, a.max());
        let dmg = if player { (dmg as f32 * MERCY).round().max(1.0) as i32 } else { dmg };
        a.hp -= dmg;
        a.flash = 5;
        a.stun += 1;
        a.stun_t = 70;
        let ko = a.hp <= 0;
        // big ones do not let a light blow stop them once they strike
        let notch = boss && thirds(a.hp, a.max()) < stage0;
        let force = if ko || notch {
            Force::Launch
        } else if boss {
            // a finished combo takes them off their feet, single blows only make them stagger now and then
            if a.stun >= 3 && force == Force::Launch { force } else if a.stun % 3 == 0 { Force::Hard } else { Force::Light }
        } else if player && a.stun >= 4 {
            Force::Launch
        } else {
            force
        };
        let armour = boss && force == Force::Light && matches!(a.st, St::Act(_));
        let weak = !player && !boss && a.hp * 3 < a.max() && force == Force::Hard;
        if !armour {
            a.face = -dir;
            a.next = None;
            match force {
                Force::Launch => {
                    a.vx = dir * if boss { 90.0 } else { 125.0 };
                    a.vz = if ko { 175.0 } else { 145.0 };
                    a.z = a.z.max(0.1);
                    a.set(St::Fly);
                }
                _ => {
                    a.vx = dir * if force == Force::Hard { 95.0 } else { 45.0 };
                    if a.z <= 0.0 {
                        a.set(if weak { St::Dizzy } else { St::Hurt });
                    }
                }
            }
        }
        let (held, x) = (a.hold, a.x);
        if !armour && (force != Force::Light || matches!(held, Hold::Body(_))) {
            self.let_go(j);
        }
        let hard = force != Force::Light;
        self.stop = self.stop.max(if ko { 7 } else if hard { 4 } else { 2 });
        self.evs.push(Ev::Hit(at.0, at.1, at.2, hard));
        self.snd(if player { S::Ouch } else if hard { S::Smack } else { S::Punch }, x);
        if hard {
            self.evs.push(Ev::Shake(if ko { 4.0 } else { 2.0 }));
        }
        if !player {
            self.seen = Some((self.actors[j].id, 0));
        }
        if notch && !ko {
            if let Who::Foe(Kind::Boss) = self.actors[j].who {
                // calls for the night shift
                let (cx, y) = (self.cam.x, self.actors[j].y);
                self.evs.push(Ev::Say("Night shift! To me!".into(), x, y - 52.0, 0xffe060));
                self.snd(S::Whistle, x);
                self.spawn(Kind::Switch, false, cx - 250.0);
                if self.two {
                    self.spawn(Kind::Switch, true, cx + 250.0);
                }
            }
        }
        // whoever is hit turns on the one who did it
        if let Some(a) = self.idx(by).filter(|k| self.actors[*k].player()) {
            if let Who::Player(p) = self.actors[a].who {
                self.actors[j].ai.target = p;
            }
        }
    }

    fn let_go(&mut self, i: usize) {
        let a = &mut self.actors[i];
        let (x, y, f) = (a.x, a.y, a.face);
        match std::mem::replace(&mut a.hold, Hold::Nothing) {
            Hold::Nothing => {}
            Hold::Item(t, n) => {
                let mut it = Item::rest(t, x, y);
                (it.n, it.z, it.vz, it.vx) = (n, 24.0, 90.0, f * 30.0);
                self.things.push(it);
            }
            Hold::Body(id) => {
                if let Some(j) = self.idx(id) {
                    self.actors[j].set(St::Fly);
                }
            }
        }
    }

    /// In the air after a heavy blow or a throw.
    fn tumble(&mut self, i: usize) {
        let a = &self.actors[i];
        let Some(by_player) = a.thrown else { return };
        let (x, y, z, id, v, thr) = (a.x, a.y, a.z, a.id, a.vx, a.stats.get(Stat::Max));
        if v.abs() < 40.0 {
            return;
        }
        let got: Vec<usize> = (0..self.actors.len())
            .filter(|j| {
                let o = &self.actors[*j];
                *j != i && o.player() != by_player && o.open() && !self.actors[i].hits.contains(&o.id) && (o.x - x).abs() < 20.0 && (o.y - y).abs() < 14.0 && z < o.tall()
            })
            .collect();
        for j in got {
            let oid = self.actors[j].id;
            self.actors[i].hits.push(oid);
            let d = damage(10.0 + thr as f32 * 0.06, 12, self.actors[j].stats.get(Stat::Guard));
            let at = (self.actors[j].x, self.actors[j].y, 22.0);
            self.hurt(j, d, Force::Launch, v.signum(), at, id);
        }
    }

    fn touch_down(&mut self, i: usize) {
        let a = &mut self.actors[i];
        let (x, y) = (a.x, a.y);
        match a.st {
            St::Air | St::Act(Mv::JumpKick) => {
                a.set(St::Free);
                self.evs.push(Ev::Dust(x, y, 3));
                self.snd(S::Land, x);
            }
            St::Act(Mv::Slam) => {
                a.vx = 0.0;
                a.t = 190;
                let (me, id, stat) = (a.player(), a.id, a.stats.get(Stat::Kick));
                self.evs.push(Ev::Shake(7.0));
                self.evs.push(Ev::Wave(x, y, 5.0));
                self.evs.push(Ev::Dust(x, y, 14));
                self.snd(S::Slam, x);
                let b = blow(Mv::Slam);
                for j in 0..self.actors.len() {
                    let o = &self.actors[j];
                    let d = (o.x - x).hypot((o.y - y) * 1.6);
                    if o.player() != me && o.open() && o.z < 5.0 && d < b.reach {
                        let (d, at, dir) = (damage(b.dmg, stat, o.stats.get(Stat::Guard)), (o.x, o.y, 6.0), if o.x < x { -1.0 } else { 1.0 });
                        self.hurt(j, d, Force::Launch, dir, at, id);
                    }
                }
            }
            St::Fly => {
                let hard = a.thrown.is_some();
                if hard {
                    // a landing hurts, but it never is the last blow for a boss
                    a.hp -= if a.boss() { 8.min(a.hp - 1) } else { 9 };
                }
                a.vx *= 0.45;
                a.set(St::Down);
                self.evs.push(Ev::Dust(x, y, 5));
                self.evs.push(Ev::Shake(if hard { 3.0 } else { 1.5 }));
                self.snd(S::Thud, x);
            }
            _ => {}
        }
    }

    fn knocked_out(&mut self, i: usize) {
        let a = &mut self.actors[i];
        a.set(St::Out);
        let (x, y, who, tough) = (a.x, a.y, a.who, a.look);
        let Who::Foe(k) = who else {
            self.snd(S::Lose, x);
            return;
        };
        self.kos += 1;
        let d = foe(k);
        let words = match k {
            Kind::Olga => "Fine! Take the street!",
            Kind::Bolt => "I'm... unplugged.",
            Kind::Boss => "All... change... please.",
            _ => *self.rng.pick(LAST_WORDS),
        };
        self.evs.push(Ev::Say(words.into(), x, y - 26.0, 0xffffff));
        let cash = (d.cash as f32 * self.rng.fr(0.8, 1.3) * if tough == d.looks[0] { 1.0 } else { 1.6 }) as i32;
        self.scatter(x, y, cash);
        if self.rng.chance(0.1) {
            self.drops.push(Drop::snack(x, y));
        }
        if d.boss {
            self.beaten |= 1 << self.stage;
            self.evs.push(Ev::BossDown);
            self.snd(S::Fanfare, x);
            if self.stage + 1 == STAGES.len() {
                self.won = Some(0);
                self.evs.push(Ev::Won);
                for a in &mut self.actors {
                    if a.player() && a.hp > 0 {
                        a.z = 0.0;
                        a.set(St::Cheer);
                    } else if !a.player() && a.hp > 0 {
                        // without a boss there is no night shift
                        a.hp = 0;
                        a.z = a.z.max(0.1);
                        a.vz = 100.0;
                        a.set(St::Fly);
                    }
                }
            }
        }
    }

    /// People do not stand inside each other.
    pub(super) fn spread(&mut self) {
        let (n, end) = (self.actors.len(), self.end());
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (&self.actors[i], &self.actors[j]);
                if a.st != St::Free || b.st != St::Free || (a.player() && b.player()) {
                    continue;
                }
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                if dx.abs() < 13.0 && dy.abs() < 7.0 {
                    let s = if dy.abs() < 0.1 { if a.id < b.id { 1.0 } else { -1.0 } } else { dy.signum() };
                    // foes make room, players go where they want
                    for (k, d) in [(i, -s), (j, s)] {
                        let o = &mut self.actors[k];
                        if !o.player() {
                            o.y = (o.y + d * 0.6).clamp(WALK.0, WALK.1);
                            let push = if k == i { -dx.signum() } else { dx.signum() } * 0.3;
                            if push < 0.0 || o.x + push <= end {
                                o.x += push;
                            }
                        }
                    }
                }
            }
        }
    }
}
