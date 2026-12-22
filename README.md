# AdventureGame: Eldoria 4.0

A hand-inked 3D adventure RPG in the browser. You arrive in the capital with a bad weapon and one skill. Everything else is bought, learned or practised.

![Lightholm, the capital](docs/lightholm.jpg)

## Run it

Requires Node.js 20 or later.

```sh
npm install
npm run dev      # development server
npm run build    # finished game in dist/
npm run preview  # try the build
```

`dist/` is a plain static site and runs from any host or subfolder.

## Lightholm

Every service has a building you walk into.

| Place | What it does |
| --- | --- |
| Adventure Guild | Quest board on the wall, Mira at the reception desk (class, rank, party) |
| Tome shop | New spells and techniques |
| Potion shop | Healing, resource recovery, strength, speed, antidotes, Phoenix Tears |
| Weaponsmith, armourer | Seven tiers of each for every class. The last tier needs dragon scales |
| Inn, stable | Rest and food, horses |
| Training yard, arena | Safe practice on dummies, duels against six champions |

![The quest board inside the Adventure Guild](docs/guild.jpg)

## Growing stronger

- **Level** opens the next tier of gear and skills.
- **Gear** matters most for the Swordsman, Heavy Knight and Hunter.
- **Tomes** matter most for the Mage and Alchemist. A mage starts with Fireball.
- **Practice** raises each skill the more you land it. Advanced skills require practice as well as gold.

| Class | Resource | How it plays |
| --- | --- | --- |
| Swordsman | Spirit, built by hitting | Fast combos. A well-timed parry staggers and guarantees a critical |
| Heavy Knight | Resolve, built by taking blows | Tower shield, slow hammer, taunts. Breaks a dragon's poise fastest |
| Hunter | Focus | Draw longer for more damage, headshots, traps. Tracks prey and carves double meat |
| Mage | Mana | Fire, frost and lightning. Frozen enemies shatter when burned |
| Alchemist | Reagents | Leaves pools that react: fire on acid explodes, frost on acid crystallises. Brews in the field |

## Law and PvP

Townsfolk can be hurt, and so can companions and the second player. Do it inside the walls and the guards come for you. You can outrun them, pay the bounty, or wake up in the gaol. Companions you attack remember it. `N` turns friendly fire on or off.

Nobody is teleported to the party. Companions run or ride to catch up, and two local players get a split screen when they part ways.

## Controls

| Key | Action |
| --- | --- |
| WASD, Space, Shift | Move, jump, dodge |
| Left mouse or F, right mouse or R | Attack, second skill |
| Z, X, C, Q | Learned skills, ultimate |
| E | Talk, read, enter, carve, cook, open |
| 1 to 4, H, V, T | Quick slots, healing potion, eat, make camp |
| Y, N | Horse, friendly fire |
| I, B, J, P, M | Skills, bag, journal, party, map |
| Esc | Close the open menu, or open the main menu |
| Backspace | Back one step in a menu |
| L | Free mouse mode |

Two players on one keyboard: open Party (P). Sora uses the arrow keys, K, L, O, U and I. Touch controls appear on phones and tablets.

## Code

![An orc warcamp and its general](docs/warcamp.jpg)

```
src/
  core/      game state, saving, gear, input, maths
  world/     map data, terrain, sky, city, camps, vegetation, small life
  gfx/       cel shading, model builder, effects, ink post-processing
  actors/    models, animation, monster and dragon AI, townsfolk, wildlife
  combat/    hits, projectiles, fighters, classes, skill library
  systems/   quests, party, law, horses, potions, cooking
  audio/     synthesised sound effects, ambience and generative music
  ui/        HUD, menus, map
```

- **New skill:** `src/combat/classes.js`. Place it in the learning order in `src/combat/book.js`.
- **New gear:** `src/core/gear.js`.
- **New monster:** add an entry to `types` in `src/actors/enemies.js`.
- **New camp:** add a line to `camps` in `src/world/map.js`. Terrain, palisade, tents and troops follow from it.
- **New animation:** a few key poses in `src/actors/animator.js`.

All models, sounds and music are generated in code. The only image files are the five pictures in `src/assets`.

`npm run lint` checks the code. `npm run build && npm test` uses every skill in Chrome, opens every menu and shop, and checks the guards, the arena, split screen, and that no road runs under water.

## Not included

Version 2.3 had online co-op through a Cloudflare server. That server code is not in this repository, so 4.0 has local co-op only.

## Licences

Three.js is MIT. RocknRoll One and M PLUS Rounded 1c are SIL Open Font License 1.1.
