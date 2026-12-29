# For anybody who changes this repository, people and AI alike

Read this before you change anything about accounts, servers or releases. Two rules come before all others:

1. **Everybody who plays online is logged in through GLic.** There is no other way in, and nobody makes one.
2. **A release is made by a tag, in the form GLic's launcher can read.** Nothing is uploaded by hand under other names.

The details are in [docs/glic.md](docs/glic.md) (what is said between the game, the server and GLic), [docs/release.md](docs/release.md) (releases) and [docs/server.md](docs/server.md) (running a server). When you change something that is described there, change the description in the same commit.

## What is where

| | |
| --- | --- |
| `engine/` | window, drawing, sound. Knows nothing about the game |
| `lore/` | tables and rules. Both the game and the server go by them, and the server uses them to check the game |
| `net/` | the messages between game and server, GLic, HTTPS, signatures, who is logged in |
| `server/` | the server, its database, its manager and its console. `hub.rs` decides, and the thread `world` moves everybody who lives there |
| `game/` | the game. Nearly all of it is a library, which the server has inside it to move the world by. `main.rs` only starts it |
| `pelican/` | the egg that runs the server in Pelican |

The game began in JavaScript. That version is [in the history](https://github.com/Krille360/AdventureGame/tree/1c5f077d579f2894654f6ac28ead7a855b9dfd7d) and not here any more. `PORT.md` tells how the two differ. The tables, places and movements that came over from it are changed by hand now.

## GLic

- **Must:** go by GLic's own guide, *Utveckla produkter med GLic*, and its `AuthModels.cs`. They are the owner's and not in this repository. [docs/glic.md](docs/glic.md) says which day's it is written after. When the owner has newer ones, compare all of it and change it together: `docs/glic.md`, `net/src/glic.rs`, `server/src/guild.rs`, the egg and `server/examples/glic.rs`. What neither of them says is not made up: ask, or write in `docs/glic.md` that it has not been seen.
- GLic is at `https://glic.natverkstjanst.se`, and the game is called `adventuregame` there. What it answers without a login may be looked at (`/v1/auth/jwks`, `/v1/servers/official?product=adventuregame`, `/v1/store/products`). Never make accounts, tickets or heartbeats there to try something out: use the small one, and say that it was the small one.
- **Must:** log in, make accounts, get tickets and list servers through GLic only (`net/src/glic.rs`, `net/src/purse.rs`). The server lets somebody in only after GLic has said yes to their ticket (`server/src/guild.rs`, `Hub::guest`).
- **Must:** know a player by their account's number at GLic. The gamertag is for people to read and can change.
- **Must:** send the names of fields and sign the texts exactly as in [docs/glic.md](docs/glic.md). One sign too many, and GLic refuses everything.
- **Must:** send away those who are missing from `licensedAccounts` when a heartbeat is answered with `ok`. If GLic does not answer, those who are inside stay and nobody new gets in.
- **Must:** check everything in a receipt: the signature, the time, the server, the number, the product and that it says whose account it is.
- **Must:** let what is on the screen stay when GLic does not answer. A list is never emptied because of the network, and nothing is asked again and again without a pause: GLic answers `429`.
- **Must:** call a server what GLic calls it, unless whoever runs it has decided something else. The order stands in [docs/glic.md](docs/glic.md#what-the-server-is-called).
- **Must:** use a server's key for one running server only. A copy of a server's folder needs an identity of its own, or GLic answers `server_key_in_use`.
- **Never:** accounts or passwords of the server's own, a way in for guests, a switch that turns GLic off, or a "test mode" in the program itself. To test, use the small GLic in `server/examples/glic.rs`, and keep it in step with the real one.
- **Never:** let the server see or store a password or an e-mail address, or write a token, a ticket, a key or a password in a log.
- **Never:** send a log to GLic (`/v1/logs/…`) unless the player has seen it and said yes to that very one. It becomes an issue in this repository, for everybody to read. `userConsented` is never `true` by itself, by a setting or because somebody said yes the last time.
- **Never:** tell GLic of an address on a private network in a security report (`/v1/security/report`).
- **Never:** put `server-private.pem`, `server-identity.json`, `login.txt`, `manager.txt`, `server.txt` or a database in the repository, a release or a test. The repository is public.
- **Never:** speak plain `http` to anything but a private network. `net/src/web.rs` sees to that; do not work around it.
- **Must:** get a server's program, identity and key from GLic in the egg, with an install token the first time and the server's own signature after that (`bootstrap-install`, then `update-download`). An update never touches the identity or the key. Never a way to install without a token, and never a key in the egg, an image or the repository.
- **Must:** take only an `accessToken` from the launcher, out of the file it points to with `GLIC_AUTH_ACCESS_TOKEN_FILE` and [as written](docs/glic.md#logged-in-by-the-launcher), and only for the GLic it came from. The file is only read, and the token is not written down anywhere.
- What one logs in again with (`refreshToken`) is good once. Write the new one down before anything else is done.
- **Must:** play on a server. Playing alone has been taken away: there is no button for it and no hero is read from the computer, and it is not put back unless the owner asks for it. What the code still does without a server is for the scripts of `--demo`, which GitHub Actions uses to try the game out.

## Releases

- The number is `version` in `Cargo.toml`. Raise it in the same change that is released. It has to be higher than every earlier release, **including the old ones with a `v` in front**: look at the list of releases, not only at the file.
- The tag is `client-alpha-X.Y.Z`, `client-beta-X.Y.Z` or `client-X.Y.Z`, with the same number. Nothing else starts a release. Do not make tags or releases called `v…` any more: the launcher does not see them.
- `.github/workflows/release.yml` makes everything else: the release of the game under that tag, the release of the server under `server-…` with the same number, from the same source. Never make the `server-…` tag yourself.
- These names and forms are read by GLic, for the launcher and for Pelican, and are written in the product there. Do not change them unless the owner changes the product as well:
  - `Eldoria-Client-win-x64.zip`, `Eldoria-Client-linux-x64.zip`, with `eldoria.exe` or `eldoria` at the top of the zip
  - `Eldoria-Server-win-x64.zip`, `Eldoria-Server-linux-x64.zip`, with `eldoria-server.exe` or `eldoria-server` at the top
  - alpha is marked as a prerelease, beta and stable are not: GLic takes every prerelease for an alpha
  - the text is short, in English and for players, and ends with `### SHA-256` and one line for each file: ``- `NAME.zip`: `64 hexadecimal digits` ``
- Both systems are always built, and lie in the same release. A release with only one of them is not finished.
- The launcher for Linux installs nothing that a program needs. Do not make the game or the server need something more from the system: see [docs/release.md](docs/release.md#what-a-computer-has-to-have).
- **Ask the owner before you publish, delete or change a release.** They are public, and the launcher hands them out at once.

## What has to stay true

- **Same source, same version.** A game and a server only work together when `wire::build()` is the same in both, and it changes with every change in `engine`, `game`, `lore` or `net`. A change in `server/` alone does not lock anybody out. The server has the game's code in it as well, so both are always built together.
- When the messages in `net/src/lib.rs` change, raise `PROTOCOL`. `Hello` and `Refused` never change.
- **The server does not believe the game.** Everything that gives gold, experience, goods or progress goes through a deed that the server works out again (`lore/src/deeds.rs`). A new way to get something needs a rule there, and a test that a made-up one is refused.
- **The server moves everybody who is not a player.** Monsters, animals, dragons, townsfolk and adventurers are thought for on the server, by the same code as in the game (`game/src/play/online/double.rs`), and the game draws what it is told. Only what [docs/server.md](docs/server.md#how-it-works) names is left to the player's own program. Something new that lives in the world goes the same way, and never gets a mind of its own on a player's computer.
- **Drawn only if it can be seen.** What is outside of the picture, or wholly behind walls and hills, is not drawn, but it is there and casts its shadow (`engine/src/veil.rs`, `Scene::sees`). Something large and flat that is new hides others by itself, if it is a `Still`. Nothing is sent to the card anew for every step one takes.
- **Lamps are lit when it grows dark**, all that can be seen at the same time, however far off they are, and are out by day (`Lamp` in `game/src/world/built.rs`, `Env::dusk`). A lamp indoors is always lit and stays in its room. The glass is `mat::LAMP`, and a lamp that shines without a `Lamp`, or the other way round, is a mistake.
- **The server has no window.** Everything in `game/` that the server runs has to manage without a graphics card, without sound and without `libvulkan`: `ink::gl::is_blind()` says when. Nothing there may hold up the thread or grow with time. `cargo run --release -- --blind 0 0 60` runs it for a minute and says what it cost.
- **Nobody is told where the others are.** No map shows another player or their companions, and the server says nothing of where somebody is who cannot be seen (`Move::unseen`).
- **A party shares all experience.** It is divided on the server (`Hub::deed`, `Hub::fallen`), and the game counts the same way (`Play::earn`), so that nothing has to be put right.
- **Everybody sells what belongs to their trade, and nothing else.** `sells` and `goods` in `lore/src/trade.rs` say what that is, and the server goes by them too. A town without a market has a food stall of its own (`LARDERS` in `lore/src/places.rs`).
- **People are solid.** Nobody walks through anybody, however fast (`game/src/play/steps.rs`).
- **Nothing stands in anything else.** Everything in a town has a plot: its place, how it is turned and how large it is (`game/src/world/plots.rs`). What the old maps put on somebody else's is moved to the nearest place that is free, and whatever is new gets a plot too, or a house is moved into it. The game and the server work it out alike.
- **A house looks at its street.** The door is on the side that is nearest to one. What the old maps turned the wrong way turns round where it stands or goes a few steps (`plots.rs`), and a test says so.
- **Villagers work out of doors.** Whoever in a village has nothing else to do goes out for wood, herbs or stone (`game/src/play/errands.rs`), whether anybody plays or not. A journey is four numbers in the world's books (`errand.83.t`), and everybody works out from them where somebody is. What nobody sees is decided by the server once a second (`rounds`), and what happens near a player happens for real: monsters see them, and they run, or fall. Whoever gets away tells the Guild, and a note about just that hangs on the board (`bounty.104.w`, `l` and `s`: who, by which lair, and which of those who have had that place). Whoever falls is replaced after four days, as everybody in the towns is. No player's program may change those numbers: only the server and its own world do (`wire::world::seen`).
- **Goods come from somewhere.** Nothing appears on a counter by itself. `CROFTS` in `lore/src/goods.rs` says what each village grows, `harvest` puts it in its barn as long as somebody lives there to do it, and those who go out for wood, herbs and stone bring theirs (`bring`). The shops cook, brew and forge by the same recipes as everybody else, out of what they have (`work`, `wares`), and what a smith has on the rack follows from the iron and coal that came in. What is only for their own use never lies on the counter (`trade::sells`), and whoever brings it is paid for it (`takes`). A new thing for sale needs somebody who makes it and something to make it of, and tests say so.
- **Wagons.** Every village and every town has one, with somebody who drives it: those in `PEOPLE` from `haul::DRIVERS` on, in the order of `lore::routes`, and after them only whoever moves into a new house. A journey is a few numbers in the world's books (`cart.12.t`), and where a wagon is follows from them for everybody (`lore/src/wagons.rs`). They only drive where there is a road, stand in line outside of the gates, and never set out if they would run into each other. The server decides what becomes of those nobody sees (`game/src/play/haul.rs`), and near a player monsters come for them. Nothing may stand on their roads: `game/tests/wagons.rs` drives all of them, and finds new ways through the villages when something there has changed (`--ignored`). Trees and boulders keep to `routes::verge`.
- **Houses that people build.** `SITES` in `lore/src/plots.rs` says where there is room for one, found by `game/tests/sites.rs` (`--ignored`), and a test says so if something else comes to stand there. A house in somebody's world is known by its place and by which of its plots it is: never change the order there, and put new ones last within their place. Whether anybody wants to live there, what a house takes and how far it has come is in `lore/src/sites.rs`, as numbers in the world's books (`site.12-0.t`, `w`, `log`, `stone`, and `d` when it is finished), and only the server changes them. Who builds and how is in `game/src/play/masons.rs`: near a player a stroke is only done by somebody who stands there and does it, and otherwise the server decides (`rounds`). What it looks like is in `game/src/world/cottages.rs`, piece by piece in the order it is built, so that nothing is sent to the card again as it grows. Whoever moves in is in `PEOPLE`, after those who drive, two for each plot, and lives nowhere before the house is finished (`masons::here`).
- **Monsters without a home.** Besides those that live in lairs, a few turn up now and then out in the country, of the kinds that live around there, and go their own way (`game/src/play/strays.rs`). Nobody ever sees them come: they turn up behind a hill or somebody's back, more than fifty metres away, and never near houses. A test says so.
- **Houses of the Guild and inns.** `HOUSES` in `lore/src/places.rs` says where they are, `BRANCHES` where the Guild is met, and the server goes by both. They are built and furnished in `game/src/world/houses.rs`, with the furniture one can buy. A test walks in through every door.
- **Stairs are walked.** Nobody is ever moved to a dungeon, between its floors or out of it by a key, a dark picture or a loading page. `lore/src/wells.rs` is the plan of every flight, and the ground, the walls, the picture and the server all go by it. The same stairs stand at both ends, the floor below is read in the background while one goes down (`game/src/play/stairs.rs`), and half way one goes over to the other end without anything on the screen, in the ears or in anybody's hair showing it. `game/tests/stairs.rs` walks all of them, both ways.
- **Three ways to go.** A walk, a jog (`Shift`) and a sprint (`Shift` twice), in `speeds` in `game/src/play/fighter.rs`. Points in agility and everything else that makes a hero quicker for good raise the sprint and how long it lasts, and never the walk or the jog.
- **What one can lies on keys.** Any ability goes on any key but those of the mouse (`Tome::bindings`), and is laid there on one page only (`spells_page` in `game/src/play/panels.rs`): it is a tome for a mage and abilities for everybody else (`Play::book`). The page of quests shows what one has taken on and which one is in focus, and `track` in the books is that.
- **Eyes, head, body.** Somebody who looks aside turns the eyes first, then the head, and the body when the neck goes no farther (`View::steer` in `game/src/play/mod.rs`, `look` in `game/src/actors/anim.rs`). One walks the way the body faces (`View::course`). In a fight the body comes at once. In first person one sees one's own body from the neck down, and never the inside of it.
- **What one carries.** `Save::belt` says what lies on the keys 1 to 9: those are places in the bag, and nothing is shown both there and in the bag. A weapon or an armour that is taken off lies in the bag and leaves `off.w` or `off.a` in the hero's books, by a deed (`strip`), and `growth::dons` is what everybody asks. Each piece of clothing in its colour is a `Cloth` (`game/src/lobby/wardrobe.rs`), what one owns is `closet.top.24.983957` in the books with its quality as the number, and what one set out in stands in the word `closet.first`. A new piece in the creator gets its price there, and a test says so. Whoever takes everything off still has their underwear.
- **Quality and stock.** `lore/src/equipment.rs` says what a tailor or a smith has today, how good it is and what it costs, how much clothes and armour protect against blows, fire and ice, and what a monster leaves behind. The game shows it and the server goes by it. Plate and layers of clothing are never worn at the same time, and a dye never changes the quality.
- **Crafting.** Everything that can be made without a workbench has its place on the page behind `C` (`craft_page` in `game/src/play/panels.rs`), and only there.
- **The page of stats tells the truth.** What stands there is worked out by the same functions as the fights (`Play::figures`, `lore/src/growth.rs`). Whatever new makes a hero stronger, tougher or quicker gets a line there.
- **No gesture or sign that belongs to Nazism or any other hatred, not even by accident.** Nobody holds out one stiff arm with a flat hand, forwards or upwards: whoever waves, points or toasts does it with a bent elbow. A test says so (`nobody_raises_a_stiff_arm` in `game/src/actors/gestures.rs`), and a new gesture for people with empty hands goes in its list. The same holds for flags, emblems, names, numbers and what people say.
- **Logs.** The game and the server write in `logs/` through `wire::log`. A line there says enough to find a fault by, and never a secret. What a picture costs is collected in `game/src/diary.rs` and summed up: nothing is written for every picture, and what the graphics card does not tell is not guessed at.
- **Two kinds of database.** Every line of SQL has to work in SQLite and in MySQL and MariaDB. Tables that exist are not changed by `CREATE TABLE IF NOT EXISTS`: a new column needs a step that adds it to old databases.
- **The console.** Every line about a player or one of their heroes begins with their gamertag: `[Krille] Mira has arrived (1 of 16)`. The manager and the server's owner go by it.
- **How somebody looks.** A new choice gets a line, or a place at the end of one, in `look_text` (`game/src/save.rs`), and the server only keeps lines whose names stand in `LOOK` (`lore/src/books.rs`). In front of the mirror a figure takes over whatever is the same as in the one before it: `Look::carved`, `flesh` and `faceless` (`game/src/actors/person.rs`) leave out what does not count, and only what changes nothing but colours, the painted face or what grows on the head may be left out there. A test makes the same people both ways. The straps for what is carried on the back (`Wear::slung`) come with the class in `attire` (`game/src/play/fighter.rs`) and are never saved or sent.
- **Presets.** A preset is a figure and nothing else: the lines of `LOOK`, a class and a name. It lies in the player's `presets/` and in the server's table `presets`, and `game/src/shelf.rs` decides for both what is taken in and which of two counts. The highest `changed` wins, everywhere the same, and one that is deleted leaves its id behind without a look, or it would come back from the next server. A new choice in how somebody looks follows along by itself, as long as it stands in `look_text`.
- **What is played.** The hands of a musician are brought to the instrument, and never the other way round (`Person::instrument`, `fingering` in `game/src/actors/person.rs`). `game/tests/bodies.rs` sees to it for all peoples.
- **What is carried.** Where a weapon rests is said once, in `game/src/actors/person.rs` (`hammer_rest`, `shield_rest`, `bow_rest`, `sheath`), and both the hand that reaches for it and the picture go by it. `game/tests/carried.rs` sees to that a hammer and a shield never touch, on any kind of back or in any blow of a knight.
- **Vulkan, and nothing else.** Everything goes through `engine/src/gl.rs`, which has Vulkan 1.3 do it (`engine/src/gl/vulkan/`). There is no other way to draw, and the game says so and stops where there is no driver. A shader is written in GLSL in `engine/src/shaders/`. After a change there, run `cargo test --release -p ink -- --ignored translate` with `glslangValidator` (glslang-tools) at hand, and commit `vulkan.bin` as well: a test says so if it has been forgotten. Never `return` in the middle of a loop in a shader: some drivers paint that black. Depth is fetched (`deep` in `post.frag`) and never read with `texture()`: NVIDIA's driver is reported to give up on RTX 50 cards where that is done, and a test says so. Try it with `ELDORIA_VALIDATE=1`, which should not complain. Synchronization and what the card reads are only looked at if the layer is asked to (`validate_sync` and `gpuav_enable` in `vk_layer_settings.txt`), and that belongs to a change in `engine/src/gl/vulkan/`. When a driver gives up all the same, the log says what the card told of it (`engine/src/gl/vulkan/fault.rs`). A computer without a graphics card can draw with Mesa's lavapipe (`mesa-vulkan-drivers`).
- **The game has no outside dependencies**, and gets HTTPS from the operating system. The server has a few well-known ones. Ask before you add another.
- What an older server has left behind is taken in, not thrown away.

## Before you push

```sh
cargo test --release --workspace
cargo test --release -p wire -- --ignored                                   # the system's HTTPS, needs a network
ELDORIA_TEST_DB=mysql://USER:PASSWORD@HOST/DATABASE cargo test -p eldoria-server   # empties that database's tables
```

To play against yourself, with the game and the server built from the same source:

```sh
cargo run --release -p eldoria-server --example glic -- 8099 my-server 127.0.0.1:4747
cargo run --release -p eldoria-server -- --dir my-server
ELDORIA_GLIC=http://127.0.0.1:8099 cargo run --release -p eldoria
```

The first is the small GLic. With `local` in place of the address it shows no servers, the way the real one does with a server on a private network. It writes an identity in `my-server/`, keeps nothing and protects nothing. Never let it be reached from outside. Given a server's program and a tag as well, it also hands out servers for the install tokens `install-me` and `install-me-again`, to try the egg against.

GitHub Actions has to be green on both Windows and Linux before anything is released. Code for Windows can seldom be tried anywhere else.
