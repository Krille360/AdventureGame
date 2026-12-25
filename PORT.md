# How the Rust version compares with the original

The JavaScript version (`eldoria-3`) is the reference. Everything in its list of features is here:

- **World:** the continent, Lightholm, the capitals and towns of all four realms, villages, camps, castles with their throne rooms, every interior, the guild with its back room and upper floor. Buildings and furniture are exported from the original, not remade.
- **Heroes:** six classes with every skill, five peoples, the creator with face, body, 22 hairstyles, wardrobe, regalia, wings, horns and colours, inborn gifts, up to twelve heroes. Death is final.
- **Danger:** 31 kinds of monster and boss, three dungeons with three floors each, eight dragons that can be fought, talked to or befriended, wild animals.
- **Living there:** hunger, thirst, cold, night, camping, fishing, hunting, cooking, brewing, forging, enchanting, horses, rain, wind and umbrellas.
- **People:** townsfolk with work and errands, shops with stock and tills, renting and furnishing a shop, law, gaol and reputation, quest board and ranks, companions, rivals, the arena with its cup, sparring, two players with a divided screen, and the whole story.
- **On screen:** the HUD, menus, map, conversations, sounds and music follow the original's layout and wording.

## What differs

- Bodies, faces, hair and clothes are sculpted anew for this engine, so people are recognisable but not identical. Townsfolk wear simpler outfits than the hero can.
- Foliage in front of the hero opens up, so that the camera always sees them.
- Saves from the browser version cannot be read. Playing alone needs no account or password: those heroes lie in a folder on the computer.
- Touch controls are left out.
- Playing online is new, with accounts at GLic and heroes that are kept on the server: see [docs/server.md](docs/server.md).

## Known flaws

- A hem can cut through a boot or a sword hilt when somebody turns quickly.
- In two-player games the land is only awake around the first player. Sora is brought back when the distance passes 95 metres.
- Controllers are not supported. The original did not support them either.
