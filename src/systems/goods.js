/**
 * Allt man kan bära. sell = grundvärde i guld, food och drink = hur mycket det
 * mättar och släcker (0–100), heal = andel av livet, buff = [namn, sekunder].
 */
import { s } from '../core/state.js'
import { TIERS, COST, weapons, armours, ORE } from '../core/gear.js'

const potion = (name, color, use, desc, price, o = {}) => ({ name, kind: 'potion', color, use, desc, price, sell: Math.round(price * .5), drink: 8, ...o })
export const items = {
  game: { name: 'Raw Venison', kind: 'meat', color: '#a8483f', heal: .12, food: 14, raw: true, cook: 'game_c', sell: 9 },
  small: { name: 'Raw Small Game', kind: 'meat', color: '#c07a66', heal: .08, food: 9, raw: true, cook: 'small_c', sell: 6 },
  wolf: { name: 'Wolf Haunch', kind: 'meat', color: '#7d3a3f', heal: .1, food: 11, raw: true, cook: 'wolf_c', sell: 11 },
  goblin: { name: 'Questionable Goblin Cut', kind: 'meat', color: '#7f8f3a', heal: .06, food: 6, raw: true, cook: 'goblin_c', sell: 4 },
  orc: { name: 'Orc Shank', kind: 'meat', color: '#8a4a3a', heal: .12, food: 15, raw: true, cook: 'orc_c', sell: 18 },
  spider: { name: 'Spider Leg', kind: 'meat', color: '#5b4a6a', heal: .08, food: 10, raw: true, cook: 'spider_c', sell: 16 },
  dragon: { name: 'Raw Dragon Sirloin', kind: 'meat', color: '#c23c4a', heal: .4, food: 40, raw: true, cook: 'dragon_c', sell: 6500 },
  jelly: { name: 'Slime Jelly', kind: 'jelly', color: '#5b9ec4', heal: .14, food: 6, drink: 12, buff: ['bounce', 45], desc: 'Wobbles on the way down. Higher jumps for 45 s.', sell: 7 },
  game_c: { name: 'Roast Venison', kind: 'roast', color: '#9a5a34', heal: .5, food: 48, buff: ['fed', 60], desc: 'Slow healing for a minute.', sell: 26 },
  small_c: { name: 'Hunter’s Skewer', kind: 'skewer', color: '#b06a38', heal: .28, food: 30, buff: ['swift', 75], desc: '15 % faster for 75 s.', sell: 18 },
  wolf_c: { name: 'Charred Wolf Haunch', kind: 'roast', color: '#6d4030', heal: .32, food: 36, buff: ['wolf', 90], desc: '15 % more damage for 90 s.', sell: 28 },
  goblin_c: { name: 'Goblin Surprise', kind: 'skewer', color: '#75803a', heal: .2, food: 18, desc: 'Either a stroke of genius or a stroke.', sell: 9 },
  orc_c: { name: 'Glazed Orc Shank', kind: 'roast', color: '#8a4b2c', heal: .45, food: 50, buff: ['hide', 100], desc: 'Take 20 % less damage for 100 s.', sell: 48 },
  spider_c: { name: 'Buttered Spider Leg', kind: 'skewer', color: '#a8643c', heal: .3, food: 34, buff: ['crit', 60], desc: 'Crunchy. Critical hits come easily for a minute.', sell: 60 },
  dragon_c: { name: 'Dragon Sirloin, rare', kind: 'roast', color: '#b0373c', heal: 1, food: 100, buff: ['dragon', 240], desc: 'Permanently +15 life. 25 % more damage for 4 min.', sell: 14000 },
  bread: { name: 'Loaf of Bread', kind: 'bread', color: '#c9904a', heal: .08, food: 30, desc: 'Honest bread.', price: 6, sell: 3 },
  apple: { name: 'Apple', kind: 'apple', color: '#c04a3f', heal: .05, food: 10, drink: 10, desc: 'Crisp and juicy.', price: 3, sell: 1 },
  berries: { name: 'Wild Berries', kind: 'apple', color: '#7a3f8a', heal: .04, food: 8, drink: 8, desc: 'Found on bushes. Probably fine.', sell: 2 },
  stew: { name: 'Bowl of Stew', kind: 'drink', color: '#a8643c', heal: .35, food: 55, drink: 25, buff: ['fed', 90], desc: 'Thick, brown and warm.', price: 22, sell: 10 },
  ale: { name: 'Mug of Ale', kind: 'drink', color: '#d9a441', heal: .04, food: 6, drink: 45, desc: 'Mostly water. Mostly.', price: 5, sell: 2 },
  hide: { name: 'Hide', kind: 'hide', color: '#8c6a4c', desc: 'For tents and leather.', sell: 22 },
  silk: { name: 'Spider Silk', kind: 'hide', color: '#dcd6e6', desc: 'Stronger than rope.', sell: 90 },
  bone: { name: 'Old Bone', kind: 'horn', color: '#e6dcc4', desc: 'It was somebody’s.', sell: 14 },
  rune: { name: 'Rune Core', kind: 'gem', color: '#79c9c4', desc: 'Still humming.', sell: 85 },
  scale: { name: 'Dragon Scale', kind: 'scale', color: '#8e3a35', desc: 'Hard as a promise.', sell: 9000 },
  warhorn: { name: 'General’s Warhorn', kind: 'horn', color: '#ddd2bd', sell: 2600 },
  crown: { name: 'Gilded Slime Crown', kind: 'horn', color: '#ffcf4a', desc: 'Sticky inside.', sell: 900 },
  // --- ur naturen ---
  stick: { name: 'Stick', kind: 'wood', color: '#8a6a4c', desc: 'For fires and tent poles.', sell: 1 },
  log: { name: 'Log', kind: 'log', color: '#7a5140', desc: 'Four sticks, or fuel for a forge.', sell: 6 },
  bark: { name: 'Bark', kind: 'bark', color: '#6d4a3f', desc: 'Dry. Catches fire quickly.', sell: 2 },
  leaf: { name: 'Leaves', kind: 'leaf', color: '#7fa356', desc: 'Kindling.', sell: 1 },
  herb: { name: 'Moonwort', kind: 'leaf', color: '#4f9a7a', desc: 'Every healing potion starts here.', sell: 6 },
  shroom: { name: 'Glowcap', kind: 'leaf', color: '#8fe6e0', desc: 'Do not eat it. Brew it.', sell: 24 },
  stone: { name: 'Stone', kind: 'stone', color: '#8d8a90', desc: 'Ring one around your fire.', sell: 1 },
  // --- mineraler ---
  coal: { name: 'Coal', kind: 'ore', color: '#3a3540', desc: 'The forge is always hungry.', sell: 12 },
  copper: { name: 'Copper Ore', kind: 'ore', color: '#c9764a', sell: 20 }, iron: { name: 'Iron Ore', kind: 'ore', color: '#9aa1a8', sell: 55 }, silver: { name: 'Moonsilver Ore', kind: 'ore', color: '#cfd8f0', sell: 260 },
  mythril: { name: 'Mythril Ore', kind: 'ore', color: '#7fe8dc', sell: 1900 }, adamant: { name: 'Adamantite Ore', kind: 'ore', color: '#5f9a78', sell: 11000 }, orichalcum: { name: 'Orichalcum Ore', kind: 'ore', color: '#ffb347', sell: 62000 },
  gem: { name: 'Cave Ruby', kind: 'gem', color: '#d94a5a', desc: 'Warm to the touch.', sell: 700 },
  // --- drycker med verkan ---
  potion: potion('Healing Potion', '#c8504a', p => p.heal(p.max * .35), 'Restores 35 % life.', 28, { heals: true }),
  potion2: potion('Greater Healing Potion', '#a32f3f', p => p.heal(p.max * .7), 'Restores 70 % life.', 160, { heals: true, big: true, lv: 5 }),
  mana: potion('Mana Potion', '#5b8fc4', p => p.gain(p.pool * .5), 'Restores half your Mana, Focus, Spirit, Resolve, Heat or Reagents.', 32),
  mana2: potion('Moonwell Draught', '#3f5fa8', p => { p.gain(p.pool); p.buffs.flow = 12 }, 'Restores your resource completely, then keeps it flowing for 12 s.', 190, { big: true, lv: 6 }),
  might: potion('Strength Potion', '#d9803a', p => { p.buffs.might = 30 }, '30 % more damage for 30 s.', 120, { lv: 3 }),
  iron_p: potion('Ironbark Tonic', '#8a7a5a', p => { p.buffs.hide = 45 }, 'Take 20 % less damage for 45 s.', 110, { lv: 3 }),
  swift: potion('Quicksilver Sip', '#b8c4cc', p => { p.buffs.haste2 = 40 }, 'Run 25 % faster for 40 s.', 80),
  antidote: potion('Antidote', '#7fae58', p => { p.sick = p.burn = p.slow = 0; p.heal(p.max * .1) }, 'Cures poison, burns and chills.', 24),
  ember: potion('Ember Cordial', '#e0683c', () => { s.warmth = 100 }, 'Warms you through, whatever the weather.', 60),
  shade: potion('Bottled Dusk', '#5b4a86', p => { p.hidden = 9 }, 'Invisible for 9 s. Guards hate this one.', 420, { lv: 8 }),
  phoenix: { name: 'Phoenix Tear', kind: 'potion', color: '#f0a04b', big: true, desc: 'Carried, not drunk. The only thing that brings a dead hero back, once, with half your life.', price: 25000, sell: 11000, lv: 10 },
}
// ---------- Fiskar ----------
/** [namn, färg, värde, sällsynthet, styrka 0–1, minsta spö] */
export const FISH = {
  roach: ['Roach', '#a8b5bd', 9, 60, .15, 0], perch: ['Striped Perch', '#8fae62', 18, 42, .25, 0], trout: ['Brook Trout', '#c9a07a', 38, 26, .35, 0], pike: ['Old Pike', '#5f7a4c', 95, 13, .55, 0], salmon: ['King Salmon', '#d98a6a', 160, 9, .55, 1], eel: ['Black Eel', '#3a3540', 240, 6, .6, 1],
  glass: ['Glassfish', '#bfe3ec', 1400, 2.4, .5, 1], golden: ['Golden Carp', '#f0c25a', 6500, .9, .7, 2], moonray: ['Moonray', '#9fb4ff', 38000, .32, .8, 2], ember_f: ['Emberfin', '#e0683c', 140000, .1, .85, 3], leviathan: ['Leviathan Fry', '#2f8f84', 900000, .03, .95, 4],
}
for (const [id, [name, color, sell, , , rod]] of Object.entries(FISH)) { items[id] = { name, kind: 'fish', color, sell, fish: true, food: 10, heal: .06, raw: true, cook: rod < 2 ? 'fish_c' : undefined, desc: rod > 1 ? 'Too precious to eat. Sell it.' : 'Fresh.' } }
items.fish_c = { name: 'Grilled Fish', kind: 'fish', color: '#b0703d', heal: .3, food: 36, buff: ['flow', 30], desc: 'Your strength recovers quickly for 30 s.', sell: 34 }

