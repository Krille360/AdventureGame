/** Minikarta och världskarta. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { groundColor } from '../world/ground.js'
import { height, shrines, camps, peaks, blocks, RADIUS } from '../world/map.js'
import { goal } from '../systems/quests.js'
import { hypot, PI, TAU, clamp, dist } from '../core/math.js'

const S = 590, N = 590; let base
function paper() {
  if (base) return base; base = document.createElement('canvas'); base.width = base.height = N; const g = base.getContext('2d'), im = g.createImageData(N, N), c = new T.Color(), sea = new T.Color('#4f8794')
  for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const x = i / N * S - S / 2, z = j / N * S - S / 2, r = hypot(x, z), k = (j * N + i) * 4; if (r > RADIUS + 1) c.copy(sea).multiplyScalar(r < RADIUS + 5 ? 1.3 : 1); else { const h = height(x, z); c.copy(groundColor(x, z, h)); const sl = height(x + 1.5, z + 1.5) - h; c.multiplyScalar(clamp(1 - sl * .2, .62, 1.25)) } c.convertLinearToSRGB(); im.data.set([c.r * 255, c.g * 255, c.b * 255, 255], k) }
  g.putImageData(im, 0, 0); g.translate(N / 2, N / 2); g.fillStyle = '#5b3a35'; for (const b of blocks) if (b.a > 1.2) g.fillRect(b.x - b.a, b.z - b.b, b.a * 2, b.b * 2)
  return base
}
const INK = '#241d2e', PAPER = '#efe6d2'
function marks(g, k, full) {
  const dot = (x, z, r, c, ring = INK) => { g.beginPath(); g.arc(x, z, r / k, 0, TAU); g.fillStyle = c; g.fill(); g.lineWidth = 1.6 / k; g.strokeStyle = ring; g.stroke() }, P = G.player.pos
  for (const c of camps) { g.lineWidth = 2.4 / k; g.strokeStyle = '#a93a3f'; g.setLineDash([5 / k, 4 / k]); g.beginPath(); g.arc(c.x, c.z, c.r, 0, TAU); g.stroke(); g.setLineDash([]) }
  peaks.forEach((p, i) => { const d = G.enemies.find(e => e.dragon && e.index === i); g.save(); g.translate(p.x, p.z); g.scale(1 / k, 1 / k); g.fillStyle = d?.dead ? '#8d8490' : '#a93a3f'; g.strokeStyle = INK; g.lineWidth = 2; g.beginPath(); g.moveTo(0, -11); g.lineTo(11, 8); g.lineTo(0, 3); g.lineTo(-11, 8); g.closePath(); g.fill(); g.stroke(); g.restore() })
  if (G.player.clsId === 'hunter') for (const a of G.animals) if (!a.dead && dist(a.pos, P) < (full ? 90 : 60)) dot(a.pos.x, a.pos.z, 3, '#e8d6a0')
  for (const a of G.enemies) if (!a.dead && !a.dragon && a.active) dot(a.pos.x, a.pos.z, a.boss ? 6 : 3.2, a.state === 'fight' ? '#e2493c' : '#8c2f35')
  shrines.forEach(([, x, z], i) => dot(x + 3, z, 5, s.found.includes(i) ? '#8fd0ea' : '#8d8490', PAPER)); for (const f of G.fighters) if (f !== G.player) dot(f.pos.x, f.pos.z, 4, '#7fa356')
}
export function drawRadar(c) {
  const g = c.getContext('2d'), n = c.width, k = 2.7, P = G.player.pos, y = G.input?.yaw ?? 0; g.setTransform(1, 0, 0, 1, 0, 0); g.fillStyle = '#4f8794'; g.fillRect(0, 0, n, n); g.translate(n / 2, n / 2); g.scale(k, k); g.translate(-P.x, -P.z); g.drawImage(paper(), -S / 2, -S / 2, S, S); marks(g, k)
  const t = goal(); if (t) { const l = Math.min(1, 47 / (dist(t, P) || 1)); g.save(); g.translate(P.x + (t.x - P.x) * l, P.z + (t.z - P.z) * l); g.rotate(PI / 4); g.fillStyle = '#ffcf4a'; g.strokeStyle = INK; g.lineWidth = .8; g.fillRect(-2.5, -2.5, 5, 5); g.strokeRect(-2.5, -2.5, 5, 5); g.restore() }
  g.translate(P.x, P.z); g.rotate(-y); g.fillStyle = PAPER; g.strokeStyle = INK; g.lineWidth = 1; g.beginPath(); g.moveTo(0, -5.5); g.lineTo(4, 4.5); g.lineTo(0, 2.4); g.lineTo(-4, 4.5); g.closePath(); g.fill(); g.stroke()
}
export function drawAtlas(c) {
  const g = c.getContext('2d'), n = c.width, k = n / S; g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(paper(), 0, 0, n, n); g.translate(n / 2, n / 2); g.scale(k, k); marks(g, k, true)
  g.textAlign = 'center'; g.lineJoin = 'round'; const text = (t, x, z, sz, col) => { g.font = `${sz / k}px "RocknRoll One"`; g.lineWidth = 6 / k; g.strokeStyle = INK; g.strokeText(t, x, z); g.fillStyle = col; g.fillText(t, x, z) }
  shrines.forEach(([t, x, z], i) => text(t, x + 3, z - 13 / k, 23, s.found.includes(i) ? PAPER : '#b9afb5')); for (const q of camps) text(q.name, q.x, q.z + q.r + 24 / k, 21, '#f0a08a'); peaks.forEach((p, i) => text(['Isryn', 'Rauk', 'Lumi', 'Vesper'][i] + ' · SSS', p.x, p.z + 32 / k, 21, '#ffb98a'))
  const t = goal(); if (t) { g.save(); g.translate(t.x, t.z); g.scale(1 / k, 1 / k); g.rotate(PI / 4); g.fillStyle = '#ffcf4a'; g.strokeStyle = INK; g.lineWidth = 2; g.fillRect(-6, -6, 12, 12); g.strokeRect(-6, -6, 12, 12); g.restore() }
  const P = G.player.pos; g.translate(P.x, P.z); g.scale(1 / k, 1 / k); g.rotate(-G.input.yaw); g.fillStyle = PAPER; g.strokeStyle = INK; g.lineWidth = 2; g.beginPath(); g.moveTo(0, -13); g.lineTo(9, 10); g.lineTo(0, 5); g.lineTo(-9, 10); g.closePath(); g.fill(); g.stroke()
}
/** Vilken upptäckt port ligger under pekaren? */
export function gateAt(c, e) { const r = c.getBoundingClientRect(), x = ((e.clientX - r.left) / r.width - .5) * S, z = ((e.clientY - r.top) / r.height - .5) * S; let b = -1, d = 14; shrines.forEach(([, a, q], i) => { const l = hypot(a + 3 - x, q - z); if (l < d && s.found.includes(i)) { d = l; b = i } }); return b }
