<p align="center">
  <img src="assets/eldoria.webp" alt="Eldoria" width="280">
</p>

# Eldoria in Rust

The game rewritten from the ground up as an ordinary desktop program for **Windows and Linux**. No browser, no engine, and no libraries: every line that opens the window, draws, sculpts, moves cloth or makes a sound is in this repository. The game has no outside dependencies. The server has three, for its database and its signatures.

![Lightholm](docs/rust-town.jpg)

It is the whole game: the same continent, towns, people, monsters, dungeons, dragons, classes, skills, shops and menus as the [JavaScript original](https://github.com/Krille360/AdventureGame/tree/36cdded0767fbc81a2a4737d4a9e7f1fb20908bf). [PORT.md](PORT.md) says what differs. The original is not kept here any more, but [its documentation](https://github.com/Krille360/AdventureGame/blob/1c5f077d579f2894654f6ac28ead7a855b9dfd7d/docs/javascript-version.md) can still be read.

## Run it

You need Rust 1.87 or later and a graphics card with a driver for Vulkan 1.3. That is roughly NVIDIA's GTX 900 series and later, AMD's RX 400 series and later and Intel's newer ones, with a driver from 2022 or later.

**Windows:** install Rust from [rustup.rs](https://rustup.rs), then

```sh
cargo run --release
```

**Arch Linux:**

```sh
sudo pacman -S --needed rust libx11 libxi vulkan-icd-loader alsa-lib   # and nvidia-utils, vulkan-radeon or vulkan-intel for the card
cargo run --release
```

Other distributions need the same libraries under their own names. They are looked up when the game starts, so no development packages are needed to build. Under Wayland the game runs through XWayland (`xorg-xwayland`), which most desktops already start.

The finished program is a single file, `target/release/eldoria` or `eldoria.exe`. It carries its fonts, shaders, pictures and sounds inside and can be moved anywhere. On Windows the crest is in the program itself. A program for Linux has no room for a picture, so the game tells the desktop which one is its own the first time it starts, with an `eldoria.desktop` and an icon under `~/.local/share`.

The game starts in fullscreen the first time. Under *Settings*, *Display*, one chooses between a window, borderless and fullscreen, and `F11` changes to the whole screen and back. The next time it starts the way it was: the same choice, the same size and, on Windows, the same place, and filling the desktop if it did. If the screen it was on is gone, it opens where there is one.

Everything is drawn with Vulkan 1.3. There is nothing else to fall back on: without a driver for it the game says so and stops, and the reason stands in the log. With `ELDORIA_VALIDATE=1` Khronos' own layer tells on standard error what is wrong with how Vulkan is used. What the driver works out is kept in `vulkan.cache` among the settings, and thrown away if the game broke right after it had been started or the driver gave up. If that happens, the game says so in a box, the log tells what the card had to say about it, and the next twenty times the card remembers what it was drawing, where the driver can (NVIDIA's).

Settings are saved in `%APPDATA%\Eldoria` on Windows and `~/.local/share/eldoria` on Linux. What happens while one plays is written in `logs/latest.log` where the game is installed, and the time before that in `previous.log`. Now and then it says there how it runs: how long the pictures take, on the processor and on the graphics card, how much is drawn and how much of the card's memory is taken, and at once when a picture took far longer than usual. With *Detailed log* under *Settings*, *Display*, it says so more often, for whoever wants to find out what is slow. What the card does not tell is said not to be known. If the game stops with an error, the reason stands last in it, and in `crash.txt` among the settings. There are no passwords in them.

## Play

Press **Play** on the title page, log in with your GLic account and choose a server. The computer remembers you after that. Started from a launcher that says who you are, you are logged in already. Heroes and the world they share are saved on the server, so you can log in on any computer. Everybody who lives there, townsfolk and monsters alike, is moved by the server, and is the same for all. Eldoria is always played on a server.

To run a server, on Windows or Linux, make one in GLic and put its `server-identity.json` and `server-private.pem` in the server's folder:

```sh
cargo run --release -p eldoria-server
```

It keeps everything in a file of SQLite, or in MySQL or MariaDB, is run from a page in the browser, and lets in only games of its own version. [docs/server.md](docs/server.md) has the manager, updates, settings, ports, and what is shared between players. [docs/release.md](docs/release.md) tells how a new version gets to the launcher.

**If you change the code, or have an AI do it, read [AGENTS.md](AGENTS.md) first.** It says what has to stay true about GLic, releases and the server.

## Controls

| Key | |
| --- | --- |
| `W A S D`, mouse | walk and look |
| `Space` / `F` | jump, twice for a flip or to get over a fence / dodge or brace behind a Heavy Knight’s shield for seven seconds |
| `Shift` | held: jog, or gallop. Twice while `W` is down: sprint. `Shift` again, or letting go of `W`, stops the sprint. Points in agility make the sprint faster and longer, and leave the jog alone. Out of breath one walks, until one strikes `Shift` anew |
| Left and right button | attack and second skill. Heavy Knights always have shield block on the right button |
| `Z` `X` `H` `R` `G` `V` `T` `Q`, `F1`–`F7` | whatever one has laid there under `N`: a mage has a tome for it, and everybody else has abilities |
| `E` / `O` | talk, read, carve, gather / chop, fish, second choice |
| `Ctrl` | talk, for as long as it is held: to those near you, to your party, and to whoever you look at |
| `L` | building: a house of one's own, a palisade, a gate, a well, a lantern post. `R` turns it, `E` marks it out |
| `C` | crafting: everything that needs no workbench. Kits, what is cooked over a fire, and potions for alchemists. Pack up a tent within two hours |
| `1`–`9` / `0` | use what lies there / umbrella. In the bag, drag things to these nine places, or `Shift` and click for the lowest free one. What lies there lies nowhere else |
| `Y` / `U` | horse / first or third person |
| `I` `K` `N` `B` `J` `P` `M` | stats, skills, tome or abilities, bag with everything one wears and holds, quests, party, map |
| `Alt` | held: look around without turning. Without it the eyes turn first, then the head, and then the body and the way one walks |
| Wheel | camera distance |
| `F11` / `Esc` | the whole screen and back / menu |
| `Enter` / `Tab` | chat / who is here |

New heroes start independent. Each guild has a house of its own in every town, and one joins at the desk there, or with Rook in Cinderhollow. The Adventure Guild has notes about what is wrong in the world just now, and ranks. The Merchant Guild pays better prices and knows what is wanted where. Both buy a wider range of goods than street vendors. Upstairs sits the master of that town, and whoever has finished a quest of rank S gets the last letter there.

Every town has an inn with four rooms. One rents a room at the desk, gets the key to it and is shown the way, and can go in and out and let in whom one likes until the time is up.

Coaches with a cloth in red and white go between the towns all day. They stop by the posts with a horseshoe outside of the gates, and any inn knows when the next one leaves. `E` beside one buys a seat, and `E` takes one down again. Whatever lives by the road comes for a coach as it comes for any other wagon.

Hold `Ctrl` and say something. Players near you hear it from where you stand, and your party wherever they are. Look at somebody who lives there, say "Hi!" or "Where do I find Khazrun?", and they answer, on a page and with the way on your map. The server listens for them, and nothing of it goes to anybody on the internet or is kept. It can be written instead, on the same page. Whoever would rather not hold a key chooses **Always open** under **Audio** in the settings: then one looks at somebody and speaks, and goes on talking while the page is open. It can be turned off there as well, and the others made louder or fainter.

Out in the country anybody may build, of wood and stone that one has fetched oneself: `L` shows what there is. Others can lend a hand. A house has the name of a family, and where two families are neighbours a town begins and is named after them.

Every city and town has a training yard with a master who teaches there.

The smiths of every town have the same plain weapons and armour in fourteen tiers, and besides those a few pieces a day that are made in a manner of their own: keen, brutal, swift, flaming, frostbound, stormforged, venomous, thirsting, and for armour reinforced, featherlight, stout, emberwoven, winterborn and thorned. Blacksmiths can forge them, and strong monsters leave some behind. The demonic and the angelic ones lie at the bottom of the two hardest dungeons, and nowhere else.

Walking fast and running cost breath, and running most of all. In the wild, outside the towns, players can strike each other down for good. A duel only knocks the loser out.

If the game runs slowly, press `Esc` and choose **Settings**. The preset **Fastest** or **Low** under **Graphics** changes the most at once, and a lower **Render scale** under **Display** draws the world in fewer points while the words stay sharp. Without shadows, with less grass and with a shorter view distance it gains more. Nothing is lowered by itself unless **Dynamic resolution** is on.

A character one likes can be kept as a preset, with the bookmark in the creator or **Save as preset** beside a hero. Presets follow the account: they are kept on the computer and on the server, and come along to other computers and other servers.

![The creator](docs/rust-creator.jpg)

![Figures, sculpted as one formula each](docs/rust-figures.jpg)

![Creatures of clay, melted together from lumps on bones](docs/rust-monsters.jpg)

![A dragon who did not want visitors](docs/rust-dragon.jpg)

## How it is built

- `engine/` (`ink`) knows nothing about Eldoria.
  - `platform/` talks to Win32 or X11 directly: window, raw mouse, sound.
  - `gl.rs` is what everything that is drawn goes through, and `gl/vulkan/` does it. The shaders are written in GLSL in `shaders/` and translated beforehand.
  - `sculpt.rs` turns distance formulas into triangles. A body is one formula. A garment is the same formula a little farther out, cut where the cloth ends, so there are no seams between body parts and clothes follow the body exactly.
  - `render.rs` and `shaders/` draw shadows, light in two tones, sky and water, and lay the ink lines from depth, direction and part.
  - `paint.rs`, `font.rs`, `ui.rs` and `audio.rs` draw faces and letters, read TrueType, build menus and mix sound.
- `lore/` holds the tables and the rules: what things cost, what monsters are worth, and what a hero can have done. The game plays by them and the server checks by them.
- `net/` (`wire`) is what the game and the server say to each other, and `server/` is the server with its manager.
- `game/` is Eldoria.
  - `actors/` holds bones, bodies, faces, hair, outfits, movements, and the cloth and hair that hang by their own weight.
  - `world/` holds the continent and everything built on it. `assets/*.bin`, `lore/src/lands.rs`, `lore/src/data.rs` and `actors/clips.rs` began as a copy of the JavaScript original, made by [scripts](https://github.com/Krille360/AdventureGame/tree/1c5f077d579f2894654f6ac28ead7a855b9dfd7d/tools) that are gone from here, and are changed by hand.
  - `play/` holds the rules: fighters and their skills, monsters, dragons, townsfolk, law, party, trade, crafts, dungeons, and the pages and HUD on top.
  - `lobby.rs` is the list of heroes and the creator, `app/cover.rs` the title page and what one sees while something loads, and `app.rs` holds it all together.

The crest and the painting on the title page are made ready by `python3 tools/logo.py LOGO.png PAINTING.png`, which writes `eldoria.ico`, `logo.jpg` and `title.jpg` in `game/assets/`. `engine/dress.rs` puts the icon and the names in the Windows programs while they are built. What is known of Vulkan is written by `python3 tools/vulkan.py` from Khronos' own header.

```sh
cargo test --workspace                               # maths, shapes, saves, and that the ground is where it was
cargo run --release -- --view out.ppm 0 40 3.14 11   # a picture of a place: x z direction hour
cargo run --release -- --lab out.ppm o=0,1,2 view=bust yaw=0.4   # figures on a workbench
cargo run --release -- --demo script.txt             # play by itself from a list of instructions
```

The fonts are M PLUS Rounded 1c, Chakra Petch and RocknRoll One, all under the SIL Open Font License.
