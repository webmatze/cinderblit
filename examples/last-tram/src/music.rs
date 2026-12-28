//! The soundtrack. `Hot` layers join when there is a fight, `Calm` layers when there is none.
use cinderblit::audio::{Layer::*, *};
use cinderblit::compose::*;
use cinderblit::synth::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum M {
    Title,
    Boogie,
    Funk,
    Steel,
    Boss,
    Shop,
    Win,
}
/// By stage.
pub const STREET: [M; 6] = [M::Boogie, M::Funk, M::Boogie, M::Steel, M::Funk, M::Steel];

const TWANG: Patch = Patch::new(Wave::Pluck).env(0.002, 0.4, 0.25, 0.12).filt(7000.0, 2500.0, 0.2).vib(10.0, 6.0).fx(0.3, 0.24);
const LEAD: Patch = Patch::new(Wave::Pulse(0.25)).env(0.005, 0.16, 0.55, 0.09).filt(5200.0, 2600.0, 0.15).vib(14.0, 5.6).fx(0.26, 0.16);
const HORN: Patch = Patch::new(Wave::Super(0.1)).env(0.02, 0.2, 0.65, 0.12).filt(1900.0, 2600.0, 0.2).vib(9.0, 5.2).fx(0.2, 0.26);
const GRIT: Patch = Patch::new(Wave::Super(0.16)).env(0.004, 0.18, 0.5, 0.06).filt(2600.0, 2400.0, 0.25).vib(10.0, 5.8).fx(0.2, 0.14);
const KEYS: Patch = Patch::new(Wave::Fm(1.0, 1.2)).env(0.003, 0.35, 0.2, 0.15).filt(4200.0, 1500.0, 0.1).fx(0.18, 0.22);
const VIBES: Patch = Patch::new(Wave::Fm(4.0, 0.8)).env(0.002, 0.5, 0.0, 0.25).filt(8000.0, 0.0, 0.1).vib(12.0, 5.0).fx(0.3, 0.32);
const PAD: Patch = Patch::new(Wave::Super(0.12)).env(0.2, 0.4, 0.8, 0.4).filt(1500.0, 500.0, 0.15).fx(0.1, 0.4);
const BASS: Patch = Patch::new(Wave::Saw).env(0.004, 0.16, 0.45, 0.05).filt(560.0, 1500.0, 0.3).fx(0.0, 0.03);
const SLAP: Patch = Patch::new(Wave::Pulse(0.4)).env(0.002, 0.12, 0.35, 0.04).filt(480.0, 2600.0, 0.4).fx(0.0, 0.03);

fn title() -> Song {
    let c = ["f2 a2 c3", "g2 b2 d3", "e2 g2 b2", "a2 c3 e3", "f2 a2 c3", "g2 b2 d3", "c3 e3 g3", "e2 g#2 b2"];
    let m = "
        c5 - - . a4 . c5 . f5 - - - e5 - d5 - | d5 - - . b4 . d5 . g5 - - - - - . . | e5 - - . b4 . e5 . g5 - - - f5 - e5 - | c5 - - - a4 - - - e4 - - - . . . . |
        c5 - - . a4 . c5 . a5 - - - g5 - f5 - | g5 - - . d5 . g5 . b5 - - - a5 - g5 - | g5 - - - e5 - - - c5 - d5 - e5 - g5 - | g#5 - - - e5 - - - b4 - - - . . . . |";
    song("Title", 96.0, 0.18, 8, 0.62, vec![
        chan(HORN, 0.24, -0.05, Always, m),
        chan(VIBES, 0.2, 0.25, Always, m),
        pads(KEYS, 0.16, -0.25, Always, &c, "x..x..x. ..x..x.."),
        bass(BASS, 0.44, Always, 0.0, &c, "r--.r.5. r--.o.5."),
        beat(0.3, Always, 8, &["k.....k. k.......", "....r... ....r..r", "a.aaa.aa a.aaa.aa"], &["........", "r.r.rrrr"]),
    ])
}

