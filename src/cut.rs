//! Changing the scene behind a moving curtain.
//!
//! Call `start` when the world has already changed but nothing of it was drawn yet, `tick` once per
//! step, and put what `draw` returns into `Post::trans`. The world should wait while `busy`.
use crate::app::TICK;
use crate::gfx::Trans;
use crate::Renderer;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    /// the view travels in this direction
    Slide(f32, f32),
    /// closes around the old place of whoever is looked at, opens around the new one
    Iris,
    Swirl,
}
impl How {
    fn len(self) -> f32 {
        match self {
            How::Slide(..) => 0.42,
            How::Iris => 0.8,
            How::Swirl => 0.85,
        }
    }
}

#[derive(Default)]
pub struct Cut {
    now: Option<(How, f32)>,
    snap: bool,
    /// on the screen: where the middle was last, and where it was when the cut began
    at: Option<(f32, f32)>,
    from: Option<(f32, f32)>,
}
impl Cut {
    pub fn start(&mut self, h: How) {
        self.now = Some((h, 0.0));
        self.from = self.at;
        self.snap = true;
    }
    pub fn busy(&self) -> bool {
        self.now.is_some()
    }
    pub fn tick(&mut self) {
        if let Some((h, t)) = &mut self.now {
            *t += TICK;
            if *t >= h.len() {
                self.now = None;
            }
        }
    }
    /// Once per frame, with the camera already set. `x`, `y`: middle of the iris in the world.
    pub fn draw(&mut self, g: &mut Renderer, x: f32, y: f32) -> Trans {
        if std::mem::take(&mut self.snap) {
            g.snapshot();
        }
        self.look((x - g.cam.0, y - g.cam.1))
    }
    fn look(&mut self, at: (f32, f32)) -> Trans {
        self.at = Some(at);
        let Some((h, t)) = self.now else { return Trans::None };
        let u = t / h.len();
        match h {
            How::Slide(x, y) => Trans::Slide(u * u * (3.0 - 2.0 * u), x, y),
            How::Iris if u < 0.48 => {
                let (x, y) = self.from.unwrap_or(at);
                Trans::Iris(-(1.0 - u / 0.48).max(0.0001), x, y)
            }
            How::Iris => Trans::Iris(((u - 0.52) / 0.48).clamp(0.0, 1.0), at.0, at.1),
            How::Swirl => Trans::Swirl(u),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iris_closes_on_the_old_place_and_opens_on_the_new() {
        let mut c = Cut::default();
        assert_eq!(c.look((10.0, 20.0)), Trans::None);
        c.start(How::Iris);
        assert_eq!(c.look((90.0, 80.0)), Trans::Iris(-1.0, 10.0, 20.0));
        let (mut n, mut last) = (0, Trans::None);
        while c.busy() {
            last = c.look((90.0, 80.0));
            c.tick();
            n += 1;
        }
        assert!((47..=49).contains(&n), "{n} steps");
        assert!(matches!(last, Trans::Iris(t, 90.0, 80.0) if t > 0.9), "{last:?}");
        assert_eq!(c.look((90.0, 80.0)), Trans::None);
    }
}
