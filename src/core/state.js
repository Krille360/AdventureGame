/** Sparfil och utveckling. */
import { floor } from './math.js'
import { weaponPower } from './gear.js'
const fresh = () => ({ cls: null, hero: { name: 'Kai', look: {}, people: 'human' }, stats: { str: 0, agi: 0, vit: 0, int: 0, sen: 0 }, title: null, exp: 0, gold: 60, life: 100, boots: false, vigor: 0, quest: 0, kills: 0, run: 0, win: false, found: [0], loot: [], contracts: {}, accepted: [], base: {}, bounties: [], done: 0, track: null, totals: {}, slain: {}, observed: [], team: [], bag: { potion: 3, bread: 2 }, quick: ['potion', 'mana', null, null], eaten: 0, camps: {}, dead: {}, learned: {}, slots: {}, mastery: {}, craft: {}, gear: {}, food: 100, water: 100, warmth: 100, skin: 3, skins: 1, day: 0, clock: .08, standing: 0, rank: 'F', srank: false, deeds: {}, gifts: null, graves: {}, trade: null, premises: {}, tools: {}, rod: null, depths: {}, tent: null, pact: true, horses: [], horse: null, debts: {}, met: [], passes: {}, arena: 0, pvp: true, tips: {}, sens: .0032, volume: .8, music: .7, quality: 'high', first: false, autoGfx: false })
export const s = fresh()
let key = null, onSave = null
/** Fyller spelet med en hjältes framsteg. key = var de ska sparas, null = ingenstans. */
export function open(k, data, saved) {
  key = k; onSave = saved; for (const f in s) delete s[f]; Object.assign(s, fresh(), data ?? {}); s.stats = { ...fresh().stats, ...s.stats }; if (data && data.rank == null) s.rank = ['F', 'F', 'D', 'C', 'B'][s.quest] ?? 'F'
  if (s.bounty) s.debts.empire = s.bounty; delete s.bounty // skulder räknas per land sedan 5.0
}
/** Läser framsteg från äldre versioner. Från 2 och 3 följer det viktigaste med. */
export function translate({ version, data: o }) {
  if (version === 'eldoria-v4') return o
  const n = {}; for (const f of ['gold', 'exp', 'quest', 'kills', 'run', 'win', 'contracts', 'vigor', 'boots', 'eaten', 'sens', 'volume', 'music', 'quality', 'cls']) if (o[f] !== undefined) n[f] = o[f]
  n.bag = o.bag ?? {}; n.bag.potion = (n.bag.potion ?? 0) + (o.pots ?? 3); n.gold ??= 60; for (let i = 0; i < (o.blade ?? 0); i++) n.gold += 60 + i * 55; if (o.exp > 200) n.gold += 500; return n
}
export function save(extra) { Object.assign(s, extra); if (!key) return; try { localStorage.setItem(key, JSON.stringify(s)); onSave?.() } catch { /* fullt eller spärrat */ } }
/** Börjar om med samma hjälte. */
export function wipe() { const k = key, h = s.hero, c = s.cls; key = null; try { localStorage.setItem(k, JSON.stringify({ hero: h, cls: c })) } catch { /* inget att göra */ } location.reload() }

