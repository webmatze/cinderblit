# Cinderblit

A small 2D pixel-art engine in Rust, on SDL3 and OpenGL 3.3. It comes without asset files: games paint their sprites and synthesize their music and sounds in code when they start.

![Last Tram Home, a street brawler made with Cinderblit](docs/last-tram.webp)

- **Light.** Sprites get normals and height from their shape, so moving lights model them. Tile shadows, bloom, shock waves, CRT look, whole-number upscaling to any window size.
- **Sound.** Live synth, songs written as text patterns, layers that join when a fight starts, sound effects from short recipes.
- **The rest of a game.** Fixed 60 Hz steps on any display, keyboard and two gamepads, camera with parallax, particles, scene transitions, menus and bars, options, save files that survive a crash.
- **Tools.** Screenshots from a script without a window, contact sheets of the art, music and sounds as `.wav`.

It is young: the API will change, and it was made for the needs of two games.

## Try it

You need Rust and SDL3 (Arch: `sudo pacman -S rust sdl3`, macOS: `brew install rust sdl3`).

```bash
cargo run --release --example hello     # walk through the dark, collect coins
cargo run --release -p last-tram        # a complete game, for one or two
```

[`examples/hello.rs`](examples/hello.rs) is the best place to start reading: one file with art, sound, music, light and particles. [Last Tram Home](examples/last-tram/README.md) shows how a bigger game is put together.

## Use it in your game

```toml
[dependencies]
cinderblit = { git = "https://github.com/webmatze/cinderblit" }
```

A game is a type with three methods:

```rust
impl cinderblit::app::Game for MyGame {
    fn tick(&mut self, i: &Input, a: &Audio) { /* rules, exactly 60 times per second */ }
    fn draw(&mut self, r: &mut Renderer) { /* queue sprites and lights, change no rules */ }
    fn quit(&self) -> bool { self.done }
}
```

1. Describe what the game is made of in a `start::Parts`: functions that return the art, the sounds and the songs, and the names of the actions.
2. Give each action one bit and map keys and buttons to it in `input::Bindings`.
3. Call `Parts::tool` with the command line, which handles the tools below, then `Parts::run`, which opens the window and plays.

Sprites are found by name (`r.spr("hero")`) and go into one of four layers:

| | |
|---|---|
| `r.world(key, …)` | lit by the lights, sorted by `key`, usually the y of the feet |
| `r.glow(…)` | added on top, not lit |
| `r.over(…)` | blended on top, not lit |
| `r.ui(…)`, `r.text(…)` | fixed to the screen |

| Module | |
|---|---|
| `app`, `start` | window, main loop, command line and tools |
| `gfx`, `canvas`, `font` | renderer, painting sprites, text |
| `synth`, `compose`, `audio` | instruments and sound effects, songs, mixer |
| `fx`, `cut`, `camera` | particles and shake, scene transitions, scrolling |
| `ui`, `input`, `options`, `store` | menus, controls, settings, save files |

`cargo doc --open` has the details.

## Tools for every game

```bash
hello shots 1280x720 "wait 30; hold right+up 20; shot a.png"    # play a script, save pictures
hello sheet art.png 4 800 hero coin                             # sprites whose names start like this
hello wav out/                                                  # music and sounds, with levels
```

Any other word in a script goes to `Game::command`, for jumping to a level, say. The same script gives the same pictures as long as the game draws its random numbers from a fixed seed, so comparing screenshots from before and after a change finds mistakes.

## What is missing

Loading images and sound files, mouse and text input, letters beyond ASCII in the font, collision, sprite atlases above 2048 x 2048. Real gamepads and Windows are untested.

```bash
cargo test --workspace
```

## License

Your choice of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). Contributions are taken under the same terms.
