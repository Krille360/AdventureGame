/**
 * Medfödda förmågor. När en hjälte skapas läser kristallen av den: oftast en
 * förmåga ur klassens hela lista, ibland ingen, mycket sällan två eller tre.
 * Rangen avgör hur stark den är. S har en chans på tio miljoner, och varje rang
 * under är hundra gånger vanligare tills det inte går längre.
 */
import { s, save } from '../core/state.js'
import { random } from '../core/math.js'

export const RANKS = ['F', 'E', 'D', 'C', 'B', 'A', 'S']
export const ODDS = { S: 1e-7, A: 1e-5, B: 1e-3, C: 1e-1, D: .2, E: .3 } // resten är F
export const POWER = { F: .7, E: .85, D: 1, C: 1.3, B: 1.7, A: 2.4, S: 4 }
export const HUE = { F: '#9a94a0', E: '#8fae62', D: '#5b9ec4', C: '#8a62b0', B: '#e0683c', A: '#e2493c', S: '#f0c25a' }
export const COUNT = [.04, .9489, .01, .0011] // ingen, en, två, tre
const rollRank = () => { const r = random(); let sum = 0; for (const k of ['S', 'A', 'B', 'C', 'D', 'E']) if (r < (sum += ODDS[k])) return k; return 'F' }
/** list = klassens förmågor ur boken. Returnerar [{ id, rank }]. */
export function roll(list) {
  let r = random(), n = 0; while (n < 3 && (r -= COUNT[n]) >= 0) n++
  const pool = [...list], out = []; for (let i = 0; i < n && pool.length; i++) out.push({ id: pool.splice(Math.floor(random() * pool.length), 1)[0].id, rank: rollRank() }); return out
}
export const giftOf = id => s.gifts?.find(g => g.id === id)
/** Det man lärt sig i skola eller ur böcker är rang D. */
export const rankOf = id => giftOf(id)?.rank ?? 'D'
export const giftPower = id => POWER[rankOf(id)]
/** En svag medfödd förmåga går att slipa upp till vad en lärare kan. */
export function refine(id) { const g = giftOf(id); if (g && RANKS.indexOf(g.rank) < 2) { g.rank = 'D'; save() } }
