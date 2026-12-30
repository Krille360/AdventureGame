# How the Rust version compares with the original

The [JavaScript version](https://github.com/Krille360/AdventureGame/tree/36cdded0767fbc81a2a4737d4a9e7f1fb20908bf) is the reference. Everything in its list of features is here:

- **World:** the continent, Lightholm, the capitals and towns of all four realms, villages, camps, castles with their throne rooms, every interior, the guild with its back room and upper floor. Buildings and furniture are exported from the original, not remade.
- **Heroes:** six classes with every skill, five peoples, the creator with face, body, 22 hairstyles, wardrobe, regalia, wings, horns and colours, inborn gifts, up to twelve heroes. Death is final.
- **Danger:** 43 kinds of monster and boss, six dungeons with fifty floors each, eight dragons that can be fought, talked to or befriended, wild animals.
- **Living there:** hunger, thirst, cold, night, camping, fishing, hunting, cooking, brewing, forging, enchanting, horses, rain, wind and umbrellas.
- **People:** townsfolk with work and errands, shops with stock and tills, renting and furnishing a shop, law, gaol and reputation, quest board and ranks, companions, rivals, the arena with its cup, sparring, and the whole story.
- **On screen:** the HUD, menus, map, conversations, sounds and music follow the original's layout and wording.

## What differs

- Bodies, faces, hair and clothes are sculpted anew for this engine, so people are recognisable but not identical. Townsfolk wear simpler outfits than the hero can.
- Men have ten kinds of beard to choose between, and muscles that go from none to a great many. Dwarves have faces, ears and bodies of their own.
- Every town has somebody who sells food, at a stall of their own. In the original it was bought from whoever sold potions.
- The stairs to the dungeons are real, and so are those between the floors: one walks all the way, down and up, and nothing goes dark on the way. In the original one pressed a key and was there.
- Every land with guards has a gaol of its own. In the original everybody woke up in the empire's.
- The nine keys are places in the bag. Weapons, armour and every piece of clothing can be taken off and put on again there, and drapers sell clothes piece by piece, with pictures. What they have is new every day, and better clothes protect better.
- There is a jog between the walk and the sprint, and agility makes the sprint faster and longer.
- Foliage in front of the hero opens up, so that the camera always sees them.
- Saves from the browser version cannot be read.
- Touch controls are left out.
- The game is always played on a server, with accounts at GLic and heroes that are kept on the server: see [docs/server.md](docs/server.md). Playing alone, and two at one keyboard, are only left for the scripts of `--demo`, which try the game out without a server.
- Sylvanor, Lunareth and Khazrun have a house of the Adventure Guild and an inn each, and no house in any town stands in another any more.
- Lakes and the sea are clear and blue, with weeds and shoals of fish in them. They are the same for everybody, since they go by the hour.
- What one has learned is laid on keys in a tome, or under Abilities, and any of it goes on any key. The journal has become a page of quests.
- The story of Mira, Sir Leon and Vesper, and the contracts that were the same for everybody, are gone. What hangs on the board follows from how things are in the world.

## Known flaws

- A hem can cut through a boot or a sword hilt when somebody turns quickly.
- Controllers are not supported. The original did not support them either.