export const xpFor = l => floor(70 * (l - 1) ** 1.85)
export function level() { let l = 1; while (l < 60 && s.exp >= xpFor(l + 1)) l++; return l }
export const gearOf = (cls = s.cls) => (s.gear[cls] ??= { w: 0, a: 0 })
export const power = (cls = s.cls ?? 'swordsman') => (1 + (level() - 1) * .07) * weaponPower(cls, gearOf(cls).w) * (1 + craft(cls).l * .012) * perk.force(cls)
/** Tre poäng per nivå att fördela. */
export const freePoints = () => (level() - 1) * 3 - Object.values(s.stats).reduce((a, b) => a + b, 0)
/** Vad egenskaperna ger, samlat på ett ställe. */
const SCHOLAR = ['mage', 'alchemist'], S_ = k => s.stats?.[k] ?? 0
export const perk = {
  /** Huvudegenskapen ger 1,2 % skada per poäng, den andra 0,4 %. */
  force: (cls = s.cls) => 1 + (SCHOLAR.includes(cls) ? S_('int') * .012 + S_('str') * .004 : S_('str') * .012 + S_('int') * .004),
  speed: () => 1 + Math.min(.25, S_('agi') * .004), cooldown: () => 1 - Math.min(.3, S_('agi') * .005), haste: () => 1 + Math.min(.25, S_('agi') * .003), life: () => S_('vit') * 9, mend: () => 1 + S_('vit') * .02, tough: () => Math.min(.2, S_('vit') * .002),
  regen: () => 1 + S_('int') * .015, pool: () => S_('int') * 1.5, crit: () => Math.min(.4, S_('sen') * .006), critPower: () => S_('sen') * .008, luck: () => 1 + S_('sen') * .015,
}
/** Vad en egenskap ger just nu, i klartext. */
export const effects = (k, cls = s.cls) => ({ str: [`+${(S_('str') * (SCHOLAR.includes(cls) ? .4 : 1.2)).toFixed(1)} % damage`], agi: [`+${((perk.speed() - 1) * 100).toFixed(1)} % run speed`, `+${((perk.haste() - 1) * 100).toFixed(1)} % attack speed`, `−${((1 - perk.cooldown()) * 100).toFixed(1)} % cooldowns`], vit: [`+${perk.life()} life`, `−${(perk.tough() * 100).toFixed(1)} % damage taken`, `+${((perk.mend() - 1) * 100).toFixed(0)} % healing over time`], int: [`+${(S_('int') * (SCHOLAR.includes(cls) ? 1.2 : .4)).toFixed(1)} % damage`, `+${perk.pool()} resource`, `+${((perk.regen() - 1) * 100).toFixed(0)} % resource recovery`], sen: [`+${(perk.crit() * 100).toFixed(1)} % critical chance`, `+${(perk.critPower() * 100).toFixed(0)} % critical damage`, `+${((perk.luck() - 1) * 100).toFixed(0)} % luck when gathering and fishing`] }[k])
export const rank = () => s.rank ?? 'F'

// ---------- Övning ger färdighet ----------
const need = l => 7 + l * 6
/** Skicklighet 0–10 i en förmåga, och hur långt det är till nästa. */
export function mastery(id) { let x = s.mastery[id] ?? 0, l = 0; while (l < 10 && x >= need(l)) { x -= need(l); l++ } return { l, k: l < 10 ? x / need(l) : 1 } }
export const masteryBoost = id => 1 + mastery(id).l * .07
// ---------- Hantverket: svärd, hammare, båge, magi, alkemi och försvar, 0 till 20 ----------
export const crafts = { swordsman: 'Swordsmanship', knight: 'Hammer and shield', hunter: 'Archery', mage: 'Spellcraft', alchemist: 'Flask throwing', smith: 'Hammer and forge', defence: 'Defence' }
const step = l => 26 + l * 15
export function craft(id) { let x = s.craft?.[id] ?? 0, l = 0; while (l < 20 && x >= step(l)) { x -= step(l); l++ } return { l, k: l < 20 ? x / step(l) : 1 } }
/** Var övningen sker avgör hur fort den går: strid ute är långsammast, sparring snabbast. [övning, tak för förmågan, hantverk, tak för hantverket] */
export const SCHOOL = { wild: [.45, 10, .4, 20], boss: [1.6, 10, 1.6, 20], dummy: [1.3, 5, 1.2, 6], target: [2, 7, 2, 11], spar: [2.6, 10, 2.8, 20] }
export function hone(id, n, cap = 20) { const a = craft(id).l; if (a >= cap) return 0; (s.craft ??= {})[id] = +((s.craft[id] ?? 0) + n).toFixed(2); const b = craft(id).l; return b > a ? b : 0 }
/** Returnerar ny nivå om övningen gav en. */
export function practise(id, n = 1, cap = 10) { const a = mastery(id).l; if (a >= cap) return 0; s.mastery[id] = (s.mastery[id] ?? 0) + n; const b = mastery(id).l; return b > a ? b : 0 }
