/**
 * Handeln. Varje stad har fyra köpare med egen kassa och eget lager: köket,
 * apoteket, smedjan och gillet. Jägare och alkemister bland folket fyller på,
 * långsamt och utan finess, och invånarna handlar. Gillet köper allt som
 * äventyrare släpar hem, men bara så länge pengarna räcker, och får in nya
 * genom att sälja vidare till butikerna.
 */
import { G } from '../core/game.js'
import { s, save, level } from '../core/state.js'
import { items, isFood, isPotion, isMetal, gradeOf, baseOf, graded, oreFor } from './goods.js'
import { have, give } from './larder.js'
import { seats, townHere } from '../world/map.js'
import { TIERS } from '../core/gear.js'
import { random, floor, clamp, max, min, pick, round } from '../core/math.js'

const HOUR = 45 // sekunder i spelet
const KINDS = {
  kitchen: { name: 'The kitchen', takes: it => isFood(it), purse: 700, income: 46, cap: 3500 }, apothecary: { name: 'The apothecary', takes: (it, id) => isPotion(it) || ['herb', 'shroom', 'jelly', 'rune'].includes(id), purse: 1500, income: 85, cap: 9000 },
  smithy: { name: 'The smithy', takes: it => isMetal(it), purse: 4000, income: 160, cap: 60000 }, guild: { name: 'The Guild', takes: () => true, purse: 6000, income: 0, cap: 1e9 },
}
const cityId = () => { const c = townHere(G.player.pos.x, G.player.pos.z, 10); return c && c.id !== 'empire' ? c.id : 'empire' }
/** Lagret för en köpare i en stad. Storstäderna har större kassor. */
export function store(kind, city = cityId()) {
  if (kind === 'guild') city = 'empire'; const T = s.trade ??= { t: 0, shops: {} }, key = city + '.' + kind; if (T.shops[key]) return T.shops[key]; const big = city === 'empire' ? 2.4 : seats.find(c => c.id === city)?.capital ? 1.5 : 1, K = KINDS[kind], S = T.shops[key] = { gold: round(K.purse * big), big, stock: {} }
  if (kind === 'kitchen') Object.assign(S.stock, { bread: 9, apple: 10, ale: 10, stew: 4, small_c: 3, potato: 8, carrot: 8, egg: 8, flour: 5, milk: 5, cheese: 4, button: 6, honey: 3, spice: city === 'beast' ? 8 : 2, rice: city === 'beast' || city === 'human' ? 7 : 2, toast: 2, ...Object.fromEntries(specials(city).map(id => [id, 2])) }); if (kind === 'apothecary') Object.assign(S.stock, { 'potion~0': 4, potion: 3, 'mana~0': 3, mana: 2, antidote: 3, 'might~0': 2, ember: 2, swift: 1, mystery: 3, giggle: 2, fizz: 2, charm: 1, cloud: 1, 'tiny_p~0': 1 }); if (kind === 'smithy') Object.assign(S.stock, { iron: 3, copper: 5, coal: 8 }); return S
}
/** Brist driver upp priset, överflöd sänker det. */
const demand = (S, id) => clamp(1.3 - (S.stock[id] ?? 0) * .07, .55, 1.3)
export const buyPrice = (kind, id) => { const it = items[id]; return max(1, round((it.price ?? it.sell * 2.1) * clamp(1.35 - (store(kind).stock[id] ?? 0) * .05, .85, 1.35))) }
export const sellPrice = (kind, id) => max(1, round(items[id].sell * (kind === 'guild' ? .85 : demand(store(kind), id)) * (kind === 'apothecary' && G.player.clsId === 'alchemist' ? 1.15 : 1) * (kind === 'kitchen' && G.player.clsId === 'hunter' ? 1.15 : 1) * (kind === 'smithy' && G.player.clsId === 'smith' ? 1.15 : 1)))
export const takes = (kind, id) => KINDS[kind].takes(items[id], id)
export const purse = kind => store(kind).gold
/** Säljer n stycken. Returnerar hur många köparen hade råd med. */
export function sellTo(kind, id, n = 1) {
  const S = store(kind); let sold = 0, sum = 0; while (sold < n && have(id) > 0) { const c = sellPrice(kind, id); if (S.gold < c) break; S.gold -= c; s.gold += c; sum += c; give(id, -1); S.stock[id] = (S.stock[id] ?? 0) + 1; sold++ }
  if (sold) { G.audio.play('coin'); if (kind === 'apothecary' && isPotion(items[id]) || kind === 'kitchen' && isFood(items[id]) || kind === 'smithy' && items[id].gear) (s.deeds ??= {}).supplied = (s.deeds.supplied ?? 0) + sold; save() } return { sold, sum }
}
export function buyFrom(kind, id, n = 1) { const S = store(kind); let got = 0; while (got < n && (S.stock[id] ?? 0) > 0) { const c = buyPrice(kind, id); if (s.gold < c) break; s.gold -= c; S.gold += c; if (--S.stock[id] <= 0) delete S.stock[id]; give(id, 1); got++ } if (got) { G.audio.play('coin'); save() } return got }

