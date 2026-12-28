//! Camera for worlds that are wider or taller than the view.
//!
//! The game says where to look once per step, the camera glides there and stays inside the world.
//! It works on centres, so the size of the window only matters when drawing.

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// point in the middle of the view
    pub x: f32,
    pub y: f32,
    /// share of the way covered per step, 1 = no smoothing
    pub ease: f32,
}

impl Camera {
    pub fn new(x: f32, y: f32) -> Camera {
        Camera { x, y, ease: 0.09 }
    }
    /// Cut to a point, without gliding.
    pub fn jump(&mut self, x: f32, y: f32) {
        (self.x, self.y) = (x, y);
    }
    pub fn follow(&mut self, x: f32, y: f32) {
        self.x += (x - self.x) * self.ease;
        self.y += (y - self.y) * self.ease;
    }
    /// Top-left corner for `Renderer::cam`. `world` is x0, y0, x1, y1; a side shorter than the
    /// view is centred.
    pub fn corner(&self, view: (f32, f32), world: (f32, f32, f32, f32)) -> (f32, f32) {
        let fit = |c: f32, v: f32, a: f32, b: f32| if b - a <= v { (a + b - v) / 2.0 } else { (c - v / 2.0).clamp(a, b - v) };
        (fit(self.x, view.0, world.0, world.2).round(), fit(self.y, view.1, world.1, world.3).round())
    }
}

/// World x at which to draw something of a layer that scrolls at `k` times the camera speed:
/// 1 = part of the world, 0 = glued to the screen.
pub fn parallax(x: f32, cam_x: f32, k: f32) -> f32 {
    (x + cam_x * (1.0 - k)).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_inside_the_world() {
        let w = (0.0, 0.0, 1000.0, 200.0);
        let at = |x: f32| Camera::new(x, 100.0).corner((400.0, 240.0), w);
        assert_eq!(at(-50.0), (0.0, -20.0));
        assert_eq!(at(500.0), (300.0, -20.0));
        assert_eq!(at(5000.0), (600.0, -20.0));
    }
    #[test]
    fn glides_and_arrives() {
        let mut c = Camera::new(0.0, 0.0);
        c.follow(100.0, 0.0);
        assert!(c.x > 0.0 && c.x < 100.0);
        for _ in 0..200 {
            c.follow(100.0, 0.0);
        }
        assert!((c.x - 100.0).abs() < 0.1);
    }
    #[test]
    fn parallax_layers() {
        assert_eq!(parallax(10.0, 200.0, 1.0), 10.0);
        assert_eq!(parallax(10.0, 200.0, 0.0), 210.0);
    }
}