fn boogie() -> Song {
    let (a, d, e) = ("a2 c#3 e3", "d3 f#3 a3", "e2 g#2 b2");
    let c = [a, a, a, a, d, d, a, a, e, d, a, e];
    let m = "
        a4' . c5 . d5 . e5 - - . d5 . c5 . a4 . | g4 . a4 - - - . . . . e5 . g5 - e5 . | a5' - g5 . e5 . d5 . c5 - d5 . e5 - - - | . . . . g4 . a4 . c5 . a4 - - - . . |
        d5' . f5 . g5 . a5 - - . g5 . f5 . d5 . | c5 . d5 - - - . . . . a5 . c6 - a5 . | e5' - d5 . c5 . a4 . c5 - d5 . e5 - - - | . . . . g5 . e5 . d5 . c5 . a4 - - - |
        b4 . d5 . e5 . g#5 - - . b5 . g#5 . e5 . | a5 . f#5 . d5 . a4 - - . d5 . f#5 . a5 . | a5' - - - g5 . e5 . d5 . c5 . a4 - - - | e5 - - - d5 . b4 . g#4 . b4 . e4 - - - |";
    song("Boogie", 152.0, 0.1, 12, 0.62, vec![
        chan(TWANG, 0.46, -0.08, Always, m),
        chan(LEAD, 0.15, 0.16, Hot, m),
        bass(BASS, 0.5, Always, 0.0, &c, "r.r.5.5. 7.7.5.5."),
        pads(GRIT, 0.075, 0.3, Hot, &c, "..x...x. ..x...xx"),
        pads(KEYS, 0.13, -0.3, Calm, &c, "..x...x. ..x...x."),
        beat(0.34, Calm, 12, &["k...k... k...k...", "....r... ....r...", "h.h.h.h. h.h.h.h."], &[]),
        beat(0.52, Hot, 12, &["k...k.k. k...k...", "....s... ....s..s", "h.h.h.h. h.h.h.o."], &["s.s.1123", "k...k..."]),
    ])
}

fn funk() -> Song {
    let c = ["d2 f2 a2", "d2 f2 a2", "g2 b2 d3", "g2 b2 d3", "bb2 d3 f3", "c3 e3 g3", "d2 f2 a2", "a2 c#3 e3"];
    let m = "
        . . a4 . d5 - . f5 . e5 . d5 - - c5 . | d5 - - - . . a4 . c5 . d5 . . . . . | . . b4 . d5 - . g5 . f5 . d5 - - b4 . | d5 - - - . . g4 . b4 . d5 . . . . . |
        f5' - - d5 . . bb4 . d5 - f5 - . g5 - . | g5' - - e5 . . c5 . e5 - g5 - . bb5 - . | a5' - - - - - f5 . d5 - . e5 . f5 - . | e5 - - - c#5 - - - a4 - - - . . . . |";
    song("Funk", 110.0, 0.14, 8, 0.62, vec![
        chan(HORN, 0.26, 0.0, Always, m),
        chan(LEAD, 0.13, -0.2, Hot, m),
        bass(SLAP, 0.44, Always, -12.0, &c, "R..r..o. .r.7.o5. | R..r..o. r.7.5.47"),
        arp(TWANG, 0.13, 0.38, Always, 24.0, &c, "..2.1..2 .1..2.1."),
        pads(KEYS, 0.12, -0.32, Always, &c, "....x..x ....x..."),
        pads(PAD, 0.07, 0.0, Calm, &c, "x---------------"),
        beat(0.32, Calm, 8, &["k......k ..k.....", "....r... ....r...", "a.aaa.a. a.aaa.a."], &[]),
        beat(0.52, Hot, 8, &["k..k...k ..k..k..", "....s..s .s..s...", "hhhhhhoh hhhhhhoh"], &["s.ss.1.2", "k..k..k."]),
    ])
}

fn steel() -> Song {
    let c = ["c3 eb3 g3", "c3 eb3 g3", "ab2 c3 eb3", "bb2 d3 f3", "c3 eb3 g3", "f2 ab2 c3", "g2 b2 d3", "g2 b2 d3"];
    let m = "
        c5' . c5 eb5 . . g5 . f5 . eb5 . c5 - - . | bb4 . c5 - - - . . g4 . bb4 . c5 - - - | c5' . c5 eb5 . . ab5 . g5 . eb5 . c5 - - . | d5 . f5 - - - . . bb4 . d5 . f5 - - - |
        g5' . g5 f5 . . eb5 . f5 . g5 . c6 - - . | ab5 . g5 . f5 . eb5 . f5 - - - c5 - - - | b4 . d5 . g5 - - - f5 . d5 . b4 - - - | g4 - - - b4 - - - d5 - - - g5 - - - |";
    song("Steel", 136.0, 0.0, 8, 0.6, vec![
        chan(GRIT, 0.27, 0.0, Always, m),
        chan(LEAD, 0.13, 0.2, Hot, m),
        bass(BASS, 0.52, Always, 0.0, &c, "R.rr.r.o r.r.7.5."),
        pads(HORN, 0.085, -0.2, Hot, &c, "X..x..x. ....x.x."),
        pads(PAD, 0.08, 0.0, Calm, &c, "x---------------"),
        arp(VIBES, 0.1, 0.4, Always, 24.0, &c, "0..1..2. .1..2..."),
        beat(0.34, Calm, 8, &["k...k... k...k...", "....r... ....r...", "..a...a. ..a...a."], &[]),
        beat(0.54, Hot, 8, &["k..k..k. k..k..k.", "....s... ....s...", "h.h.h.h. h.h.h.o."], &["1.1.2.2s", "k...k..."]),
    ])
}

