/**
 * Demoner och orcher är inte välkomna. De börjar bland de utstötta i vildmarken,
 * folk springer när de ser dem och stadsvakterna drar blankt. Gott rykte ändrar
 * det, ett land i taget, och en och annan struntar i horn redan från början.
 */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { mindOf, regard, repute, people } from './minds.js'
import { law } from './law.js'
import { cityAt, realms, HOLLOW, shrines } from '../world/map.js'
import { clear } from '../actors/nav.js'
import { dist, pick, range, random } from '../core/math.js'

/** Hur gott rykte som krävs i ett land innan vakterna låter bli. */
export const PARDON = 30
export const OUTCASTS = ['orc', 'demon']
export const outcast = () => OUTCASTS.includes(people())
export const pardoned = realm => repute(realm) >= PARDON
Object.defineProperty(G, 'outcast', { get: outcast, configurable: true })
export const waystone = () => shrines.findIndex(q => q[0] === HOLLOW.name)

const terror = {
  demon: ['Demon! DEMON!', 'Horns! It has horns!', 'The Abyss is walking down my street!', 'Do not look it in the eyes!', 'Run! Leave the bread!', 'I knew it. I KNEW the cat was trying to warn us.'],
  orc: ['Orc! Inside the walls!', 'They are here! They brought the drums!', 'Hide the mill!', 'Tusks! Run!', 'It is Friday? They said FRIDAY!', 'Not my roof again!'],
}, spite = ['Go back to whatever hole you climbed out of.', 'You have some nerve, showing that face here.', 'I spit on your shadow.', 'My brother fought your kind. Keep walking.', 'There is a rope with your name on it, monster.'], odd = ['Nice horns. No, I mean it.', 'My mother says you eat people. You look more like a soup person.', 'Shh. I never saw you. Take an apple.']
const hue = { empire: '“Enemy inside the walls! To arms!”', elf: '“Defiled ground! Drive it out!”', beast: '“Wrong smell! WRONG SMELL! Bite it!”', human: '“It is REAL! Ring every bell we have!”' }
/** En stadsbo får syn på en utstött. Svarar true om den reagerade. */
export function dread(n, near) {
  if (near > 8 || (n.fright ?? 0) > G.time || n.hollow || n.role === 'guard' || n.sit || n.master || G.player.hidden > 0 || !clear(n.pos, G.player.pos, true)) return false; const r = regard(n), m = mindOf(n); n.fright = G.time + range(16, 34)
  if (r > -8) { if (random() < .3 && near < 5) n.say(pick(odd), 3); return false } if (r > -28) { n.anim.express(7, 2); return false }
  if (n.keeper || n.named || m.bold > .7) { n.anim.express(2, 3); n.say(pick(spite), 3); return false }
  n.say(pick(terror[people()]), 3); n.state = 'flee'; n.t = range(4, 8); n.threat = G.player; n.told = false; n.anim.express(6, 4); return true
}
let look = 1, told = 0
/** Vakterna håller utkik. En berlock från lägret gör att de måste stå nära för att märka något. */
export function patrol(dt) {
  const p = G.player; if (!outcast() || !p.alive || p.hidden > 0 || law.wanted.has(p) || G.duel || G.bout || (look -= dt) > 0) return; look = .4
  const id = cityAt(p.pos.x, p.pos.z, 3); if (!id || pardoned(id)) return; const R = s.tools.glamour ? 4.5 : 17
  const g = G.folk.find(q => q.role === 'guard' && q.realm === id && q.active && !q.dead && dist(q.pos, p.pos) < R && clear(q.pos, p.pos, true)); if (!g) { if (told < G.time && G.folk.some(q => q.role === 'guard' && q.active && !q.dead && dist(q.pos, p.pos) < 34)) { told = G.time + 90; G.hud.tell('Stay out of sight. The guards attack your kind on sight here.') } return }
  law.where = id; law.hunted = true; law.wanted.set(p, 26); G.audio.play('whistle', g.pos); G.hud.shout(realms[id].guard, hue[id])
}
/** Den som just vaknat till liv som utstött. */
export function banish() { const w = waystone(); s.found = [w]; s.hollow = true; return HOLLOW }
/** Den egna sorten: orchläger låter orcher vara, avgrundens folk låter demoner vara, så länge ingen börjar bråka. */
const KIN = { orc: ['orc', 'orcspear', 'general'], demon: ['demon', 'wraith', 'heart'] }
export const kindred = (e, f) => f === G.player && outcast() && (KIN[people()].includes(e.type)) && !(e.grudge?.has(f)) && !(e.camp?.grudge > G.time)
