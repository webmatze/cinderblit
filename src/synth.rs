//! Software synth: band-limited oscillators, envelopes, filters, drums, echo and reverb.
use crate::rng::Rng;
use std::f32::consts::TAU;

pub const SR: f32 = 48000.0;

#[derive(Clone, Copy, Debug)]
pub enum Wave {
    Pulse(f32),
    Saw,
    /// three detuned saws
    Super(f32),
    Tri,
    Sine,
    /// 2-op FM: ratio, index
    Fm(f32, f32),
    /// plucked string-ish: tri + decaying bright partials
    Pluck,
    Noise,
}

#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub wave: Wave,
    pub a: f32,
    pub d: f32,
    pub s: f32,
    pub r: f32,
    pub vib: f32,
    pub vib_hz: f32,
    pub cutoff: f32,
    pub cut_env: f32,
    pub res: f32,
    pub gain: f32,
    pub echo: f32,
    pub rev: f32,
    /// pitch offset in semitones decaying quickly at note start
    pub bend: f32,
}
impl Patch {
    pub const fn new(wave: Wave) -> Self {
        Patch { wave, a: 0.004, d: 0.12, s: 0.6, r: 0.08, vib: 0.0, vib_hz: 5.5, cutoff: 9000.0, cut_env: 0.0, res: 0.1, gain: 1.0, echo: 0.0, rev: 0.1, bend: 0.0 }
    }
    pub const fn env(mut self, a: f32, d: f32, s: f32, r: f32) -> Self {
        self.a = a;
        self.d = d;
        self.s = s;
        self.r = r;
        self
    }
    pub const fn filt(mut self, cutoff: f32, env: f32, res: f32) -> Self {
        self.cutoff = cutoff;
        self.cut_env = env;
        self.res = res;
        self
    }
    pub const fn vib(mut self, cents: f32, hz: f32) -> Self {
        self.vib = cents;
        self.vib_hz = hz;
        self
    }
    pub const fn fx(mut self, echo: f32, rev: f32) -> Self {
        self.echo = echo;
        self.rev = rev;
        self
    }
    pub const fn bend(mut self, st: f32) -> Self {
        self.bend = st;
        self
    }
}

pub fn midi_hz(n: f32) -> f32 {
    440.0 * 2f32.powf((n - 69.0) / 12.0)
}

fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// State variable low-pass.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    a: f32,
    b: f32,
}
impl Svf {
    pub fn run(&mut self, x: f32, cut: f32, res: f32) -> (f32, f32) {
        let g = (std::f32::consts::PI * (cut.clamp(20.0, SR * 0.45)) / SR).tan();
        let k = 2.0 - 1.9 * res.clamp(0.0, 1.0);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = a1 * self.a + a1 * g * v3;
        let v2 = self.b + g * v1;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        (v2, x - k * v1 - v2)
    }
}

#[derive(Clone)]
pub struct Voice {
    p: Patch,
    note: f32,
    vel: f32,
    gate: f32,
    t: f32,
    ph: [f32; 3],
    f: Svf,
    rng: u32,
    pub done: bool,
}

