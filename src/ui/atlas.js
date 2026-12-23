/** Minikarta och världskarta. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { baked, detail } from '../world/ground.js'
import { borders } from '../world/abroad.js'
import { KEY } from '../world/stream.js'
import { shrines, camps, peaks, ranges, blocks, blocksNear, halls, rooms, stops, seats, roads, realms, realmAt, frontier, shore, SIZE, WATER, YARD, ARENA, STABLE } from '../world/map.js'
import { goal } from '../systems/quests.js'
import { depths } from '../world/depths.js'
import { hypot, PI, TAU, clamp, dist, min } from '../core/math.js'

const S = SIZE, N = baked.n, INK = '#241d2e', PAPER = '#efe6d2', SEA = '#4f8794'; let base, tint
const seaRGB = (() => { const c = new T.Color(SEA).convertLinearToSRGB(); return [c.r * 255, c.g * 255, c.b * 255] })()
const solidBlock = b => !b.round && b.h !== 2.4 && (b.a > 1.15 || b.b > 1.15)
/** Hela kontinenten som målat papper. Ritas en gång, medan spelet laddar. */
export function paper() {
  if (base) return base; base = document.createElement('canvas'); base.width = base.height = N; const g = base.getContext('2d'), im = g.createImageData(N, N)
  const { px, heights: H, hn } = baked, Z = (i, j) => H[Math.min(hn - 1, Math.round(j / N * (hn - 1))) * hn + Math.min(hn - 1, Math.round(i / N * (hn - 1)))]
  for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const k = (j * N + i) * 4, h = Z(i, j); if (h < WATER) { const f = h > WATER - 1.1 ? 1.2 : 1; im.data[k] = seaRGB[0] * f; im.data[k + 1] = seaRGB[1] * f; im.data[k + 2] = seaRGB[2] * f } else { const f = clamp(1 - (Z(i + 2, j + 2) - h) * .04, .6, 1.28); im.data[k] = px[k] * f; im.data[k + 1] = px[k + 1] * f; im.data[k + 2] = px[k + 2] * f } im.data[k + 3] = 255 }
  g.putImageData(im, 0, 0); g.translate(N / 2, N / 2); g.scale(N / S, N / S); g.fillStyle = '#5b3a35'; for (const b of blocks) if (solidBlock(b)) g.fillRect(b.x - b.a, b.z - b.b, b.a * 2, b.b * 2)
  return base
}
/** Ländernas färger: svaga inåt, starka längs gränsen. */
function politics() {
  if (tint) return tint; const M = 420; tint = document.createElement('canvas'); tint.width = tint.height = M; const g = tint.getContext('2d'), im = g.createImageData(M, M), C = Object.fromEntries(Object.entries(realms).map(([k, r]) => [k, [1, 3, 5].map(i => parseInt(r.color.slice(i, i + 2), 16))]))
  for (let j = 0; j < M; j++) for (let i = 0; i < M; i++) { const x = (i + .5) / M * S - S / 2, z = (j + .5) / M * S - S / 2; if (shore(x, z) < 0) continue; const id = realmAt(x, z), f = frontier(x, z), k = (j * M + i) * 4; im.data[k] = C[id][0]; im.data[k + 1] = C[id][1]; im.data[k + 2] = C[id][2]; im.data[k + 3] = 255 * ((id === 'empire' ? .07 : .2) + .42 * clamp(1 - f / 95) ** 1.6) }
  g.putImageData(im, 0, 0); return tint
}
const pics = new Map()
/** Skarp bild av en ruta nära spelaren, med hus och vatten. */
function close(key, c) {
  if (pics.has(key)) return pics.get(key); const q = document.createElement('canvas'), n = q.width = q.height = c.n, g = q.getContext('2d'), im = g.createImageData(n, n), { heights: H, hn } = baked
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const k = (j * n + i) * 4, u = Math.round(((c.x + (i + .5) / n * c.w) / S + .5) * (hn - 1)), v = Math.round(((c.z + (j + .5) / n * c.w) / S + .5) * (hn - 1)), wet = (H[clamp(v, 0, hn - 1) * hn + clamp(u, 0, hn - 1)] ?? -9) < WATER; for (let a = 0; a < 3; a++) im.data[k + a] = wet ? seaRGB[a] : c.data[k + a]; im.data[k + 3] = 255 }
  g.putImageData(im, 0, 0); g.scale(n / c.w, n / c.w); g.translate(-c.x, -c.z); g.fillStyle = '#c4a988'; for (const r of rooms) g.fillRect(r.x0, r.z0, r.x1 - r.x0, r.z1 - r.z0); g.fillStyle = '#5b3a35'; const seen = new Set(); for (let x = c.x; x < c.x + c.w; x += 11) for (let z = c.z; z < c.z + c.w; z += 11) for (const b of blocksNear(x, z)) if (!seen.has(b)) { seen.add(b); if (solidBlock(b)) g.fillRect(b.x - b.a, b.z - b.b, b.a * 2, b.b * 2) }
  pics.set(key, q); if (pics.size > 40) pics.delete(pics.keys().next().value); return q
}
function frontierLines(g, k, w) { g.lineCap = 'round'; g.beginPath(); for (const [a, b] of borders()) { g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]) } g.lineWidth = w / k; g.strokeStyle = INK; g.stroke(); g.lineWidth = w * .42 / k; g.strokeStyle = '#ffe9a8'; g.stroke() }

