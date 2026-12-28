//! Small building blocks for menus and HUDs: icons, nine-slice panels and key hints.
use crate::canvas::{mix, Canvas, Rgb};
use crate::{AtlasBuilder, Renderer, Spr};

pub fn icon(g: &mut Renderer, n: &str, x: f32, y: f32, a: f32) {
    let s = g.spr(n);
    g.ui(Spr::new(s, x.round(), y.round()).a(a));
}

/// Cut a square frame into the nine pieces `panel` draws from, named `{name}_0` to `{name}_8`.
/// The side must be a multiple of 3; corners keep their size, edges and centre are stretched.
pub fn add_panel(a: &mut AtlasBuilder, name: &str, c: &Canvas) {
    assert!(c.w == c.h && c.w > 0 && c.w % 3 == 0, "panel {name}: {}x{} does not split into nine squares", c.w, c.h);
    let k = c.w / 3;
    for y in 0..3 {
        for x in 0..3 {
            a.add(format!("{name}_{}", y * 3 + x), c.sub(x * k, y * k, k, k), 0.0, 0.0);
        }
    }
}
/// Nine-slice panel from sprites made by `add_panel`.
pub fn panel(g: &mut Renderer, name: &str, x: f32, y: f32, w: f32, h: f32, a: f32) {
    let k = g.spr(&format!("{name}_0")).w;
    let (x, y, w, h) = (x.round(), y.round(), w.round().max(k * 2.0), h.round().max(k * 2.0));
    let cols = [(x, k), (x + k, w - k * 2.0), (x + w - k, k)];
    let rows = [(y, k), (y + k, h - k * 2.0), (y + h - k, k)];
    for (j, r) in rows.iter().enumerate() {
        for (i, c) in cols.iter().enumerate() {
            let s = g.spr(&format!("{name}_{}", j * 3 + i));
            g.ui(Spr::new(s, c.0, r.0).scale(c.1 / k, r.1 / k).a(a));
        }
    }
}
/// Little keycap with a letter. Returns its width.
pub fn key(g: &mut Renderer, s: &str, x: f32, y: f32, a: f32) -> f32 {
    let w = g.text_w(s) + 6.0;
    let (x, y) = (x.round(), y.round());
    g.ui_rect(x, y, w, 11.0, [16, 12, 26], a * 0.9);
    g.ui_rect(x + 1.0, y, w - 2.0, 9.0, [206, 200, 220], a);
    g.ui_rect(x, y + 1.0, w, 7.0, [206, 200, 220], a);
    g.ui_rect(x + 1.0, y + 9.0, w - 2.0, 1.0, [120, 112, 146], a);
    g.ui_raw(s, x + 3.0, y + 1.0, [36, 28, 54], a);
    w
}
/// Line of keycaps and what they do, such as `J` sword, `K` item, centred on x. `c` colours the words.
pub fn keys(g: &mut Renderer, v: &[(&str, &str)], x: f32, y: f32, c: Rgb, a: f32) {
    let w: f32 = v.iter().map(|p| g.text_w(p.0) + 6.0 + 3.0 + g.text_w(p.1) + 10.0).sum::<f32>() - 10.0;
    let mut cx = x - w / 2.0;
    for p in v {
        cx += key(g, p.0, cx, y, a) + 3.0;
        g.text(p.1, cx, y + 1.0, c, a, 0.0);
        cx += g.text_w(p.1) + 10.0;
    }
}

/// Colours of a health bar. The frame around it is up to the game.
#[derive(Clone, Copy)]
pub struct Bar {
    pub back: Rgb,
    pub fill: Rgb,
    /// top and bottom line of the filled part
    pub shine: Rgb,
    pub shade: Rgb,
    /// a second value behind the first, such as what was just lost
    pub lag: (f32, Rgb),
}
impl Bar {
    pub fn new(back: Rgb, fill: Rgb) -> Bar {
        Bar { back, fill, shine: mix(fill, [255; 3], 0.5), shade: mix(fill, [0; 3], 0.35), lag: (0.0, back) }
    }
    /// `k` = 0..1. The last bit of health stays visible.
    pub fn draw(&self, g: &mut Renderer, x: f32, y: f32, w: f32, h: f32, k: f32) {
        g.ui_rect(x, y, w, h, self.back, 1.0);
        let u = (w * self.lag.0.clamp(0.0, 1.0)).round();
        if u > 0.0 {
            g.ui_rect(x, y, u, h, self.lag.1, 1.0);
        }
        let u = (w * k.clamp(0.0, 1.0)).ceil();
        if u > 0.0 {
            g.ui_rect(x, y, u, h, self.fill, 1.0);
            g.ui_rect(x, y, u, 1.0, self.shine, 1.0);
            g.ui_rect(x, y + h - 1.0, u, 1.0, self.shade, 1.0);
        }
    }
}

/// Move the cursor of a menu with `n` lines, around the ends. True if it moved.
pub fn step(sel: &mut usize, n: usize, up: bool, down: bool) -> bool {
    if n == 0 || up == down {
        return false;
    }
    *sel = (*sel + if up { n - 1 } else { 1 }) % n;
    true
}
/// New value of a 0..=max setting: left and right (`dx`) stop at the ends, a press goes round.
pub fn turn(v: i32, max: i32, dx: i32, press: bool) -> i32 {
    if dx != 0 { (v + dx).clamp(0, max) } else if press { (v + 1) % (max + 1) } else { v }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus() {
        let mut s = 0;
        assert!(step(&mut s, 3, true, false) && s == 2);
        assert!(step(&mut s, 3, false, true) && s == 0);
        assert!(!step(&mut s, 3, true, true) && !step(&mut s, 0, true, false) && s == 0);
        assert_eq!([turn(10, 10, 1, false), turn(0, 10, -1, false), turn(2, 2, 0, true), turn(1, 2, 0, false)], [10, 0, 0, 1]);
    }
}
