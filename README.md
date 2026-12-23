# AdventureGame: Eldoria 8.1

A hand-inked 3D adventure RPG in the browser. You arrive in the capital with a bad weapon and one skill. Everything else is bought, learned, practised, brewed, forged or cooked. Beyond the walls lies a continent of four countries, and you only get one life in it.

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

The title page asks you to sign in or create an account. Each account holds up to four heroes. The creator sets woman or man, people (human, elf, orc, demon or one of six beastfolk kin), height, build, muscles, bust, hips, bottom, hair, colours and class. Fifteen sliders shape the face and head. Drag to turn the figure, or up and down to look from above and below. Clothes come from the class, a set of regalia, or a wardrobe of 11 tops, 12 bottoms, stockings and shoes, with a setting for how much skin they show. All characters are adults. A class is for life. A save from an earlier version shows up as "Your earlier adventure" and can be brought in.

Accounts are stored in the browser on that device. There is no server, so an account does not follow you to another computer, and clearing site data removes it. The password keeps siblings out of each other's saves. It is not real online security.

![The hero creator](docs/creator.jpg)

![Human, elf, fox kin, orc, demon and a swordsman](docs/characters.jpg)

## One life

- **Death is final.** When a hero dies the hero is buried, and you create a new one. A Phoenix Tear brings you back once, if you are carrying one.
- The arena and sparring never kill. Losing shows "You have lost" for a few seconds. Guards take you to the gaol.
- **Townsfolk die too.** They are buried, and after a while an heir takes over the house or the shop.
- **Inborn gifts.** A crystal reads up to three gifts at birth, rank F to S. Each rank above D is a hundred times rarer than the one before: C 1 in 10, B 1 in 1,000, A 1 in 100,000 and S 1 in 10,000,000.
- **Food, water and warmth** all run down. Eat, fill a waterskin at a well, fountain or lake, and keep warm.

## Out in the wild

Nights are cold and more dangerous. Pick leaves and bark, chop or saw down trees, collect stones and take hides from what you hunt. Build a campfire and a tent with `6`. Knives, axes, saws, pickaxes and waterskins come from the blacksmith.

Fishing rods cost from 350 to 38,000,000 gold, and better rods reach rarer fish. Water ripples around whoever wades in it.

### Weather

The sky can be clear, cloudy, windy, rainy or stormy. Wind lifts skirts, capes, scarves and hair, and so does running or riding fast. Rain makes you cold. The Draper sells six oilpaper umbrellas in the old style. `9` opens and folds yours, and townsfolk bring their own.

![A storm in Lightholm](docs/rain.jpg)

### Cooking

Any fire roasts raw meat and fish and cooks eight simple dishes, such as skewers, baked potatoes and camp broth. A stove cooks all 21 dishes. The inn rents its kitchen for 5 gold, and you can put a stove in your own shop. Every dish has an effect: noodles set your sword on fire, pancakes make you light, and curry makes you fast. Each country's shops sell their own specialities.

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
| Adventure Guild | Quest board, Elsie at the reception desk (rank, party, selling loot), Mira the deputy, a backroom, and the guildmaster's office upstairs for those who are invited |
| Tome shop | New spells and techniques |
| Potion shop | 24 kinds of potion in four qualities, from healing to shrinking, walking on water and dyeing your hair |
| Weaponsmith, armourer | Fourteen tiers for every class, up to 50,000,000 gold. The last tiers need dragon scales |
| Inn, stable | Rest and food, horses |
| Training yard | Dummies, still and moving targets, spell crystals, a quintain that hits back, five sparring partners |
| Arena | Six champions, a ranked ladder, a cup, bets, and best of three against player two |

![The quest board inside the Adventure Guild](docs/guild.jpg)

## Work and trade

Shops have limited stock and a limited till. NPC hunters and alchemists supply them slowly and with thinner goods, so your own potions, meals and forged gear sell well. The Guild buys everything adventurers carry home. It has to earn the money back by selling on to the shops, so it can run out.

