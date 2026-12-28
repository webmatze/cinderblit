//! What foes want. They take turns: only a few attack at once, the others circle and wait.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Mode {
    #[default]
    Circle,
    Attack,
    Fetch,
}
#[derive(Clone, Default, Debug)]
pub struct Ai {
    pub mode: Mode,
    /// where to go
    pub goal: (f32, f32),
    /// index of the player it is after
    pub target: usize,
    /// steps until the next idea, until the next attack
    pub think: i32,
    pub rest: i32,
    plan: Option<Mv>,
    /// blows still to come in this attack
    more: i32,
    aim: i32,
}

impl World {
    pub(super) fn think(&mut self, i: usize) -> Ctl {
        let mut c = Ctl::default();
        let Who::Foe(kind) = self.actors[i].who else { return c };
        let style = foe(kind).style;
        // somebody to fight?
        let t = self.actors[i].ai.target;
        let hero = self.actors.iter().position(|a| a.who == Who::Player(t) && a.up()).or_else(|| self.actors.iter().position(|a| a.player() && a.up()));
        let Some(h) = hero else { return c };
        let (hx, hy, hz, hst) = (self.actors[h].x, self.actors[h].y, self.actors[h].z, self.actors[h].st);
        self.actors[i].ai.rest -= 1;
        self.actors[i].ai.think -= 1;
        if let St::Act(m) = self.actors[i].st {
            // keep punching while it works
            if self.actors[i].ai.more > 0 && self.actors[i].t == blow(m).wind + FOE_WIND + 2 {
                self.actors[i].ai.more -= 1;
                c.punch = self.actors[i].landed || matches!(self.actors[i].hold, Hold::Item(..));
            }
            return c;
        }
        if self.actors[i].st == St::Air {
            c.kick = (hx - self.actors[i].x).abs() < 46.0 && self.actors[i].vz < 60.0;
            return c;
        }
        if self.actors[i].st != St::Free {
            return c;
        }
        let (x, y, hold) = (self.actors[i].x, self.actors[i].y, self.actors[i].hold);
        let busy = self.actors.iter().enumerate().filter(|(j, a)| *j != i && !a.player() && a.up() && a.ai.mode == Mode::Attack && a.st != St::Down).count();
        let most = if self.stage < 2 { 1 } else { 2 } + self.two as usize;
        let boss = foe(kind).boss;

        if self.actors[i].ai.think <= 0 {
            self.actors[i].ai.think = self.rng.range(25, 55);
            let roll = self.rng.range(0, 100);
            let mode = self.actors[i].ai.mode;
            if mode == Mode::Circle {
                let free_thing = self.things.iter().filter(|t| t.by.is_none() && (t.x - x).abs() < 150.0).map(|t| (t.x, t.y)).next();
                if hold == Hold::Nothing && roll < style.fetch / 2 && free_thing.is_some() && !boss {
                    self.actors[i].ai.mode = Mode::Fetch;
                    self.actors[i].ai.goal = free_thing.unwrap();
                    self.actors[i].ai.think = 150;
                } else if self.actors[i].ai.rest <= 0 && (boss || busy < most) && !matches!(hst, St::Down | St::Rise | St::Fly) {
                    let mut r = self.rng.range(0, 100);
                    let mut plan = Mv::Jab;
                    for (p, m) in [(style.kick, Mv::Kick), (style.ram, Mv::Ram), (style.jump, Mv::JumpKick), (style.slam, Mv::Slam)] {
                        if r < p {
                            plan = m;
                            break;
                        }
                        r -= p;
                    }
                    if matches!(hold, Hold::Item(..)) {
                        plan = Mv::Swing;
                    }
                    let more = self.rng.range(0, 3);
                    let a = &mut self.actors[i].ai;
                    a.mode = Mode::Attack;
                    a.plan = Some(plan);
                    a.more = more;
                    a.aim = 0;
                    a.think = 200;
                } else {
                    // keep a respectful distance, on the nearer side
                    let side = if x < hx { -1.0 } else { 1.0 };
                    let gx = hx + side * self.rng.fr(55.0, 105.0);
                    let gy = hy + self.rng.fr(-38.0, 38.0);
                    self.actors[i].ai.goal = (gx.clamp(14.0, self.end() - 14.0), gy.clamp(WALK.0, WALK.1));
                    if roll > 96 && (x - self.cam.x).abs() < 180.0 {
                        let s = self.rng.pick(TAUNTS).to_string();
                        self.evs.push(Ev::Say(s, x, y - 50.0, 0xffd0a0));
                    }
                }
            } else {
                // took too long
                self.actors[i].ai.mode = Mode::Circle;
                self.actors[i].ai.rest = 20;
            }
        }

        let done = |a: &mut Actor, r: i32| {
            a.ai.mode = Mode::Circle;
            a.ai.think = 0;
            a.ai.rest = r;
        };
        let mut go = |gx: f32, gy: f32, near: f32| {
            if (gx - x).abs() > near {
                c.dx = (gx - x).signum();
            }
            if (gy - y).abs() > 3.0 {
                c.dy = (gy - y).signum();
            }
        };
        match self.actors[i].ai.mode {
            Mode::Circle => {
                let (gx, gy) = self.actors[i].ai.goal;
                go(gx, gy, 4.0);
                let far = (gx - x).abs() > 130.0;
                c.run = far;
                if c.dx == 0.0 {
                    self.actors[i].face = if hx > x { 1.0 } else { -1.0 };
                }
            }
            Mode::Fetch => {
                let (gx, gy) = self.actors[i].ai.goal;
                go(gx, gy, 6.0);
                if hold != Hold::Nothing {
                    done(&mut self.actors[i], 10);
                } else if (gx - x).abs() < 12.0 && (gy - y).abs() < 7.0 {
                    if self.within_grasp(i).is_some() { c.punch = true } else { done(&mut self.actors[i], 20) }
                }
            }
            Mode::Attack => {
                let plan = self.actors[i].ai.plan.unwrap_or(Mv::Jab);
                let side = if x < hx { -1.0 } else { 1.0 };
                let big = matches!(hold, Hold::Item(t, _) if t.big());
                let range = if big { 110.0 } else { match plan {
                    Mv::Ram => 95.0,
                    Mv::JumpKick => 70.0,
                    Mv::Slam => 80.0,
                    Mv::Swing => 30.0,
                    m => blow(m).reach - 5.0,
                } };
                go(hx + side * range, hy, 5.0);
                let gap = (hx - x).abs();
                let in_line = (hy - y).abs() < 6.0;
                let close = gap < range + 9.0;
                c.run = gap > 170.0;
                if in_line && close && (gap > range - 30.0 || !matches!(plan, Mv::Ram | Mv::JumpKick)) {
                    // a moment to see it coming
                    c.dx = 0.0;
                    self.actors[i].face = -side;
                    self.actors[i].ai.aim += 1;
                    let wait = if boss { 9 } else { 15 - self.stage as i32 };
                    if self.actors[i].ai.aim > wait && hz < 30.0 {
                        let r = self.rng.range(style.rest.0, style.rest.1);
                        done(&mut self.actors[i], r);
                        match plan {
                            _ if big => c.kick = true,
                            Mv::Ram => {
                                (c.dx, c.run, c.punch) = (-side, true, true);
                                self.actors[i].ai.more = 0;
                            }
                            Mv::JumpKick => (c.dx, c.jump) = (-side, true),
                            Mv::Slam => {
                                self.actors[i].ai.goal = (hx, hy);
                                self.actors[i].hits.clear();
                                self.actors[i].set(St::Act(Mv::Slam));
                                self.snd(S::Growl, x);
                                return Ctl::default();
                            }
                            Mv::Kick => c.kick = true,
                            _ => c.punch = true,
                        }
                    }
                }
            }
        }
        c
    }
}
