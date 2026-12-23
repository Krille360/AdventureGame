/**
 * Världen byggs i rutor kring spelaren. Varje ström har en generator som får
 * några millisekunder per bild, så att en ny ruta aldrig fryser spelet.
 */
import { hypot, min } from '../core/math.js'

const all = []
export const KEY = (i, j) => (i + 200) * 1000 + j + 200
/** build(i, j) är en generator som lämnar tillbaka rutan. drop(ruta) städar. */
export function stream({ size, near, far = near * 1.25, build, drop, show }) { const S = { size, near, far, build, drop, show, live: new Map(), cur: null, idle: false, ax: 1e9, az: 1e9 }; all.push(S); return S }
const gap = (S, i, j, points) => min(...points.map(p => hypot((i + .5) * S.size - p.x, (j + .5) * S.size - p.z)))

function pick(S, points) {
  let best = null, d = S.near
  for (const p of points) {
    const n = Math.ceil(S.near / S.size), ci = Math.floor(p.x / S.size), cj = Math.floor(p.z / S.size)
    for (let i = ci - n; i <= ci + n; i++) for (let j = cj - n; j <= cj + n; j++) { if (S.live.has(KEY(i, j))) continue; const l = hypot((i + .5) * S.size - p.x, (j + .5) * S.size - p.z); if (l < d) { d = l; best = { i, j } } }
  }
  return best
}
let tick = 0
/** Bygger vidare. ms = Infinity bygger klart allt, till exempel efter en resa. */
export function flow(points, ms = 3) {
  const end = performance.now() + ms, sum = points.reduce((a, p) => [a[0] + p.x, a[1] + p.z], [points.length * 7, 0]); tick++
  for (const S of all) {
    if (hypot(S.ax - sum[0], S.az - sum[1]) > S.size * .08) { S.idle = false; S.ax = sum[0]; S.az = sum[1] }
    if (tick % 15 === 0 || ms > 100) for (const [k, c] of S.live) { const l = gap(S, c.i, c.j, points); if (l > S.far) { S.live.delete(k); S.drop(c.v) } else S.show?.(c.v, l) }
  }
  for (const S of all) while (!S.idle) {
    if (!S.cur) { const c = pick(S, points); if (!c) { S.idle = true; break } S.cur = { ...c, it: S.build(c.i, c.j) } }
    const r = S.cur.it.next(); if (r.done) { S.live.set(KEY(S.cur.i, S.cur.j), { i: S.cur.i, j: S.cur.j, v: r.value }); S.show?.(r.value, gap(S, S.cur.i, S.cur.j, points)); S.cur = null }
    if (performance.now() > end) return false
  }
  return true
}

/** Fasta saker som bara ritas när någon är nära nog att se dem. */
const statics = []
export const still = (mesh, x, z, reach = 520) => { statics.push([mesh, x, z, reach]); return mesh }
export function sweep(points) { for (const [m, x, z, r] of statics) m.visible = points.some(p => (p.x - x) ** 2 + (p.z - z) ** 2 < r * r) }
