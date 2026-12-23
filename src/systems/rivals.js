/**
 * Andra äventyrare. De lever sitt eget liv: vilar vid gillet, tränar, vandrar ut
 * och jagar, blir starkare, tävlar på arenan. Långt bort räknas de bara fram,
 * nära dig är de riktiga kämpar som spelar med samma förmågor som du.
 */
import { G } from '../core/game.js'
import { s, save, level } from '../core/state.js'
import { Fighter } from '../combat/fighter.js'
import { height, blocked, YARD, ARENA, camps } from '../world/map.js'
import { spots } from '../world/build.js'
import { dist, heading, sin, cos, random, range, pick, hypot, TAU, clamp, max } from '../core/math.js'

export const cast = [
  { name: 'Kestrel', cls: 'hunter', lv: 3, temper: 'dry', line: 'I do not miss. I choose other things to hit.', look: { hair: 'braid', hairColor: '#8a4a30', soft: true, eyes: '#5a8a5a', kit: { coat: '#4d6b52', cape: '#3a5040', scarf: '#d9a441' } } },
  { name: 'Aldous Vane', cls: 'mage', lv: 5, temper: 'vain', line: 'You may have heard of me. If not, stand by.', look: { hair: 'long', hairColor: '#e6dfd0', eyes: '#8a62b0', kit: { coat: '#35507f', cape: '#7c2f38', trim: '#d9a441' } } },
  { name: 'Brunhild', cls: 'knight', lv: 7, temper: 'loud', line: 'HAH! You there! Do you lift?', look: { hair: 'twin', hairColor: '#e0bb5c', soft: true, eyes: '#4f86b8', kit: { helm: false, coat: '#7c2f38', cape: '#35507f', shieldColor: '#7c2f38' } } },
  { name: 'Ren', cls: 'swordsman', lv: 9, temper: 'calm', line: 'I train at dawn. You are welcome to lose there.', look: { hair: 'spiky', hairColor: '#2a2434', eyes: '#c0453f', kit: { coat: '#3a3547', cape: null, scarf: '#a93a3f' } } },
  { name: 'Pocket', cls: 'alchemist', lv: 4, temper: 'odd', line: 'Smell this. No? Your loss. Your gain, really.', look: { hair: 'bob', hairColor: '#7fae58', soft: true, eyes: '#c0703a', beast: 'fox', fur: '#c8662f', kit: { coat: '#8a5a7a', cape: null, scarf: '#d9a441' } } },
  { name: 'Ithrael', cls: 'hunter', lv: 14, temper: 'cold', line: 'Your bow arm drops. You are welcome.', look: { elf: true, hair: 'long', hairColor: '#dfe6ea', eyes: '#2f8f84', build: [.95, 1.1], kit: { coat: '#2f6f78', cape: '#1f5560', scarf: null } } },
  { name: 'Orso', cls: 'knight', lv: 12, temper: 'warm', line: 'Friend! Sit! I have a whole pig and no plan.', look: { beast: 'bear', full: true, fur: '#6b4a34', build: [1.2, 1.14], kit: { helm: false, coat: '#a8553a', cape: null, shieldColor: '#a8553a' } } },
  { name: 'Nyx', cls: 'swordsman', lv: 18, temper: 'sharp', line: 'I have watched you fight. Three habits. I will let you guess.', look: { hair: 'tail', hairColor: '#4d3b52', soft: true, eyes: '#8a62b0', kit: { coat: '#2f2a3d', cape: '#2f2a3d', scarf: '#5b4a86' } } },
]
export const recs = []
const doing = { rest: 'resting at the Guild', train: 'training in the Yard', arena: 'at the arena', hunt: 'out hunting', camp: 'scouting a warcamp', stroll: 'walking about town' }
/** Alla äventyrare med det sparade läget: nivå, matcher och rating. */
export function enroll() {
  recs.length = 0; const M = s.rivals ??= {}
  cast.forEach((c, i) => { const m = M[c.name] ??= { xp: 0, lv: c.lv, w: 0, l: 0, elo: 880 + c.lv * 22 }; const a = i / cast.length * TAU; recs.push({ ...c, m, i, x: 6 + sin(a) * 6, z: 50 + cos(a) * 5, task: 'rest', t: range(10, 60), f: null }) })
}
const nextXp = l => 90 + l * 55
function grow(r, xp) { const m = r.m; m.xp += xp; while (m.xp >= nextXp(m.lv) && m.lv < 45) { m.xp -= nextXp(m.lv); m.lv++; if (r.f) { G.fx.pillar(r.f.pos, 1, 6, '#f0d27a', .8); G.audio.play('level', r.f.pos, .6); popupLv(r) } } }
const popupLv = r => G.hud.popup(r.f.pos, `Level ${r.m.lv}`, 'gold')
/** Vart nu? Olika kynne väljer olika, och en stark äventyrare söker sig längre bort. */
function plan(r) {
  const n = G.night > .6, w = n ? { rest: 6, stroll: 1, train: .5, arena: .5, hunt: .5 } : { rest: 1, train: 2, arena: 1.6, hunt: 4, stroll: 1.4, camp: r.m.lv > 10 ? 1.2 : 0 }; let sum = 0; for (const k in w) sum += w[k]; let q = random() * sum; for (const k in w) if ((q -= w[k]) < 0) { r.task = k; break }
  r.t = range(70, 190); r.there = false; r.goal = null
  if (r.task === 'rest') { r.goal = { x: 8 + range(-5, 5), z: 44 + range(-3, 5) } } else if (r.task === 'train') r.goal = { x: YARD.x + range(-9, 9), z: YARD.z + range(-2, 3) }; else if (r.task === 'arena') { const a = range(2.4, 3.9); r.goal = { x: ARENA.x + sin(a) * (ARENA.r + 5), z: ARENA.z + cos(a) * (ARENA.r + 5) } } else if (r.task === 'stroll') r.goal = { x: range(-14, 14), z: range(-6, 30) }
  else if (r.task === 'camp') { const c = camps.filter(c => hypot(c.x, c.z) < 520).sort(() => random() - .5)[0]; const a = Math.atan2(-c.x, -c.z); r.goal = { x: c.x + sin(a) * (c.r + 32), z: c.z + cos(a) * (c.r + 32) } }
  else { // jakt: en riktig flock, lagom svår för nivån
    const min = { slime: 0, wolf: 2, goblin: 4, goblinthrower: 5, bandit: 6, banditarcher: 7, golem: 9, orc: 9, orcspear: 10 }, L = G.lairs.list.filter(q => !q.extra?.camp && !q.gone && !q.e?.dead && min[q.type] <= r.m.lv && min[q.type] >= Math.min(9, r.m.lv) - 7 && hypot(q.x, q.z) < 300 + r.m.lv * 14); const q = L.length && pick(L); r.goal = q ? { x: q.x + range(-3, 3), z: q.z + range(-3, 3) } : { x: 8, z: 44 } }
  r.goal ??= { x: 8, z: 44 }
}
export function embody(r, x = r.x, z = r.z) {
  const f = r.f = new Fighter({ name: r.name, cls: r.cls, look: r.look, ai: true, max: 100 }); f.rival = r; Object.defineProperty(f, 'max', { configurable: true, get: () => Math.round((140 + r.m.lv * 34) * f.cls.hp) }); Object.defineProperty(f, 'power', { configurable: true, get: () => .7 + r.m.lv * .11 }); f.life = f.max; f.place(x, z); f.immune = 0
  f.guide = { pos: { x, z }, yaw: 0, aim: {}, calm: 9 }; G.fighters.push(f); return f
}
const vanish = r => { r.x = r.f.pos.x; r.z = r.f.pos.z; G.dropFighter(r.f); r.f = null }
export function updateRivals(dt) {
  for (const r of recs) {
    if (r.busy) continue; r.t -= dt; if (!r.goal || r.t < 0) plan(r)
    const d = hypot(r.x - G.player.pos.x, r.z - G.player.pos.z), f = r.f
    if (f) {
      r.x = f.pos.x; r.z = f.pos.z; const D = G.near(f.pos); if (D > 125 && !f.rogue) { vanish(r); continue }
      const g = f.follow > G.time ? null : r.goal; f.guide.pos.x = g ? g.x : G.player.pos.x + 2; f.guide.pos.z = g ? g.z : G.player.pos.z + 2
      if (g && dist(f.pos, g) < 3) { if (!r.there) { r.there = true; r.spot = { x: r.goal.x, z: r.goal.z } } act(r, f, dt) }
    } else {
      const l = hypot(r.goal.x - r.x, r.goal.z - r.z); if (l > 3) { const v = 5.4 * dt; r.x += (r.goal.x - r.x) / l * Math.min(l, v); r.z += (r.goal.z - r.z) / l * Math.min(l, v) } else { r.there = true; if (r.task === 'hunt' || r.task === 'camp') grow(r, dt * (1.6 + r.m.lv * .12)); else if (r.task === 'train') grow(r, dt * .8) }
      if (d < 100 && !G.split) { let x = r.x, z = r.z; for (let i = 0; i < 24 && blocked(x, z, .6); i++) { x = r.x + sin(i * 2.4) * i * .7; z = r.z + cos(i * 2.4) * i * .7 } if (!blocked(x, z, .5) && height(x, z) > -1.5) embody(r, x, z) }
    }
  }
}
/** Små saker de gör när de är framme. */
function act(r, f, dt) {
  if (f.busy || f.foe) return; if (r.task === 'hunt' && !f.foe && (r.dull = (r.dull ?? 0) + dt) > 9) { r.dull = 0; const t = r.t; plan(r); r.task = 'hunt'; r.t = max(t, 40) } r.k = (r.k ?? 0) - dt; if (r.k > 0) return
  if (r.task === 'train') { const t = G.animals.filter(a => a.dummy && a.active).sort((a, b) => dist(a.pos, f.pos) - dist(b.pos, f.pos)).find(a => ['knight', 'swordsman'].includes(r.cls) ? a.id === 'dummy' : a.id !== 'spinner'); if (t) { const far = !['knight', 'swordsman'].includes(r.cls), l = dist(t.pos, f.pos); f.aim.yaw = heading(f.pos, t.pos); f.aim.target = t; f.aim.point.set(t.pos.x, t.pos.y + 1.4, t.pos.z); if (!far && l > 2) { r.goal = { x: t.pos.x, z: t.pos.z - 1.5 }; return } f.press('lmb'); if (r.cls === 'hunter') { setTimeout(() => f.alive && f.release('lmb'), 700); r.k = 1.6 } else { f.release('lmb'); r.k = .55 } grow(r, .5); return } }
  r.k = range(3, 8); f.anim.play(pick(['look', 'stretch', 'talk1', 'nod', 'inspect']))
}
G.rivals = () => recs.map(r => ({ name: r.name, cls: r.cls, lv: r.m.lv, wins: r.m.w, doing: doing[r.task] }))
export const activity = r => doing[r.task]