// ---------- Kvalitet ----------
/** Drycker finns i fyra kvaliteter. Id:t får ett tillägg: potion~0 är vattnig, potion~3 ett mästerverk. */
export const GRADES = [['Watery', .65, .55], ['', 1, 1], ['Fine', 1.35, 1.8], ['Masterwork', 1.8, 3.4]]
for (const [id, it] of Object.entries(items)) if (it.use) for (const q of [0, 2, 3]) {
  const [word, k, value] = GRADES[q]; items[`${id}~${q}`] = { ...it, base: id, grade: q, name: `${word} ${it.name}`, price: Math.round(it.price * value), sell: Math.max(2, Math.round(it.sell * value)), desc: `${it.desc} ${q ? `${Math.round((k - 1) * 100)} % stronger.` : 'Thin stuff: a third weaker.'}`, use: p => strength(p, k, it) }
}
/** Samma verkan, starkare eller svagare. */
function strength(p, k, it) { const heal = p.heal, gain = p.gain, was = { ...p.buffs }; p.heal = (n, q) => heal.call(p, n * k, q); p.gain = n => gain.call(p, n * k); try { it.use(p) } finally { delete p.heal; delete p.gain } for (const b in p.buffs) if (p.buffs[b] !== was[b]) p.buffs[b] *= k; if (it === items.ember && k < 1) s.warmth = 70 }
export const baseOf = id => id.split('~')[0], gradeOf = id => items[id]?.grade ?? 1, graded = (id, q) => q === 1 ? id : `${id}~${q}`

