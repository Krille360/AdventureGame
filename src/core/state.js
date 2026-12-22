/** Sparfil och utveckling. */
import { floor } from './math.js'
const KEY = 'eldoria-v3', OLD = 'eldoria-world-v2'
const fresh = () => ({ cls: null, exp: 0, gold: 0, life: 100, pots: 3, blade: 0, boots: false, vigor: 0, quest: 0, kills: 0, run: 0, win: false, found: [0], loot: [], contracts: {}, track: null, totals: {}, slain: {}, observed: [], team: [], bag: {}, eaten: 0, camps: {}, dead: {}, sens: .0032, volume: .8, music: .7, quality: 'high', flipped: false })
export const s = fresh()
let blockSave = false

try {
  const saved = localStorage.getItem(KEY)
  if (saved) Object.assign(s, JSON.parse(saved))
  else {
    // ta med framstegen från version 2
    const o = JSON.parse(localStorage.getItem(OLD) || 'null')
    if (o) for (const k of ['gold', 'exp', 'pots', 'blade', 'quest', 'kills', 'run', 'win', 'loot', 'contracts', 'team', 'sens']) if (o[k] !== undefined) s[k] = o[k]
  }
} catch { /* privat läge: spela utan sparfil */ }

export function save(extra) { if (blockSave) return; try { localStorage.setItem(KEY, JSON.stringify(Object.assign(s, extra))) } catch { /* fullt eller spärrat */ } }
export function wipe() { blockSave = true; try { localStorage.removeItem(KEY); localStorage.removeItem(OLD) } catch { /* inget att göra */ } location.reload() }

export const xpFor = l => floor(70 * (l - 1) ** 1.85)
export function level() { let l = 1; while (l < 60 && s.exp >= xpFor(l + 1)) l++; return l }
export const power = () => 1 + (level() - 1) * .11 + s.blade * .09
export const rank = () => ['F', 'F', 'C', 'A', 'S'][s.quest]
