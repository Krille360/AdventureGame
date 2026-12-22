# AdventureGame: Eldoria 3.0

A hand-inked 3D adventure RPG in the browser. Five classes, a guild with a cracked crystal, orc warcamps, and four dragons you should not wake.

![An orc warcamp and its general](docs/warcamp.jpg)

## Run it

Requires Node.js 20 or later.

```sh
npm install
npm run dev      # development server
npm run build    # finished game in dist/
npm run preview  # try the build
```

`dist/` is a plain static site and runs from any host or subfolder.

## Classes

| Class | Resource | How it plays |
| --- | --- | --- |
| Swordsman | Spirit, built by hitting | Fast combos. A well-timed parry staggers and guarantees a critical |
| Heavy Knight | Resolve, built by taking blows | Tower shield, slow hammer, taunts. Breaks a dragon's poise fastest |
| Hunter | Focus | Draw longer for more damage, headshots, traps. Tracks prey and carves double meat |
| Mage | Mana | Fire, frost and lightning. Frozen enemies shatter when burned |
| Alchemist | Reagents | Leaves pools that react: fire on acid explodes, frost on acid crystallises. Brews in the field |

Switch class at any time with Mira at the Guild.

## Controls

| Key | Action |
| --- | --- |
| WASD, Space, Shift | Move, jump (twice), dodge |
| Left mouse or F, right mouse or R | Attack, second skill |
| Z, X, C, Q | Skills, ultimate |
| E | Talk, carve, cook, open |
| H, V, T | Drink elixir, eat, make camp |
| I, B, J, G, P, M | Class, bag, quests, guild, party, map |
| L, Esc | Free mouse mode, menu |

Two players on one keyboard: open Party (P). Sora uses the arrow keys, K, L, O, U and I. Touch controls appear on phones and tablets.

## Code

```
src/
  core/      game state, saving, input, maths
  world/     map data, terrain, sky, towns, camps, vegetation
  gfx/       cel shading, model builder, effects, ink post-processing
  actors/    models, animation, monster and dragon AI, wildlife
  combat/    hits, projectiles, fighters, the five classes
  systems/   quests, party, carving, cooking, alchemy
  audio/     synthesised sound effects and generative music
  ui/        HUD, menus, map
```

- **New skill:** `src/combat/classes.js`. Each class is one object.
- **New monster:** add an entry to `types` in `src/actors/enemies.js`.
- **New camp:** add a line to `camps` in `src/world/map.js`. Terrain, palisade, tents and troops follow from it.
- **New animation:** a few key poses in `src/actors/animator.js`.

All models, sounds and music are generated in code. The only image files are the five pictures in `src/assets`.

`npm run lint` checks the code. `npm run build && npm test` plays every skill against every monster in Chrome.

## Not included

Version 2.3 had online co-op through a Cloudflare server. That server code is not in this repository, so 3.0 has local co-op only.

## Licences

Three.js is MIT. RocknRoll One and M PLUS Rounded 1c are SIL Open Font License 1.1.