impl Voice {
    pub fn new(p: Patch, note: f32, vel: f32, gate: f32) -> Self {
        Voice { p, note, vel, gate, t: 0.0, ph: [0.0, 0.33, 0.71], f: Svf::default(), rng: 0x1234567 ^ (note * 977.0) as u32, done: false }
    }
    fn env(&self) -> f32 {
        let p = &self.p;
        let on = |t: f32| {
            if t < p.a {
                t / p.a
            } else {
                p.s + (1.0 - p.s) * (-(t - p.a) / (p.d * 0.45).max(1e-3)).exp()
            }
        };
        if self.t < self.gate { on(self.t) } else { on(self.gate) * (-(self.t - self.gate) / (p.r * 0.35).max(1e-3)).exp() }
    }
    pub fn next(&mut self) -> f32 {
        let p = self.p;
        let e = self.env();
        if self.t > self.gate + p.r * 2.0 {
            self.done = true;
            return 0.0;
        }
        let vib = if p.vib > 0.0 { (self.t * p.vib_hz * TAU).sin() * p.vib / 100.0 * ((self.t - 0.15) * 4.0).clamp(0.0, 1.0) } else { 0.0 };
        let bend = if p.bend != 0.0 { p.bend * (-self.t * 28.0).exp() } else { 0.0 };
        let hz = midi_hz(self.note + vib + bend);
        let dt = hz / SR;
        let step = |ph: &mut f32, d: f32| {
            *ph += d;
            if *ph >= 1.0 {
                *ph -= 1.0;
            }
            *ph
        };
        let saw = |t: f32, dt: f32| 2.0 * t - 1.0 - blep(t, dt);
        let x = match p.wave {
            Wave::Pulse(w) => {
                let t = step(&mut self.ph[0], dt);
                let t2 = (t + 1.0 - w).fract();
                let a = if t < w { 1.0 } else { -1.0 };
                (a + blep(t, dt) - blep(t2, dt) - (2.0 * w - 1.0)) * 0.7
            }
            Wave::Saw => {
                let t = step(&mut self.ph[0], dt);
                saw(t, dt)
            }
            Wave::Super(det) => {
                let mut s = 0.0;
                for (i, k) in [1.0, 1.0 + det, 1.0 - det].iter().enumerate() {
                    let t = step(&mut self.ph[i], dt * k);
                    s += saw(t, dt * k);
                }
                s * 0.45
            }
            Wave::Tri => {
                let t = step(&mut self.ph[0], dt);
                4.0 * (t - 0.5).abs() - 1.0
            }
            Wave::Sine => (step(&mut self.ph[0], dt) * TAU).sin(),
            Wave::Fm(r, i) => {
                let m = (step(&mut self.ph[1], dt * r) * TAU).sin() * i * (0.25 + 0.75 * e);
                (step(&mut self.ph[0], dt) * TAU + m).sin()
            }
            Wave::Pluck => {
                let t = step(&mut self.ph[0], dt) * TAU;
                let d = |k: f32| (-self.t * k).exp();
                (t.sin() + 0.5 * (2.0 * t).sin() * d(5.0) + 0.35 * (3.0 * t).sin() * d(9.0) + 0.25 * (5.0 * t).sin() * d(16.0)) * 0.6
            }
            Wave::Noise => {
                self.rng ^= self.rng << 13;
                self.rng ^= self.rng >> 17;
                self.rng ^= self.rng << 5;
                self.rng as f32 / u32::MAX as f32 * 2.0 - 1.0
            }
        };
        self.t += 1.0 / SR;
        let cut = p.cutoff + p.cut_env * (-self.t * 6.0).exp();
        let (lp, _) = self.f.run(x, cut, p.res);
        lp * e * self.vel * p.gain
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drum {
    Kick,
    Snare,
    Hat,
    Open,
    Clap,
    Tom(f32),
    Crash,
    Rim,
    Shaker,
}

#[derive(Clone)]
pub struct DrumVoice {
    k: Drum,
    vel: f32,
    t: f32,
    ph: f32,
    f: Svf,
    f2: Svf,
    rng: Rng,
    pub done: bool,
}
impl DrumVoice {
    pub fn new(k: Drum, vel: f32, seed: u64) -> Self {
        DrumVoice { k, vel, t: 0.0, ph: 0.0, f: Svf::default(), f2: Svf::default(), rng: Rng::new(seed), done: false }
    }
    pub fn next(&mut self) -> f32 {
        let t = self.t;
        self.t += 1.0 / SR;
        let n = self.rng.f() * 2.0 - 1.0;
        let mut osc = |hz: f32| {
            self.ph = (self.ph + hz / SR).fract();
            (self.ph * TAU).sin()
        };
        let ex = |k: f32| (-t * k).exp();
        let (v, len) = match self.k {
            Drum::Kick => (osc(46.0 + 150.0 * ex(38.0)) * ex(9.0) * 1.15 + n * ex(300.0) * 0.4, 0.45),
            Drum::Snare => {
                let (_, hp) = self.f.run(n, 1400.0, 0.1);
                (hp * ex(17.0) * 0.75 + osc(185.0 + 60.0 * ex(50.0)) * ex(22.0) * 0.6, 0.3)
            }
            Drum::Hat => (self.f.run(n, 7500.0, 0.2).1 * ex(60.0) * 0.5, 0.09),
            Drum::Shaker => (self.f.run(n, 5200.0, 0.3).1 * (t * 60.0).min(1.0) * ex(38.0) * 0.35, 0.12),
            Drum::Open => (self.f.run(n, 6800.0, 0.2).1 * ex(11.0) * 0.42, 0.4),
            Drum::Clap => {
                let g = if t < 0.03 { ((t * 100.0).fract() * -3.0).exp() } else { ex(18.0) * 1.6 };
                let (lp, _) = self.f2.run(n, 2600.0, 0.3);
                (self.f.run(lp, 700.0, 0.1).1 * g * 0.9, 0.25)
            }
            Drum::Tom(hz) => (osc(hz * (1.0 + 0.7 * ex(22.0))) * ex(9.0) * 0.95 + n * ex(120.0) * 0.12, 0.4),
            Drum::Crash => (self.f.run(n, 4200.0, 0.15).1 * ex(2.6) * 0.42, 1.6),
            Drum::Rim => (osc(1750.0) * ex(110.0) * 0.5 + n * ex(220.0) * 0.3, 0.06),
        };
        if t > len {
            self.done = true;
        }
        v * self.vel
    }
}

/// Ping-pong echo.
pub struct Echo {
    l: Vec<f32>,
    r: Vec<f32>,
    i: usize,
    fb: f32,
    lp: [f32; 2],
}
impl Echo {
    pub fn new(sec: f32, fb: f32) -> Self {
        let n = (sec * SR) as usize;
        Echo { l: vec![0.0; n.max(1)], r: vec![0.0; n.max(1)], i: 0, fb, lp: [0.0; 2] }
    }
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let (a, b) = (self.l[self.i], self.r[self.i]);
        self.lp[0] += (a - self.lp[0]) * 0.35;
        self.lp[1] += (b - self.lp[1]) * 0.35;
        self.l[self.i] = (l + r) * 0.5 + self.lp[1] * self.fb;
        self.r[self.i] = self.lp[0] * self.fb;
        self.i = (self.i + 1) % self.l.len();
        (a, b)
    }
}

/// Compact Schroeder reverb.
pub struct Reverb {
    combs: Vec<(Vec<f32>, usize, f32)>,
    aps: Vec<(Vec<f32>, usize)>,
    fb: f32,
}
impl Reverb {
    pub fn new(fb: f32) -> Self {
        let z = |n: usize| vec![0.0; n];
        Reverb {
            combs: [1687, 1931, 2053, 2251, 1723, 1997, 2129, 2341].iter().map(|n| (z(*n), 0, 0.0)).collect(),
            aps: [605, 480, 661, 521].iter().map(|n| (z(*n), 0)).collect(),
            fb,
        }
    }
    pub fn run(&mut self, x: f32) -> (f32, f32) {
        let mut o = [0.0f32; 2];
        for (i, (b, p, lp)) in self.combs.iter_mut().enumerate() {
            let y = b[*p];
            *lp += (y - *lp) * 0.55;
            b[*p] = x * 0.12 + *lp * self.fb;
            *p = (*p + 1) % b.len();
            o[i / 4] += y;
        }
        for (i, (b, p)) in self.aps.iter_mut().enumerate() {
            let ch = i / 2;
            let y = b[*p];
            let v = o[ch] + y * 0.5;
            b[*p] = v;
            o[ch] = y - v * 0.5;
            *p = (*p + 1) % b.len();
        }
        (o[0], o[1])
    }
}

/// Offline sound-effect painter: layer tones and noise at offsets, then bake.
pub struct Sfx {
    buf: Vec<[f32; 2]>,
    gain: f32,
}
impl Sfx {
    pub fn new(sec: f32) -> Self {
        Sfx { buf: vec![[0.0; 2]; (sec * SR) as usize], gain: 1.0 }
    }
    fn mix(&mut self, at: f32, dur: f32, pan: f32, mut f: impl FnMut(f32) -> f32) {
        let s = (at * SR) as usize;
        let n = (dur * SR) as usize;
        let (gl, gr) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
        for i in 0..n {
            if let Some(b) = self.buf.get_mut(s + i) {
                let t = i as f32 / SR;
                let edge = (t * 400.0).min(1.0) * ((dur - t) * 200.0).min(1.0);
                let v = f(t) * edge;
                b[0] += v * gl;
                b[1] += v * gr;
            }
        }
    }
    /// Pitch sweep f0->f1 (exponential) with decay `k`.
    pub fn sweep(mut self, w: Wave, at: f32, dur: f32, f0: f32, f1: f32, vol: f32, k: f32) -> Self {
        let mut ph = 0.0f32;
        self.mix(at, dur, 0.0, |t| {
            let hz = f0 * (f1 / f0).powf(t / dur);
            let dt = hz / SR;
            ph = (ph + dt).fract();
            let x = match w {
                Wave::Pulse(d) => if ph < d { 0.7 } else { -0.7 },
                Wave::Saw | Wave::Super(_) => 2.0 * ph - 1.0 - blep(ph, dt),
                Wave::Tri => 4.0 * (ph - 0.5).abs() - 1.0,
                Wave::Fm(r, i) => (ph * TAU + (t * hz * r * TAU).sin() * i * (-t * k).exp()).sin(),
                _ => (ph * TAU).sin(),
            };
            x * vol * (-t * k).exp()
        });
        self
    }
    pub fn note(mut self, p: Patch, at: f32, note: f32, len: f32, vol: f32, pan: f32) -> Self {
        let mut v = Voice::new(p, note, vol, len);
        self.mix(at, len + p.r * 2.0, pan, |_| v.next());
        self
    }
    /// Filtered noise, cutoff c0->c1; `hp` picks the high-pass output.
    pub fn noise(mut self, at: f32, dur: f32, c0: f32, c1: f32, vol: f32, k: f32, hp: bool) -> Self {
        let mut f = Svf::default();
        let mut r = Rng::new((at * 1000.0) as u64 + c0 as u64);
        self.mix(at, dur, 0.0, |t| {
            let c = c0 * (c1 / c0).powf(t / dur);
            let (l, h) = f.run(r.f() * 2.0 - 1.0, c, 0.35);
            (if hp { h } else { l }) * vol * (-t * k).exp()
        });
        self
    }
    pub fn drum(mut self, d: Drum, at: f32, vol: f32) -> Self {
        let mut v = DrumVoice::new(d, vol, 7);
        self.mix(at, 1.5, 0.0, |_| if v.done { 0.0 } else { v.next() });
        self
    }
    pub fn rev(mut self, amt: f32) -> Self {
        let mut r = Reverb::new(0.8);
        for b in &mut self.buf {
            let (a, c) = r.run((b[0] + b[1]) * 0.5);
            b[0] += a * amt;
            b[1] += c * amt;
        }
        let n = self.buf.len();
        let f = (SR * 0.05) as usize;
        for i in 0..f.min(n) {
            let g = i as f32 / f as f32;
            for c in &mut self.buf[n - 1 - i] {
                *c *= g;
            }
        }
        self
    }
    /// Loudness in the finished mix, does not change the sound itself.
    pub fn gain(mut self, k: f32) -> Self {
        self.gain = k;
        self
    }
    pub fn bake(self) -> Vec<[f32; 2]> {
        let k = self.gain;
        self.buf.into_iter().map(|b| [b[0].tanh() * k, b[1].tanh() * k]).collect()
    }
}

/// Short run of notes: (time, midi note, length).
pub fn run(s: Sfx, p: Patch, vol: f32, pan: f32, notes: &[(f32, f32, f32)]) -> Sfx {
    notes.iter().fold(s, |s, n| s.note(p, n.0, n.1, n.2, vol, pan))
}

/// Bake one sound for each id, spread over the cores.
pub fn bank<T: Copy + Sync>(all: &[T], recipe: impl Fn(T) -> Sfx + Sync) -> Vec<Vec<[f32; 2]>> {
    let n = std::thread::available_parallelism().map_or(4, |p| p.get()).clamp(1, 12);
    let mut out = vec![vec![]; all.len()];
    let recipe = &recipe;
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..n).map(|k| sc.spawn(move || {
            all.iter().enumerate().skip(k).step_by(n).map(|(i, s)| (i, recipe(*s).bake())).collect::<Vec<_>>()
        })).collect();
        for h in hs {
            for (i, b) in h.join().unwrap() {
                out[i] = b;
            }
        }
    });
    out
}

/// Ids for the sounds of a game: an enum `S` in the order of the bank, and `ALL` of them.
#[macro_export]
macro_rules! sounds {
    ($($n:ident),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum S { $($n),* }
        pub const ALL: &[S] = &[$(S::$n),*];
    };
}
