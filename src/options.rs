//! What every player wants to set: volumes, screen shake, CRT look, fullscreen.
use crate::{Audio, Store};

/// Kept in the store as `options`, one "name number" per line.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// 0..=10
    pub music: i32,
    pub sfx: i32,
    /// 0 off, 1 gentle, 2 full
    pub shake: i32,
    pub crt: bool,
    pub full: bool,
    /// numbers of the game itself, see `own`
    own: Vec<(String, i32)>,
}
impl Default for Options {
    fn default() -> Self {
        Options { music: 7, sfx: 8, shake: 2, crt: false, full: false, own: vec![] }
    }
}
impl Options {
    /// Whatever is missing or unreadable keeps its default.
    pub fn load(s: &Store) -> Options {
        let mut o = Options::default();
        for l in s.get("options").unwrap_or_default().lines() {
            let Some((k, v)) = l.split_once(' ') else { continue };
            let Ok(v) = v.trim().parse::<i32>() else { continue };
            match k {
                "music" => o.music = v.clamp(0, 10),
                "sfx" => o.sfx = v.clamp(0, 10),
                "shake" => o.shake = v.clamp(0, 2),
                "crt" => o.crt = v != 0,
                "fullscreen" => o.full = v != 0,
                _ => o.set_own(k, v),
            }
        }
        o
    }
    /// Says so on stderr if it fails: no reason to stop a game.
    pub fn save(&self, s: &Store) {
        let mut t = format!("music {}\nsfx {}\nfullscreen {}\ncrt {}\nshake {}\n", self.music, self.sfx, self.full as i32, self.crt as i32, self.shake);
        for (k, v) in &self.own {
            t += &format!("{k} {v}\n");
        }
        if let Err(e) = s.put("options", &t) {
            eprintln!("could not save options: {e}");
        }
    }
    /// A number that only this game knows, such as a best time. 0 if never set.
    pub fn own(&self, k: &str) -> i32 {
        self.own.iter().find(|o| o.0 == k).map_or(0, |o| o.1)
    }
    /// `k` must be one word.
    pub fn set_own(&mut self, k: &str, v: i32) {
        match self.own.iter_mut().find(|o| o.0 == k) {
            Some(o) => o.1 = v,
            None => self.own.push((k.into(), v)),
        }
    }
    pub fn volumes(&self, a: &Audio) {
        a.volumes(self.music as f32 / 10.0, self.sfx as f32 / 10.0);
    }
    /// Strength for `Effects::jolt`.
    pub fn shaking(&self) -> f32 {
        self.shake as f32 / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn come_back_and_survive_junk() {
        let dir = std::env::temp_dir().join(format!("cinderblit-options-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = Store::at(&dir);
        assert_eq!(Options::load(&s), Options::default());
        let mut o = Options { music: 0, shake: 1, full: true, crt: true, ..Default::default() };
        o.set_own("best", 754);
        o.set_own("best", 700);
        o.save(&s);
        assert_eq!(Options::load(&s), o);
        assert_eq!((o.own("best"), o.own("wins")), (700, 0));
        s.put("options", "music 99\nsfx\nshake loud\n\ncrt 1").unwrap();
        assert_eq!(Options::load(&s), Options { music: 10, crt: true, ..Default::default() });
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
