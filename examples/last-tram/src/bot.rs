//! A stand-in player. Shows that the game can be finished, and how hard it is.
use crate::content::*;
use crate::sim::*;
use cinderblit::Rng;

pub struct Bot {
    rng: Rng,
    /// lets go of the button between presses
    wait: i32,
    pub shopped: i32,
    /// presses until it steps back, steps it still backs off
    combo: i32,
    back: i32,
    side: f32,
    /// time of the last visit to a shop
    left: u32,
}
impl Bot {
    pub fn new(seed: u64) -> Bot {
        Bot { rng: Rng::new(seed ^ 0xb07), wait: 0, shopped: 0, combo: 4, back: 0, side: 1.0, left: 0 }
    }
    pub fn play(&mut self, w: &World, p: usize) -> Ctl {
        let mut c = Ctl::default();
        self.wait -= 1;
        if w.t < 3 {
            self.shopped = 0;
        }
        if let Some(v) = &w.visit {
            if v.who != p || v.t % 12 != 0 {
                return c;
            }
            // whatever is cheap and new, otherwise food while it is needed
            let Some(a) = w.players().find(|a| a.who == Who::Player(p)) else { return c };
            let hurt = a.max() - a.hp;
            let want = SHOPS[v.shop].goods.iter().enumerate().filter(|(_, g)| {
                g.price <= w.cash && match g.tech {
                    Some(t) => !w.knows(t),
                    None => (g.heal > 0 && hurt > 8) || g.gains.iter().any(|x| a.stats.get(x.0) < if x.0 == Stat::Max { 110 } else { 38 }),
                }
            }).map(|x| x.0).last();
            match want {
                Some(k) if k == v.sel => c.punch = true,
                Some(_) => c.run = true,
                None => c.kick = true,
            }
            return c;
        }
        let Some(a) = w.players().find(|a| a.who == Who::Player(p)) else { return c };
        if !a.up() {
            return c;
        }
        let to = |c: &mut Ctl, x: f32, y: f32, near: f32| {
            if (x - a.x).abs() > near {
                c.dx = (x - a.x).signum();
            }
            if (y - a.y).abs() > 3.0 {
                c.dy = (y - a.y).signum();
            }
        };
        let foe = w.foes().filter(|f| f.up() && f.st != St::Held).min_by(|f, g| {
            let d = |f: &Actor| (f.x - a.x).abs() + (f.y - a.y).abs() * 1.5;
            d(f).total_cmp(&d(g))
        });
        if let Some(f) = foe {
            let gap = (f.x - a.x).abs();
            let line = (f.y - a.y).abs() < 7.0;
            let side = if a.x < f.x { -1.0 } else { 1.0 };
            if f.st == St::Act(Mv::Slam) && gap < 90.0 {
                c.dx = side;
                c.jump = f.z > 0.0 && f.vz < -60.0 && f.z < 26.0;
                return c;
            }
            self.back -= 1;
            if self.back > 0 && gap < 95.0 {
                (c.dx, c.dy) = (side, self.side);
                return c;
            }
            let loaded = matches!(a.hold, Hold::Body(_)) || matches!(a.hold, Hold::Item(t, _) if t.big());
            let range = if loaded { 70.0 } else if a.hold != Hold::Nothing { 32.0 } else { 19.0 };
            to(&mut c, f.x + side * range, f.y, 4.0);
            c.run = gap > 120.0;
            if gap < range + 8.0 && line {
                if (f.x - a.x).signum() != a.face {
                    c.dx = -side;
                } else if self.wait <= 0 {
                    // about as quick as a relaxed human
                    self.wait = self.rng.range(6, 12);
                    self.combo -= 1;
                    if self.combo <= 0 {
                        self.combo = self.rng.range(4, 8);
                        self.back = 34;
                        self.side = if a.y > 200.0 { -1.0 } else { 1.0 };
                    }
                    if self.rng.chance(0.12) { c.kick = true } else { c.punch = true }
                    c.dx = 0.0;
                }
            }
            return c;
        }
        // the second player stays close
        if let Some(o) = w.players().find(|o| p == 1 && o.who == Who::Player(0) && o.up()) {
            to(&mut c, o.x - 20.0, (o.y + 14.0).min(WALK.1), 12.0);
            c.run = (o.x - a.x).abs() > 60.0;
            if o.x > w.def().len() - 40.0 && !w.boss_waits() {
                c.dx = 1.0;
            }
            return c;
        }
        // pick up the money
        if let Some(d) = w.drops.iter().filter(|d| d.t < DROP_LIFE - 200).min_by(|d, e| (d.x - a.x).abs().total_cmp(&(e.x - a.x).abs())) {
            to(&mut c, d.x, d.y, 4.0);
            return c;
        }
        let hurt = a.hp * 10 < a.max() * 7;
        if self.shopped != w.stage as i32 + 1 || hurt {
            let d = w.def().doors().into_iter().filter(|(x, s)| (*x - a.x).abs() < 700.0 && w.cash >= SHOPS[*s].goods[0].price * 2 && (!hurt || SHOPS[*s].goods[0].heal > 0) && w.time > self.left + 600 && *x > a.x - 420.0).min_by(|d, e| (d.0 - a.x).abs().total_cmp(&(e.0 - a.x).abs()));
            if let Some((x, _)) = d.filter(|(x, _)| hurt || (*x - a.x).abs() < 60.0) {
                to(&mut c, x, WALK.0, 6.0);
                c.enter = c.dx == 0.0 && a.y < WALK.0 + 8.0;
                if c.enter {
                    self.shopped = w.stage as i32 + 1;
                    self.left = w.time;
                }
                return c;
            }
        }
        c.dx = 1.0;
        c.run = a.hp * 2 > a.max();
        c.dy = if a.y < 190.0 { 1.0 } else if a.y > 210.0 { -1.0 } else { 0.0 };
        c
    }
}

