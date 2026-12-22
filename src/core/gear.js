/** Vapen och rustningar. Krigarklasserna lever på stål, magiker och alkemister mer på kunskap. */
export const COST = [0, 90, 280, 750, 1900, 4600, 9000], LEVEL = [1, 3, 6, 10, 16, 23, 30]
const steel = [1, 1.3, 1.65, 2.1, 2.7, 3.5, 4.6], focus = [1, 1.14, 1.3, 1.5, 1.75, 2.05, 2.45]
export const weapons = {
  swordsman: ['Chipped Longsword', 'Guild Steel', 'Knight’s Edge', 'Bluefrost Blade', 'Duskfang', 'Sunforged Katana', 'Dragonslayer'],
  knight: ['Dented Hammer', 'Iron Maul', 'Gatebreaker', 'Thunderhead', 'Titan’s Fist', 'Kingsbane', 'Worldanvil'],
  hunter: ['Bent Shortbow', 'Yew Longbow', 'Composite Bow', 'Windsinger', 'Nightstring', 'Phoenix Recurve', 'Wyrmbone Bow'],
  mage: ['Hedge Staff', 'Apprentice Staff', 'Glasswood Staff', 'Stormcaller', 'Moonwell Staff', 'Archmage’s Crook', 'Eye of the Dragon'],
  alchemist: ['Cracked Flasks', 'Clean Glassware', 'Copper Flasks', 'Crystal Retorts', 'Quicksilver Set', 'Philosopher’s Kit', 'Dragonglass'],
}
export const armours = {
  swordsman: ['Travel Clothes', 'Padded Coat', 'Brigandine', 'Duellist’s Mail', 'Silverguard', 'Royal Harness', 'Dragonscale Coat'],
  knight: ['Rusty Plate', 'Iron Plate', 'Tempered Plate', 'Bastion Plate', 'Titan Plate', 'Kingsguard Plate', 'Dragonscale Plate'],
  hunter: ['Worn Leathers', 'Tanned Leathers', 'Wolfhide', 'Ranger’s Garb', 'Nightcloak', 'Griffin Leathers', 'Dragonscale Leathers'],
  mage: ['Threadbare Robe', 'Wool Robe', 'Warded Robe', 'Starwoven Robe', 'Moonsilk Robe', 'Archmage’s Regalia', 'Dragonscale Mantle'],
  alchemist: ['Stained Apron', 'Leather Apron', 'Fireproof Coat', 'Brass-lined Coat', 'Plague Doctor’s Coat', 'Royal Alchemist’s Coat', 'Dragonscale Coat'],
}
export const DR = [0, .05, .09, .13, .17, .21, .26], HP = [0, 22, 48, 85, 135, 200, 285]
export const weaponPower = (cls, t) => (['mage', 'alchemist'].includes(cls) ? focus : steel)[t]
/** Toppnivån kräver drakfjäll. */
export const SCALES = [0, 0, 0, 0, 0, 0, 3]
/** Klingans, juvelens och beslagens färg per nivå. */
export const LOOK = [
  { metal: '#b9bfc2', gem: '#8a8f96', trim: '#a08a5a' }, { metal: '#dfe6ea', gem: '#6fb7d8', trim: '#c99a45' }, { metal: '#cfdbe6', gem: '#7fae58', trim: '#d6d2c4' }, { metal: '#a9d3e6', gem: '#5b8fe0', trim: '#7fb3cf' },
  { metal: '#8f7fb0', gem: '#d478e8', trim: '#6f5a94' }, { metal: '#f3d48f', gem: '#e0683c', trim: '#f0c25a' }, { metal: '#d2555a', gem: '#ffd76a', trim: '#3a2c30' },
]
