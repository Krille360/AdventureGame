/**
 * Vägvisning. Alla som går i världen frågar här åt vilket håll de ska.
 * Är vägen fri går de rakt på. Annars söks en väg runt hindren, och den som
 * ska in i eller ut ur en stad, ett slott eller ett läger tar närmaste port.
 */
import { blocksNear, onBlock, walls } from '../world/map.js'
import { yieldTo } from '../systems/solid.js'
import { hypot, abs, max, min, floor, heading, random, sin, cos } from '../core/math.js'

// ---------- Rutnät över hinder, byggt efter hand ----------
const C = 32, cells = new Map(), KEY = (i, j) => (i + 100) * 1000 + j + 100, WALK = 1, SEE = 2
onBlock.push(b => { if (!cells.size) return; for (let i = floor((b.x - b.a - 1) / C); i <= floor((b.x + b.a + 1) / C); i++) for (let j = floor((b.z - b.b - 1) / C); j <= floor((b.z + b.b + 1) / C); j++) cells.delete(KEY(i, j)) })
function cell(i, j) {
  const k = KEY(i, j); let g = cells.get(k); if (g) return g; g = new Uint8Array(C * C); const x0 = i * C, z0 = j * C, seen = new Set()
  for (let x = x0 - 1; x <= x0 + C + 6; x += 6) for (let z = z0 - 1; z <= z0 + C + 6; z += 6) for (const b of blocksNear(x, z)) {
    if (seen.has(b)) continue; seen.add(b); const m = .4, bit = WALK | (b.h > 2.2 && max(b.a, b.b) > .9 ? SEE : 0)
    for (let u = max(0, Math.ceil(b.x - b.a - m - x0 - .5)); u <= min(C - 1, floor(b.x + b.a + m - x0 - .5)); u++) for (let v = max(0, Math.ceil(b.z - b.b - m - z0 - .5)); v <= min(C - 1, floor(b.z + b.b + m - z0 - .5)); v++) g[v * C + u] |= bit
  }
  cells.set(k, g); if (cells.size > 420) cells.delete(cells.keys().next().value); return g
}
const at = (x, z) => { const i = floor(x / C), j = floor(z / C); return cell(i, j)[floor(z - j * C) * C + floor(x - i * C)] }
export const solidAt = (x, z) => (at(x, z) & WALK) > 0
/** Är det fri väg (eller fri sikt) mellan två punkter? */
export function clear(a, b, sight = false, far = 60) {
  const bit = sight ? SEE : WALK, l = hypot(b.x - a.x, b.z - a.z); if (l > far) return sight ? false : !blockedAhead(a, b, bit); const n = Math.ceil(l / .5)
  for (let i = 1; i < n; i++) if (at(a.x + (b.x - a.x) * i / n, a.z + (b.z - a.z) * i / n) & bit) return false; return true
}
const blockedAhead = (a, b, bit) => { const l = hypot(b.x - a.x, b.z - a.z); for (let d = .5; d < 45; d += .5) if (at(a.x + (b.x - a.x) * d / l, a.z + (b.z - a.z) * d / l) & bit) return true; return false }

// ---------- A* i ett fönster kring den som går ----------
const W = 144, cost = new Float32Array(W * W), from = new Int32Array(W * W), heap = [], score = []
function push(k, f) { let i = heap.length; heap.push(k); score.push(f); while (i) { const p = (i - 1) >> 1; if (score[p] <= score[i]) break; [heap[p], heap[i]] = [heap[i], heap[p]]; [score[p], score[i]] = [score[i], score[p]]; i = p } }
function pop() { const k = heap[0], l = heap.pop(), f = score.pop(); if (heap.length) { heap[0] = l; score[0] = f; let i = 0; for (;;) { let c = i * 2 + 1; if (c >= heap.length) break; if (c + 1 < heap.length && score[c + 1] < score[c]) c++; if (score[c] >= score[i]) break; [heap[c], heap[i]] = [heap[i], heap[c]]; [score[c], score[i]] = [score[i], score[c]]; i = c } } return k }
const DIR = [[1, 0, 1], [-1, 0, 1], [0, 1, 1], [0, -1, 1], [1, 1, 1.42], [1, -1, 1.42], [-1, 1, 1.42], [-1, -1, 1.42]]
/** Returnerar en lista med punkter, eller vägen till det närmaste man kan komma. */
export function findPath(a, b) {
  const l = hypot(b.x - a.x, b.z - a.z), k = l > 58 ? 58 / l : 1, gx = a.x + (b.x - a.x) * k, gz = a.z + (b.z - a.z) * k, ox = floor((a.x + gx) / 2) - W / 2, oz = floor((a.z + gz) / 2) - W / 2, S = p => floor(p)
  const sx = S(a.x) - ox, sz = S(a.z) - oz, tx = S(gx) - ox, tz = S(gz) - oz, h = (x, z) => { const u = abs(x - tx), v = abs(z - tz); return max(u, v) + .42 * min(u, v) }
  cost.fill(1e9); heap.length = score.length = 0; const s = sz * W + sx; cost[s] = 0; from[s] = -1; push(s, h(sx, sz)); let best = s, bh = h(sx, sz), n = 0
  while (heap.length && n++ < 4500) {
    const c = pop(), x = c % W, z = (c / W) | 0, d = h(x, z); if (d < bh) { bh = d; best = c } if (d < 1.1) break
    for (const [dx, dz, w] of DIR) { const u = x + dx, v = z + dz; if (u < 1 || v < 1 || u >= W - 1 || v >= W - 1) continue; const q = v * W + u, g = cost[c] + w; if (g >= cost[q] - 1e-4 || at(ox + u + .5, oz + v + .5) & WALK) continue; if (dx && dz && (at(ox + x + dx + .5, oz + z + .5) & WALK || at(ox + x + .5, oz + z + dz + .5) & WALK)) continue; cost[q] = g; from[q] = c; push(q, g + h(u, v) * 1.02) }
  }
  const P = []; for (let c = best; c >= 0; c = from[c]) P.push({ x: ox + c % W + .5, z: oz + ((c / W) | 0) + .5 }); P.reverse()
  // dra ut hörnen så att gången blir rak
  const out = []; let i = 0; while (i < P.length - 1) { let j = Math.min(P.length - 1, i + 26); while (j > i + 1 && !clear(P[i], P[j])) j--; out.push(P[j]); i = j } return out
}

