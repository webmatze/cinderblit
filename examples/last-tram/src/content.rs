//! Tables: who is out tonight, what the shops sell, which stops the line has.
use crate::art::people::{Hair::*, Look, Top::*};

macro_rules! look {
    ($n:literal, $skin:literal, $hair:expr, $hc:literal, $top:expr, $tc:literal, $u:literal, $l:literal, $s:literal, $sl:literal, $b:literal, $t:literal, $beard:literal) => {
        Look { name: $n, skin: $skin, hair: $hair, hair_c: $hc, top: $top, top_c: $tc, under: $u, legs: $l, shoes: $s, sleeves: $sl, bulk: $b, tall: $t, beard: $beard }
    };
}
pub const LOOKS: &[Look] = &[
    look!("mika", 0, Quiff, 0x8a4a2a, Jacket, 0xd8343c, 0xf0ece0, 0x33508c, 0xf0e8dc, true, 1.0, 1.0, false),
    look!("juno", 1, Bun, 0x2c2440, Jacket, 0x1fae9c, 0xf6d860, 0x4a4060, 0xf08030, true, 0.96, 1.0, false),
    look!("rust", 0, Beanie, 0x3c78a8, Overall, 0x6a7c90, 0xc87848, 0x4c6484, 0x5a3a2c, false, 1.0, 0.97, false),
    look!("rust2", 2, Beanie, 0xc84848, Overall, 0x8a6a50, 0xd8c8a0, 0x7a5a48, 0x40302c, false, 1.04, 0.98, false),
    look!("rat", 3, Cap, 0x9048c8, Stripes, 0xe048a0, 0xf8d0e8, 0x38305c, 0xf0f0f0, true, 0.9, 0.96, false),
    look!("rat2", 1, Cap, 0x30b8d8, Stripes, 0x3058c0, 0xc8e8f8, 0x28243c, 0xf0f0f0, true, 0.92, 0.97, false),
    look!("hop", 0, Bald, 0xb06030, Plain, 0x6c8c3c, 0xf0f0f0, 0x6a4c38, 0x3a2820, false, 1.24, 1.03, true),
    look!("hop2", 2, Bald, 0x28201c, Plain, 0xb88830, 0xf0f0f0, 0x44403c, 0x2c2420, false, 1.28, 1.05, true),
    look!("choir", 3, Hood, 0x5a5c74, Plain, 0x5a5c74, 0xf0f0f0, 0x30303e, 0xb8e038, true, 0.96, 0.98, false),
    look!("choir2", 1, Hood, 0x7c3040, Plain, 0x7c3040, 0xf0f0f0, 0x302430, 0xf0b830, true, 0.98, 0.99, false),
    look!("switch", 1, Helmet, 0xf0c030, Vest, 0xf07818, 0x3c4868, 0x3c4868, 0x40302c, true, 1.04, 1.0, false),
    look!("switch2", 0, Helmet, 0xe8e8f0, Vest, 0xb8d828, 0x54405c, 0x443a50, 0x302428, true, 1.08, 1.02, true),
    look!("olga", 3, Curls, 0xe85838, Overall, 0xc83868, 0xf8e8d0, 0xa82858, 0xf0d040, false, 1.38, 1.14, false),
    look!("bolt", 0, Mohawk, 0x58d048, Plain, 0x343048, 0xf0f0f0, 0x5c4030, 0x201820, false, 1.42, 1.18, true),
    look!("boss", 3, Peak, 0x283860, Coat, 0x283860, 0xf0f0f0, 0x20283c, 0x181420, true, 1.2, 1.2, false),
];

// ---------------------------------------------------------------- people