// ---------- Rangordning ----------
export const myElo = () => s.elo ??= 900
const odds = (a, b) => 1 / (1 + 10 ** ((b - a) / 400))
export function settle(winner, loser) { // vinnare och förlorare: post eller null för dig
  const A = winner ? winner.m : { elo: myElo() }, B = loser ? loser.m : { elo: myElo() }, d = Math.round(36 * (1 - odds(A.elo, B.elo))); if (winner) { A.elo += d; A.w++; grow(winner, 30) } else s.elo = myElo() + d; if (loser) { B.elo -= d; B.l++; grow(loser, 18) } else s.elo = max(100, myElo() - d); return d
}
/** En match du inte ser avgörs av rating och dagsform. */
export const simulate = (a, b) => { const w = random() < odds(a.m.elo + range(-60, 60), b.m.elo) ? a : b; settle(w, w === a ? b : a); return w }
export const ladder = () => [...recs.map(r => ({ r, name: r.name, elo: r.m.elo, w: r.m.w, l: r.m.l, lv: r.m.lv, cls: r.cls })), { r: null, name: s.hero.name, elo: myElo(), w: s.duels?.w ?? 0, l: s.duels?.l ?? 0, lv: level(), cls: G.player.clsId }].sort((a, b) => b.elo - a.elo)
/** Hur skickligt en motståndare spelar sin klass, 0 till 1. */
export const wile = r => clamp(.5 + r.m.elo / 3600 + r.m.lv * .006, .5, .97)
void spots; void save
