//! Tracker-style sequencer with adaptive layers, sample voices and the output mixer.
use crate::synth::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub enum Kind {
    Notes(Patch),
    Drums,
}

/// When a channel is audible.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Layer {
    Always,
    /// fades in with intensity (combat)
    Hot,
    /// fades out with intensity
    Calm,
}

#[derive(Clone, Debug)]
pub struct Ev {
    pub step: u32,
    pub len: f32,
    pub note: f32,
    pub vel: f32,
    pub drum: Option<Drum>,
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub kind: Kind,
    pub vol: f32,
    pub pan: f32,
    pub layer: Layer,
    pub evs: Vec<Ev>,
}

#[derive(Clone, Debug)]
pub struct Song {
    pub name: &'static str,
    pub bpm: f32,
    pub swing: f32,
    pub steps: u32,
    pub looped: bool,
    pub echo_steps: f32,
    pub echo_fb: f32,
    pub room: f32,
    pub gain: f32,
    pub chans: Vec<Channel>,
}

pub fn note_num(s: &str) -> Option<f32> {
    let b = s.as_bytes();
    let base = match b.first()? {
        b'c' => 0, b'd' => 2, b'e' => 4, b'f' => 5, b'g' => 7, b'a' => 9, b'b' => 11, _ => return None,
    };
    let (acc, rest) = match b.get(1)? {
        b'#' => (1, &s[2..]),
        b'b' if b.len() > 2 => (-1, &s[2..]),
        _ => (0, &s[1..]),
    };
    let oct: i32 = rest.parse().ok()?;
    Some((12 * (oct + 1) + base + acc) as f32)
}

/// Parse "e5 - . g5'" style patterns: note, `-` tie, `.` rest, trailing `'` = accent,
/// trailing `,` = soft. One token is one 16th step; `|` is ignored.
pub fn parse_notes(s: &str) -> (Vec<Ev>, u32) {
    let mut v: Vec<Ev> = vec![];
    let mut step = 0;
    let mut open = false;
    for tok in s.split_whitespace() {
        match tok {
            "|" => continue,
            "-" => {
                if open {
                    if let Some(e) = v.last_mut() {
                        e.len += 1.0;
                    }
                }
            }
            "." => open = false,
            _ => {
                let (t, vel) = if let Some(t) = tok.strip_suffix('\'') { (t, 1.15) } else if let Some(t) = tok.strip_suffix(',') { (t, 0.6) } else { (tok, 0.9) };
                match note_num(t) {
                    Some(n) => {
                        v.push(Ev { step, len: 1.0, note: n, vel, drum: None });
                        open = true;
                    }
                    None => panic!("bad note '{tok}'"),
                }
            }
        }
        step += 1;
    }
    (v, step)
}

/// "k..h s..h": one char per step, blanks and `|` ignored. Upper case = accent.
pub fn parse_drums(lines: &[&str]) -> (Vec<Ev>, u32) {
    let mut v = vec![];
    let mut max = 0;
    for l in lines {
        let mut step = 0;
        for c in l.chars().filter(|c| !c.is_whitespace() && *c != '|') {
            let d = match c.to_ascii_lowercase() {
                'k' => Some(Drum::Kick),
                's' => Some(Drum::Snare),
                'h' => Some(Drum::Hat),
                'o' => Some(Drum::Open),
                'c' => Some(Drum::Clap),
                'x' => Some(Drum::Crash),
                'r' => Some(Drum::Rim),
                'a' => Some(Drum::Shaker),
                '1' => Some(Drum::Tom(70.0)),
                '2' => Some(Drum::Tom(98.0)),
                '3' => Some(Drum::Tom(138.0)),
                _ => None,
            };
            if d.is_some() {
                v.push(Ev { step, len: 1.0, note: 0.0, vel: if c.is_ascii_uppercase() { 1.1 } else { 0.8 }, drum: d });
            }
            step += 1;
        }
        max = max.max(step);
    }
    v.sort_by_key(|e| e.step);
    (v, max)
}

pub fn chan(p: Patch, vol: f32, pan: f32, layer: Layer, s: &str) -> Channel {
    Channel { kind: Kind::Notes(p), vol, pan, layer, evs: parse_notes(s).0 }
}
pub fn drums(vol: f32, layer: Layer, lines: &[&str]) -> Channel {
    Channel { kind: Kind::Drums, vol, pan: 0.0, layer, evs: parse_drums(lines).0 }
}

enum V {
    N(Voice, usize),
    D(DrumVoice, usize),
}

