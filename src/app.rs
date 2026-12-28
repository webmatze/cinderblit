//! Window, fixed 60 Hz loop and headless runner.
use crate::audio::{Audio, Mixer};
use crate::gfx::{AtlasBuilder, Renderer};
use crate::input::{Bindings, Input, InputState};
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback};
use sdl3::event::{Event, WindowEvent};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const TICK: f32 = 1.0 / 60.0;

/// Turns uneven frame times into fixed steps.
///
/// Around 60 Hz one frame should be one step, or timer jitter shows as judder. So frames close to a
/// step count as one, and what that skips is remembered: jitter cancels out, a display that really
/// runs at another rate (59 or 70 Hz) adds up and is paid back.
#[derive(Default)]
struct Clock {
    acc: f32,
    /// real time minus counted time
    owed: f32,
}
impl Clock {
    /// Steps to run for a frame that took `dt` seconds.
    fn frame(&mut self, dt: f32) -> u32 {
        let mut t = dt;
        if (dt - TICK).abs() < 0.0025 {
            // forgetting a little keeps 59.94 Hz smooth forever, at 0.1 % off
            self.owed = self.owed * 0.99 + dt - TICK;
            t = TICK;
            if self.owed.abs() > TICK * 0.5 {
                t += self.owed;
                self.owed = 0.0;
            }
        }
        self.acc = (self.acc + t).min(TICK * 5.0);
        let mut n = 0;
        while self.acc >= TICK * 0.999 {
            self.acc = (self.acc - TICK).max(0.0);
            n += 1;
        }
        n
    }
}

pub trait Game {
    /// Advance exactly one 60 Hz step.
    fn tick(&mut self, i: &Input, a: &Audio);
    /// Queue draws. Must not change game state.
    fn draw(&mut self, r: &mut Renderer);
    fn quit(&self) -> bool;
    /// Fullscreen wish, polled every frame.
    fn fullscreen(&self) -> bool {
        false
    }
    fn focus_lost(&mut self) {}
    /// The window is about to go away, whoever asked for it. Not called after a headless script.
    fn closing(&mut self) {}
    fn using_pad(&mut self, _: bool) {}
    /// Debug command from a headless script.
    fn command(&mut self, _: &str) {}
}

/// The open output. sdl3 0.23 frees a stream's callback before it stops the stream, so the audio
/// thread would play freed memory on the way out: fade, keep the callback, let SDL close the stream.
struct Sound<'a>(Option<(AudioStreamWithCallback<Cb>, sdl3::AudioSubsystem)>, &'a Audio);
impl Drop for Sound<'_> {
    fn drop(&mut self) {
        if let Some((s, au)) = self.0.take() {
            self.1.bye();
            std::thread::sleep(std::time::Duration::from_millis(90));
            let _ = s.pause();
            std::mem::forget(s);
            drop(au);
        }
    }
}

pub enum Step {
    Wait(u32),
    Hold(u32, u32),
    Shot(String),
    Cmd(String),
}

pub struct Cfg {
    pub title: String,
    pub app_id: String,
    pub win: (u32, u32),
    pub min_view: (i32, i32),
    pub bindings: Bindings,
    pub fullscreen: bool,
    /// Some = no visible window, run this script and exit
    pub script: Option<Vec<Step>>,
}

struct Cb(Arc<Mutex<Mixer>>, Vec<f32>);
impl AudioCallback<f32> for Cb {
    fn callback(&mut self, s: &mut AudioStream, n: i32) {
        self.1.resize((n.max(0) as usize).div_ceil(2) * 2, 0.0);
        if let Ok(mut m) = self.0.lock() {
            m.render(&mut self.1);
        }
        let _ = s.put_data_f32(&self.1);
    }
}

/// Place of a gamepad in the order they were plugged in.
fn nth(v: &[sdl3::gamepad::Gamepad], which: sdl3::joystick::JoystickId) -> usize {
    v.iter().position(|g| g.id().is_ok_and(|i| i == which)).unwrap_or(0)
}

