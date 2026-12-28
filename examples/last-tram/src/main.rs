//! Last Tram Home: a street brawler with shops. Example game for the Cinderblit engine.
mod art;
mod bot;
mod content;
mod game;
mod hud;
mod music;
mod sfx;
mod sim;
#[cfg(test)]
mod tests;
mod view;

use cinderblit::app::Cfg;
use cinderblit::input::Bindings;
use cinderblit::sdl3::gamepad::Button as B;
use cinderblit::sdl3::keyboard::Scancode as K;
use cinderblit::start::{help, Parts, Tool};
use game::key::*;

const HELP: &str = "Last Tram Home, a street brawler

  last-tram                  play
  last-tram --fullscreen     start in fullscreen

Tools:
  last-tram prove <from> <n> [two]  let bots finish n games
  last-tram duel <stage> <seed>     print a boss fight, blow by blow
";

fn bindings() -> Bindings {
    let two = |v: Vec<(B, u32)>| v.into_iter().map(|(b, a)| (b, if a < 256 { a << P2 } else { a })).collect();
    let pads = vec![
        (B::DPadLeft, L), (B::DPadRight, R), (B::DPadUp, U), (B::DPadDown, D), (B::West, PUNCH), (B::North, KICK), (B::South, JUMP), (B::East, KICK),
        (B::RightShoulder, RUN), (B::LeftShoulder, RUN), (B::Start, PAUSE),
    ];
    Bindings {
        keys: vec![
            (K::A, L), (K::D, R), (K::W, U), (K::S, D), (K::J, PUNCH), (K::K, KICK), (K::F, PUNCH), (K::G, KICK), (K::X, PUNCH), (K::C, KICK), (K::Space, JUMP), (K::L, JUMP), (K::LShift, RUN),
            // these belong to the second player, or to the first one if alone
            (K::Left, L << P2), (K::Right, R << P2), (K::Up, U << P2), (K::Down, D << P2), (K::Period, PUNCH << P2), (K::Slash, KICK << P2), (K::RShift, JUMP << P2), (K::RCtrl, RUN << P2),
            (K::Return, OK), (K::KpEnter, OK), (K::Escape, PAUSE | BACK), (K::P, PAUSE), (K::Backspace, BACK), (K::F11, FULL),
        ],
        pads2: two(pads.clone()),
        pads,
        stick: [L, R, U, D],
        stick2: [L, R, U, D].map(|a| a << P2),
    }
}

const PARTS: Parts = Parts {
    art: art::build,
    sounds: sfx::bank,
    names: || sfx::ALL.iter().map(|s| format!("{s:?}")).collect(),
    songs: music::songs,
    keys: &[("left", L), ("right", R), ("up", U), ("down", D), ("punch", PUNCH), ("kick", KICK), ("jump", JUMP), ("run", RUN), ("ok", OK), ("back", BACK), ("pause", PAUSE)],
    paper: cinderblit::canvas::rgb(0x56667a),
};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let mut full = false;
    let mut script = None;
    let mut win = (1280, 800);
    match PARTS.tool(&a) {
        Ok(Tool::Done) => return,
        Ok(Tool::Shots(size, s)) => (win, script) = (size, Some(s)),
        Ok(Tool::No) => match a.first().map(|s| s.as_str()) {
            None => {}
            Some("--fullscreen") => full = true,
            Some("prove") => std::process::exit(!bot::prove(num(1, 1), num(2, 8), a.len() > 3) as i32),
            Some("duel") => return bot::duel(num(1, 1).min(content::STAGES.len() as u64 - 1) as usize, num(2, 1)),
            Some("-h" | "--help") => return println!("{HELP}{}", help("last-tram")),
            Some(o) => {
                eprintln!("cannot do {o}\n\n{HELP}{}", help("last-tram"));
                std::process::exit(2);
            }
        },
        Err(e) => {
            eprintln!("last-tram: {e}");
            std::process::exit(2);
        }
    }
    let headless = script.is_some();
    let cfg = Cfg { title: "Last Tram Home".into(), app_id: "last-tram".into(), win, min_view: (384, 216), bindings: bindings(), fullscreen: full, script };
    if let Err(e) = PARTS.run(cfg, |_| game::App::new(full, headless)) {
        eprintln!("last-tram: {e}");
        std::process::exit(1);
    }
}

#[test]
fn no_key_does_two_things() {
    let b = bindings();
    for (i, k) in b.keys.iter().enumerate() {
        assert!(b.keys[..i].iter().all(|q| q.0 != k.0), "{:?} is bound twice", k.0);
    }
    // all a player can do is on the keyboard and on both pads
    for a in [L, R, U, D, PUNCH, KICK, JUMP, RUN] {
        for a in [a, a << P2] {
            assert!(b.keys.iter().any(|k| k.1 == a), "no key for {a}");
        }
        assert!(b.pads.iter().any(|k| k.1 == a) && b.pads2.iter().any(|k| k.1 == a << P2), "no button for {a}");
    }
}
