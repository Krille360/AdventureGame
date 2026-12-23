# Eldoria in Rust

The game rewritten from the ground up as an ordinary desktop program for **Windows and Linux**. No browser, no engine, and no libraries: every line that opens the window, draws, sculpts, moves cloth or makes a sound is in this repository. `Cargo.toml` has no outside dependencies.

![Lightholm](docs/rust-town.jpg)

This is the first playable part, not the whole game. [PORT.md](PORT.md) lists what has moved and what has not. The complete JavaScript version is on the `eldoria-3` branch, and its source stays in `src/` here as the original to port from. [Its own documentation](docs/javascript-version.md) is kept too.

## Run it

You need Rust 1.87 or later and a graphics card with OpenGL 3.3.

**Windows:** install Rust from [rustup.rs](https://rustup.rs), then

```sh
cargo run --release
```

**Arch Linux:**

```sh
sudo pacman -S --needed rust libx11 libxi libglvnd mesa alsa-lib
cargo run --release
```

Other distributions need the same libraries under their own names. They are looked up when the game starts, so no development packages are needed to build. Under Wayland the game runs through XWayland (`xorg-xwayland`), which most desktops already start.

The finished program is a single file, `target/release/eldoria` or `eldoria.exe`. It carries its fonts, shaders and sounds inside and can be moved anywhere.

Heroes and settings are saved in `%APPDATA%\Eldoria` on Windows and `~/.local/share/eldoria` on Linux. If the game stops with an error, the reason is in `crash.txt` in the same folder.

## Controls

| Key | |
| --- | --- |
| `W A S D`, mouse | walk and look |
| `Shift` / `Space` / `F` | run / jump / roll |
| Left button | strike: three cuts for the swordsman, bolts for the mage |
| Right button | guard. Raise it at the last moment and nothing gets through |
| `Z` `X` `C` | skills |
| `H` | healing potion |
| `E` | talk, read, open |
| `M` | map |
| Wheel | camera distance |
| `F11` / `Esc` | full screen / rest |

If the game runs slowly, lower **Sharpness** in the settings: it draws the picture in fewer points.

![A conversation with Mira](docs/rust-mira.jpg)

![Storm over the goblin camp](docs/rust-storm.jpg)

## How it is built

- `engine/` (`ink`) knows nothing about Eldoria.
  - `platform/` talks to Win32 or X11 directly: window, OpenGL, raw mouse, sound.
  - `sculpt.rs` turns distance formulas into triangles. A body is one formula. A garment is the same formula a little farther out, cut where the cloth ends, so there are no seams between body parts and clothes follow the body exactly.
  - `render.rs` and `shaders/` draw shadows, light in two tones, sky and water, and lay the ink lines from depth, direction and part.
  - `paint.rs`, `font.rs`, `ui.rs` and `audio.rs` draw faces and letters, read TrueType, build menus and mix sound.
- `game/` is Eldoria.
  - `actors/` holds bones, bodies, faces, hair, outfits, movements, and the cloth and hair that hang by their own weight.
  - `world/` holds the continent. `data.rs` and `actors/clips.rs` are written by `node tools/export.mjs` from the JavaScript original.
  - `play/` holds the hero, the monsters, the townsfolk, conversations and what is drawn on top.

```sh
cargo test                                           # maths, shapes, saves, and that the ground is where it was
cargo run --release -- --view out.ppm 0 40 3.14 11   # a picture of a place: x z direction hour
cargo run --release -- --lab out.ppm o=0,1,2 view=bust yaw=0.4   # figures on a workbench
cargo run --release -- --demo script.txt             # play by itself from a list of instructions
```

The fonts are M PLUS Rounded 1c, Chakra Petch and RocknRoll One, all under the SIL Open Font License.
