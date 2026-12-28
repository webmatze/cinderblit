//! Cinderblit: a small 2D pixel-art engine.
//!
//! * `gfx`    deferred 2D renderer: albedo/normal/height G-buffer, dynamic lights with
//!            tile shadows, HDR bloom, screen effects, integer upscaling to any window size
//! * `canvas` CPU pixel canvas used to paint all art at startup, incl. auto normal maps
//! * `audio`  live synth, tracker-style sequencer and mixer (no sample files)
//! * `compose` songs as patterns over chords
//! * `camera` side-scrolling camera with parallax
//! * `app`    window, fixed-step loop, input, headless mode with scripted input
//! * `start`  command line, dev tools (sound export, contact sheets, screenshots), loading
//! * `cut`    transitions between scenes
//! * `fx`     particles, floating text, light flashes, shake and shock waves
//! * `ui`     icons, nine-slice panels, bars, key hints and menu stepping
//! * `options` volumes, shake, CRT and fullscreen, plus numbers of the game
//! * `store`  save files that survive a crash
pub mod app;
pub mod audio;
pub mod camera;
pub mod canvas;
pub mod compose;
pub mod cut;
pub mod font;
pub mod fx;
pub mod gfx;
pub mod input;
pub mod options;
pub mod rng;
pub mod start;
pub mod store;
pub mod synth;
pub mod ui;

pub use audio::Audio;
pub use camera::Camera;
pub use canvas::Canvas;
pub use gfx::{AtlasBuilder, Light, Renderer, Spr, Sprite};
pub use input::Input;
pub use cut::Cut;
pub use options::Options;
pub use rng::Rng;
pub use store::Store;
pub use sdl3;