// ---------- Folkets eget arbete ----------
/** Vad varje stads kök är känt för. */
const SPECIAL = { empire: ['pie', 'pancakes', 'tart', 'broth', 'omelette'], elf: ['salad', 'tea', 'sorbet', 'dumplings'], beast: ['curry', 'noodles', 'shroom_s', 'fish_h'], human: ['chowder', 'riceballs', 'tea', 'potato_b'] }
function specials(city) { const c = seats.find(q => q.id === city); return SPECIAL[c?.realm ?? city] ?? SPECIAL.empire }
const PANTRY = ['potato', 'carrot', 'egg', 'flour', 'milk', 'cheese', 'button', 'honey', 'spice', 'rice']
const cooked = ['small_c', 'game_c', 'small_c', 'wolf_c', 'fish_c'], brewed = ['potion', 'potion', 'mana', 'mana', 'antidote', 'might', 'swift', 'ember', 'iron_p', 'potion2', 'mana2', 'mystery', 'mystery', 'giggle', 'fizz', 'charm', 'cloud', 'tiny_p', 'float', 'mischief', 'thunder', 'giant_p', 'honey_p', 'hiccup']
const count = S => Object.values(S.stock).reduce((a, b) => a + b, 0), take = (S, id) => { if (--S.stock[id] <= 0) delete S.stock[id] }
function hour() {
  for (const key in s.trade.shops) {
    const S = s.trade.shops[key], kind = key.split('.')[1], K = KINDS[kind]; if (S.closed) continue; S.gold = min(K.cap * S.big, S.gold + round(K.income * S.big)); const add = (id, cap, n = 1) => { if ((S.stock[id] ?? 0) < cap) S.stock[id] = (S.stock[id] ?? 0) + n }
    if (kind === 'kitchen') { add('bread', 10, 2); add('ale', 10, 2); add('apple', 10); if (random() < .5) add('stew', 5); if (random() < .4) add(pick(cooked), 3); for (let i = 0; i < 3; i++) add(pick(PANTRY), 9, 2); if (random() < .6) add(pick(specials(key.split('.')[0])), 3) } // jägarna i trakten bär in lite var dag
    if (kind === 'apothecary' && random() < .55) { const id = pick(brewed); if (level() + 3 >= (items[id].lv ?? 1)) add(random() < .72 ? graded(id, 0) : id, 4) } // byns alkemister brygger tunt
    if (kind === 'smithy' && random() < .6) add(pick(['copper', 'coal', 'iron', 'coal']), 8)
    // invånarna handlar det mesta som ligger framme
    const L = Object.keys(S.stock); for (let i = 0; i < 2 + S.big && L.length; i++) { const id = pick(L); if (kind !== 'guild' && S.stock[id] > 0 && random() < .4) { const it = items[id]; if (it) { S.gold = min(K.cap * S.big, S.gold + min(400, round((it.price ?? it.sell * 1.6)))); take(S, id) } } }
  }
  // gillet säljer vidare till dem som har råd
  const g = store('guild'), L = Object.keys(g.stock).sort((a, b) => items[b].sell - items[a].sell); let sold = 0
  for (const id of L) { if (sold >= 5) break; for (const kind of ['kitchen', 'apothecary', 'smithy']) for (const city of ['empire', ...seats.map(c => c.id)]) { const S = s.trade.shops[city + '.' + kind]; if (!S || sold >= 5 || !g.stock[id] || !KINDS[kind].takes(items[id], id)) continue; const c = round(items[id].sell * 1.12); if (S.gold > c * 1.4) { S.gold -= c; g.gold += c; take(g, id); S.stock[id] = (S.stock[id] ?? 0) + 1; sold++ } } }
  // dyrgripar går till samlare utifrån, någon gång ibland
  if (L.length && random() < .25) { const id = L[0]; if (g.stock[id]) { g.gold += round(items[id].sell * 1.2); take(g, id) } } if (g.gold < 1200) g.gold += 90 // avgifter och soppa
}
export function updateTrade(dt) { const T = s.trade ??= { t: 0, shops: {} }; if (!Object.keys(T.shops).length) for (const k in KINDS) store(k, 'empire'); T.t += dt; if (T.t > HOUR) { T.t -= HOUR; hour(); G.premises?.hour() } }
/** Tiden gick medan man sov. */
export const pass = hours => { for (let i = 0; i < hours; i++) { hour(); G.premises?.hour() } }
export const stockOf = kind => Object.entries(store(kind).stock).filter(([id]) => items[id]).sort((a, b) => baseOf(a[0]).localeCompare(baseOf(b[0])) || gradeOf(a[0]) - gradeOf(b[0]))
void floor; void oreFor; void TIERS; void count
