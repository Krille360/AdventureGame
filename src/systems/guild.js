/**
 * Gillet: rangordning, betalning och vem som får gå upp för trappan.
 * Rang F till A förtjänar man med uppdrag. S går inte att förtjäna på tavlan,
 * den ger gillesmästaren till den som gjort det ingen annan gör.
 */
import { G } from '../core/game.js'
import { s, save, level } from '../core/state.js'
import { clamp, round } from '../core/math.js'

export const LADDER = ['F', 'E', 'D', 'C', 'B', 'A', 'S']
export const step = r => r === 'SS' ? 7 : r === 'SSS' ? 8 : LADDER.indexOf(r)
/** Anseende och nivå som krävs för varje rang. */
const NEED = { E: [30, 3], D: [130, 7], C: [420, 12], B: [1300, 19], A: [3600, 27] }
const STANDING = { F: 10, E: 25, D: 60, C: 140, B: 320, A: 700, S: 1400, SS: 2200, SSS: 3000 }
/** Lön per rang: [lägst, högst]. Tak: F några hundra, S en kvarts miljon. */
export const PAY = { F: [60, 300], E: [500, 2000], D: [2500, 10000], C: [12000, 50000], B: [40000, 100000], A: [90000, 175000], S: [180000, 230000], SS: [200000, 240000], SSS: [220000, 250000] }
/** Hur svårt ett uppdrag är inom sin rang, 0 till 1, blir pengar. */
export const pay = (rank, k) => { const [a, b] = PAY[rank], v = a + (b - a) * clamp(k), q = v > 50000 ? 5000 : v > 5000 ? 500 : v > 500 ? 50 : 5; return Math.min(b, round(v / q) * q) }
export const next = () => LADDER[LADDER.indexOf(s.rank) + 1] ?? null
/** Vad som saknas till nästa rang. */
export function progress() { const n = next(); if (!n) return null; if (n === 'S') return { rank: 'S', secret: true }; const [st, lv] = NEED[n]; return { rank: n, standing: s.standing, need: st, level: lv, ok: s.standing >= st && level() >= lv } }
export function promote() { const p = progress(); if (!p?.ok) return null; s.rank = p.rank; save(); G.audio.play('level'); G.hud.system('Promotion', [`Your guild card now says <b>rank ${s.rank}</b>.`, 'Better quests hang on the board. So do worse ideas.']); return s.rank }
export const reward = rank => { s.standing += STANDING[rank] ?? 10; const D = s.deeds ??= {}; if (step(rank) >= 5) D.high = (D.high ?? 0) + 1; if (step(rank) >= 7) { D.ss = (D.ss ?? 0) + 1; if (!s.upstairs) { s.upstairs = 'asked' } } }
/** Man får ta uppdrag upp till ett steg över sin egen rang. S och uppåt kräver A. */
export const allowed = rank => step(rank) <= 5 ? step(rank) <= step(s.rank) + 1 : step(s.rank) >= 5

// ---------- S-rang ----------
/** Allt måste vara uppfyllt samtidigt. */
export const trials = () => { const D = s.deeds ?? {}, bottoms = Object.values(s.depths ?? {}).filter(d => d.done).length; return [
  ['Hold rank A', step(s.rank) >= 5], ['Reach level 45', level() >= 45], ['Finish 50 quests', s.done >= 50, `${s.done} / 50`], ['Finish 8 quests of rank A or higher', (D.high ?? 0) >= 8, `${D.high ?? 0} / 8`], ['Finish 2 quests of rank SS or higher', (D.ss ?? 0) >= 2, `${D.ss ?? 0} / 2`],
  ['Reach the bottom of every dungeon', bottoms >= 3, `${bottoms} / 3`], ['Slay or befriend 3 dragons', dragons() >= 3, `${dragons()} / 3`], ['Win the arena championship', s.arena >= 6, `${s.arena} / 6`], ['Owe nothing to any crown', !Object.values(s.debts).some(v => v > 0)]] }
const dragons = () => { const L = new Set(Object.keys(s.slain ?? {}).filter(i => s.slain[i])); for (const i in s.wyrms ?? {}) if ((s.wyrms[i]?.r ?? 0) > 28) L.add(i); return L.size }
export const worthy = () => trials().every(t => t[1])
export function crownS() { if (!worthy() || s.srank) return false; s.srank = true; s.rank = 'S'; save(); G.audio.play('learn'); G.audio.play('level'); G.fx.pillar(G.player.pos, 1.6, 12, '#f0c25a', 1.6); G.hud.system('Rank S', [`<b>${s.hero.name}</b> is an S-rank adventurer of Eldoria.`, 'There are four others. They have all been told to be nice to you.']); return true }
