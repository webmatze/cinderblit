//! From the command line to a running game, and the tools every game needs on the way: contact
//! sheets of the art, sounds as files, screenshots by script.
use crate::app::{self, Cfg, Game, Step};
use crate::audio::{render_song, save_wav, Audio, Song};
use crate::canvas::Rgb;
use crate::synth::SR;
use crate::{AtlasBuilder, Renderer};

/// What a game is made of.
pub struct Parts {
    pub art: fn() -> AtlasBuilder,
    pub sounds: fn() -> Vec<Vec<[f32; 2]>>,
    /// one for each sound, for file names
    pub names: fn() -> Vec<String>,
    pub songs: fn() -> Vec<Song>,
    /// names of the actions, for scripts
    pub keys: &'static [(&'static str, u32)],
    /// behind the contact sheet
    pub paper: Rgb,
}

/// Lines about these tools for the help text of a game.
pub fn help(app: &str) -> String {
    let pad = |s: &str| format!("  {:<w$}", format!("{app} {s}"), w = app.len() + 25);
    format!(
        "{}write music and sounds as .wav, with levels\n{}\n{}headless: \"wait 60; hold right+up 20; shot a.png\"",
        pad("wav <dir>"), pad("sheet <out.png> <scale> <width> <prefix>..."), pad("shots <WxH> <script>")
    )
}

pub enum Tool {
    /// not one of ours: up to the game
    No,
    /// did its work, leave
    Done,
    /// window size and script for `Cfg`
    Shots((u32, u32), Vec<Step>),
}

impl Parts {
    /// Handle `wav`, `sheet` and `shots`. `a` are the arguments without the program.
    pub fn tool(&self, a: &[String]) -> Result<Tool, String> {
        let a: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
        Ok(match a[..] {
            ["wav"] => self.wav("wav").map(|_| Tool::Done)?,
            ["wav", dir] => self.wav(dir).map(|_| Tool::Done)?,
            ["sheet", out, k, w, ref pre @ ..] if !pre.is_empty() => {
                (self.art)().sheet(out, pre, number(k)?, number(w)?, self.paper);
                Tool::Done
            }
            ["shots", size, s] => {
                let (w, h) = size.split_once('x').ok_or("size as WxH, please")?;
                Tool::Shots((number(w)?, number(h)?), script(s, self.keys)?)
            }
            ["sheet" | "shots" | "wav", ..] => return Err(format!("{} needs other arguments", a[0])),
            _ => Tool::No,
        })
    }

    /// Paint and synthesize side by side, open the window, play until the player leaves.
    pub fn run<G: Game>(&self, cfg: Cfg, make: impl FnOnce(&Renderer) -> G) -> Result<(), String> {
        let (sounds, songs) = (self.sounds, self.songs);
        let snd = std::thread::spawn(move || Audio::new(sounds(), songs()));
        let atlas = (self.art)();
        let audio = snd.join().map_err(|_| "audio synthesis failed")?;
        app::run(cfg, atlas, audio, make)
    }

    /// Every song twice through, calm and hot, and every sound.
    fn wav(&self, dir: &str) -> Result<(), String> {
        let e = |x: std::io::Error| format!("{dir}: {x}");
        std::fs::create_dir_all(dir).map_err(e)?;
        std::thread::scope(|sc| {
            let all: Vec<_> = (self.songs)().into_iter().map(|s| sc.spawn(move || song_files(dir, &s))).collect();
            all.into_iter().try_for_each(|t| t.join().expect("a song cannot be played"))
        }).map_err(e)?;
        for (n, b) in (self.names)().iter().zip((self.sounds)()) {
            let f: Vec<f32> = b.iter().flatten().copied().collect();
            let (p, r) = level(&f);
            println!("{n:10} {:4.2}s peak {p:5.1} rms {r:5.1}", b.len() as f32 / SR);
            save_wav(&format!("{dir}/sfx_{}.wav", n.to_lowercase()), &f).map_err(e)?;
        }
        Ok(())
    }
}

fn number<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("{s} is not a number that works here"))
}

/// Steps from text, separated by `;`. What is not `wait`, `hold` or `shot` goes to `Game::command`.
pub fn script(s: &str, keys: &[(&str, u32)]) -> Result<Vec<Step>, String> {
    s.split(';').map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| {
        let p: Vec<&str> = s.split_whitespace().collect();
        Ok(match p[..] {
            ["wait", n] => Step::Wait(number(n)?),
            ["shot", f] => Step::Shot(f.into()),
            // hold right+atk 20
            ["hold", k, n] => {
                let bit = |k: &str| keys.iter().find(|n| n.0 == k).map(|n| n.1).ok_or(format!("no key {k}"));
                Step::Hold(k.split('+').try_fold(0, |a, k| Ok::<_, String>(a | bit(k)?))?, number(n)?)
            }
            ["wait" | "shot" | "hold", ..] => return Err(format!("cannot read \"{s}\"")),
            _ => Step::Cmd(s.into()),
        })
    }).collect()
}

/// Peak and average in dB.
fn level(b: &[f32]) -> (f32, f32) {
    let db = |v: f32| 20.0 * v.max(1e-6).log10();
    let rms = (b.iter().map(|v| v * v).sum::<f32>() / b.len().max(1) as f32).sqrt();
    (db(b.iter().fold(0.0, |a, v| a.max(v.abs()))), db(rms))
}

fn song_files(dir: &str, s: &Song) -> std::io::Result<()> {
    let len = s.steps as f32 * 15.0 / s.bpm;
    for (h, n) in [(0.0, "calm"), (1.0, "hot")] {
        let b = render_song(s, len * 2.0, h);
        let (p, r) = level(&b);
        // jump at the loop point compared with the usual sample step
        let half = (len * SR) as usize * 2;
        let step = |i: usize| (b[i] - b[i - 2]).abs();
        let seam = (half - 400..half + 400).map(step).fold(0.0, f32::max);
        let usual = (4000..half).map(step).fold(0.0, f32::max);
        println!("{:9}{n:5} {len:5.1}s peak {p:5.1} dB rms {r:5.1} dB seam {seam:.3} of {usual:.3}", s.name);
        save_wav(&format!("{dir}/{}_{n}.wav", s.name.to_lowercase()), &b)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts() {
        let k = [("left", 1), ("jump", 4)];
        let v = script("wait 5; hold left+jump 20;; shot a.png; boss 2;", &k).unwrap();
        assert!(matches!(&v[..], [Step::Wait(5), Step::Hold(5, 20), Step::Shot(f), Step::Cmd(c)] if f == "a.png" && c == "boss 2"));
        for bad in ["wait", "wait long", "hold fly 3", "hold left", "shot"] {
            assert!(script(bad, &k).is_err(), "{bad}");
        }
    }
}