pub struct Player {
    song: Arc<Song>,
    step: u32,
    left: f32,
    voices: Vec<V>,
    idx: Vec<usize>,
    echo: Echo,
    rev: Reverb,
    pub heat: f32,
    pub vol: f32,
    pub ended: bool,
    n: u64,
}

impl Player {
    pub fn new(song: Arc<Song>) -> Self {
        let st = 60.0 / song.bpm / 4.0;
        Player {
            idx: vec![0; song.chans.len()], echo: Echo::new(st * song.echo_steps, song.echo_fb), rev: Reverb::new(song.room),
            song, step: 0, left: 0.0, voices: vec![], heat: 0.0, vol: 0.0, ended: false, n: 0,
        }
    }
    fn trigger(&mut self) {
        let st = 60.0 / self.song.bpm / 4.0;
        if self.step >= self.song.steps {
            if !self.song.looped {
                self.ended = true;
                return;
            }
            self.step = 0;
            self.idx.iter_mut().for_each(|i| *i = 0);
        }
        for (ci, c) in self.song.chans.iter().enumerate() {
            while let Some(e) = c.evs.get(self.idx[ci]) {
                if e.step > self.step {
                    break;
                }
                self.idx[ci] += 1;
                self.n += 1;
                match (&c.kind, e.drum) {
                    (_, Some(d)) => self.voices.push(V::D(DrumVoice::new(d, e.vel, self.n), ci)),
                    (Kind::Notes(p), _) => self.voices.push(V::N(Voice::new(*p, e.note, e.vel, e.len * st * 0.94), ci)),
                    _ => {}
                }
            }
        }
        let sw = if self.step % 2 == 0 { 1.0 + self.song.swing } else { 1.0 - self.song.swing };
        self.left += st * sw * SR;
        self.step += 1;
    }
    pub fn next(&mut self) -> (f32, f32) {
        if !self.ended {
            self.left -= 1.0;
            if self.left <= 0.0 {
                self.trigger();
            }
        }
        let (mut l, mut r, mut es, mut rs) = (0.0, 0.0, 0.0, 0.0);
        let song = self.song.clone();
        self.voices.retain_mut(|v| {
            let (x, ci, done, echo, rev) = match v {
                V::N(v, c) => {
                    let Kind::Notes(p) = &song.chans[*c].kind else { return false };
                    (v.next(), *c, v.done, p.echo, p.rev)
                }
                V::D(v, c) => (v.next(), *c, v.done, 0.0, 0.07),
            };
            let c = &song.chans[ci];
            let g = c.vol * match c.layer {
                Layer::Always => 1.0,
                Layer::Hot => self.heat,
                Layer::Calm => 1.0 - self.heat,
            };
            let x = x * g;
            l += x * (1.0 - c.pan).min(1.0);
            r += x * (1.0 + c.pan).min(1.0);
            es += x * echo;
            rs += x * rev;
            !done
        });
        let (el, er) = self.echo.run(es, es);
        let (rl, rr) = self.rev.run(rs + (el + er) * 0.15);
        let g = song.gain * self.vol;
        ((l + el + rl) * g, (r + er + rr) * g)
    }
}

struct Smp {
    buf: Arc<Vec<[f32; 2]>>,
    pos: f64,
    rate: f64,
    vol: f32,
    pan: f32,
}

pub struct Mixer {
    /// overall level, runs to zero once `bye` is set
    master: f32,
    bye: bool,
    bank: Vec<Arc<Vec<[f32; 2]>>>,
    songs: Vec<Arc<Song>>,
    voices: Vec<Smp>,
    cur: Option<(usize, Player)>,
    old: Option<Player>,
    heat: f32,
    pub music_vol: f32,
    pub sfx_vol: f32,
    muffle: f32,
    muffle_to: f32,
    lp: [Svf; 2],
    duck: f32,
    env: f32,
}

