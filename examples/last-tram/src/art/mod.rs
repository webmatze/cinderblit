//! All pictures, painted when the game starts.
pub mod people;
pub mod street;
pub mod things;

use cinderblit::canvas::*;
use cinderblit::{AtlasBuilder, Canvas};

pub const INK: Rgb = rgb(0x120c1e);

/// Outline, then inflate for lighting.
pub fn finish(c: &Canvas) -> Canvas {
    c.finish(INK, 0.3, 3.5, 1.4)
}

pub fn build() -> AtlasBuilder {
    let mut a = AtlasBuilder::new();
    cinderblit::fx::sprites(&mut a);
    street::build(&mut a);
    things::build(&mut a);
    people::build(&mut a);
    a
}
