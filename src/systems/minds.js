/**
 * Alla är någon. Varje person får ett eget sinnelag, egna åsikter och ett eget
 * minne av dig. Sinnet räknas fram ur platsen personen bor på, så att samma
 * bagare är samma bagare i morgon. Bara det som ändrats sparas.
 */
import { G } from '../core/game.js'
import { sexOf } from '../actors/humanoid.js'
import { s } from '../core/state.js'
import { topics, firstNames, quirks, hello } from './opinions.js'
import { rng, pick, clamp, dist, random, range, heading, abs, round } from '../core/math.js'

export const TOPICS = Object.keys(topics)
const folkOf = n => n.look?.elf ? 'elf' : n.look?.beast ? 'beast' : n.look?.demon ? 'demon' : n.look?.orc ? 'orc' : 'human'
export const kinTopic = { human: 'humans', elf: 'elves', beast: 'beastfolk', orc: 'orcs', demon: 'demons' }
const hash = t => { let h = 7; for (const c of t) h = (h * 31 + c.charCodeAt(0)) % 2147483647; return h || 1 }
/** Hur folken i stort ser på varandra: [medel, spridning]. De enskilda avviker rejält. */
const bias = { elf: { humans: [-.42, .78], beastfolk: [-.12, .5], elves: [.5, .4], orcs: [-.74, .3], demons: [-.92, .22] }, beast: { humans: [-.38, .8], elves: [-.2, .5], beastfolk: [.6, .3], orcs: [-.55, .42], demons: [-.82, .28] }, human: { elves: [.12, .55], beastfolk: [.02, .55], humans: [.3, .4], orcs: [-.72, .34], demons: [-.88, .26] }, demon: { demons: [.5, .3], orcs: [.35, .3], humans: [-.2, .5], elves: [-.35, .5], beastfolk: [0, .5] }, orc: { orcs: [.4, .5], humans: [-.1, .7], elves: [-.35, .5], beastfolk: [.2, .5], demons: [.3, .4] } }
const minds = new Map()
export function mindOf(n) {
  if (n.mind) return n.mind
  const key = `${n.realm ?? 'empire'}|${n.name}|${round(n.home.x)}|${round(n.home.z)}${n.soul ? '|' + n.soul : ''}`; let m = minds.get(key); if (m) return n.mind = m
  const R = rng(hash(key)), kin = folkOf(n), views = {}, lean = () => (R() + R() + R() - 1.5) / 1.5
  for (const t of TOPICS) { const [a, b] = bias[kin][t] ?? [.05, .8]; views[t] = clamp(a + lean() * b * 1.5, -1, 1) }
  if (n.role === 'guard') views.ruler = Math.max(views.ruler, .1); if (kin === 'elf') views.magic = Math.max(views.magic, -.1)
  const plain = !n.named && !n.keeper; m = { key, kin, first: plain ? R.pick(firstNames[kin].filter((_, i) => i % 2 === (sexOf(n.look ?? {}) === 'f' ? 1 : 0))) : n.name, job: plain ? n.name : n.title, plain, views, warm: R(), bold: R(), wit: R(), greed: R(), open: R(), quirk: R.pick(quirks), age: kin === 'elf' ? Math.round(R.range(90, 700)) : Math.round(R.range(19, 74)), fond: {} }
  const old = s.minds?.[key]; if (old?.v) Object.assign(m.views, old.v); minds.set(key, m); return n.mind = m
}
/** Det sparade minnet av hjälten. Skapas först när något händer. */
function memory(m, make) { const M = s.minds ??= {}; if (!M[m.key] && make) { const K = Object.keys(M); if (K.length > 220) delete M[K[0]]; M[m.key] = { r: 0, n: 0 } } return M[m.key] }
export const known = m => !m.plain || memory(m)?.n > 0
export const nameOf = n => { if (n.role === 'guard' && !known(mindOf(n))) return n.name; const m = mindOf(n); return m.plain ? known(m) ? `${m.first}, ${m.job}` : m.job : n.name }
export const people = () => s.hero.people ?? 'human'
export const repute = realm => s.repute?.[realm] ?? 0
export function fame(realm, d) { const R = s.repute ??= {}; R[realm] = clamp((R[realm] ?? 0) + d, -100, 100) }
/** Vad personen tycker om hjälten just nu, -100 till 100. Fördomar tynar när man lär känna varandra. */
export function regard(n) {
  const m = mindOf(n), M = memory(m), known = Math.min(1, (M?.n ?? 0) / 8), bad = G.law?.owed(n.realm ?? 'empire') ? 25 : 0
  if (n.hollow) return clamp((['orc', 'demon'].includes(people()) ? 30 : -4) + (m.warm - .4) * 26 + (M?.r ?? 0), -100, 100) // bland de utstötta är alla redan utstötta
  return clamp(m.views[kinTopic[people()]] * 62 * (1 - known * .6) + (m.warm - .4) * 26 + repute(n.realm ?? 'empire') * .45 + (M?.r ?? 0) - bad, -100, 100)
}
export const mood = r => r < -45 ? 'hate' : r < -12 ? 'cold' : r < 38 ? 'even' : 'warm'
export const moodName = r => r < -70 ? 'Despises you' : r < -45 ? 'Hostile' : r < -12 ? 'Wary' : r < 15 ? 'Neutral' : r < 38 ? 'Friendly' : r < 70 ? 'Fond of you' : 'A true friend'
/** Ändrar relationen. Ansiktet visar det direkt. */
export function feel(n, d) { const m = mindOf(n), M = memory(m, true); M.r = clamp(M.r + d, -100, 100); n.anim?.express(d > 6 ? 4 : d < -6 ? 2 : d < 0 ? 7 : 4, 1.6); return regard(n) }
export const meet = n => { const M = memory(mindOf(n), true); M.n++; M.t = Math.floor(G.time) }
export const greet = n => pick(hello[mood(regard(n))][mindOf(n).kin])

