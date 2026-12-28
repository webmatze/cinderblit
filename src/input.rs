//! Action based input: every action is one bit, fed by keys, gamepad or a script.
use sdl3::gamepad::{Axis, Button};
use sdl3::keyboard::Scancode;

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub down: u32,
    pub pressed: u32,
}
impl Input {
    pub fn held(&self, a: u32) -> bool {
        self.down & a != 0
    }
    pub fn hit(&self, a: u32) -> bool {
        self.pressed & a != 0
    }
}

#[derive(Clone, Default)]
pub struct Bindings {
    pub keys: Vec<(Scancode, u32)>,
    pub pads: Vec<(Button, u32)>,
    /// left, right, up, down bits for the left stick
    pub stick: [u32; 4],
    /// Buttons and stick of the second gamepad. Empty = every gamepad does the same.
    pub pads2: Vec<(Button, u32)>,
    pub stick2: [u32; 4],
}
impl Bindings {
    fn pad(&self, n: usize) -> (&[(Button, u32)], &[u32; 4]) {
        if n == 0 || self.pads2.is_empty() { (&self.pads, &self.stick) } else { (&self.pads2, &self.stick2) }
    }
}
/// Bits that a button stands for.
fn bits<T: PartialEq>(v: &[(T, u32)], k: &T) -> u32 {
    v.iter().filter(|x| x.0 == *k).fold(0, |a, x| a | x.1)
}

#[derive(Default)]
pub struct InputState {
    keys_down: Vec<Scancode>,
    /// gamepad (0 = first), button
    pads_down: Vec<(usize, Button)>,
    axis: [[f32; 2]; 2],
    pressed: u32,
    last: u32,
    /// bits held by a script
    pub script: u32,
    pub using_pad: bool,
}

impl InputState {
    pub fn key(&mut self, b: &Bindings, k: Scancode, down: bool) {
        self.keys_down.retain(|x| *x != k);
        if down {
            self.using_pad = false;
            self.keys_down.push(k);
            // register the edge even when press and release fall into one frame
            self.pressed |= bits(&b.keys, &k) & !self.last;
        }
    }
    /// `n`: which gamepad, 0 = the first
    pub fn pad(&mut self, b: &Bindings, n: usize, k: Button, down: bool) {
        self.pads_down.retain(|x| *x != (n, k));
        if down {
            self.using_pad = true;
            self.pads_down.push((n, k));
            self.pressed |= bits(b.pad(n).0, &k) & !self.last;
        }
    }
    pub fn axis(&mut self, n: usize, a: Axis, v: i16) {
        let s = &mut self.axis[n.min(1)];
        match a {
            Axis::LeftX => s[0] = v as f32 / 32767.0,
            Axis::LeftY => s[1] = v as f32 / 32767.0,
            _ => {}
        }
    }
    pub fn release_all(&mut self) {
        self.keys_down.clear();
        self.pads_down.clear();
        self.axis = [[0.0; 2]; 2];
    }
    /// State for one tick; consumes pressed edges.
    pub fn tick(&mut self, b: &Bindings) -> Input {
        let mut d = self.script;
        for k in &self.keys_down {
            d |= bits(&b.keys, k);
        }
        for (n, k) in &self.pads_down {
            d |= bits(b.pad(*n).0, k);
        }
        for (n, [x, y]) in self.axis.iter().enumerate() {
            let len = (x * x + y * y).sqrt();
            if len > 0.35 {
                let (nx, ny) = (x / len, y / len);
                for (v, i) in [(-nx, 0), (nx, 1), (-ny, 2), (ny, 3)] {
                    if v > 0.38 {
                        d |= b.pad(n).1[i];
                    }
                }
            }
        }
        let p = (d & !self.last) | self.pressed;
        self.last = d;
        self.pressed = 0;
        Input { down: d, pressed: p }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two(b: &Bindings) -> [u32; 2] {
        [0, 1].map(|n| {
            let mut s = InputState::default();
            s.pad(b, n, Button::South, true);
            s.axis(n, Axis::LeftX, 32767);
            s.tick(b).down
        })
    }
    #[test]
    fn second_pad_has_its_own_actions_if_wanted() {
        let mut b = Bindings { pads: vec![(Button::South, 1)], stick: [0, 2, 0, 0], ..Default::default() };
        assert_eq!(two(&b), [3, 3]);
        b.pads2 = vec![(Button::South, 4)];
        b.stick2 = [0, 8, 0, 0];
        assert_eq!(two(&b), [3, 12]);
    }
}
