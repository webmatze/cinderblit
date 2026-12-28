//! What has to stay true, whatever is changed in the tables.
use crate::content::*;
use crate::sim::*;
use crate::{art, bot, music, sfx};

const NONE: [Ctl; 2] = [Ctl { dx: 0.0, dy: 0.0, run: false, punch: false, kick: false, jump: false, enter: false }; 2];

/// Mika and one foe, 18 apart, nobody else.
fn ring(k: Kind) -> World {
    let mut w = World::new(5, false);
    w.skip_groups();
    w.things.clear();
    let x = w.actors[0].x;
    w.spawn(k, false, x + 18.0);
    let y = w.actors[0].y;
    w.actors[1].y = y;
    w.actors[1].face = -1.0;
    w
}

#[test]
fn pictures_match_the_tables() {
    let a = art::build();
    for h in STAGES.iter().flat_map(|s| s.houses) {
        if *h != "gap" {
            let c = a.get(h).unwrap_or_else(|| panic!("no picture for {h}"));
            assert_eq!(c.w as f32, house_w(h), "{h}");
        }
    }
    for l in LOOKS {
        assert!(a.get(&format!("{}_face", l.name)).is_some());
        for p in ["idle0", "idle1", "walk0", "walk1", "walk2", "walk3", "run0", "run1", "run2", "run3", "jab0", "jab1", "jab2", "up0", "up1", "kick0", "kick1", "kick2", "ram", "jump0", "jump1", "jkick", "hurt0", "hurt1", "dizzy0", "dizzy1", "fly", "down", "rise", "lift0", "carry0", "carry1", "toss0", "toss1", "sw0", "sw1", "sw2", "cheer0", "cheer1"] {
            assert!(a.get(&format!("{}_{p}", l.name)).is_some(), "{} cannot {p}", l.name);
        }
    }
    for g in SHOPS.iter().flat_map(|s| s.goods) {
        assert!(a.get(g.icon).is_some(), "no picture for {}", g.name);
    }
    for t in [Thing::Pipe, Thing::Bat, Thing::Bottle, Thing::Crate, Thing::Bin, Thing::Tire] {
        assert!(a.get(t.sprite()).is_some(), "no picture for {t:?}");
    }
}

#[test]
fn every_street_has_a_shop_and_every_shop_a_street() {
    let mut seen = [false; 4];
    for s in STAGES {
        let d = s.doors();
        assert!(!d.is_empty(), "{} has no shop", s.name);
        d.iter().for_each(|d| seen[d.1] = true);
        assert!(s.groups.windows(2).all(|g| g[0].0 < g[1].0), "{}: groups out of order", s.name);
    }
    assert_eq!(seen, [true; 4]);
}

#[test]
fn songs_and_sounds() {
    assert_eq!(sfx::bank().len(), sfx::ALL.len());
    let s = music::songs();
    assert_eq!(s.len(), 7);
    assert_eq!(music::STREET.len(), STAGES.len());
    for (i, b) in sfx::bank().iter().enumerate() {
        assert!(b.iter().flatten().all(|v| v.is_finite() && v.abs() <= 1.0), "{:?} clips", sfx::ALL[i]);
    }
}

#[test]
fn a_punch_lands_and_costs_health() {
    let mut w = ring(Kind::Rust);
    let hp = w.actors[1].hp;
    let mut c = NONE;
    c[0].punch = true;
    w.tick(c);
    for _ in 0..20 {
        w.tick(NONE);
    }
    assert!(w.actors[1].hp < hp);
}

#[test]
fn nobody_hits_across_the_street() {
    let mut w = ring(Kind::Rust);
    w.actors[1].y = WALK.1;
    w.actors[0].y = WALK.0;
    let hp = w.actors[1].hp;
    let mut c = NONE;
    c[0].punch = true;
    w.tick(c);
    for _ in 0..12 {
        w.tick(NONE);
    }
    assert_eq!(w.actors[1].hp, hp);
}

