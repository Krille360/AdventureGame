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
]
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