fn boss() -> Song {
    let c = ["e2 g2 b2", "e2 g2 b2", "c3 e3 g3", "d3 f#3 a3", "e2 g2 b2", "e2 g2 b2", "a2 c3 e3", "b2 d#3 f#3"];
    let m = "
        e5' . b4 . e5 . g5 . f#5 . e5 . d5 . b4 . | e5' - - . g5 - - . b5 - - - a5 . g5 . | c5' . g4 . c5 . e5 . g5 . e5 . c5 . g4 . | d5' - - . f#5 - - . a5 - - - g5 . f#5 . |
        b5' . a5 . g5 . f#5 . e5 . f#5 . g5 . a5 . | b5' - - - e6 - - - d6 . b5 . g5 . e5 . | a5' . e5 . c5 . e5 . a5 . c6 . b5 . a5 . | b5 - - - f#5 - - - d#5 - - - b4 - - - |";
    song("Boss", 162.0, 0.0, 8, 0.54, vec![
        chan(GRIT, 0.27, 0.05, Always, m),
        chan(LEAD, 0.14, -0.15, Always, m),
        bass(BASS, 0.54, Always, 0.0, &c, "R.r.o.r. r.r.o.7. | R.r.o.r. 5.5.7.o."),
        pads(HORN, 0.095, 0.2, Always, &c, "X--.x-.x --.x..X."),
        beat(0.54, Always, 8, &["k..k..k. k..k..k.", "....s... ....s..s", "h.hhh.hh h.hhh.ho"], &["ssss1122", "k.k.k.k."]),
    ])
}

fn shop() -> Song {
    let c = ["f2 a2 c3", "g2 bb2 d3", "c3 e3 g3", "f2 a2 c3", "bb2 d3 f3", "f2 a2 c3", "g2 b2 d3", "c3 e3 g3"];
    let m = "
        a4 . c5 . f5 - - . e5 . f5 . c5 - - . | bb4 . d5 . g5 - - . f5 . d5 . bb4 - - . | g4 . bb4 . e5 - - . d5 . c5 . bb4 - - . | a4 . c5 . a4 - - - . . . . . . . . |
        d5 . f5 . bb5 - - . a5 . g5 . f5 - - . | c5 . f5 . a5 - - . g5 . f5 . c5 - - . | b4 . d5 . g5 - - . f5 . d5 . b4 - - . | c5 - - - e5 - - - g5 - - - . . . . |";
    song("Shop", 104.0, 0.2, 8, 0.72, vec![
        chan(VIBES, 0.42, 0.0, Always, m),
        bass(BASS, 0.4, Always, 0.0, &c, "r..5..o. r..5..o."),
        pads(KEYS, 0.14, -0.3, Always, &c, "..x..x.. ..x..x.."),
        beat(0.28, Always, 8, &["k.....k. k.....k.", "...r..r. ...r....", "a.aaa.aa a.aaa.aa"], &[]),
    ])
}

fn win() -> Song {
    let c = ["c3 e3 g3", "f2 a2 c3", "g2 b2 d3", "c3 e3 g3", "a2 c3 e3", "f2 a2 c3", "g2 b2 d3", "c3 e3 g3"];
    let m = "
        g4 . c5 . e5 - - . g5 - - - e5 - c5 - | a4 . c5 . f5 - - . a5 - - - f5 - c5 - | b4 . d5 . g5 - - . b5 - - - a5 - g5 - | e5 - - - g5 - - - c6 - - - . . . . |
        a5' - g5 . e5 . c5 . a4 - c5 . e5 . a5 . | a5' - f5 . c5 . a4 . c5 - f5 . a5 . c6 . | b5' - a5 . g5 . d5 . g5 - a5 . b5 . d6 . | c6 - - - g5 - - - c5 - - - . . . . |";
    song("Win", 126.0, 0.1, 8, 0.62, vec![
        chan(HORN, 0.25, 0.0, Always, m),
        chan(TWANG, 0.3, -0.15, Always, m),
        arp(VIBES, 0.14, 0.35, Always, 24.0, &c, "0.1.2.3. 2.3.4.3."),
        bass(BASS, 0.46, Always, 0.0, &c, "r.r.5.5. o.o.5.5."),
        beat(0.44, Always, 8, &["k...k... k...k.k.", "....s... ....s...", "h.h.h.h. h.h.h.o."], &["s.s.1.2.", "k......."]),
    ])
}

/// Same order as `M`.
pub fn songs() -> Vec<Song> {
    vec![title(), boogie(), funk(), steel(), boss(), shop(), win()]
}
