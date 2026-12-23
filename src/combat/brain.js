/**
 * Stridshjärnan. Lär sig med belöning vad som lönar sig i varje läge: avstånd,
 * vad motståndaren gör just nu, hur mycket liv och kraft den har kvar. Grunden
 * är intränad i förväg genom tusentals matcher och ligger i instinct.json. Sedan
 * fortsätter den att lära av dig, och det den lär sig sparas med hjälten.
 */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import instinct from './instinct.json'
import { habits } from './habits.js'
import { foes } from './combat.js'
import { clear, steer } from '../actors/nav.js'
import { abs, angle, clamp, dist, heading, random, sin, cos, max } from '../core/math.js'

export const MOVES = ['close', 'back', 'left', 'right', 'lmb', 'rmb', 'z', 'x', 'c', 'q', 'dodge', 'wait']
const A = MOVES.length, STEP = .28, FAR = ['hunter', 'mage', 'alchemist'], tables = {}
const table = cls => tables[cls] ??= (() => { const t = new Map(); for (const src of [instinct[cls] ?? instinct.knight, s.brains?.[cls]]) for (const k in src ?? {}) t.set(+k, src[k].map(v => v / 10)); return t })()
export function forget() { for (const k in tables) delete tables[k] }
const row = (cls, k) => { const t = table(cls); let r = t.get(k); if (!r) t.set(k, r = MOVES.map(m => prior(cls, k, m))); return r }
/** Sunt förnuft innan något är lärt. */
function prior(cls, k, m) { const r = Math.floor(k / 32) % 5, foe = Math.floor(k / 4) % 4, far = FAR.includes(cls); if (m === 'lmb') return far ? r < 1 ? .5 : 2 : r === 0 ? 2.5 : -1; if (m === 'close') return far ? r > 3 ? 1.5 : -1 : r > 0 ? 1.6 : 0; if (m === 'back') return far && r < 2 ? 1.2 : -.6; if (m === 'dodge') return foe === 1 && r < 2 ? 1.6 : -.5; if (m === 'wait') return -.8; if (m === 'left' || m === 'right') return far ? .5 : -.1; return r < 3 ? 1 : 0 }
/** Läget som ett tal: avstånd 5, motståndarens läge 4, eget liv 2, kraft 2, och om den skjuter eller hugger. */
function sense(f, foe) {
  const l = dist(f.pos, foe.pos) - foe.r, r = l < 2 ? 0 : l < 4.5 ? 1 : l < 9 ? 2 : l < 17 ? 3 : 4, a = foe.action ?? foe.atk, does = foe.guard > .5 ? 3 : foe.held?.draw != null || a && a.t < (a.events?.[0]?.[0] ?? a.hit ?? .4) + .02 && (foe.held?.draw != null || a.events?.length || a.hit) ? 1 : foe.stun > 0 || foe.st?.stun > 0 || a && a.t < (a.lock ?? a.dur ?? 0) ? 2 : 0
  return ((FAR.includes(foe.clsId) ? 1 : 0) * 5 + r) * 32 + 0 * 16 + does * 4 + (f.life < f.max * .4 ? 2 : 0) + (f.res > f.pool * .45 ? 1 : 0)
}
const can = (f, m) => { if (m === 'close' || m === 'back' || m === 'left' || m === 'right' || m === 'wait') return true; const k = f.slots[m]; return !!k && (f.cd[m] ?? 0) <= 0 && f.res >= (k.cost ?? 0) && !(m === 'rmb' && f.clsId === 'alchemist' && random() < .6) }
/** skill 0–1: hur ofta den gör det den vet är bäst. */
export function duelist(f, foe, dt, { skill = .8, learn = true, naive = false } = {}) {
  const B = f.mind ??= { t: 0 }, y = heading(f.pos, foe.pos), l = dist(f.pos, foe.pos) - foe.r; f.aim.yaw = y; f.aim.target = foe; const lead = f.clsId === 'hunter' ? clamp(l / 42, 0, .6) : clamp(l / 24, 0, .7) * .7; f.aim.point.set(foe.pos.x + (foe.vx ?? 0) * lead, foe.pos.y + 1, foe.pos.z + (foe.vz ?? 0) * lead)
  if (f.held.draw != null && (f.held.lmb > .72 || l < 2.5) && f.clsId === 'hunter') f.release('lmb')
  if (f.held.rmb != null && f.clsId === 'knight' && (B.block -= dt) < 0) f.release('rmb')
  if ((B.t -= dt) <= 0) {
    const k = sense(f, foe), Q = naive ? MOVES.map(m => prior(f.clsId, k, m)) : row(f.clsId, k), ok = MOVES.map(m => can(f, m))
    if (B.k != null && B.who === foe) { // belöning: skada gjord minus skada tagen, och lite för att inte stå och trampa
      const dealt = clamp((B.foe - foe.life) / foe.max * 60, -4, 14), taken = clamp((B.me - f.life) / f.max * 60, -4, 14); f.score = (f.score ?? 0) + dealt - taken
      if (learn) { const T = B.trail ??= []; T.unshift({ k: B.k, a: B.a, r: -taken * .75 - .05, n: k, ok }); if (T[1]) T[1].r -= taken * .25; const hit = T.find(e => e.a > 3 && e.a < 10) ?? T[0]; hit.r += dealt; if (T.length > 4) digest(f, foe, T.pop()) }
    } else B.trail = []
    let a = 0, v = -1e9; if (random() < 1 - skill) { do a = Math.floor(random() * A); while (!ok[a]) } else Q.forEach((x, i) => { if (ok[i] && x + random() * .15 > v) { v = x + random() * .15; a = i } })
    const m = MOVES[a]; Object.assign(B, { k, a, me: f.life, foe: foe.life, who: foe, t: STEP * (.85 + random() * .3), move: m })
    if (!f.busy) { if (m === 'lmb') { f.press('lmb'); if (f.clsId === 'hunter') B.t = .85; else f.release('lmb') } else if (m === 'rmb' && f.clsId === 'knight') { f.press('rmb'); f.held.rmb = 0; B.block = .55 } else if (m === 'dodge') { const side = foe === G.player && abs(habits().side) > .2 ? -Math.sign(habits().side) : random() < .5 ? 1 : -1, back = FAR.includes(f.clsId) ? -.7 : .1; f.wish = { x: cos(y) * side + sin(y) * back, z: -sin(y) * side + cos(y) * back }; f.press('dodge'); f.release('dodge') } else if (ok[a] && a > 3 && m !== 'wait') { f.press(m); f.release(m) } }
  }
  const ring = G.bout?.at; if (ring && dist(f.pos, ring) > (ring.r ?? 15) - 1.2) { const c = heading(f.pos, ring); return { x: sin(c), z: cos(c) } }
  const go = d => ({ x: sin(y + d), z: cos(y + d) }), far = FAR.includes(f.clsId); if (l > 6 && !clear(f.pos, foe.pos)) { const w = steer(f, foe.pos, dt); return { x: sin(w), z: cos(w) } }
  switch (B.move) { case 'close': return l > .9 ? go(.12) : null; case 'back': return go(Math.PI * .92); case 'left': return go(far ? 1.7 : 1.25); case 'right': return go(far ? -1.7 : -1.25); case 'wait': return null; case 'lmb': return far ? go(l < 6 ? 2.4 : l > 16 ? .5 : B.k % 2 ? 1.6 : -1.6) : l > 1.1 ? go(0) : null; default: return far ? null : l > 1.4 ? go(0) : null }
}
const seen = new Map()
/** Slag och skott landar med fördröjning. Skadan läggs på det anfall som orsakade den, och valet bedöms först när den hunnit fram. */
function digest(f, foe, e, end = 0) {
  const w = row(f.clsId, e.k), id = `${f.clsId}${e.k}.${e.a}`, n = (seen.get(id) ?? 0) + 1; seen.set(id, n); const next = end ? end : .88 * max(...row(f.clsId, e.n).filter((_, i) => e.ok[i]))
  w[e.a] = clamp(w[e.a] + Math.max(.03, .3 / (1 + n * .05)) * (e.r + next - w[e.a]), -40, 40); if (foe === G.player || f.keep) keep(f.clsId, e.k, w)
}
/** När matchen är slut: sista ordet. */
export function verdict(f, foe, won) { const B = f.mind; if (!B?.trail) return; B.trail.forEach((e, i) => digest(f, foe, e, i ? 0 : won ? 12 : -12)); f.mind = null }
/** Sparar bara raderna som ändrats, med en decimal. */
function keep(cls, k, q) { const M = (s.brains ??= {})[cls] ??= {}; M[k] = q.map(v => Math.round(v * 10)) }
export const snapshot = () => Object.fromEntries(Object.entries(tables).map(([c, t]) => [c, Object.fromEntries([...t].map(([k, q]) => [k, q.map(v => Math.round(v * 10))]))]))
export const lessons = () => Object.values(s.brains ?? {}).reduce((n, t) => n + Object.keys(t).length, 0)
export { foes, abs, angle }