/// What a person is good at. Food and training raise these.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stat {
    Punch,
    Kick,
    Arms,
    Throw,
    Speed,
    Guard,
    Max,
}
pub const STATS: [(Stat, &str); 7] = [
    (Stat::Punch, "Punch"), (Stat::Kick, "Kick"), (Stat::Arms, "Arms"), (Stat::Throw, "Throw"), (Stat::Speed, "Speed"), (Stat::Guard, "Guard"), (Stat::Max, "Stamina"),
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stats(pub [i32; 7]);
impl Stats {
    pub const START: Stats = Stats([10, 10, 10, 10, 10, 10, 80]);
    pub fn get(&self, s: Stat) -> i32 {
        self.0[s as usize]
    }
    pub fn add(&mut self, s: Stat, n: i32) {
        let cap = if s == Stat::Max { 160 } else { 60 };
        self.0[s as usize] = (self.0[s as usize] + n).min(cap);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Rust,
    Rat,
    Hop,
    Choir,
    Switch,
    Olga,
    Bolt,
    Boss,
}
/// How somebody likes to fight. Shares of 100, the rest is plain punching.
#[derive(Clone, Copy)]
pub struct Style {
    pub kick: i32,
    pub ram: i32,
    pub jump: i32,
    /// goes for things lying around
    pub fetch: i32,
    /// jumps and shakes the ground on landing
    pub slam: i32,
    /// steps between two attacks: least, most
    pub rest: (i32, i32),
}
pub struct FoeDef {
    pub looks: [usize; 2],
    pub names: &'static [&'static str],
    pub stats: Stats,
    /// in cents
    pub cash: i32,
    pub boss: bool,
    pub style: Style,
}
pub fn foe(k: Kind) -> &'static FoeDef {
    const fn st(kick: i32, ram: i32, jump: i32, fetch: i32, slam: i32, rest: (i32, i32)) -> Style {
        Style { kick, ram, jump, fetch, slam, rest }
    }
    static T: [FoeDef; 8] = [
        FoeDef { looks: [2, 3], names: &["Fiete", "Hein", "Piet", "Jonte", "Knut", "Okke"], stats: Stats([5, 5, 6, 6, 4, 4, 26]), cash: 90, boss: false, style: st(25, 5, 0, 30, 0, (70, 150)) },
        FoeDef { looks: [4, 5], names: &["Vicky", "Jazz", "Nino", "Lola", "Dex", "Pim"], stats: Stats([6, 9, 7, 9, 22, 4, 28]), cash: 140, boss: false, style: st(60, 25, 10, 15, 0, (50, 110)) },
        FoeDef { looks: [6, 7], names: &["Bruno", "Gerd", "Malte", "Uwe", "Horst"], stats: Stats([16, 10, 12, 18, 0, 14, 52]), cash: 210, boss: false, style: st(15, 15, 0, 45, 0, (70, 140)) },
        FoeDef { looks: [8, 9], names: &["Alto", "Basso", "Tenor", "Viola", "Echo"], stats: Stats([12, 16, 12, 12, 16, 10, 44]), cash: 250, boss: false, style: st(35, 5, 45, 5, 0, (45, 100)) },
        FoeDef { looks: [10, 11], names: &["Kurbel", "Weiche", "Signal", "Puffer", "Gleis"], stats: Stats([18, 16, 20, 16, 12, 16, 58]), cash: 320, boss: false, style: st(30, 15, 10, 50, 0, (45, 95)) },
        FoeDef { looks: [12, 12], names: &["Big Olga"], stats: Stats([15, 12, 12, 16, 8, 12, 130]), cash: 1500, boss: true, style: st(15, 45, 0, 20, 0, (40, 90)) },
        FoeDef { looks: [13, 13], names: &["Bolt"], stats: Stats([16, 14, 14, 16, 6, 14, 150]), cash: 2500, boss: true, style: st(20, 15, 0, 10, 32, (50, 100)) },
        FoeDef { looks: [14, 14], names: &["The Dispatcher"], stats: Stats([20, 20, 22, 20, 18, 18, 220]), cash: 5000, boss: true, style: st(35, 20, 20, 10, 20, (30, 70)) },
    ];
    &T[k as usize]
}

/// Said on the way down.
pub const LAST_WORDS: &[&str] = &[
    "Not the nose!", "I had a ticket!", "Ow. Fair.", "Tell mum...", "My good shirt!", "Is it over?", "I'll walk.", "Wrong stop!", "Need a nap.", "Mind the gap!", "Oof!", "Refund!",
];
pub const TAUNTS: &[&str] = &["Line's closed!", "Lost, are we?", "Tickets, please!", "Our street!", "Going far?", "Night's young!"];