#[derive(Debug)]
pub struct Report {
    pub won: bool,
    pub minutes: f32,
    pub kos: u32,
    pub lost: u32,
    /// defeats by stage
    pub at: [u32; 6],
    pub stage: usize,
    pub cash: i32,
}
/// One whole game without pictures.
pub fn game(seed: u64, two: bool) -> Report {
    let mut w = World::new(seed, two);
    let mut b = [Bot::new(seed), Bot::new(seed + 1)];
    let mut r = Report { won: false, minutes: 0.0, kos: 0, lost: 0, at: [0; 6], stage: 0, cash: 0 };
    for _ in 0..60 * 60 * 60 {
        let c = [b[0].play(&w, 0), if two { b[1].play(&w, 1) } else { Ctl::default() }];
        w.tick(c);
        for e in w.evs.drain(..) {
            if matches!(e, Ev::Lost) {
                r.lost += 1;
                r.at[w.stage] += 1;
            }
        }
        if w.won.is_some() {
            r.won = true;
            break;
        }
    }
    (r.minutes, r.kos, r.stage, r.cash) = (w.time as f32 / 3600.0, w.kos, w.stage, w.cash);
    r
}
/// Play `n` games side by side and print how they went. True if all were won.
pub fn prove(from: u64, n: u64, two: bool) -> bool {
    let all: Vec<Report> = std::thread::scope(|s| {
        let t: Vec<_> = (0..n.min(8)).map(|k| s.spawn(move || (from + k..from + n).step_by(8).map(|x| game(x, two)).collect::<Vec<_>>())).collect();
        t.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    for r in &all {
        println!("{r:?}");
    }
    let won = all.iter().filter(|r| r.won).count();
    println!("{won} of {n} won, {:.1} min and {:.1} defeats on average", all.iter().map(|r| r.minutes).sum::<f32>() / n as f32, all.iter().map(|r| r.lost).sum::<u32>() as f32 / n as f32);
    won == n as usize
}

/// Print a fight against the boss of a street, one line for each blow.
pub fn duel(stage: usize, seed: u64) {
    let mut w = World::new(seed, false);
    w.enter(stage, true);
    let l = w.def().len();
    w.skip_groups();
    w.actors[0].x = l - 320.0;
    let mut b = Bot::new(seed);
    b.shopped = 99;
    let mut last = (0, 0, String::new());
    for t in 0..60 * 90 {
        let c = b.play(&w, 0);
        w.tick([c, Ctl::default()]);
        let (Some(p), Some(f)) = (w.players().next(), w.foes().find(|f| f.boss())) else { continue };
        let s = format!("{:?}/{:?}", p.st, f.st);
        if (p.hp, f.hp) != (last.0, last.1) || s != last.2 {
            println!("{t:5} hp {:3} {:3}  {s:32} gap {:4.0} lane {:4.0} foes {}", p.hp, f.hp, (f.x - p.x).abs(), f.y - p.y, w.foes().count());
        }
        last = (p.hp, f.hp, s);
        if p.hp <= 0 || f.hp <= 0 {
            break;
        }
    }
}
