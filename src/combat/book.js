/** Vad man kan, vad som finns att lära och vad det kräver. */
import { classes, extras, brewList } from './classes.js'
import { s, level, mastery, save } from '../core/state.js'

/** [guld, nivå, övning i grundattacken] */
const steps = [[120, 1, 1], [450, 2, 2], [1600, 4, 3], [4200, 6, 4], [9500, 9, 5], [24000, 13, 7], [48000, 17, 8], [95000, 22, 9]]
const scholar = ['mage', 'alchemist']
const order = {
  swordsman: ['rmb', 'z', 'moon', 'x', 'c', 'q', 'wave', 'cuts', 'fangs'], knight: ['rmb', 'z', 'x', 'disc', 'c', 'q', 'banner', 'lionroar'], hunter: ['rmb', 'z', 'bomb', 'x', 'c', 'q', 'wolf', 'volley'],
  mage: ['lance', 'mend', 'z', 'rmb', 'c', 'x', 'q', 'tempest', 'renew', 'purify', 'swift', 'aegis', 'blessing', 'sanctuary', 'wall', 'well', 'beam', 'edge', 'feather', 'hearth', 'wisp', 'bubble', 'swap', 'stone', 'growth', 'mirror', 'overload', 'silence'], alchemist: ['firebrew', 'z', 'frostbrew', 'x', 'cask', 'c', 'q', 'mutagen', 'bloom'], smith: ['rmb', 'z', 'x', 'c', 'q'],
}
const at = { hearth: 0, edge: 1, feather: 1, wisp: 2, bubble: 2, swap: 3, stone: 3, growth: 4, mirror: 4, overload: 5, silence: 7, renew: 0, purify: 1, swift: 2, aegis: 3, blessing: 4, sanctuary: 6, wall: 3, well: 5, wave: 3, fangs: 6, lionroar: 6, volley: 6, beam: 6, bloom: 6 }
/** Knappar för vanliga förmågor, i den ordning de fylls. T tar även stora anfall. */
export const ACTS = ['rmb', 'z', 'x', 'c', 'r', 'g', 'v', 't'], ULTS = ['q', 't']
export const library = {}
for (const cls of Object.keys(classes)) {
  const L = library[cls] = []
  order[cls].forEach((k, i) => {
    if (!k) return; const n = at[k] ?? i, [gold, lv, prac] = steps[n], brew = k.endsWith('brew') && brewList[k === 'firebrew' ? 1 : 2]
    const skill = brew ? { name: brew.name + ' Flask', icon: 'flask', passive: true, desc: k === 'firebrew' ? 'Learn to brew fire. Switch flasks with the right mouse button. Fire on an acid pool explodes.' : 'Learn to brew frost. Frost on an acid pool crystallises everyone in it.' } : classes[cls].skills[k] ?? extras[cls][k]
    const only = ['swordsman', 'knight', 'smith'].includes(cls) && k === 'rmb' ? ['rmb'] : k === 'q' || skill.ult ? ULTS : cls === 'alchemist' ? ACTS.slice(1) : ACTS
    L.push({ id: `${cls}.${k}`, k, cls, skill, slots: brew ? [] : only, brew, master: skill.master, need: { gold: scholar.includes(cls) ? Math.round(gold * 1.5 / 10) * 10 : gold, lv, prac: scholar.includes(cls) ? Math.max(0, prac - 2) : prac } })
  })
}
const known = cls => (s.learned[cls] ??= [])
export const knows = e => known(e.cls).includes(e.id)
export const basicId = cls => cls + '.lmb'
export const meets = e => level() >= e.need.lv && mastery(basicId(e.cls)).l >= e.need.prac
/** Lär in och lägg på första lediga knapp. */
export function learn(e) { known(e.cls).push(e.id); const S = (s.slots[e.cls] ??= {}); const free = e.slots.find(k => !S[k]); if (free) S[free] = e.id; save(); return free }
/** Lägger en förmåga på en knapp. Den som låg där byter plats om den får. Samma knapp igen tar bort den. */
export function assign(e, key) { const S = (s.slots[e.cls] ??= {}), was = Object.keys(S).find(k => S[k] === e.id), other = S[key]; if (was) S[was] = null; if (was === key) return save(); S[key] = e.id; if (was && other && byId(other).slots.includes(was)) S[was] = other; save() }
export const byId = id => library[id.split('.')[0]].find(e => e.id === id)

/** Knapparna för en kämpe. Spelaren har bara det den lärt sig, följeslagare kan sitt yrke. */
export function slotsFor(f) {
  const c = classes[f.clsId], tag = (k, id) => Object.assign(Object.create(k), { id }), out = { lmb: tag(c.skills.lmb, basicId(f.clsId)), dodge: tag(f.clsId === 'mage' && !f.ai ? sidestep : c.skills.dodge, f.clsId + '.dodge') }
  if (f.ai) { for (const k of ['rmb', 'z', 'x', 'c', 'q']) out[k] = tag(c.skills[k], `${f.clsId}.${k}`); return out }
  const S = s.slots[f.clsId] ?? {}; for (const k of [...ACTS, 'q']) if (S[k] && known(f.clsId).includes(S[k])) out[k] = tag(byId(S[k]).skill, S[k])
  if (f.clsId === 'alchemist') { f.brews = [brewList[0], ...library.alchemist.filter(e => e.brew && knows(e)).map(e => e.brew)]; f.brew = 0; out.rmb ??= f.brews.length > 1 ? tag(c.skills.rmb, 'alchemist.swap') : undefined; if (f.brews.length > 1) out.rmb = tag(c.skills.rmb, 'alchemist.swap') }
  if (f.clsId === 'mage' && level() >= 5) out.dodge = tag(c.skills.dodge, 'mage.dodge')
  return out
}
const sidestep = { name: 'Sidestep', icon: 'step', cd: 1.6, desc: 'A quick hop to safety. Becomes Blink at level 5.', use(f) { return classes.swordsman.skills.dodge.use(f) } }
