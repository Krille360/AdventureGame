/** Sparfil och utveckling. */
import { floor } from './math.js'
import { weaponPower } from './gear.js'
const KEY = 'eldoria-v4', OLD = ['eldoria-v3', 'eldoria-world-v2']
const fresh = () => ({ cls: null, exp: 0, gold: 60, life: 100, boots: false, vigor: 0, quest: 0, kills: 0, run: 0, win: false, found: [0], loot: [], contracts: {}, accepted: [], base: {}, bounties: [], done: 0, track: null, totals: {}, slain: {}, observed: [], team: [], bag: { potion: 3 }, quick: ['potion', 'mana', null, null], eaten: 0, camps: {}, dead: {}, learned: {}, slots: {}, mastery: {}, gear: {}, horses: [], horse: null, debts: {}, met: [], arena: 0, pvp: true, tips: {}, sens: .0032, volume: .8, music: .7, quality: 'high' })
export const s = fresh()
let blockSave = false

try {
  const saved = localStorage.getItem(KEY)
  if (saved) Object.assign(s, JSON.parse(saved))
  else for (const k of OLD) {
    // ta med framstegen från äldre versioner. Kartan är ny, så platser börjar om.
    const o = JSON.parse(localStorage.getItem(k) || 'null'); if (!o) continue
    for (const f of ['cls', 'gold', 'exp', 'quest', 'kills', 'run', 'win', 'contracts', 'vigor', 'boots', 'eaten', 'sens', 'volume', 'music', 'quality']) if (o[f] !== undefined) s[f] = o[f]
    if (o.bag) s.bag = o.bag; s.bag.potion = (s.bag.potion ?? 0) + (o.pots ?? 3); for (let i = 0; i < (o.blade ?? 0); i++) s.gold += 60 + i * 55; if (o.exp > 200) s.gold += 500; break
  }
  // skulder räknas per land sedan 5.0
  if (s.bounty) { s.debts.empire = s.bounty } delete s.bounty
} catch { /* privat läge: spela utan sparfil */ }

export function save(extra) { if (blockSave) return; try { localStorage.setItem(KEY, JSON.stringify(Object.assign(s, extra))) } catch { /* fullt eller spärrat */ } }
export function wipe() { blockSave = true; try { for (const k of [KEY, ...OLD]) localStorage.removeItem(k) } catch { /* inget att göra */ } location.reload() }

export const xpFor = l => floor(70 * (l - 1) ** 1.85)
export function level() { let l = 1; while (l < 60 && s.exp >= xpFor(l + 1)) l++; return l }
export const gearOf = (cls = s.cls) => (s.gear[cls] ??= { w: 0, a: 0 })
export const power = (cls = s.cls ?? 'swordsman') => (1 + (level() - 1) * .07) * weaponPower(cls, gearOf(cls).w)
export const rank = () => ['F', 'F', 'C', 'A', 'S'][s.quest]

// ---------- Övning ger färdighet ----------
const need = l => 7 + l * 6
/** Skicklighet 0–10 i en förmåga, och hur långt det är till nästa. */
export function mastery(id) { let x = s.mastery[id] ?? 0, l = 0; while (l < 10 && x >= need(l)) { x -= need(l); l++ } return { l, k: l < 10 ? x / need(l) : 1 } }
export const masteryBoost = id => 1 + mastery(id).l * .07
/** Returnerar ny nivå om övningen gav en. Dockor räcker bara till nivå 4. */
export function practise(id, n = 1, cap = 10) { const a = mastery(id).l; if (a >= cap) return 0; s.mastery[id] = (s.mastery[id] ?? 0) + n; const b = mastery(id).l; return b > a ? b : 0 }
