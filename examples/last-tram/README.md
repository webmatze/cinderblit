# Last Tram Home

![Two players in a street fight outside a neon club](../../docs/last-tram.webp)

23:58, Mole 9. The last tram of line 13 does not stop for you. Six stops to walk, five gangs in between, and at the depot a word with the man in the peaked cap.

A side-scrolling brawler with shops, for one or two players. It is an example game for the [Cinderblit](../../README.md) engine. Every picture, tune and sound is made by code at startup.

```bash
cargo run --release -p last-tram      # needs Rust and SDL3 (macOS: brew install sdl3)
```

- **Fight** with fists, kicks, pipes, bats, bottles, crates, tires, or with whoever is lying on the ground.
- **Eat and read.** Beaten foes drop coins. Food heals and makes you stronger for good, books teach new moves.
- **Lose** and you wake up at the last stop with half your money.
- The game saves at every stop and after every visit to a shop.

## Controls

| | Player 1 | Player 2 | Gamepad |
|---|---|---|---|
| Move | `WASD` | arrows | stick, d-pad |
| Punch, grab, buy | `J` / `F` | `.` | X |
| Kick, throw, leave | `K` / `G` | `/` | Y / B |
| Jump | `Space` / `L` | right `Shift` | A |
| Run | left `Shift`, or tap twice | right `Ctrl`, or tap twice | RB / LB |
| Enter a shop | up, at the door | up | up |
| Pause | `Esc` / `P` | | Start |
| Fullscreen | `F11` | | |

Alone, arrows with `X` and `C` work as well. The first gamepad is player 1, the second one player 2. Not yet tried with real pads.

## Tools

```bash
cargo test --release -p last-tram
./target/release/last-tram prove 1 12        # bots play 12 games from start to end
./target/release/last-tram prove 1 8 two     # the same with two players
./target/release/last-tram wav out/          # export music and sounds
./target/release/last-tram shots 1280x800 "stage 1; wait 220; shot a.png"
```

Streets, gangs, shops and prices are tables in `src/content.rs`. Saves: `~/.local/share/last-tram` (or `$LAST_TRAM_DIR`).
