//! Short hand for writing songs: basses, pads, arpeggios and drums as patterns over chords.
use crate::audio::*;
use crate::synth::Patch;

/// "a3 c4 e4" per bar, "bb3 d4 f4/c4 e4 g4" for two half bars.
pub fn chord(bar: &str, step: u32) -> Vec<f32> {
    let h: Vec<&str> = bar.split('/').collect();
    let s = h[(step as usize * h.len() / 16).min(h.len() - 1)];
    s.split_whitespace().map(|n| note_num(n).unwrap()).collect()
}
/// Walk a pattern (any number of bars) over the chords.
pub fn walk(bars: &[&str], pat: &str, mut f: impl FnMut(&[f32], char) -> Vec<f32>) -> Vec<Ev> {
    let p: Vec<char> = pat.chars().filter(|c| !c.is_whitespace() && *c != '|').collect();
    assert!(p.len() % 16 == 0, "pattern length {}: {pat}", p.len());
    let mut v: Vec<Ev> = vec![];
    let mut open = 0;
    for s in 0..bars.len() as u32 * 16 {
        let c = p[s as usize % p.len()];
        match c {
            '-' => {
                let n = v.len();
                for e in &mut v[n - open..] {
                    e.len += 1.0;
                }
            }
            '.' => open = 0,
            _ => {
                let up = c.is_ascii_uppercase();
                let ns = f(&chord(bars[s as usize / 16], s % 16), c.to_ascii_lowercase());
                open = ns.len();
                for n in ns {
                    v.push(Ev { step: s, len: 1.0, note: n, vel: if up { 1.1 } else { 0.85 }, drum: None });
                }
            }
        }
    }
    v
}
/// x = whole chord
pub fn pads(p: Patch, vol: f32, pan: f32, l: Layer, bars: &[&str], pat: &str) -> Channel {
    Channel { kind: Kind::Notes(p), vol, pan, layer: l, evs: walk(bars, pat, |c, _| c.to_vec()) }
}
/// digits pick chord tones, past the end = an octave up
pub fn arp(p: Patch, vol: f32, pan: f32, l: Layer, up: f32, bars: &[&str], pat: &str) -> Channel {
    let evs = walk(bars, pat, |c, d| {
        let i = d.to_digit(10).unwrap_or(0) as usize;
        vec![c[i % c.len()] + 12.0 * (i / c.len()) as f32 + up]
    });
    Channel { kind: Kind::Notes(p), vol, pan, layer: l, evs }
}
/// r root, o octave, 5 fifth, 7 flat seventh, 4 fourth, b flat second, 3 minor third, m major third
pub fn bass(p: Patch, vol: f32, l: Layer, down: f32, bars: &[&str], pat: &str) -> Channel {
    let evs = walk(bars, pat, |c, d| {
        let k = match d { 'o' => 12.0, '5' => 7.0, '7' => 10.0, '4' => 5.0, 'b' => 1.0, '3' => 3.0, 'm' => 4.0, 'd' => -12.0, _ => 0.0 };
        vec![c[0] - down + k]
    });
    Channel { kind: Kind::Notes(p), vol, pan: 0.0, layer: l, evs }
}
/// Drum pattern repeated to `bars`; every 8th bar ends in `fill`.
pub fn beat(vol: f32, l: Layer, bars: usize, pat: &[&str], fill: &[&str]) -> Channel {
    let (p, n) = parse_drums(pat);
    let (f, _) = parse_drums(fill);
    let mut v = vec![];
    for b in 0..bars {
        let s = b as u32 * 16;
        let q = b as u32 % (n / 16).max(1);
        let last = b % 8 == 7 && !f.is_empty();
        for e in p.iter().filter(|e| e.step / 16 == q && !(last && e.step % 16 >= 8)) {
            v.push(Ev { step: s + e.step % 16, ..e.clone() });
        }
        if last {
            v.extend(f.iter().map(|e| Ev { step: s + 8 + e.step, ..e.clone() }));
        }
    }
    v.sort_by_key(|e| e.step);
    Channel { kind: Kind::Drums, vol, pan: 0.0, layer: l, evs: v }
}
/// Transpose by `n` half steps.
pub fn shift(mut c: Channel, n: f32) -> Channel {
    c.evs.iter_mut().for_each(|e| e.note += n);
    c
}
/// A looping song with the usual echo and room.
pub fn song(name: &'static str, bpm: f32, swing: f32, bars: u32, gain: f32, chans: Vec<Channel>) -> Song {
    for c in &chans {
        let end = c.evs.iter().map(|e| e.step).max().unwrap_or(0);
        assert!(end < bars * 16, "{name}: channel runs past the loop ({end} >= {})", bars * 16);
    }
    Song { name, bpm, swing, steps: bars * 16, looped: true, echo_steps: 3.0, echo_fb: 0.38, room: 0.82, gain, chans }
}
