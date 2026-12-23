/** Hantverk: brygga, smida och laga. Kvaliteten följer yrket, övningen och platsen. */
import { G } from '../core/game.js'
import { s, save, craft, hone, level, gearOf } from '../core/state.js'
import { items, graded, oreFor } from './goods.js'
import { have, give } from './larder.js'
import { TIERS, LEVEL } from '../core/gear.js'
import { random, clamp, min } from '../core/math.js'

/** Alkemi. lv = hantverksnivå som krävs. */
export const BREWS = [
  { id: 'potion', need: { herb: 2, jelly: 1 }, lv: 0, n: 2 }, { id: 'mana', need: { shroom: 1, herb: 1 }, lv: 1, n: 2 }, { id: 'antidote', need: { herb: 2, leaf: 1 }, lv: 0, n: 2 }, { id: 'ember', need: { coal: 1, herb: 1, berries: 1 }, lv: 1, n: 2 },
  { id: 'might', need: { herb: 2, wolf: 1, berries: 2 }, lv: 3, n: 2 }, { id: 'swift', need: { shroom: 1, berries: 3 }, lv: 3, n: 2 }, { id: 'iron_p', need: { bark: 3, iron: 1, herb: 1 }, lv: 4, n: 2 }, { id: 'potion2', need: { herb: 5, jelly: 3, shroom: 1 }, lv: 6, n: 2 },
  { id: 'mana2', need: { shroom: 3, rune: 1 }, lv: 7, n: 2 }, { id: 'shade', need: { silk: 2, shroom: 3, coal: 1 }, lv: 9, n: 1 }, { id: 'phoenix', need: { scale: 1, gem: 3, herb: 8, rune: 4 }, lv: 15, n: 1 },
  { id: 'giggle', need: { berries: 2, shroom: 1 }, lv: 1, n: 2 }, { id: 'fizz', need: { berries: 3, honey: 1 }, lv: 1, n: 2 }, { id: 'mystery', need: { leaf: 2, berries: 1, jelly: 1 }, lv: 0, n: 3 }, { id: 'charm', need: { herb: 2, honey: 1, berries: 1 }, lv: 2, n: 2 },
  { id: 'cloud', need: { jelly: 2, shroom: 1, milk: 1 }, lv: 3, n: 2 }, { id: 'tiny_p', need: { button: 3, shroom: 1 }, lv: 3, n: 2 }, { id: 'float', need: { jelly: 3, silk: 1 }, lv: 4, n: 2 }, { id: 'mischief', need: { small: 1, shroom: 2, carrot: 2 }, lv: 5, n: 2 },
  { id: 'thunder', need: { rune: 1, copper: 2, herb: 1 }, lv: 6, n: 2 }, { id: 'giant_p', need: { orc: 1, herb: 3, egg: 2 }, lv: 6, n: 2 }, { id: 'honey_p', need: { honey: 3, shroom: 2, silver: 1 }, lv: 7, n: 2 }, { id: 'hiccup', need: { spice: 4, coal: 2, rune: 1 }, lv: 8, n: 2 }, { id: 'goldfinger', need: { honey: 2, gem: 1, copper: 6 }, lv: 10, n: 1 },
]
/** Maträtter. @meat och @fish betyder vad som helst av det slaget. Det som är simple går över öppen eld, resten kräver en spis. */
export const DISHES = [
  { id: 'shroom_s', need: { button: 2, stick: 1 }, simple: true }, { id: 'potato_b', need: { potato: 1 }, simple: true }, { id: 'apple_b', need: { apple: 1, honey: 1 }, simple: true }, { id: 'toast', need: { bread: 1, cheese: 1 }, simple: true }, { id: 'eggs_f', need: { egg: 2 }, simple: true }, { id: 'broth', need: { '@meat': 1, potato: 1, carrot: 1 }, simple: true }, { id: 'fish_h', need: { '@fish': 1, herb: 1, stick: 1 }, simple: true }, { id: 'tea', need: { herb: 1, honey: 1 }, simple: true, n: 2 },
  { id: 'omelette', need: { egg: 3, cheese: 1, button: 1 } }, { id: 'pie', need: { '@meat': 2, flour: 1, potato: 1 } }, { id: 'chowder', need: { '@fish': 2, milk: 1, potato: 1 } }, { id: 'dumplings', need: { flour: 1, '@meat': 1, herb: 1 } }, { id: 'noodles', need: { flour: 1, egg: 1, spice: 2 } }, { id: 'curry', need: { rice: 1, '@meat': 1, spice: 1, carrot: 1 } }, { id: 'riceballs', need: { rice: 1, '@fish': 1 }, n: 2 }, { id: 'pancakes', need: { flour: 1, egg: 1, milk: 1, honey: 1 } },
  { id: 'tart', need: { flour: 1, egg: 1, berries: 3, honey: 1 } }, { id: 'salad', need: { herb: 2, berries: 2, leaf: 2 } }, { id: 'pudding', need: { jelly: 2, milk: 1, honey: 1 } }, { id: 'sorbet', need: { milk: 1, berries: 3 } }, { id: 'feast', need: { '@meat': 4, '@fish': 2, bread: 2, cheese: 1, spice: 2, berries: 3 } },
]
const group = k => Object.keys(s.bag).filter(id => items[id]?.raw && (k === '@fish' ? items[id].fish && items[id].cook : items[id].kind === 'meat' && id !== 'dragon')).sort((a, b) => items[a].sell - items[b].sell)
export const larderOf = k => k[0] === '@' ? group(k).reduce((n, id) => n + have(id), 0) : have(k)
export const stocked = need => Object.entries(need).every(([k, n]) => larderOf(k) >= n)
/** Lagar en rätt. Billigaste köttet och fisken går åt först. */
export function prepare(d) { if (!stocked(d.need)) return false; for (const [k, n] of Object.entries(d.need)) { if (k[0] !== '@') { give(k, -n); continue } let left = n; for (const id of group(k)) { const u = min(left, have(id)); if (u) give(id, -u); if (!(left -= u)) break } } give(d.id, d.n ?? 1); hone('hunter', G.player.clsId === 'hunter' ? .8 : 0); G.audio.play('sizzle'); G.earn(6 + Math.round(items[d.id].sell * .25)); (s.deeds ??= {}).cooked = (s.deeds.cooked ?? 0) + 1; save(); return true }
/** Smide: [malm, kol, hudar eller stockar] växer med nivån. */
export function forgeNeed(t, slot) { const ore = oreFor(t), n = 3 + Math.floor(t * 1.1) + (slot === 'a' ? 2 : 0), N = { [ore]: n, coal: 2 + Math.floor(t / 2) }; slot === 'a' ? N.hide = 2 + Math.floor(t / 3) : N.log = 1 + Math.floor(t / 4); if (t === 6 || t > 11) N.scale = t === 13 ? 12 : t === 12 ? 6 : 3; if (t > 7) N.gem = t - 6; return N }
export const forgeLevel = t => min(20, Math.max(0, Math.round((t - 1) * 1.7)))
export const enough = need => Object.entries(need).every(([k, n]) => have(k) >= n)
const spend = need => { for (const k in need) give(k, -need[k]) }
/** Skickligheten i det hantverk stationen kräver. Den som har fel yrke kan bara grunderna. */
export const skillFor = kind => G.player.clsId === (kind === 'brew' ? 'alchemist' : 'smith') ? craft(kind === 'brew' ? 'alchemist' : 'smith').l : -1
/** 0 vattnig … 3 mästerverk. bench = 1 vid en riktig arbetsplats, 0 i fält. */
export function grade(kind, lv, bench = 1) { const k = skillFor(kind); if (k < 0) return 0; const x = random() * .55 + clamp((k - lv) * .055, 0, .55) + bench * .16 + s.stats.sen * .004; return x > .98 ? 3 : x > .62 ? 2 : x > .2 ? 1 : 0 }
export function brew(b, bench) {
  if (!enough(b.need)) return null; const k = skillFor('brew'); if (k < b.lv) return null; spend(b.need); const q = b.id === 'phoenix' ? 1 : grade('brew', b.lv, bench), id = graded(b.id, q); give(id, b.n); hone('alchemist', 1.2 + b.lv * .35); G.audio.play('bubble'); G.earn(8 + b.lv * 14); (s.deeds ??= {}).brewed = (s.deeds.brewed ?? 0) + b.n; save(); return id
}
/** Smider ett föremål att sälja, eller tar på det direkt om det är till dig. */
export function forge(cls, t, slot) {
  const need = forgeNeed(t, slot); if (!enough(need) || skillFor('forge') < forgeLevel(t)) return null; spend(need); const id = `${slot}.${cls}.${t}`; give(id, 1); hone('smith', 2 + t * 1.1); G.audio.play('anvil'); G.earn(20 + t * t * 26); (s.deeds ??= {}).forged = (s.deeds.forged ?? 0) + 1; save(); return id
}
/** Tar på ett smitt föremål i den egna klassen. */
export function wear(id) { const g = items[id].gear, own = gearOf(g.cls); if (g.cls !== G.player.clsId || own[g.slot] >= g.t || level() < LEVEL[g.t] || !have(id)) return false; give(id, -1); own[g.slot] = g.t; const p = G.player, f = p.life / p.max; p.setClass(g.cls); p.life = Math.round(p.max * f); G.hud.refreshSkills(); G.audio.play('equip'); save(); return true }
export const tiers = () => Array.from({ length: TIERS - 1 }, (_, i) => i + 1)