// ---------- Portar ----------
/** Nästa anhalt om en mur ligger emellan, annars målet självt. */
export function gateway(a, b) {
  let goal = b
  for (let k = 0; k < 4; k++) {
    let hop = null
    for (const w of walls) {
      const i = w.has(a.x, a.z), o = w.has(goal.x, goal.z); if (i === o) continue
      let best = null, d = 1e9; for (const g of w.gates) { const l = hypot(g[0] - a.x, g[1] - a.z) + hypot(g[0] - goal.x, g[1] - goal.z); if (l < d) { d = l; best = g } }
      const [x, z, nx, nz] = best, out = { x: x + nx * 5.5, z: z + nz * 5.5 }, inn = { x: x - nx * 5.5, z: z - nz * 5.5 }, near = hypot(x - a.x, z - a.z) < 7.5
      hop = i ? (near ? out : inn) : near ? inn : out; if (hypot(hop.x - a.x, hop.z - a.z) < 1.4) hop = i ? out : inn; break
    }
    if (!hop) break; if (hop.x === goal.x && hop.z === goal.z) break; goal = hop; if (walls.every(w => w.has(a.x, a.z) === w.has(goal.x, goal.z))) break
  }
  return goal
}

let budget = 2
/** Så många vägar får sökas per bild. Resten väntar en stund till. */
export const refresh = () => { budget = 2 }
/** Riktningen mot målet just nu, runt hinder och genom portar. */
export const steer = (o, to, dt) => yieldTo(o, course(o, to, dt), to)
function course(o, to, dt = .016) {
  const N = o.nav ??= { t: random() * .2, k: 0 }, p = o.pos; N.t -= dt; N.k += dt
  // står man och trycker mot något är vägen inte fri, vad ögat än säger
  if (N.k > .7) { const l = N.x == null ? 9 : hypot(p.x - N.x, p.z - N.z); N.stuck = l < .35 && N.asked > .45 ? (N.stuck ?? 0) + 1 : 0; N.x = p.x; N.z = p.z; N.k = 0; N.asked = 0; if (N.stuck) N.t = 0 } N.asked = (N.asked ?? 0) + dt
  if (N.t <= 0 || !N.goal || hypot(to.x - N.to.x, to.z - N.to.z) > 3) {
    const goal = gateway(p, to); N.goal = goal; N.to = { x: to.x, z: to.z }
    if (!N.stuck && clear(p, goal)) { N.path = null; N.t = .22 + random() * .16 } else if (budget > 0) { budget--; N.path = findPath(p, goal); N.i = 0; N.t = .9 + random() * .6 } else N.t = .05
  }
  if (N.path?.length) { while (N.i < N.path.length - 1 && hypot(N.path[N.i].x - p.x, N.path[N.i].z - p.z) < .8) N.i++; const q = N.path[N.i]; if (N.i === N.path.length - 1 && hypot(q.x - p.x, q.z - p.z) < .8) { N.path = null; N.t = 0 } else return heading(p, q) }
  return heading(p, N.goal === to || hypot(N.goal.x - N.to.x, N.goal.z - N.to.z) < .1 ? to : N.goal)
}
/** Är raka vägen till målet spärrad just nu? */
export const detour = o => !!o.nav?.path?.length
/** Snabb känsel för den som flyr: vik av innan man springer in i något. */
export function feel(p, yaw) { for (const o of [0, .45, -.45, .9, -.9, 1.5, -1.5]) { const y = yaw + o; if (![1.1, 2.2, 3.4].some(d => solidAt(p.x + sin(y) * d, p.z + cos(y) * d))) return y } return yaw + 2.6 }