- **Alchemists** brew at a fire or a bench. Skill, tools and luck decide between Watery and Masterwork.
- **Blacksmiths** forge weapons and armour from ore, coal, logs and hides.
- **Anyone** can rent an empty shop in a city, furnish it, set prices and stock the shelves. Customers come by themselves.

Furnishing opens a view from above with 65 pieces, floors, walls and colours. Drag things into place, turn and undo them, or pick one of five ready rooms and change what you like.

![Furnishing a tea house](docs/furnish.jpg)

## The Guild

Quests pay by rank: F up to 300 gold, E 2,000, D 10,000, C 50,000, B 100,000, A 175,000, and S and above 250,000. You may take quests up to one rank above your own. Rank S cannot be earned from quests. The guildmaster grants it herself, and her conditions are extreme.

## Dungeons

Three dungeons have their entrances above ground: The Hollow Cellars (3 floors), The Sleepless Crypt (4) and The Sunken Labyrinth (5). Each floor has torches, coffers, ore from copper to orichalcum and tougher monsters than the last. A guardian seals the stairs down until you defeat it. The map draws itself as you explore.

![Inside the Hollow Cellars](docs/dungeon.jpg)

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
| Mage | Mana | 28 spells. Fire, frost and lightning, healing and support, enhancement magic (elemental weapons, stoneskin, giant growth, overload), and trickery such as mirror images, bubbles, swapping places and stopping time |
| Alchemist | Reagents | Leaves pools that react: fire on acid explodes, frost on acid crystallises. Brews in the field |
| Blacksmith | Heat | Hammer, anvil and molten metal. Tempers armour for the whole party |

### Practice

Skills rise from 0 to 10 and your craft (swordsmanship, archery, spellcraft and so on) from 0 to 20. Defence rises when you dodge, block or parry. Where you practise decides how fast it goes, per hit:

| Where | Skill | Craft |
| --- | --- | --- |
| Fighting monsters | 0.45 | 0.4 |
| Dummies, up to skill 5 | 1.3 | 1.2 |
| Targets and crystals, up to skill 7 | 2 | 2 |
| Sparring | 2.6 | 2.8 |

## People

You can talk to anyone. Each person has a name, a temper, opinions on twelve subjects and a memory of you. Agree, argue, joke, give gifts or insult them, and it changes how they see you. Some change their minds. They argue with each other too, run errands and go home at night.

Most elves and beastfolk distrust humans. Some do not mind them, and a few like them. Time and good deeds soften the rest.

![Night in Lightholm](docs/night.jpg)

### The outcasts

Orcs and demons do not start in the capital. They wake up in Cinderhollow, a camp in the wilderness with its own traders, a teacher and a broker who hands out work. Townsfolk are afraid of them or hate them, and guards attack them on sight. Earn 30 reputation in a country and its guards leave you alone. A Quiet Charm from the camp makes you harder to notice until then. A few people never minded the horns.

![Cinderhollow](docs/cinderhollow.jpg)

## Dragons

Eight dragons, at least one in every country, ranked S to SSS. The greatest, Aurelion, guards Lightholm from the mountain behind the castle because of a promise to the first king. Attack her and the pact is broken: she raids villages until she is dead or the crown is paid.

All of them can talk. Each has its own taste, so one dragon may welcome your hero and attack another's. Offer gifts, answer riddles, ask for a blessing or spar with them. Strike first and they remember it.

![Aurelion, willing to talk](docs/dragon-talk.jpg)

## Adventurers who learn

Eight adventurers live in the world as if they were players. They rest, train, hunt, level up and fight for rank in the arena. You can hunt with them or challenge them.

