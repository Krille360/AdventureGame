/** Vapen och rustningar i fjorton nivåer. Krigarklasserna lever på stål, magiker och alkemister mer på kunskap. */
export const COST = [0, 400, 1800, 7500, 28000, 90000, 240000, 600000, 1400000, 3200000, 7000000, 15000000, 28000000, 50000000], LEVEL = [1, 3, 6, 10, 16, 23, 30, 34, 38, 42, 46, 50, 55, 60]
export const TIERS = COST.length
const steel = [1, 1.3, 1.65, 2.1, 2.7, 3.5, 4.6, 5.3, 6.1, 7, 8, 9.2, 10.6, 12.5], focus = [1, 1.14, 1.3, 1.5, 1.75, 2.05, 2.45, 2.8, 3.2, 3.65, 4.2, 4.8, 5.5, 6.5]
/** Mineralen varje nivå smids av. */
export const ORE = ['copper', 'copper', 'iron', 'iron', 'silver', 'silver', 'mythril', 'mythril', 'mythril', 'adamant', 'adamant', 'orichalcum', 'orichalcum', 'orichalcum']
export const weapons = {
  swordsman: ['Chipped Longsword', 'Guild Steel', 'Knight’s Edge', 'Bluefrost Blade', 'Duskfang', 'Sunforged Katana', 'Dragonslayer', 'Mythril Whisper', 'Oathkeeper', 'Stormveil Odachi', 'Adamant Requiem', 'Orichalcum Dawn', 'Heavenrender', 'Excelsior, the First Blade'],
  knight: ['Dented Hammer', 'Iron Maul', 'Gatebreaker', 'Thunderhead', 'Titan’s Fist', 'Kingsbane', 'Worldanvil', 'Mythril Bastion', 'Giantsbell', 'Mountain’s Verdict', 'Adamant Ram', 'Orichalcum Colossus', 'Skyfall Maul', 'The Pillar of Creation'],
  hunter: ['Bent Shortbow', 'Yew Longbow', 'Composite Bow', 'Windsinger', 'Nightstring', 'Phoenix Recurve', 'Wyrmbone Bow', 'Mythril Reed', 'Moonpiercer', 'Thousand-League Bow', 'Adamant Talon', 'Orichalcum Sunbow', 'Starfall Greatbow', 'Artemisia, Bow of the Hunt'],
  mage: ['Hedge Staff', 'Apprentice Staff', 'Glasswood Staff', 'Stormcaller', 'Moonwell Staff', 'Archmage’s Crook', 'Eye of the Dragon', 'Mythril Conduit', 'Voidlantern', 'Staff of Seven Moons', 'Adamant Oracle', 'Orichalcum Sunstaff', 'Worldroot Sceptre', 'Genesis, the Unwritten Staff'],
  alchemist: ['Cracked Flasks', 'Clean Glassware', 'Copper Flasks', 'Crystal Retorts', 'Quicksilver Set', 'Philosopher’s Kit', 'Dragonglass', 'Mythril Alembics', 'Homunculus Vessels', 'The Red Decanter', 'Adamant Crucibles', 'Orichalcum Stills', 'Azoth Grail', 'Magnum Opus, the Living Flask'],
  smith: ['Borrowed Hammer', 'Journeyman’s Hammer', 'Steel Sledge', 'Emberhead', 'Moonsilver Mallet', 'Forgeheart', 'Dragontooth Hammer', 'Mythril Beat', 'Starstriker', 'Volcano’s Tongue', 'Adamant Tempest', 'Orichalcum Sunhammer', 'Godsforge Maul', 'Hephaion, Maker of Makers'],
}
export const armours = {
  swordsman: ['Travel Clothes', 'Padded Coat', 'Brigandine', 'Duellist’s Mail', 'Silverguard', 'Royal Harness', 'Dragonscale Coat', 'Mythril Weave', 'Oathguard', 'Stormveil Garb', 'Adamant Brigandine', 'Orichalcum Mail', 'Heaven’s Raiment', 'The First King’s Coat'],
  knight: ['Rusty Plate', 'Iron Plate', 'Tempered Plate', 'Bastion Plate', 'Titan Plate', 'Kingsguard Plate', 'Dragonscale Plate', 'Mythril Plate', 'Giantsbane Plate', 'Mountainheart Plate', 'Adamant Plate', 'Orichalcum Plate', 'Skyfall Plate', 'The Unbroken Wall'],
  hunter: ['Worn Leathers', 'Tanned Leathers', 'Wolfhide', 'Ranger’s Garb', 'Nightcloak', 'Griffin Leathers', 'Dragonscale Leathers', 'Mythril-laced Leathers', 'Moonshade Garb', 'Windrunner’s Garb', 'Adamant Hide', 'Orichalcum Leathers', 'Starfall Garb', 'Mantle of the Great Hunt'],
  mage: ['Threadbare Robe', 'Wool Robe', 'Warded Robe', 'Starwoven Robe', 'Moonsilk Robe', 'Archmage’s Regalia', 'Dragonscale Mantle', 'Mythril Vestments', 'Voidsilk Robe', 'Robe of Seven Moons', 'Adamant Vestments', 'Orichalcum Regalia', 'Worldroot Robe', 'The Unwritten Robe'],
  alchemist: ['Stained Apron', 'Leather Apron', 'Fireproof Coat', 'Brass-lined Coat', 'Plague Doctor’s Coat', 'Royal Alchemist’s Coat', 'Dragonscale Coat', 'Mythril-lined Coat', 'Homunculist’s Coat', 'Crimson Doctorate', 'Adamant Coat', 'Orichalcum Coat', 'Azoth Mantle', 'Coat of the Great Work'],
  smith: ['Scorched Apron', 'Thick Apron', 'Studded Apron', 'Fireproof Harness', 'Moonsilver Harness', 'Master’s Harness', 'Dragonscale Harness', 'Mythril Harness', 'Starstriker’s Harness', 'Volcanic Harness', 'Adamant Harness', 'Orichalcum Harness', 'Godsforge Harness', 'Harness of the Maker'],
}
export const DR = [0, .05, .09, .13, .17, .21, .26, .29, .32, .35, .38, .41, .44, .48], HP = [0, 22, 48, 85, 135, 200, 285, 360, 450, 560, 700, 880, 1100, 1400]
export const weaponPower = (cls, t) => (['mage', 'alchemist'].includes(cls) ? focus : steel)[t]
/** Några nivåer kräver drakfjäll. */
export const SCALES = [0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 6, 12]
/** Klingans, juvelens och beslagens färg per nivå. */
export const LOOK = [
  { metal: '#b9bfc2', gem: '#8a8f96', trim: '#a08a5a' }, { metal: '#dfe6ea', gem: '#6fb7d8', trim: '#c99a45' }, { metal: '#cfdbe6', gem: '#7fae58', trim: '#d6d2c4' }, { metal: '#a9d3e6', gem: '#5b8fe0', trim: '#7fb3cf' },
  { metal: '#8f7fb0', gem: '#d478e8', trim: '#6f5a94' }, { metal: '#f3d48f', gem: '#e0683c', trim: '#f0c25a' }, { metal: '#d2555a', gem: '#ffd76a', trim: '#3a2c30' }, { metal: '#bff0ee', gem: '#4fe0d0', trim: '#e6f6f4' }, { metal: '#dfe3ff', gem: '#7a8cff', trim: '#ffd76a' },
  { metal: '#7f98d8', gem: '#fff27a', trim: '#cfe6ff' }, { metal: '#5b6b62', gem: '#6fffb0', trim: '#a6d9b8' }, { metal: '#ffb347', gem: '#ff5a3c', trim: '#fff0b8' }, { metal: '#fff3d8', gem: '#ff8ad8', trim: '#ffcf4a' }, { metal: '#ffffff', gem: '#8ff0ff', trim: '#ffd24a' },
]