export const stance = v => v > .22 ? 'plus' : v < -.22 ? 'minus' : 'zero'
/** En åsikt i ord. Samma person håller fast vid samma svar. */
export function opinion(n, t) { const m = mindOf(n), L = topics[t][stance(m.views[t])]; return L[Math.floor(abs(hash(m.key + t)) % L.length)] }
/** Man kan ändra sig, om man har ett öppet sinne. Returnerar true när åsikten flyttade sig. */
export function sway(n, t, d) { const m = mindOf(n), a = stance(m.views[t]); if (random() > m.open * .8 + .1) return false; m.views[t] = clamp(m.views[t] + d, -1, 1); const M = memory(m, true); (M.v ??= {})[t] = +m.views[t].toFixed(2); return stance(m.views[t]) !== a }

/** Två som möts: den ena säger vad den tycker, den andra svarar. De kommer överens eller inte. */
export function banter(a, b) {
  const A = mindOf(a), B = mindOf(b), T = TOPICS.filter(t => abs(A.views[t]) > .25), t = T.length ? pick(T) : 'weather', same = A.views[t] * B.views[t] > .02, clash = A.views[t] * B.views[t] < -.08
  a.say(opinion(a, t), 4.2); a.anim.play('talk1'); a.anim.speaking = G.time + 2.4; b.reply = { t: 2.9, fn() { if (dist(a.pos, b.pos) > 5) return; b.say(clash ? pick(['No. No, I cannot agree with that.', 'You always say that. You are always wrong.', opinion(b, t)]) : same ? pick(['That is what I keep saying!', 'Exactly. Exactly that.', 'You took the words out of my mouth. Give them back.']) : pick(['If you say so.', 'Hm. Never thought about it.', opinion(b, t)]), 4); b.anim.play(clash ? 'talk2' : 'nod'); b.anim.express(clash ? 7 : 4, 2.4); b.anim.speaking = G.time + 2; a.anim.express(clash ? 2 : 4, 2); A.fond[B.key] = (A.fond[B.key] ?? 0) + (clash ? -1 : 1) } }
  return clash ? 6 : 9
}
/** Vad någon säger när hjälten går förbi. */
export function remark(n) {
  const m = mindOf(n), r = regard(n), k = mood(r), p = G.player; n.anim.humour = k === 'hate' ? 2 : k === 'cold' ? 7 : k === 'warm' ? 4 : 0
  if (p.mount && random() < .4) return m.bold > .5 ? 'Get that horse off the pavement!' : 'Beautiful animal. Does it bite?'
  if (G.weather?.rain > .3 && random() < .4) return p.rig.parasol ? pick(['Lovely umbrella. Mine left with my husband.', 'You came prepared. I respect that.', 'Is there room for one more under there?']) : pick(['You are dripping on my shoes.', 'The Draper sells umbrellas. Just saying.', 'Good weather, if you are a turnip.'])
  if (G.weather?.wind > 6 && random() < .25) return pick(['Hold on to your hat!', 'The wind took my washing. All of it.', 'My skirt is trying to leave without me.'])
  if (p.life < p.max * .35 && r > -30 && random() < .7) return pick(['You are bleeding on the street.', 'Sit down before you fall down.', 'The Cauldron sells red bottles. Buy a red bottle.'])
  if (G.cold > .5 && random() < .3) return pick(['Cold enough to crack a bell.', 'Blow on your fingers. Then keep walking.', 'I can see my own words today.'])
  if ((s.arena ?? 0) > 2 && random() < .25) return r > 0 ? 'I saw you in the ring! Well. I saw dust, and then you.' : 'So you can fight. So can geese.'
  return random() < .55 ? greet(n) : opinion(n, pick(TOPICS))
}
/** De som ser en trollformel eller ett dragdrag i staden reagerar olika. */
export function gawk(n) { const m = mindOf(n), magic = ['mage', 'alchemist'].includes(G.player.clsId), like = magic ? m.views.magic : m.bold - .5; n.anim.express(like > .1 ? 4 : like < -.2 ? 6 : 0, 2); n.say(like > .1 ? pick(['Ooh! Do it again!', 'Now THAT is a trick.', 'Did you see that?!']) : like < -.2 ? pick(['Not near the thatch!', 'Put that away!', 'There are children here!']) : pick(['Hm.', 'Showing off again.', 'Adventurers.']), 3) }

const compass = ['north', 'north-east', 'east', 'south-east', 'south', 'south-west', 'west', 'north-west']
export const towards = (a, b) => { const y = heading(a, b), i = Math.round((Math.PI - y) / (Math.PI / 4)); return compass[((i % 8) + 8) % 8] }
export const patience = m => Math.round(4 + m.warm * 4 + m.open * 2)
export { range }