In duels they use a small reinforcement learner. It was trained in several thousand simulated matches (`src/combat/instinct.json`) and keeps learning from how you fight. Its lessons are saved with your hero. Monsters keep score too: clever ones repeat what hits you, fake a swing when you dodge early, block, drink potions and surround you.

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
| E | Talk, read, enter, carve, cook, gather, open |
| O (8 with two players) | Second choice: chop, fish, furnish your shop |
| 1 to 4, H | Quick slots, healing potion |
| 5, 6, 7 | Eat, make camp, drink from the waterskin |
| 9 | Open or fold the umbrella |
| Y, N | Horse, friendly fire |
| I, K, B, J, P, M | Stats, skills, bag, journal, party, map. Tabs jump between them |
| Esc | Close the open menu, or open the main menu |
| Backspace | Back one step in a menu |
| L | Free mouse mode |

First person is an option in the main menu. Graphics are never lowered automatically unless you turn that on.

Two players on one keyboard: open Party (P). Sora uses the arrow keys, K, L, O, U and I. Touch controls appear on phones and tablets.

## Code

![The training yard](docs/yard.jpg)

```
src/
  core/      game state, saving, gear, accounts, input, maths
  world/     countries, terrain, sky, cities, castles, camps, vegetation, streaming
  gfx/       cel shading, model builder, effects, ink post-processing
  actors/    models, animation, pathfinding, monster and dragon AI, townsfolk, wildlife
  combat/    hits, projectiles, fighters, classes, skill library, the learning duel brain
  systems/   quests, party, adventurers, minds and opinions, dragons' tempers, solid bodies, law, horses, trade, crafts, needs, wilderness, rented shops, gifts, life and death
  audio/     synthesised sound effects, ambience and generative music
  ui/        title page, hero creator, HUD, menus, map
```

Open the game with `#debug` at the end of the address to skip the title page. `window.eldoria` is then available in the console.

- **New opinion or line:** `src/systems/opinions.js`.
- **New skill:** `src/combat/classes.js`. Place it in the learning order in `src/combat/book.js`.
- **New enhancement or trick spell:** `src/combat/arcana.js`.
- **New potion:** `src/systems/goods.js`, with odd effects in `src/systems/draughts.js` and the recipe in `src/systems/craft.js`.
- **New dish:** `src/systems/goods.js` and `DISHES` in `src/systems/craft.js`.
- **New dungeon floor:** `DUNGEONS` in `src/world/depths.js`.
- **New garment:** the `own` outfit in `src/actors/humanoid.js`. Fabrics are drawn in `src/gfx/textiles.js`.
- **Bodies and clothes:** `src/actors/body.js` measures the body as one surface, and every garment is the same surface a little farther out. `src/actors/drape.js` moves skirts, capes and scarves as cloth.
- **New furniture or ready room:** `src/systems/furniture.js`. The view from above is `src/ui/decor.js`.
- **Weather, umbrellas and outcasts:** `src/world/weather.js`, `src/systems/umbrella.js` and `src/systems/outcast.js`.
- **New gear:** `src/core/gear.js`.
- **New monster:** add an entry to `types` in `src/actors/enemies.js`.
- **New country shape, town or road:** change `src/world/realms.js` and `scripts/chart.mjs`, then run `npm run chart`. It rewrites `src/world/lands.js`.
- **New camp near Lightholm:** add a line to `camps` in `src/world/map.js`. Terrain, palisade, tents and troops follow from it.
- **New animation:** a few key poses in `src/actors/animator.js`. `src/actors/tangle.js` then keeps weapon, shield and cloth clear of the body.

All models, sounds and music are generated in code. The only image files are the pictures in `src/assets`.

`npm run lint` checks the code. `npm run build && npm test` uses every skill in Chrome, opens every menu and shop, visits every city, walks to every throne, drinks every potion, cooks every dish, clears every dungeon floor, rents a shop, and checks the guards, castle permits, conversations, dragons, sparring, the arena, that boulders are solid, that nobody walks through anybody, that no weapon, shield or cape cuts into the body in any movement, sprinting, the arena, split screen, and that no road runs under water.

## Not included

Version 2.3 had online co-op through a Cloudflare server. That server code is not in this repository, so 8.1 has local two-player only.

## Licences

Three.js is MIT. RocknRoll One, M PLUS Rounded 1c and Chakra Petch are SIL Open Font License 1.1.