const dotter = (g, k) => (x, z, r, c, ring = INK) => { g.beginPath(); g.arc(x, z, r / k, 0, TAU); g.fillStyle = c; g.fill(); g.lineWidth = 1.6 / k; g.strokeStyle = ring; g.stroke() }
const peakMark = (g, k, p, dead, z = 1) => { g.save(); g.translate(p.x, p.z); g.scale(z / k, z / k); g.fillStyle = dead ? '#8d8490' : '#a93a3f'; g.strokeStyle = INK; g.lineWidth = 2; g.beginPath(); g.moveTo(0, -11); g.lineTo(11, 8); g.lineTo(0, 3); g.lineTo(-11, 8); g.closePath(); g.fill(); g.stroke(); g.restore() }
const dragon = i => G.enemies.find(e => e.dragon && e.index === i)

/** Kartan under jord: bara det man själv har sett. */
function deepMap(g, k) {
  const L = depths.here, { TILE: T4, X0, Z0 } = depths, P = G.player.pos, dot = dotter(g, k); if (!L) { g.fillStyle = '#b08e6d'; g.fillRect(P.x - 9, P.z - 7, 18, 14); return }
  for (const [w, c] of [[2.4 / k + .4, '#8d7f96'], [0, L.D.theme.floor[0]]]) { g.fillStyle = c; for (const q of L.seen ?? []) { const i = Math.floor(q / 100), j = q % 100; g.fillRect(X0 + i * T4 - w, Z0 + j * T4 - w, T4 + w * 2 + .05, T4 + w * 2 + .05) } }
  const seen = p => L.seen?.has(Math.floor((p.x - X0) / T4) * 100 + Math.floor((p.z - Z0) / T4))
  for (const n of L.nodes) if (seen(n.pos)) dot(n.pos.x, n.pos.z, 3.4, '#8fe6e0'); for (const n of L.chests) if (!n.open && seen(n.pos)) dot(n.pos.x, n.pos.z, 4, '#ffcf4a')
  for (const [p, t] of [[L.up, '▲'], [L.down, '▼']]) if (p && seen(p)) { dot(p.x, p.z, 8, t === '▲' ? '#5f9a5a' : L.clear ? '#a93a3f' : '#57505f', PAPER); g.fillStyle = PAPER; g.font = `${9 / k}px sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(t, p.x, p.z); g.textBaseline = 'alphabetic' }
  for (const a of G.enemies) if (!a.dead && a.deep && seen(a.pos) && dist(a.pos, P) < 26) dot(a.pos.x, a.pos.z, a.boss ? 6 : 3.2, a.state === 'fight' ? '#e2493c' : '#8c2f35')
}
/** Dungeonportarna syns på kartan när man känner till dem. */
const gateMark = (g, k, q, z = 1) => { g.save(); g.translate(q.x, q.z); g.scale(z / k, z / k); g.fillStyle = '#4b3f63'; g.strokeStyle = INK; g.lineWidth = 2; g.beginPath(); g.moveTo(-9, 9); g.lineTo(-9, -2); g.arc(0, -2, 9, PI, 0); g.lineTo(9, 9); g.closePath(); g.fill(); g.stroke(); g.fillStyle = '#c9a8ff'; g.beginPath(); g.moveTo(-4, 9); g.lineTo(-4, 0); g.arc(0, 0, 4, PI, 0); g.lineTo(4, 9); g.fill(); g.restore() }

export function drawRadar(c) {
  const g = c.getContext('2d'), n = c.width, k = 2.5, P = G.player.pos, y = G.input?.yaw ?? 0, R = n / 2 / k + 6, near = (x, z, r = 0) => Math.abs(x - P.x) < R + r && Math.abs(z - P.z) < R + r
  g.setTransform(1, 0, 0, 1, 0, 0); const deep = P.x > 2600; g.fillStyle = deep ? '#1d1826' : SEA; g.fillRect(0, 0, n, n); g.translate(n / 2, n / 2); g.scale(k, k); g.translate(-P.x, -P.z); let fresh = 1; if (deep) deepMap(g, k); else {
  if (detail) for (let i = Math.floor((P.x - R) / 130); i <= Math.floor((P.x + R) / 130); i++) for (let j = Math.floor((P.z - R) / 130); j <= Math.floor((P.z + R) / 130); j++) { const key = KEY(i, j), t = detail.live.get(key)?.v; if (t && (pics.has(key) || fresh-- > 0)) g.drawImage(close(key, t), t.x, t.z, t.w, t.w); else g.drawImage(paper(), (i * 130 / S + .5) * N, (j * 130 / S + .5) * N, 130 / S * N, 130 / S * N, i * 130, j * 130, 130, 130) }
  const dot = dotter(g, k); if (P.x > 560) frontierLines(g, k, 7); if (near(0, 0, 110)) halls.forEach(h => { const q = Math.abs(Math.round(h.ry / 1.5708)) % 2, a = q ? h.d : h.w, d = q ? h.w : h.d; g.fillStyle = h.roof; g.fillRect(h.x - a / 2, h.z - d / 2, a, d) })
  g.textAlign = 'center'; g.textBaseline = 'middle'; g.font = `${13 / k}px "RocknRoll One"`; for (const [id, x, z] of places()) if (near(x, z)) { dot(x, z, 9, { guild: '#a93a3f', tomes: '#5b4a86', potions: '#4d7a5a', weapons: '#7a3f3a', armour: '#5b6577', inn: '#a8643c' }[id] ?? '#8a6a3c', PAPER); g.fillStyle = PAPER; g.fillText({ guild: 'G', tomes: 'T', potions: 'P', weapons: 'W', armour: 'A', inn: 'I', yard: 'Y', arena: '⚔', stable: 'H', master: 'M' }[id], x, z + .3) } g.textBaseline = 'alphabetic'
  for (const c of camps) if (near(c.x, c.z, c.r)) { g.lineWidth = 2.4 / k; g.strokeStyle = '#a93a3f'; g.setLineDash([5 / k, 4 / k]); g.beginPath(); g.arc(c.x, c.z, c.r, 0, TAU); g.stroke(); g.setLineDash([]) }
  peaks.forEach((p, i) => near(p.x, p.z) && peakMark(g, k, p, dragon(i)?.dead))
  if (G.player.clsId === 'hunter') for (const a of G.animals) if (!a.dead && dist(a.pos, P) < 62) dot(a.pos.x, a.pos.z, 3, '#e8d6a0')
  for (const a of G.enemies) if (!a.dead && !a.dragon && a.active) dot(a.pos.x, a.pos.z, a.boss ? 6 : 3.2, a.state === 'fight' ? '#e2493c' : '#8c2f35')
  shrines.forEach(([, x, z], i) => near(x, z) && dot(x + 3, z, 5, s.found.includes(i) ? '#8fd0ea' : '#8d8490', PAPER)); for (const f of G.fighters) if (f !== G.player) dot(f.pos.x, f.pos.z, 4, '#7fa356'); for (const q of depths.gates()) if (near(q.x, q.z)) gateMark(g, k, q)
  }
  const t = goal(); if (t) { const l = Math.min(1, 51 / (dist(t, P) || 1)); g.save(); g.translate(P.x + (t.x - P.x) * l, P.z + (t.z - P.z) * l); g.rotate(PI / 4); g.fillStyle = '#ffcf4a'; g.strokeStyle = INK; g.lineWidth = .8; g.fillRect(-2.5, -2.5, 5, 5); g.strokeRect(-2.5, -2.5, 5, 5); g.restore() }
  g.translate(P.x, P.z); g.rotate(-y); g.fillStyle = PAPER; g.strokeStyle = INK; g.lineWidth = 1; g.beginPath(); g.moveTo(0, -5.5); g.lineTo(4, 4.5); g.lineTo(0, 2.4); g.lineTo(-4, 4.5); g.closePath(); g.fill(); g.stroke()
}

// ---------- Världskartan ----------
/** Vad som visas: mittpunkt i världen och förstoring. */
export const view = { x: 0, z: 0, zoom: 1 }
const MAX = 7
export function look(x, z, zoom = view.zoom) { view.zoom = clamp(zoom, 1, MAX); const r = S / 2 * (1 - 1 / view.zoom); view.x = clamp(x, -r, r); view.z = clamp(z, -r, r) }
const toWorld = (c, e) => { const r = c.getBoundingClientRect(), w = S / view.zoom; return [view.x + ((e.clientX - r.left) / r.width - .5) * w, view.z + ((e.clientY - r.top) / r.height - .5) * w] }
/** Zooma mot pekaren. */
export function zoomAt(c, e, f) { const [x, z] = toWorld(c, e), o = view.zoom, n = clamp(o * f, 1, MAX); look(x + (view.x - x) * o / n, z + (view.z - z) * o / n, n) }
export function drawAtlas(c) {
  if (G.player.pos.x > 2600) { // under jord ritas våningen i stället för världen
    const g = c.getContext('2d'), n = c.width, L = depths.here, { TILE, X0, Z0 } = depths, w = 27 * TILE, k = n / (L ? w + 10 : 40), P = G.player.pos; g.setTransform(1, 0, 0, 1, 0, 0); g.fillStyle = '#1d1826'; g.fillRect(0, 0, n, n); g.translate(n / 2, n / 2); g.scale(k, k); L ? g.translate(-(X0 + w / 2), -(Z0 + w / 2)) : g.translate(-P.x, -P.z); deepMap(g, k * .55)
    g.translate(P.x, P.z); g.scale(1 / k, 1 / k); g.rotate(-G.input.yaw); g.fillStyle = PAPER; g.strokeStyle = INK; g.lineWidth = 2; g.beginPath(); g.moveTo(0, -16); g.lineTo(11, 12); g.lineTo(0, 6); g.lineTo(-11, 12); g.closePath(); g.fill(); g.stroke(); return
  }
  const g = c.getContext('2d'), n = c.width, Z = view.zoom, k = n / S * Z, dot = dotter(g, k); g.setTransform(1, 0, 0, 1, 0, 0); g.fillStyle = SEA; g.fillRect(0, 0, n, n); g.translate(n / 2, n / 2); g.scale(k, k); g.translate(-view.x, -view.z)
  g.imageSmoothingQuality = 'high'; g.drawImage(paper(), -S / 2, -S / 2, S, S); g.drawImage(politics(), -S / 2, -S / 2, S, S)
  g.lineCap = g.lineJoin = 'round'; for (const [w, col] of [[Math.max(3.4, 7 * k), '#6b4a36'], [Math.max(1.6, 4.4 * k), '#e0bf8d']]) { g.beginPath(); for (const [a, b, x, z] of roads) { g.moveTo(a, b); g.lineTo(x, z) } g.lineWidth = w / k; g.strokeStyle = col; g.stroke() }
  frontierLines(g, k, 9)
  // de vanliga bergen som små tecknade toppar
  for (const p of ranges) { g.save(); g.translate(p.x, p.z); g.scale(.62 * min(1.5, Z) / k * (p.h / 60), .62 * min(1.5, Z) / k * (p.h / 60)); for (const [dx, q] of [[-17, .7], [16, .8], [0, 1.15]]) { g.beginPath(); g.moveTo(dx - 18 * q, 14); g.lineTo(dx, -20 * q); g.lineTo(dx + 18 * q, 14); g.closePath(); g.fillStyle = '#85838f'; g.fill(); g.lineWidth = 3; g.strokeStyle = INK; g.stroke(); g.beginPath(); g.moveTo(dx - 6 * q, -8 * q); g.lineTo(dx, -20 * q); g.lineTo(dx + 6 * q, -8 * q); g.lineTo(dx, -4 * q); g.closePath(); g.fillStyle = '#efeae2'; g.fill() } g.restore() }
  g.textAlign = 'center'; const text = (t, x, z, sz, col, edge = 6) => { g.font = `${sz / k}px "RocknRoll One"`; g.lineWidth = edge / k; g.strokeStyle = INK; g.strokeText(t, x, z); g.fillStyle = col; g.fillText(t, x, z) }
  for (const q of camps) { g.lineWidth = 2.4 / k; g.strokeStyle = '#a93a3f'; g.setLineDash([5 / k, 4 / k]); g.beginPath(); g.arc(q.x, q.z, Math.max(q.r, 7 / k), 0, TAU); g.stroke(); g.setLineDash([]); if (Z > 2.4) text(q.name, q.x, q.z + q.r + 22 / k, 19, '#f0a08a') }
  peaks.forEach((p, i) => { peakMark(g, k, p, dragon(i)?.dead, Z > 1.6 ? 1.2 : 1); if (Z > 1.6) text(p.name + ' · ' + (dragon(i)?.rank ?? 'S'), p.x, p.z + 30 / k, 20, '#ffb98a') })
  for (const q of depths.gates()) { gateMark(g, k, q, Z > 1.6 ? 1.2 : .9); if (Z > 1.6) text(depths.DUNGEONS[q.id].name, q.x, q.z + 28 / k, 20, '#d4baff') }
  for (const p of stops) { g.fillStyle = PAPER; g.strokeStyle = INK; g.lineWidth = 2 / k; g.fillRect(p[0] - 4 / k, p[1] - 4 / k, 8 / k, 8 / k); g.strokeRect(p[0] - 4 / k, p[1] - 4 / k, 8 / k, 8 / k) }
  shrines.forEach(([t, x, z], i) => { dot(x + 3, z, Z > 1.6 ? 6 : 4.2, s.found.includes(i) ? '#8fd0ea' : '#8d8490', PAPER); const town = stops.some(p => p.name === t); if (i && i !== 5 && !seats.some(q => q.name === t) && Z > (town ? 1.55 : 2.4)) text(t, x + 3, z - 13 / k, town ? 20 : 17, s.found.includes(i) ? PAPER : '#c9bfc4') })
  // länder och huvudstäder
  if (Z < 3.2) for (const r of Object.values(realms)) { const [x, z] = r.at; g.globalAlpha = clamp(3.4 - Z); g.save(); g.translate(x, z); g.scale(1 / k, 1 / k); const big = r.id === 'empire' ? 46 : r.id === 'human' ? 25 : 38; g.font = `${big}px "RocknRoll One"`; g.letterSpacing = '2px'; g.lineWidth = 9; g.strokeStyle = INK; g.strokeText(r.name, 0, 0); g.fillStyle = r.pale; g.fillText(r.name, 0, 0); if (r.sub) { g.font = `800 ${big * .42}px "M PLUS Rounded 1c"`; g.lineWidth = 6; const w = r.id === 'human' ? ['Kingdom at the', 'Edge of the World'] : [r.sub]; w.forEach((q, i) => { g.strokeText(q, 0, big * (.62 + i * .48)); g.fillStyle = PAPER; g.fillText(q, 0, big * (.62 + i * .48)) }) } g.restore(); g.globalAlpha = 1; g.letterSpacing = '0px' }
  for (const c of [{ x: 0, z: 0, name: 'Lightholm', id: 'empire' }, ...seats]) { g.save(); g.translate(c.x, c.z); g.scale(1 / k, 1 / k); g.beginPath(); for (let i = 0; i < 10; i++) { const a = i * PI / 5, q = i % 2 ? 6 : 14; g.lineTo(Math.sin(a) * q, -Math.cos(a) * q) } g.closePath(); g.fillStyle = '#ffcf4a'; g.lineWidth = 4; g.strokeStyle = INK; g.stroke(); g.fill(); g.restore(); text(c.name, c.x, c.z - 20 / k, 24, '#ffe9a8', 7) }
  const t = goal(); if (t) { g.save(); g.translate(t.x, t.z); g.scale(1 / k, 1 / k); g.rotate(PI / 4); g.fillStyle = '#ffcf4a'; g.strokeStyle = INK; g.lineWidth = 2; g.fillRect(-7, -7, 14, 14); g.strokeRect(-7, -7, 14, 14); g.restore() }
  for (const f of G.fighters) if (f !== G.player && !f.minion) dot(f.pos.x, f.pos.z, 4, '#7fa356')
  const P = G.player.pos; g.translate(P.x, P.z); g.scale(1 / k, 1 / k); g.beginPath(); g.arc(0, 0, 20, 0, TAU); g.lineWidth = 3; g.strokeStyle = PAPER; g.stroke(); g.rotate(-G.input.yaw); g.fillStyle = PAPER; g.strokeStyle = INK; g.lineWidth = 2; g.beginPath(); g.moveTo(0, -14); g.lineTo(10, 11); g.lineTo(0, 5); g.lineTo(-10, 11); g.closePath(); g.fill(); g.stroke()
}
/** Butikernas symboler på minikartan. */
export const places = () => [...halls.map(h => [h.id, h.x, h.z]), ['yard', YARD.x, YARD.z], ['arena', ARENA.x, ARENA.z], ['stable', STABLE.x, STABLE.z], ...G.folk.filter(f => f.keeper && f.realm !== 'empire').map(f => [f.shop, f.home.x, f.home.z])]
/** Vilken upptäckt vägsten ligger under pekaren? */
export function gateAt(c, e) { const [x, z] = toWorld(c, e); let b = -1, d = Math.max(9, 34 / view.zoom); shrines.forEach(([, a, q], i) => { const l = hypot(a + 3 - x, q - z); if (l < d && s.found.includes(i)) { d = l; b = i } }); return b }