#[test]
fn beaten_foes_leave_money() {
    let mut w = ring(Kind::Rust);
    w.actors[1].hp = 1;
    let mut c = NONE;
    c[0].punch = true;
    w.tick(c);
    for _ in 0..90 {
        w.tick(NONE);
    }
    assert_eq!(w.kos, 1);
    assert!(w.cash > 200 || w.drops.iter().any(|d| d.val > 0));
}

#[test]
fn shopping() {
    let mut w = World::new(1, false);
    let (shop, sel) = SHOPS.iter().enumerate().find_map(|(i, s)| s.goods.iter().position(|g| !g.gains.is_empty() && g.tech.is_none()).map(|j| (i, j))).unwrap();
    let g = &SHOPS[shop].goods[sel];
    let (stat, n) = g.gains[0];
    let before = w.actors[0].stats.get(stat);
    w.visit = Some(Visit { shop, who: 0, sel, t: 99, say: "" });
    w.cash = g.price - 1;
    assert!(!w.buy());
    assert_eq!((w.cash, w.actors[0].stats.get(stat)), (g.price - 1, before));
    w.cash = g.price;
    assert!(w.buy());
    assert_eq!((w.cash, w.actors[0].stats.get(stat)), (0, before + n));
}

#[test]
fn a_book_is_only_sold_once() {
    let mut w = World::new(1, false);
    let (shop, sel) = SHOPS.iter().enumerate().find_map(|(i, s)| s.goods.iter().position(|g| g.tech.is_some()).map(|j| (i, j))).unwrap();
    w.cash = 100_000;
    w.visit = Some(Visit { shop, who: 0, sel, t: 99, say: "" });
    assert!(w.buy());
    let left = w.cash;
    assert!(w.knows(SHOPS[shop].goods[sel].tech.unwrap()));
    assert!(!w.buy());
    assert_eq!(w.cash, left);
}

#[test]
fn saves_come_back_as_they_were() {
    let mut w = World::new(3, true);
    w.enter(4, true);
    (w.cash, w.techs, w.beaten, w.kos, w.time) = (1234, 5, 2, 77, 99_999);
    w.actors[0].stats.add(Stat::Kick, 7);
    w.actors[1].hp = 41;
    let s = w.save();
    let q = World::load(&s, 9).expect("a save must load");
    assert_eq!(s, q.save());
    assert_eq!((q.stage, q.two, q.cash, q.players().count()), (4, true, 1234, 2));
    // health and strength reach the people, not only the file
    assert_eq!(q.actors[0].stats.get(Stat::Kick), w.actors[0].stats.get(Stat::Kick));
}

#[test]
fn broken_saves_are_refused() {
    let s = World::new(3, false).save();
    let long = format!("{s} 1");
    let far = s.replacen("1 0 ", "1 6 ", 1);
    for b in ["", "hello", "1 2 3", &long, &far, &s.replacen("1 ", "2 ", 1)] {
        assert!(World::load(b, 1).is_none(), "{b}");
    }
}

#[test]
fn losing_costs_money_but_not_the_game() {
    let mut w = ring(Kind::Rust);
    w.cash = 1000;
    w.actors[0].hp = 0;
    w.actors[0].set(St::Out);
    for _ in 0..1200 {
        w.tick(NONE);
        if w.lost.is_none() && w.cash < 1000 {
            break;
        }
    }
    assert!(w.cash < 1000 && w.cash > 0, "{}", w.cash);
    assert!(w.actors[0].hp > 0);
}

#[test]
fn bots_get_home() {
    std::thread::scope(|s| {
        for i in 0..4 {
            s.spawn(move || {
                let r = bot::game(100 + i, i % 2 == 1);
                assert!(r.won, "{r:?}");
            });
        }
    });
}

#[test]
fn bosses_stay_on_this_side_of_the_barrier() {
    let mut w = World::new(2, false);
    w.enter(3, true);
    w.skip_groups();
    w.actors[0].x = w.end();
    for _ in 0..1500 {
        w.tick(NONE);
        let end = w.end();
        assert!(w.foes().all(|f| f.x <= end + 0.01), "somebody is out of reach");
    }
    assert!(w.boss_out);
}