// ---------------------------------------------------------------- things

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thing {
    Pipe,
    Bat,
    Bottle,
    Crate,
    Bin,
    Tire,
}
impl Thing {
    pub fn sprite(self) -> &'static str {
        ["w_pipe", "w_bat", "w_bottle", "w_crate", "w_bin", "w_tire"][self as usize]
    }
    /// Carried overhead with both hands.
    pub fn big(self) -> bool {
        matches!(self, Thing::Crate | Thing::Bin | Thing::Tire)
    }
    /// Damage when used, and how many blows it lasts.
    pub fn power(self) -> (f32, i32) {
        [(9.0, 14), (11.0, 10), (13.0, 1), (15.0, 1), (13.0, 4), (9.0, 8)][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tech {
    Rapid,
    Double,
    Circle,
    Express,
}
pub const TECHS: [Tech; 4] = [Tech::Rapid, Tech::Double, Tech::Circle, Tech::Express];

pub struct Good {
    pub name: &'static str,
    pub icon: &'static str,
    /// in cents
    pub price: i32,
    pub heal: i32,
    pub gains: &'static [(Stat, i32)],
    pub tech: Option<Tech>,
    pub note: &'static str,
}
const fn food(name: &'static str, icon: &'static str, price: i32, heal: i32, gains: &'static [(Stat, i32)], note: &'static str) -> Good {
    Good { name, icon, price, heal, gains, tech: None, note }
}
const fn tome(name: &'static str, price: i32, tech: Tech, note: &'static str) -> Good {
    Good { name, icon: "i_book", price, heal: 0, gains: &[], tech: Some(tech), note }
}
use Stat::*;
pub struct Shop {
    pub house: &'static str,
    pub name: &'static str,
    pub hello: &'static str,
    pub goods: &'static [Good],
}
pub const SHOPS: &[Shop] = &[
    Shop {
        house: "kiosk", name: "Kiosk 24", hello: "You look like you missed your tram.", goods: &[
            food("Pretzel", "i_pretzel", 120, 18, &[(Max, 1)], "Fresh. This morning."),
            food("Lemonade", "i_lemonade", 160, 14, &[(Speed, 1)], "Fizzy legs."),
            food("Coffee", "i_coffee", 240, 10, &[(Speed, 2), (Punch, 1)], "Black as the tunnel."),
            food("Cake", "i_cake", 380, 40, &[(Max, 3)], "Somebody's birthday."),
        ],
    },
    Shop {
        house: "grill", name: "Omas Grill", hello: "Sit down, child. You are too thin.", goods: &[
            food("Fries", "i_fries", 200, 24, &[(Kick, 1), (Throw, 1)], "With everything."),
            food("Currywurst", "i_sausage", 320, 34, &[(Punch, 2), (Max, 1)], "The house secret."),
            food("Kebab", "i_kebab", 450, 45, &[(Kick, 2), (Arms, 1)], "Extra garlic."),
            food("Pea soup", "i_soup", 520, 50, &[(Guard, 2), (Max, 2)], "The spoon stands up."),
            food("Sunday roast", "i_dinner", 1200, 160, &[(Punch, 2), (Kick, 2), (Guard, 2), (Max, 5)], "Even on a Tuesday."),
        ],
    },
    Shop {
        house: "books", name: "Old Books", hello: "Shh. Read, then hit.", goods: &[
            tome("Rapid Fare", 900, Tech::Rapid, "Punches come twice as fast."),
            tome("Double Decker", 1100, Tech::Double, "A second kick follows the first."),
            tome("Circle Line", 1400, Tech::Circle, "Weapons hit all around you."),
            tome("Express", 1700, Tech::Express, "Run and punch: nothing stops you."),
        ],
    },
    Shop {
        house: "sport", name: "Sport-Eck", hello: "All sizes. No returns.", goods: &[
            food("Boxing gloves", "i_gloves", 800, 0, &[(Punch, 5)], "Punch +5"),
            food("Runners", "i_shoes", 850, 0, &[(Speed, 5), (Kick, 2)], "Speed +5, Kick +2"),
            food("Padded jacket", "i_jacket", 950, 0, &[(Guard, 6)], "Guard +6"),
            food("Medicine ball", "w_tire", 700, 0, &[(Throw, 5), (Arms, 4)], "Throw +5, Arms +4"),
        ],
    },
];

// ---------------------------------------------------------------- the line

/// Foot of the houses.
pub const WALL: f32 = 150.0;
/// Where people can walk: y from, to.
pub const WALK: (f32, f32) = (159.0, 240.0);

/// Width of a house picture. `gap` lets the sky through.
pub fn house_w(n: &str) -> f32 {
    match n {
        "flat0" | "flat1" | "flat2" | "flat3" => 112.0,
        "kiosk" | "grill" | "books" | "sport" | "club" => 120.0,
        "ware" => 168.0,
        "boxes" => 128.0,
        "garage" => 104.0,
        "wall" | "fence" => 96.0,
        "brew" => 160.0,
        "under" => 144.0,
        "depot" => 208.0,
        "gap" => 40.0,
        _ => panic!("no house {n}"),
    }
}

pub struct Stage {
    pub name: &'static str,
    pub gang: &'static str,
    pub houses: &'static [&'static str],
    pub cobble: bool,
    pub port: bool,
    pub ambient: [f32; 3],
    pub rain: bool,
    /// comes out when somebody gets this far: share of the street, who
    pub groups: &'static [(f32, &'static [Kind])],
    pub boss: Option<Kind>,
    pub things: &'static [(Thing, f32)],
}
use Kind::*;
use Thing::*;
pub const STAGES: &[Stage] = &[
    Stage {
        name: "Mole 9", gang: "Rustlings", cobble: true, port: true, ambient: [0.50, 0.50, 0.72], rain: false,
        houses: &["fence", "ware", "boxes", "gap", "garage", "fence", "ware", "kiosk", "boxes", "fence", "ware", "wall"],
        groups: &[(0.22, &[Rust, Rust]), (0.45, &[Rust, Rust, Rust]), (0.8, &[Rust, Rust, Rat])],
        boss: None, things: &[(Crate, 0.16), (Pipe, 0.32), (Crate, 0.5), (Bin, 0.72), (Bottle, 0.62)],
    },
    Stage {
        name: "Canal Street", gang: "Neon Rats", cobble: true, port: true, ambient: [0.50, 0.46, 0.70], rain: true,
        houses: &["wall", "flat1", "grill", "flat0", "gap", "club", "flat2", "wall", "books", "flat3", "garage", "gap", "club", "fence"],
        groups: &[(0.14, &[Rat, Rust]), (0.35, &[Rat, Rat, Rust]), (0.58, &[Rat, Rat, Rat])],
        boss: Some(Olga), things: &[(Bin, 0.12), (Bat, 0.3), (Crate, 0.46), (Bottle, 0.55), (Tire, 0.7), (Bin, 0.86), (Crate, 0.92)],
    },
    Stage {
        name: "Market Hall", gang: "Hop Heads", cobble: false, port: false, ambient: [0.54, 0.46, 0.64], rain: false,
        houses: &["flat3", "kiosk", "flat1", "wall", "sport", "flat0", "gap", "grill", "garage", "flat2", "wall", "brew", "fence"],
        groups: &[(0.12, &[Hop, Rat]), (0.36, &[Hop, Rat, Rat]), (0.6, &[Hop, Hop, Rust]), (0.82, &[Hop, Hop, Rat])],
        boss: None, things: &[(Crate, 0.1), (Bat, 0.26), (Tire, 0.42), (Bin, 0.55), (Crate, 0.68), (Bottle, 0.76)],
    },
    Stage {
        name: "Old Brewery", gang: "Hop Heads", cobble: true, port: false, ambient: [0.56, 0.44, 0.58], rain: false,
        houses: &["wall", "brew", "gap", "books", "brew", "garage", "grill", "brew", "gap", "flat0", "brew", "wall"],
        groups: &[(0.14, &[Hop, Hop, Choir]), (0.34, &[Hop, Choir, Choir]), (0.58, &[Hop, Hop, Choir, Rat])],
        boss: Some(Bolt), things: &[(Crate, 0.12), (Crate, 0.18), (Pipe, 0.38), (Bin, 0.5), (Bottle, 0.6), (Crate, 0.75), (Bin, 0.9)],
    },
    Stage {
        name: "Ring Underpass", gang: "Underpass Choir", cobble: false, port: false, ambient: [0.40, 0.44, 0.62], rain: true,
        houses: &["wall", "under", "under", "sport", "under", "garage", "under", "kiosk", "under", "under", "fence"],
        groups: &[(0.12, &[Choir, Choir]), (0.34, &[Choir, Choir, Hop]), (0.58, &[Choir, Choir, Choir]), (0.82, &[Switch, Choir, Switch])],
        boss: None, things: &[(Tire, 0.14), (Bat, 0.3), (Bin, 0.46), (Pipe, 0.62), (Crate, 0.74)],
    },
    Stage {
        name: "Depot", gang: "Switchmen", cobble: true, port: false, ambient: [0.46, 0.46, 0.68], rain: false,
        houses: &["fence", "garage", "ware", "grill", "wall", "books", "ware", "fence", "garage", "ware", "depot", "wall"],
        groups: &[(0.1, &[Switch, Switch]), (0.3, &[Switch, Switch, Choir]), (0.52, &[Switch, Switch, Hop, Rat])],
        boss: Some(Boss), things: &[(Pipe, 0.08), (Crate, 0.22), (Bin, 0.4), (Pipe, 0.5), (Crate, 0.66), (Tire, 0.78), (Crate, 0.9)],
    },
];
impl Stage {
    pub fn len(&self) -> f32 {
        self.houses.iter().map(|h| house_w(h)).sum()
    }
    /// (x of the door, index in `SHOPS`)
    pub fn doors(&self) -> Vec<(f32, usize)> {
        let mut x = 0.0;
        let mut v = vec![];
        for h in self.houses {
            if let Some(i) = SHOPS.iter().position(|s| s.house == *h) {
                v.push((x + house_w(h) / 2.0, i));
            }
            x += house_w(h);
        }
        v
    }
}