impl Mixer {
    pub fn render(&mut self, out: &mut [f32]) {
        for o in out.chunks_exact_mut(2) {
            let (mut l, mut r) = (0.0, 0.0);
            if let Some((_, p)) = &mut self.cur {
                p.vol += (1.0 - p.vol) * 0.00006;
                p.heat += (self.heat - p.heat) * 0.00003;
                let (a, b) = p.next();
                l += a;
                r += b;
            }
            if let Some(p) = &mut self.old {
                p.vol *= 0.99993;
                let (a, b) = p.next();
                l += a;
                r += b;
                if p.vol < 0.002 {
                    self.old = None;
                }
            }
            self.muffle += (self.muffle_to - self.muffle) * 0.0004;
            let cut = 18000.0 * (420.0f32 / 18000.0).powf(self.muffle);
            if self.muffle > 0.01 {
                l = self.lp[0].run(l, cut, 0.1).0;
                r = self.lp[1].run(r, cut, 0.1).0;
            }
            self.duck += (1.0 - self.duck) * 0.00003;
            let mv = self.music_vol * self.duck;
            l *= mv;
            r *= mv;
            let sv = self.sfx_vol;
            self.voices.retain_mut(|v| {
                let i = v.pos as usize;
                if i + 1 >= v.buf.len() {
                    return false;
                }
                let f = (v.pos - i as f64) as f32;
                let (a, b) = (v.buf[i], v.buf[i + 1]);
                l += (a[0] + (b[0] - a[0]) * f) * v.vol * sv * (1.0 - v.pan).min(1.0);
                r += (a[1] + (b[1] - a[1]) * f) * v.vol * sv * (1.0 + v.pan).min(1.0);
                v.pos += v.rate;
                true
            });
            // gentle limiter
            let pk = l.abs().max(r.abs());
            self.env = if pk > self.env { pk } else { self.env + (pk - self.env) * 0.0002 };
            if self.bye {
                self.master *= 0.9975;
            }
            let g = self.master * if self.env > 0.85 { 0.85 / self.env } else { 1.0 };
            o[0] = (l * g).clamp(-1.0, 1.0);
            o[1] = (r * g).clamp(-1.0, 1.0);
        }
    }
}

/// Cheap handle for the game; all calls are non-blocking in practice.
#[derive(Clone)]
pub struct Audio {
    pub mx: Arc<Mutex<Mixer>>,
}

impl Audio {
    pub fn new(bank: Vec<Vec<[f32; 2]>>, songs: Vec<Song>) -> Self {
        Audio {
            mx: Arc::new(Mutex::new(Mixer {
                bank: bank.into_iter().map(Arc::new).collect(),
                songs: songs.into_iter().map(Arc::new).collect(),
                voices: vec![], cur: None, old: None, heat: 0.0, music_vol: 0.8, sfx_vol: 0.8,
                muffle: 0.0, muffle_to: 0.0, lp: [Svf::default(); 2], duck: 1.0, env: 0.0, master: 1.0, bye: false,
            })),
        }
    }
    pub fn play(&self, id: usize, vol: f32, pitch: f32, pan: f32) {
        let mut m = self.mx.lock().unwrap();
        if let Some(b) = m.bank.get(id).cloned() {
            if m.voices.len() > 40 {
                m.voices.remove(0);
            }
            m.voices.push(Smp { buf: b, pos: 0.0, rate: pitch as f64, vol, pan: pan.clamp(-0.8, 0.8) });
        }
    }
    /// Crossfade to a song; no-op if already playing.
    pub fn music(&self, id: usize) {
        let mut m = self.mx.lock().unwrap();
        if m.cur.as_ref().is_some_and(|c| c.0 == id) {
            return;
        }
        if let Some(s) = m.songs.get(id).cloned() {
            let mut p = Player::new(s);
            p.heat = m.heat;
            p.vol = if m.cur.is_none() { 1.0 } else { 0.25 };
            let old = m.cur.replace((id, p));
            m.old = old.map(|o| o.1);
        }
    }
    /// Fade everything out for good.
    pub fn bye(&self) {
        self.mx.lock().unwrap().bye = true;
    }
    pub fn heat(&self, h: f32) {
        self.mx.lock().unwrap().heat = h.clamp(0.0, 1.0);
    }
    pub fn muffle(&self, k: f32) {
        self.mx.lock().unwrap().muffle_to = k;
    }
    /// Briefly lower the music under a jingle.
    pub fn duck(&self, to: f32) {
        self.mx.lock().unwrap().duck = to;
    }
    pub fn volumes(&self, music: f32, sfx: f32) {
        let mut m = self.mx.lock().unwrap();
        m.music_vol = music;
        m.sfx_vol = sfx;
    }
}

/// Render a song offline (for tests): interleaved stereo.
pub fn render_song(song: &Song, sec: f32, heat: f32) -> Vec<f32> {
    let mut p = Player::new(Arc::new(song.clone()));
    p.vol = 1.0;
    p.heat = heat;
    let mut out = Vec::with_capacity((sec * SR) as usize * 2);
    for _ in 0..(sec * SR) as usize {
        let (l, r) = p.next();
        out.push(l);
        out.push(r);
    }
    out
}

pub fn save_wav(path: &str, stereo: &[f32]) -> std::io::Result<()> {
    let mut b = Vec::with_capacity(44 + stereo.len() * 2);
    let dl = (stereo.len() * 2) as u32;
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + dl).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&(SR as u32).to_le_bytes());
    b.extend_from_slice(&(SR as u32 * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&dl.to_le_bytes());
    for s in stereo {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, b)
}
