# AdventureGame: Eldoria 6.1

A hand-inked 3D adventure RPG in the browser. You arrive in the capital with a bad weapon and one skill. Everything else is bought, learned or practised. Beyond the walls lies a continent of four countries.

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

## Accounts and heroes

The title page asks you to sign in or create an account. Each account holds up to four heroes. The creator sets people (human, elf or one of six beastfolk kin), height, build, face, hair, colours, clothes and class. A save from an earlier version shows up as "Your earlier adventure" and can be brought in.

Accounts are stored in the browser on that device. There is no server, so an account does not follow you to another computer, and clearing site data removes it. The password keeps siblings out of each other's saves. It is not real online security.

![The hero creator](docs/creator.jpg)

## The world

About 9.5 km² of land. Thick lines on the map (`M`) are national borders.

| Country | Share | Capital | Other cities | People |
| --- | --- | --- | --- | --- |
| The Eldorian Empire | 75 % | Lightholm | Wintermere, Goosegate, Barley Cross, Whitby Hollow | Humans |
| Elowyn | 11.5 % | Sylvanor, around the World Tree | Lunareth | Elves |
| Rukhara | 7.5 % | Thornfang | | Beastfolk |
| Lastlight | 5.5 % | Lastlight Keep, at the edge of the world | | Humans |

Every country has its own landscape, music, guards, shops, ruler and law. A bounty counts only where the crime happened. Monsters get tougher the farther you are from Lightholm.

![Sylvanor, capital of the elves](docs/sylvanor.jpg)

![Lunareth, second city of the elves](docs/lunareth.jpg)

![Thornfang, capital of the beastfolk](docs/thornfang.jpg)

![The world map with its borders](docs/map.jpg)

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

## Castles

The King's Castle in Lightholm has a gatehouse, courtyard, foyer, throne room, banquet hall, library, war council, hall of heroes, music salon, royal chambers and treasury. King Aldric sits on the throne. Every other city has a smaller hall with its own ruler.

You need permission to enter. Ask the steward by the gate. It is free once you have earned it, or you can donate gold.

| Castle | Free from | Donation |
| --- | --- | --- |
| The King's Castle | Guild rank C | 600 gold |
| Foreign capitals | Level 6 | 250 gold |
| Smaller cities | Level 4 | 120 gold |

Walk in without it and the guards give you a few seconds to turn around. Then they chase you.

![The throne room](docs/throne.jpg)

## Growing stronger

- **Ability points:** three per level, spent in the Stats window on Strength, Agility, Vitality, Intellect and Sense.
- **Level** opens the next tier of gear and skills.
- **Gear** matters most for the Swordsman, Heavy Knight and Hunter.
- **Tomes** matter most for the Mage and Alchemist. A mage starts with Fireball.
- **Practice** raises each skill the more you land it. Advanced skills require practice as well as gold.
- **Foreign masters** teach one art per class: Master Erendil in Sylvanor (Mage, Hunter, Alchemist) and Stormpaw in Thornfang (Swordsman, Heavy Knight).

![The Stats window](docs/status.jpg)

| Class | Resource | How it plays |
| --- | --- | --- |
| Swordsman | Spirit, built by hitting | Fast combos. A well-timed parry staggers and guarantees a critical |
| Heavy Knight | Resolve, built by taking blows | Tower shield, slow hammer, taunts. Breaks a dragon's poise fastest |
| Hunter | Focus | Draw longer for more damage, headshots, traps. Tracks prey and carves double meat |
| Mage | Mana | Fire, frost and lightning. Frozen enemies shatter when burned |
| Alchemist | Reagents | Leaves pools that react: fire on acid explodes, frost on acid crystallises. Brews in the field |

## Law and PvP

Townsfolk can be hurt, and so can companions and the second player. Do it inside the walls and the guards come for you. Leave the city and they lose you after a while, but the debt remains. Under 250 gold they leave you alone when you return. From 250 gold they recognise you. Pay a guard to clear it, or wake up in the gaol. Companions you attack remember it. `N` turns friendly fire on or off.

Nobody is teleported to the party. Companions run or ride to catch up, and two local players get a split screen when they part ways.

## Controls

| Key | Action |
| --- | --- |
| WASD, Space | Walk, jump |
| Shift | Sprint, or gallop on a horse |
| F | Dodge |
| Left mouse, right mouse | Attack, second skill |
| Z, X, C, R, G, V, T | Learned skills. T also takes a second ultimate |
| Q | Ultimate |
| E | Talk, read, enter, carve, cook, open |
| 1 to 4, H | Quick slots, healing potion |
| 5, 6 | Eat, make camp |
| Y, N | Horse, friendly fire |
| I, K, B, J, P, M | Stats, skills, bag, journal, party, map. Tabs jump between them |
| Esc | Close the open menu, or open the main menu |
| Backspace | Back one step in a menu |
| L | Free mouse mode |

Two players on one keyboard: open Party (P). Sora uses the arrow keys, K, L, O, U and I. Touch controls appear on phones and tablets.

## Code

![An orc warcamp and its general](docs/warcamp.jpg)

```
src/
  core/      game state, saving, gear, accounts, input, maths
  world/     countries, terrain, sky, cities, castles, camps, vegetation, streaming
  gfx/       cel shading, model builder, effects, ink post-processing
  actors/    models, animation, pathfinding, monster and dragon AI, townsfolk, wildlife
  combat/    hits, projectiles, fighters, classes, skill library
  systems/   quests, party, law, horses, potions, cooking
  audio/     synthesised sound effects, ambience and generative music
  ui/        title page, hero creator, HUD, menus, map
```

Open the game with `#debug` at the end of the address to skip the title page. `window.eldoria` is then available in the console.

- **New skill:** `src/combat/classes.js`. Place it in the learning order in `src/combat/book.js`.
- **New gear:** `src/core/gear.js`.
- **New monster:** add an entry to `types` in `src/actors/enemies.js`.
- **New country shape, town or road:** change `src/world/realms.js` and `scripts/chart.mjs`, then run `npm run chart`. It rewrites `src/world/lands.js`.
- **New camp near Lightholm:** add a line to `camps` in `src/world/map.js`. Terrain, palisade, tents and troops follow from it.
- **New animation:** a few key poses in `src/actors/animator.js`. `src/actors/tangle.js` then keeps weapon, shield and cloth clear of the body.

All models, sounds and music are generated in code. The only image files are the pictures in `src/assets`.

`npm run lint` checks the code. `npm run build && npm test` uses every skill in Chrome, opens every menu and shop, visits every city, walks to every throne, and checks the guards, castle permits, that no weapon, shield or cape cuts into the body in any movement, sprinting, the arena, split screen, and that no road runs under water.

## Not included

Version 2.3 had online co-op through a Cloudflare server. That server code is not in this repository, so 6.1 has local co-op only.

## Licences

Three.js is MIT. RocknRoll One, M PLUS Rounded 1c and Chakra Petch are SIL Open Font License 1.1.