// ---------- Smitt gods ----------
/** Varor en smed kan göra och sälja: vapen och rustningar för varje nivå, i tre kvaliteter. */
const kinds = { swordsman: 'Blade', knight: 'Maul', hunter: 'Bow', mage: 'Staff', alchemist: 'Glassware', smith: 'Hammer' }
for (let t = 1; t < TIERS; t++) for (const cls in kinds) { const worth = Math.round(COST[t] * .42); items[`w.${cls}.${t}`] = { name: weapons[cls][t], kind: 'blade', color: '#cfd6da', gear: { cls, t, slot: 'w' }, sell: worth, desc: `Tier ${t + 1} ${kinds[cls].toLowerCase()}.` }; items[`a.${cls}.${t}`] = { name: armours[cls][t], kind: 'plate', color: '#aab4c0', gear: { cls, t, slot: 'a' }, sell: worth, desc: `Tier ${t + 1} armour.` } }
export const oreFor = t => ORE[t]
/** Vad en sak är värd för den som köper. */
export const worth = id => items[id]?.sell ?? 0
/** Kategorier: vem köper vad. */
export const isFood = it => ['meat', 'roast', 'skewer', 'jelly', 'fish', 'bread', 'apple', 'drink'].includes(it.kind), isPotion = it => it.kind === 'potion', isMetal = it => ['ore', 'blade', 'plate', 'log', 'hide', 'gem', 'horn'].includes(it.kind)