pub fn run<G: Game>(cfg: Cfg, atlas: AtlasBuilder, audio: Audio, make: impl FnOnce(&Renderer) -> G) -> Result<(), String> {
    let headless = cfg.script.is_some();
    if headless {
        if cfg!(target_os = "macos") {
            // no offscreen OpenGL here: a hidden window of an app without dock icon does it
            sdl3::hint::set("SDL_MAC_BACKGROUND_APP", "1");
        } else {
            std::env::set_var("SDL_VIDEODRIVER", "offscreen");
        }
    }
    let e = |x: sdl3::Error| x.to_string();
    sdl3::hint::set("SDL_APP_ID", &cfg.app_id);
    sdl3::hint::set("SDL_VIDEO_WAYLAND_ALLOW_LIBDECOR", "0");
    let sdl = sdl3::init().map_err(e)?;
    let video = sdl.video().map_err(e)?;
    let at = video.gl_attr();
    at.set_context_profile(sdl3::video::GLProfile::Core);
    at.set_context_version(3, 3);
    at.set_double_buffer(true);
    let mut b = video.window(&cfg.title, cfg.win.0, cfg.win.1);
    b.opengl().position_centered();
    if headless {
        b.hidden();
    } else {
        b.resizable().high_pixel_density();
    }
    let mut win = b.build().map_err(|x| x.to_string())?;
    let _ctx = win.gl_create_context().map_err(e)?;
    let gl = unsafe {
        glow::Context::from_loader_function(|s| video.gl_get_proc_address(s).map(|f| f as *const _).unwrap_or(std::ptr::null()))
    };
    let mut r = Renderer::new(gl, atlas, cfg.min_view, headless);
    let sz = win.size_in_pixels();
    r.resize(sz.0 as i32, sz.1 as i32);
    let mut game = make(&r);
    let mut inp = InputState::default();

    if let Some(script) = cfg.script {
        for s in script {
            match s {
                Step::Wait(n) => {
                    for _ in 0..n {
                        let i = inp.tick(&cfg.bindings);
                        game.tick(&i, &audio);
                    }
                }
                Step::Hold(bits, n) => {
                    inp.script = bits;
                    for _ in 0..n {
                        let i = inp.tick(&cfg.bindings);
                        game.tick(&i, &audio);
                    }
                    inp.script = 0;
                    let i = inp.tick(&cfg.bindings);
                    game.tick(&i, &audio);
                }
                Step::Shot(p) => {
                    game.draw(&mut r);
                    r.flush();
                    r.capture(&p);
                    println!("shot {p}");
                }
                Step::Cmd(c) => {
                    // drawing first lets transitions snapshot a real frame
                    game.draw(&mut r);
                    r.flush();
                    game.command(&c)
                }
            }
        }
        return Ok(());
    }

    let _sound = Sound(match sdl.audio() {
        Ok(au) => {
            let spec = AudioSpec { freq: Some(48000), channels: Some(2), format: Some(AudioFormat::f32_sys()) };
            match au.open_playback_stream(&spec, Cb(audio.mx.clone(), vec![])) {
                Ok(s) => {
                    let _ = s.resume();
                    Some((s, au))
                }
                Err(x) => {
                    eprintln!("no audio: {x}");
                    None
                }
            }
        }
        Err(x) => {
            eprintln!("no audio: {x}");
            None
        }
    }, &audio);
    let pads = sdl.gamepad().ok();
    let mut open_pads = vec![];
    let vsync = win.subsystem().gl_set_swap_interval(sdl3::video::SwapInterval::VSync).is_ok();
    sdl.mouse().show_cursor(false);
    let mut ev = sdl.event_pump().map_err(e)?;
    let mut last = Instant::now();
    let mut clock = Clock::default();
    let mut full = false;
    if cfg.fullscreen {
        full = win.set_fullscreen(true).is_ok();
    }
    'main: loop {
        for e in ev.poll_iter() {
            match e {
                Event::Quit { .. } => break 'main,
                Event::KeyDown { scancode: Some(k), repeat: false, .. } => inp.key(&cfg.bindings, k, true),
                Event::KeyUp { scancode: Some(k), .. } => inp.key(&cfg.bindings, k, false),
                Event::GamepadAdded { which, .. } => {
                    if let Some(p) = &pads {
                        if let Ok(g) = p.open(which) {
                            open_pads.push(g);
                        }
                    }
                }
                Event::GamepadRemoved { which, .. } => {
                    open_pads.retain(|g: &sdl3::gamepad::Gamepad| g.id().is_ok_and(|i| i != which));
                    inp.release_all();
                    game.focus_lost();
                }
                Event::GamepadButtonDown { which, button, .. } => inp.pad(&cfg.bindings, nth(&open_pads, which), button, true),
                Event::GamepadButtonUp { which, button, .. } => inp.pad(&cfg.bindings, nth(&open_pads, which), button, false),
                Event::GamepadAxisMotion { which, axis, value, .. } => inp.axis(nth(&open_pads, which), axis, value),
                Event::Window { win_event, .. } => match win_event {
                    WindowEvent::FocusLost => {
                        inp.release_all();
                        game.focus_lost();
                    }
                    WindowEvent::CloseRequested => break 'main,
                    _ => {}
                },
                _ => {}
            }
        }
        let sz = win.size_in_pixels();
        r.resize(sz.0 as i32, sz.1 as i32);
        let now = Instant::now();
        let steps = clock.frame((now - last).as_secs_f32());
        last = now;
        game.using_pad(inp.using_pad);
        for _ in 0..steps {
            let i = inp.tick(&cfg.bindings);
            game.tick(&i, &audio);
        }
        if game.quit() {
            break;
        }
        if game.fullscreen() != full {
            full = !full;
            let _ = win.set_fullscreen(full);
        }
        game.draw(&mut r);
        r.flush();
        win.gl_swap_window();
        if !vsync {
            std::thread::sleep(Duration::from_secs_f32((TICK - now.elapsed().as_secs_f32()).max(0.0)));
        }
    }
    game.closing();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steps per second at `hz`, frame times off by up to `jitter` seconds.
    fn speed(hz: f32, jitter: f32) -> f32 {
        let mut r = crate::Rng::new(1);
        let mut c = Clock::default();
        let (mut t, mut n) = (0.0f64, 0);
        let mut late = 0.0;
        while t < 120.0 {
            // a late frame makes the next one short, as with vsync
            let l = r.fr(0.0, jitter);
            let dt = 1.0 / hz + l - late;
            late = l;
            t += dt as f64;
            n += c.frame(dt);
        }
        n as f32 / t as f32
    }

    #[test]
    fn same_speed_on_every_display() {
        for hz in [30.0, 50.0, 55.0, 58.0, 59.0, 59.94, 60.0, 61.0, 62.0, 65.0, 68.0, 70.0, 72.0, 75.0, 90.0, 120.0, 144.0, 165.0, 240.0] {
            for jitter in [0.0, 0.001, 0.003] {
                let s = speed(hz, jitter);
                assert!((s / 60.0 - 1.0).abs() < 0.01, "{hz} Hz, jitter {jitter}: {s} steps per second");
            }
        }
    }
    #[test]
    fn one_step_per_frame_around_60_hz() {
        for hz in [59.94, 60.0] {
            let mut r = crate::Rng::new(2);
            let mut c = Clock::default();
            let mut late = 0.0;
            for k in 0..60 * 60 * 10 {
                let l = r.fr(0.0, 0.002);
                assert_eq!(c.frame(1.0 / hz + l - late), 1, "{hz} Hz, frame {k}");
                late = l;
            }
        }
    }
    #[test]
    fn a_long_pause_is_not_caught_up() {
        assert_eq!(Clock::default().frame(3.0), 5);
    }
}
