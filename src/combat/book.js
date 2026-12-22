/** Vad man kan, vad som finns att lära och vad det kräver. */
import { classes, extras, brewList } from './classes.js'
import { s, level, mastery, save } from '../core/state.js'

/** [guld, nivå, övning i grundattacken] */
const steps = [[50, 1, 1], [130, 2, 2], [280, 4, 3], [460, 6, 4], [700, 9, 5], [1600, 13, 7], [2600, 17, 8], [4200, 22, 9]]
const scholar = ['mage', 'alchemist']
const order = {
  swordsman: ['rmb', 'z', 'moon', 'x', 'c', 'q', null, 'cuts'], knight: ['rmb', 'z', 'x', 'disc', 'c', 'q', 'banner'], hunter: ['rmb', 'z', 'bomb', 'x', 'c', 'q', 'wolf'],
  mage: ['lance', 'z', 'mend', 'rmb', 'c', 'x', 'q', 'tempest', 'wall', 'well'], alchemist: ['firebrew', 'z', 'frostbrew', 'x', 'cask', 'c', 'q', 'mutagen'],
}
const at = { wall: 3, well: 5 }
export const library = {}
for (const cls of Object.keys(classes)) {
  const L = library[cls] = []
  order[cls].forEach((k, i) => {
    if (!k) return; const n = at[k] ?? i, [gold, lv, prac] = steps[n], brew = k.endsWith('brew') && brewList[k === 'firebrew' ? 1 : 2]
    const skill = brew ? { name: brew.name + ' Flask', icon: 'flask', passive: true, desc: k === 'firebrew' ? 'Learn to brew fire. Switch flasks with the right mouse button. Fire on an acid pool explodes.' : 'Learn to brew frost. Frost on an acid pool crystallises everyone in it.' } : classes[cls].skills[k] ?? extras[cls][k]
    const only = ['swordsman', 'knight'].includes(cls) && k === 'rmb' ? ['rmb'] : k === 'q' || skill.ult ? ['q'] : cls === 'alchemist' ? ['z', 'x', 'c'] : ['rmb', 'z', 'x', 'c']
    L.push({ id: `${cls}.${k}`, k, cls, skill, slots: brew ? [] : only, brew, need: { gold: scholar.includes(cls) ? Math.round(gold * 1.5 / 10) * 10 : gold, lv, prac: scholar.includes(cls) ? Math.max(0, prac - 2) : prac } })
  })
}
const known = cls => (s.learned[cls] ??= [])
export const knows = e => known(e.cls).includes(e.id)
export const basicId = cls => cls + '.lmb'
export const meets = e => level() >= e.need.lv && mastery(basicId(e.cls)).l >= e.need.prac
/** Lär in och lägg på första lediga knapp. */
export function learn(e) { known(e.cls).push(e.id); const S = (s.slots[e.cls] ??= {}); const free = e.slots.find(k => !S[k]); if (free) S[free] = e.id; save(); return free }
export function assign(e, key) { const S = (s.slots[e.cls] ??= {}); for (const k in S) if (S[k] === e.id) S[k] = null; S[key] = e.id; save() }
export const byId = id => library[id.split('.')[0]].find(e => e.id === id)

/** Knapparna för en kämpe. Spelaren har bara det den lärt sig, följeslagare kan sitt yrke. */
export function slotsFor(f) {
  const c = classes[f.clsId], tag = (k, id) => Object.assign(Object.create(k), { id }), out = { lmb: tag(c.skills.lmb, basicId(f.clsId)), shift: tag(f.clsId === 'mage' && !f.ai ? sidestep : c.skills.shift, f.clsId + '.shift') }
  if (f.ai) { for (const k of ['rmb', 'z', 'x', 'c', 'q']) out[k] = tag(c.skills[k], `${f.clsId}.${k}`); return out }
  const S = s.slots[f.clsId] ?? {}; for (const k of ['rmb', 'z', 'x', 'c', 'q']) if (S[k] && known(f.clsId).includes(S[k])) out[k] = tag(byId(S[k]).skill, S[k])
  if (f.clsId === 'alchemist') { f.brews = [brewList[0], ...library.alchemist.filter(e => e.brew && knows(e)).map(e => e.brew)]; f.brew = 0; out.rmb ??= f.brews.length > 1 ? tag(c.skills.rmb, 'alchemist.swap') : undefined; if (f.brews.length > 1) out.rmb = tag(c.skills.rmb, 'alchemist.swap') }
  if (f.clsId === 'mage' && level() >= 5) out.shift = tag(c.skills.shift, 'mage.shift')
  return out
}
const sidestep = { name: 'Sidestep', icon: 'step', cd: 1.6, desc: 'A quick hop to safety. Becomes Blink at level 5.', use(f) { return classes.swordsman.skills.shift.use(f) } }
