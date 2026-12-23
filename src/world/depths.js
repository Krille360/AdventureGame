/**
 * Dungeons. Varje våning ritas upp när man går in i den: rum, gångar, facklor,
 * malm, kistor, monster och en väktare framför trappan ned. Bara våningen man
 * står på finns, och den ligger långt öster om världen, där ingen annan går.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save, level } from '../core/state.js'
import { shapes, Kit } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { textiles } from '../gfx/textiles.js'
import { discard } from '../gfx/kit.js'
import { DEPTH, below, block, unblock, deck, undeck, caves, height, road, camps, stops, seats, peaks, shore, blocked, inCity, hallAt } from './map.js'
import { lamps, fires, frame, world, part, box, solid, sign, lamp, spots, stone, stone2, wood } from './build.js'
import { rng, sin, cos, PI, TAU, abs, hypot, max, min, dist, random, floor, range } from '../core/math.js'

/** Vad som finns på varje våning. ore = [mineral, antal ådror], mobs = [sort, antal], k = hur starka de är. */
export const DUNGEONS = {
  hollow: { name: 'The Hollow Cellars', want: [-66, 232], theme: { wall: ['#6b5648', '#5e4a3e', '#76604f'], floor: ['#7a6450', '#6d5946', '#846d58'], trim: '#4a3a30', top: '#3a2e28', fog: '#2a1f1a', light: '#ffb25e', deco: 'roots' }, lv: 2, line: 'Somebody dug these. Nobody remembers who, or what for.', floors: [
    { mobs: [['slime', 15]], k: 0, boss: 'slimeking', ore: [['coal', 6], ['copper', 6]], gold: 120 }, { mobs: [['spider', 11], ['goblin', 5], ['goblinthrower', 2]], k: 0, boss: 'broodqueen', ore: [['copper', 4], ['iron', 7], ['coal', 3]], gold: 420 }, { mobs: [['crystal', 6], ['spider', 7]], k: 0, boss: 'crystaltitan', ore: [['iron', 6], ['silver', 4], ['gem', 2]], gold: 1600 }] },
  crypt: { name: 'The Sleepless Crypt', want: [-344, -336], theme: { wall: ['#6d7486', '#5f6678', '#7a8294'], floor: ['#5d6374', '#525868', '#676e80'], trim: '#3d4354', top: '#2a2f3d', fog: '#161b2a', light: '#9fc8ff', deco: 'tombs' }, lv: 12, line: 'The dead here were buried properly. They have complaints anyway.', floors: [
    { mobs: [['skeleton', 13], ['skeletonarcher', 5]], k: 0, boss: 'bonelord', ore: [['iron', 7], ['silver', 4]], gold: 2200 }, { mobs: [['skeleton', 12], ['skeletonarcher', 6], ['wraith', 3]], k: 1, boss: 'cantor', ore: [['silver', 9], ['gem', 2]], gold: 5200 }, { mobs: [['wraith', 10], ['skeleton', 8]], k: 1, boss: 'weeper', ore: [['silver', 6], ['mythril', 3], ['gem', 3]], gold: 11000 }, { mobs: [['wraith', 9], ['skeleton', 8], ['demon', 3]], k: 2, boss: 'lich', ore: [['mythril', 9], ['gem', 4]], gold: 32000 }] },
  abyss: { name: 'The Sunken Labyrinth', want: [-760, 560], theme: { wall: ['#4a3f55', '#3f3549', '#564a62'], floor: ['#4d4357', '#433a4d', '#584d63'], trim: '#c0532f', top: '#1f1926', fog: '#1a0f18', light: '#ff8a4a', deco: 'embers' }, lv: 24, line: 'It was built to keep something in. Then somebody lost the key, and the map, and the architect.', floors: [
    { mobs: [['crystal', 7], ['spider', 10]], k: 2, boss: 'gorehorn', ore: [['mythril', 5], ['silver', 6], ['gem', 3]], gold: 14000 }, { mobs: [['minotaur', 7], ['skeletonarcher', 7]], k: 2, boss: 'asterion', ore: [['mythril', 10], ['gem', 3]], gold: 30000 }, { mobs: [['crystal', 7], ['demon', 5]], k: 3, boss: 'obsidian', ore: [['mythril', 6], ['adamant', 5], ['gem', 4]], gold: 60000 }, { mobs: [['demon', 11], ['wraith', 5]], k: 3, boss: 'malgrath', ore: [['adamant', 9], ['orichalcum', 2]], gold: 110000 }, { mobs: [['demon', 12], ['minotaur', 4]], k: 4, boss: 'heart', ore: [['orichalcum', 8], ['adamant', 5], ['gem', 5]], gold: 260000 }] },
}
export const ORES = { coal: '#2a2630', copper: '#c9764a', iron: '#9aa1a8', silver: '#cfd8f0', mythril: '#7fe8dc', adamant: '#5f9a78', orichalcum: '#ffb347', gem: '#d94a5a' }, HARD = { coal: 2, copper: 2, iron: 3, silver: 3, mythril: 4, adamant: 5, orichalcum: 6, gem: 3 }
const TILE = 4, N = 27, FLOOR = 4, HIGH = 5.4, X0 = DEPTH + 260, Z0 = -N * TILE / 2
const note = id => (s.depths[id] ??= { max: 0, kills: {}, mined: {}, loot: {} })
let here = null
export const now = () => here && { id: here.id, f: here.f }

// ---------- Ingångarna i världen ----------
const gate = {}
/** Letar upp en bit fast mark nära den önskade platsen. */
function site([x0, z0]) { for (let r = 0; r < 260; r += 6) for (let i = 0; i < max(1, r / 4); i++) { const a = i / max(1, r / 4) * TAU, x = x0 + sin(a) * r, z = z0 + cos(a) * r, h = height(x, z); if (h < .6 || h > 17 || shore(x, z) < 30 || road(x, z) < 15 || road(x, z) > 70 || inCity(x, z, 30) || camps.some(c => hypot(c.x - x, c.z - z) < c.r + 34) || stops.some(p => hypot(p[0] - x, p[1] - z) < 46) || seats.some(c => hypot(c.x - x, c.z - z) < c.r + 40) || peaks.some(p => hypot(p.x - x, p.z - z) < p.flat + p.slope * .8) || blocked(x, z, 7)) continue; if ([0, 1, 2, 3].every(k => abs(height(x + sin(k * PI / 2) * 9, z + cos(k * PI / 2) * 9) - h) < 2.6)) return [x, z] } return [x0, z0] }
/** Stenvalvet med trappan ned i mörkret. */
export function buildGates() {
  for (const id in DUNGEONS) {
    const D = DUNGEONS[id], [x, z] = site(D.want), t = D.theme, y = min(...[[0, 0], [-5, -5], [5, -5], [-5, 5], [5, 5]].map(([a, b]) => height(x + a, z + b))); let ry = 0, best = 1e9; for (let i = 0; i < 4; i++) { const d = road(x + sin(i * PI / 2) * 14, z + cos(i * PI / 2) * 14); if (d < best) { best = d; ry = i * PI / 2 } }
    frame(x, z, ry, () => {
      part('ball', t.wall[1], 0, 1.4, -4.6, 15, 9, 9, .2, .7, .1); part('ball', t.wall[0], -4.6, .8, -3.2, 8, 6, 7, .4, .2, .2); part('ball', t.wall[2], 5, .8, -3.4, 7.4, 6.4, 7, .1, 1.2, .3); part('ball', '#6f8a4a', -1, 5, -5, 9, 2.4, 6, .1, .4, .1); part('ball', '#5f7a44', 4, 3.4, -4, 5, 1.6, 4, .1, 1, .2)
      for (const q of [-1, 1]) { for (let i = 0; i < 4; i++) box(i % 2 ? stone : stone2, q * 2.5, .6 + i * 1.12, .3, 1.5, 1.1, 1.7); box(t.trim, q * 2.5, 4.9, .3, 1.8, .3, 2) } for (let i = 0; i < 7; i++) { const a = (i - 3) / 3 * 1.35; box(i % 2 ? stone2 : stone, sin(a) * 2.75, 4.6 + cos(a) * 1.7, .3, 1.15, 1.2, 1.6, 0, 0, -a) } box('#0c0910', 0, 2.3, -.7, 3.8, 5.4, .3); part('gem', t.light, 0, 6.5, 1.25, .8, 1, .4, 0, 0, 0, true)
      for (let i = 0; i < 4; i++) box(i % 2 ? stone : stone2, 0, .05 - i * .1, 1.6 - i * .55, 3.6, .22, .6); box('#8b8078', 0, .02, 3.4, 5.4, .16, 3.4); for (const q of [-1, 1]) { lamp(q * 3.6, 3.6); part('cyl', stone2, q * 4.6, .8, 1.6, 1, 1.6 + q * .5, 1) } sign(D.name, 'Enter at your own risk', 0, 5.2, 1.5, 5.6, 1.1); solid(0, -4.2, 6.4, 3.4, 7); for (const q of [-1, 1]) solid(q * 2.7, .3, .9, 1, 5)
      gate[id] = { id, x, z, door: world(0, 2.1), out: world(0, 4.6), ry }
    }, y)
  }
  spots.gates2 = gate
}
export const gates = () => Object.values(gate)

// ---------- Ritningen ----------
function plan(id, f) {
  const R = rng(id.length * 7717 + f * 1931 + id.charCodeAt(0) * 31), g = Array.from({ length: N }, () => new Uint8Array(N)), rooms = [], ok = (x, z, w, d) => x > 0 && z > 0 && x + w < N - 1 && z + d < N - 1 && !rooms.some(r => x < r.x + r.w + 1 && r.x < x + w + 1 && z < r.z + r.d + 1 && r.z < z + d + 1), add = (x, z, w, d, kind) => { const r = { x, z, w, d, kind, cx: x + (w - 1) / 2, cz: z + (d - 1) / 2 }; rooms.push(r); for (let i = x; i < x + w; i++) for (let j = z; j < z + d; j++) g[i][j] = kind === 'boss' ? 3 : 1; return r }
  const start = add(R.int?.(10, 12) ?? 11, N - 6, 4, 4, 'start'), big = f > 2 ? 9 : 8, bx = R() < .5 ? 1 + floor(R() * 4) : N - big - 2 - floor(R() * 4), boss = add(bx, 1, big, big - 1, 'boss'); void start
  for (let i = 0; i < 260 && rooms.length < 10 + min(3, f); i++) { const w = 3 + floor(R() * 4), d = 3 + floor(R() * 3), x = 1 + floor(R() * (N - w - 2)), z = 1 + floor(R() * (N - d - 2)); if (ok(x, z, w, d)) add(x, z, w, d, 'room') }
  const dig = (x, z) => { if (!g[x][z]) g[x][z] = 2 }, tunnel = (a, b) => { let x = Math.round(a.cx), z = Math.round(a.cz); const X = Math.round(b.cx), Z = Math.round(b.cz), first = R() < .5; const goX = () => { while (x !== X) { x += Math.sign(X - x); dig(x, z) } }, goZ = () => { while (z !== Z) { z += Math.sign(Z - z); dig(x, z) } }; first ? (goX(), goZ()) : (goZ(), goX()) }
  // varje rum kopplas till sitt närmaste redan kopplade rum. Väktarens sal får bara en väg in
  const done = [rooms[0]], left = rooms.filter(r => r.kind === 'room'); while (left.length) { let b = null, k = 1e9; for (const r of left) for (const q of done) { const l = hypot(r.cx - q.cx, r.cz - q.cz); if (l < k) { k = l; b = [r, q] } } tunnel(b[1], b[0]); done.push(b[0]); left.splice(left.indexOf(b[0]), 1) } for (let i = 0; i < 2; i++) { const a = R.pick(done), b = R.pick(done); if (a !== b) tunnel(a, b) }
  const door = { x: Math.round(boss.cx), z: boss.z + boss.d }, last = done.filter(r => r.kind === 'room').sort((a, b) => hypot(a.cx - door.x, a.cz - door.z) - hypot(b.cx - door.x, b.cz - door.z))[0]; { let x = door.x, z = door.z; dig(x, z); const X = Math.round(last.cx), Z = Math.round(last.cz); z++; dig(x, z); while (x !== X) { x += Math.sign(X - x); dig(x, z) } while (z !== Z) { z += Math.sign(Z - z); dig(x, z) } }
  // gångar får inte skära in i salen någon annanstans än vid porten
  for (let i = boss.x - 1; i <= boss.x + boss.w; i++) for (let j = boss.z - 1; j <= boss.z + boss.d; j++) if ((i < boss.x || i >= boss.x + boss.w || j < boss.z || j >= boss.z + boss.d) && g[i]?.[j] === 2 && !(i === door.x && j === door.z)) g[i][j] = i >= 0 && j === boss.z + boss.d ? 0 : g[i][j] === 2 ? 0 : g[i][j]
  // allt som inte går att nå från början fylls igen, och räcker det inte hugger man en rak gång till porten
  const reach = () => { const seen = new Set(), q = [[Math.round(rooms[0].cx), Math.round(rooms[0].cz)]]; while (q.length) { const [x, z] = q.pop(), k = x * 100 + z; if (seen.has(k) || !g[x]?.[z]) continue; seen.add(k); q.push([x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]) } return seen }
  let S = reach(); if (!S.has(door.x * 100 + door.z)) { let x = door.x, z = door.z + 1; dig(x, z); const T0 = rooms[0]; while (z < T0.z) { z++; dig(x, z) } while (x !== Math.round(T0.cx)) { x += Math.sign(Math.round(T0.cx) - x); dig(x, z) } S = reach() } for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) if (g[i][j] && !S.has(i * 100 + j)) g[i][j] = 0
  return { g, rooms: rooms.filter(r => S.has(Math.round(r.cx) * 100 + Math.round(r.cz))), start: rooms[0], boss, door, R }
}
const wx = i => X0 + (i + .5) * TILE, wz = j => Z0 + (j + .5) * TILE

// ---------- Bygget ----------
/** Samlar likadana former i ett anrop, som i städerna, men går att riva igen. */
class Pile { b = {}; put(k, c, x, y, z, w, h, d, rx = 0, ry = 0, rz = 0, lit = false) { (this.b[k + (lit ? '|1' : '|0')] ??= []).push([c, x, y, z, w, h, d, rx, ry, rz]) }
  bake(group) { const o = new T.Object3D(), c = new T.Color(); for (const key in this.b) { const [k, lit] = key.split('|'), L = this.b[key], m = new T.InstancedMesh(shapes[k], lit === '1' ? lamps_ ??= toon({}, { lit: true }) : solid_ ??= toon(), L.length); L.forEach(([col, x, y, z, w, h, d, rx, ry, rz], i) => { o.position.set(x, y, z); o.rotation.set(rx, ry, rz); o.scale.set(w, h, d); o.updateMatrix(); m.setMatrixAt(i, o.matrix); m.setColorAt(i, c.set(col)) }); m.receiveShadow = true; m.frustumCulled = false; group.add(m) } } }
let lamps_ = null, solid_ = null
const veins = {}
function vein(kind) { const g = veins[kind] ??= (() => { const k = new Kit(), c = ORES[kind], R = rng(kind.length * 77 + 3); k.bone('b', null, 0, 0, 0); for (const [x, y, z, q] of [[0, .35, 0, 1.5], [.55, .25, .2, 1], [-.5, .3, .1, 1.1], [.1, .75, -.15, .9]]) k.add('b', 'ball', '#57505f', [x, y, z], [q, q * .8, q * .9], [q, x * 3, z]); k.cloak('metal', 1, 1); for (let i = 0; i < 11; i++) { const a = R() * TAU, h = .25 + R() * .8; k.add('b', kind === 'coal' ? 'ball' : 'gem', c, [sin(a) * (.68 - h * .3), h, cos(a) * (.62 - h * .3)], [.17 + R() * .16, .26 + R() * .3, .17 + R() * .14], [cos(a) * .9, 0, -sin(a) * .9], ['mythril', 'orichalcum', 'gem', 'silver'].includes(kind) ? .5 : kind === 'adamant' ? .3 : 0) } return k.bake(1.5).geometry })(); const m = new T.Mesh(g, toon({ vertexColors: true }, { glow: true, fabric: textiles() })); return m }
let chestGeo = null
const coffer = () => { chestGeo ??= (() => { const k = new Kit(); k.bone('b', null, 0, 0, 0).cloak('leather', 2, 1).add('b', 'box', '#5b3a4a', [0, .32, 0], [1.4, .62, .88]).add('b', 'cyl', '#6b4555', [0, .64, 0], [.88, 1.4, .88], [0, 0, PI / 2]).cloak('metal', 1, 1); for (const x of [-.5, .5]) k.add('b', 'box', '#d9a441', [x, .36, 0], [.13, .74, .94]).add('b', 'cyl', '#d9a441', [x, .64, 0], [.95, .14, .95], [0, 0, PI / 2]); k.add('b', 'box', '#ffe08a', [0, .58, .46], [.24, .28, .07], [0, 0, 0], .4); return k.bake(1.5).geometry })(); return new T.Mesh(chestGeo, toon({ vertexColors: true }, { glow: true, fabric: textiles() })) }

function build(id, f) {
  const D = DUNGEONS[id], F = D.floors[f], t = D.theme, P = plan(id, f), { g, R } = P, M = note(id), pile = new Pile(), group = new T.Group(), L = here = { id, f, D, F, P, group, blocks: [], decks: [], lamps: [], nodes: [], chests: [], mobs: [], t: 0 }, at = (i, j) => i >= 0 && j >= 0 && i < N && j < N ? g[i][j] : 0
  const cave = L.cave = { id: 'cave', dungeon: id, floor: f, name: `${D.name} · Floor ${f + 1}`, x0: X0, x1: X0 + N * TILE, z0: Z0, z1: Z0 + N * TILE, h: HIGH, y: FLOOR }; caves.push(cave)
  const boss = P.boss; const bossCave = L.hall = { ...cave, name: `${D.name} · The guardian’s hall`, x0: X0 + boss.x * TILE, x1: X0 + (boss.x + boss.w) * TILE, z0: Z0 + boss.z * TILE, z1: Z0 + (boss.z + boss.d) * TILE, h: 10.5, boss: true }; caves.unshift(bossCave)
  { const d = { x0: X0 - 2, x1: cave.x1 + 2, z0: Z0 - 2, z1: cave.z1 + 2, h: FLOOR }; deck(d); L.decks.push(d) }
  // golv och tak, fyra hällar per ruta
  for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) { const c = at(i, j); if (!c) continue; const x = wx(i), z = wz(j), H = c === 3 ? 10.5 : HIGH; for (const a of [-1, 1]) for (const b of [-1, 1]) pile.put('box', R.pick(t.floor), x + a, FLOOR - .14 + R() * .05, z + b, 1.94, .3, 1.94); pile.put('box', t.trim, x, FLOOR - .2, z, 4, .2, 4); pile.put('box', t.top, x, FLOOR + H + .2, z, 4.05, .5, 4.05); if (c === 2 && (i + j) % 2 === 0) pile.put('box', t.trim, x, FLOOR + H - .12, z, at(i + 1, j) || at(i - 1, j) ? .5 : 4, .42, at(i + 1, j) || at(i - 1, j) ? 4 : .5)
    if (t.deco === 'embers' && R() < .13) pile.put('box', '#ff7a3a', x + R.range(-1, 1), FLOOR + .02, z + R.range(-1, 1), R.range(.8, 2.6), .02, .09, 0, R() * 3, 0, true) }
  // väggar: skiftesvis lagda stenar på de sidor man ser
  const near = (i, j) => { for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) if (at(i + a, j + b)) return true; return false }
  for (let j = -1; j <= N; j++) { let run = null; const flush = () => { if (run) L.blocks.push(block((wx(run[0]) + wx(run[1])) / 2, wz(j), (run[1] - run[0] + 1) * TILE / 2, TILE / 2, 12)); run = null }
    for (let i = -1; i <= N + 1; i++) { if (i <= N && !at(i, j) && near(i, j)) { run ? run[1] = i : run = [i, i]; const x = wx(i), z = wz(j), tall = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => at(i + a, j + b) === 3), H = tall ? 10.5 : HIGH; pile.put('box', t.wall[1], x, FLOOR + H / 2, z, 3.9, H, 3.9)
      for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { if (!at(i + a, j + b)) continue; const rows = Math.round(H / .9), side = a !== 0; for (let r = 0; r < rows; r++) for (let q = 0; q < 3; q++) { const u = (q - 1) * 1.36 + (r % 2 ? .34 : -.34), l = 1.3; if (R() < .1) continue; pile.put('box', R.pick(t.wall), x + a * 1.98 + (side ? R() * .06 : u), FLOOR + (r + .5) * H / rows, z + b * 1.98 + (side ? u : R() * .06), side ? .16 : l, H / rows - .06, side ? l : .16) } pile.put('box', t.trim, x + a * 2.02, FLOOR + .28, z + b * 2.02, side ? .3 : 4, .56, side ? 4 : .3); pile.put('box', t.trim, x + a * 2.02, FLOOR + H - .2, z + b * 2.02, side ? .26 : 4, .4, side ? 4 : .26) } } else flush() } }
  // facklor
  const torch = (x, z, a, b, H = 2.6) => { pile.put('box', '#3a2d33', x - a * .12, FLOOR + H - .3, z - b * .12, .12, .7, .12, b * .35, 0, -a * .35); pile.put('bell', '#4a3a40', x + a * .06, FLOOR + H, z + b * .06, .34, .26, .34); pile.put('gem', t.light, x + a * .06, FLOOR + H + .36, z + b * .06, .3, .62, .3, 0, R(), 0, true); pile.put('gem', '#fff2c8', x + a * .06, FLOOR + H + .28, z + b * .06, .16, .36, .16, 0, R(), 0, true); const l = { pos: new T.Vector3(x + a * .6, FLOOR + H + .3, z + b * .6), cave: true, tint: t.light }; lamps.push(l); L.lamps.push(l) }
  let every = 0; for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) { const c = at(i, j); if (!c) continue; for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) if (!at(i + a, j + b) && every++ % (c === 3 ? 4 : 5) === 0) torch(wx(i) + a * 1.86, wz(j) + b * 1.86, -a, -b, c === 3 ? 3.4 : 2.6) }
  // inredning efter tema
  const taken = [], spot = (r, m = .8) => { for (let k = 0; k < 40; k++) { const x = X0 + (r.x + m + R() * (r.w - m * 2)) * TILE, z = Z0 + (r.z + m + R() * (r.d - m * 2)) * TILE; if (!taken.some(q => hypot(q[0] - x, q[1] - z) < 3)) { taken.push([x, z]); return [x, z] } } return null }, edge = r => { for (let k = 0; k < 60; k++) { const side = floor(R() * 4), u = R.range(.5, (side % 2 ? r.d : r.w) - .5), x = X0 + (side === 0 || side === 2 ? r.x + u : side === 1 ? r.x + r.w - .24 : r.x + .24) * TILE, z = Z0 + (side === 1 || side === 3 ? r.z + u : side === 0 ? r.z + .24 : r.z + r.d - .24) * TILE, [a, b] = [[0, -1], [1, 0], [0, 1], [-1, 0]][side], i = floor((x - X0) / TILE), j = floor((z - Z0) / TILE); if (at(i + a, j + b) || taken.some(q => hypot(q[0] - x, q[1] - z) < 2.4)) continue; taken.push([x, z]); return [x, z, a, b] } return null }
  const rooms = P.rooms.filter(r => r.kind === 'room')
  for (const r of rooms) for (let n = 0; n < 1 + r.w * r.d / 8; n++) { const e = edge(r); if (!e) continue; const [x, z, a, b] = e, y = FLOOR, o = Math.atan2(-a, -b)
    if (t.deco === 'roots') { if (R() < .5) { for (let k = 0; k < 4; k++) pile.put('cyl', '#5b4236', x + R.range(-.9, .9), y + 2.6 + R(), z + R.range(-.3, .3), .12, 3 + R() * 2, .12, R.range(-.3, .3), 0, R.range(-.4, .4)); for (let k = 0; k < 3; k++) { const c = R.pick(['#8fe6e0', '#b9a6ff']), q = .3 + R() * .5, u = x + R.range(-.9, .9) - a * .5, w = z + R.range(-.9, .9) - b * .5; pile.put('cyl', '#d8d0c0', u, y + q * .5, w, .12, q, .12); pile.put('cone', c, u, y + q + .1, w, .55, .3, .55, 0, 0, 0, true) } } else { pile.put('box', '#7a5140', x - a * .4, y + .5, z - b * .4, 1, 1, 1, 0, R()); pile.put('cyl', '#6b4538', x - a * .4 + 1, y + .55, z - b * .4, .8, 1.1, .8) } }
    if (t.deco === 'tombs') { if (R() < .6) { pile.put('box', '#8a92a4', x - a * .7, y + .5, z - b * .7, a ? 2.4 : 1.2, 1, a ? 1.2 : 2.4); pile.put('box', '#a4acbe', x - a * .7, y + 1.08, z - b * .7, a ? 2.6 : 1.4, .2, a ? 1.4 : 2.6, 0, R() < .3 ? .2 : 0); L.blocks.push(block(x - a * .7, z - b * .7, a ? 1.2 : .7, a ? .7 : 1.2, 1.2)) } else for (let k = 0; k < 5; k++) { const q = .2 + R() * .35, u = x + R.range(-.8, .8), w = z + R.range(-.4, .4); pile.put('cyl', '#efe6d2', u, y + q / 2, w, .12, q, .12); pile.put('gem', '#ffe6a0', u, y + q + .12, w, .1, .24, .1, 0, 0, 0, true) } }
    if (t.deco === 'embers') { for (let k = 0; k < 4; k++) pile.put('gem', k % 2 ? '#ff7a3a' : '#5b4a6a', x + R.range(-.9, .9) - a * .3, y + .6 + R() * .5, z + R.range(-.9, .9) - b * .3, .5 + R() * .4, 1.6 + R() * 2, .5 + R() * .4, R.range(-.5, .5), R(), R.range(-.5, .5), k % 2 === 1) } void o }
  // salens pelare
  for (const a of [-1, 1]) for (const b of [-1, 0, 1]) { const x = (bossCave.x0 + bossCave.x1) / 2 + a * (boss.w * TILE / 2 - 4.6), z = (bossCave.z0 + bossCave.z1) / 2 + b * (boss.d * TILE / 2 - 5); pile.put('cyl', t.wall[2], x, FLOOR + 5.2, z, 1.7, 10.5, 1.7); for (const q of [.4, 9.9]) pile.put('box', t.trim, x, FLOOR + q, z, 2.4, .8, 2.4); for (let k = 1; k < 5; k++) pile.put('cyl', t.wall[0], x, FLOOR + k * 2.1, z, 1.86, .24, 1.86); L.blocks.push(block(x, z, .95, .95, 10)) }
  // porten in till väktaren och de två trapporna
  const dx = wx(P.door.x), dz = wz(P.door.z); for (const q of [-1, 1]) { pile.put('box', t.trim, dx + q * 1.75, FLOOR + 2.3, dz - 1.4, .7, 4.6, 1.1); pile.put('gem', t.light, dx + q * 1.75, FLOOR + 3.4, dz - .8, .4, .7, .2, 0, 0, 0, true) } pile.put('box', t.trim, dx, FLOOR + 4.9, dz - 1.4, 4.2, .9, 1.2); pile.put('orb', '#e6dcc4', dx, FLOOR + 5, dz - .7, .7, .8, .5); for (const q of [-1, 1]) pile.put('orb', '#1a1218', dx + q * .15, FLOOR + 5, dz - .46, .18, .2, .1)
  const stairs = (x, z, up, ry = 0) => { for (let i = 0; i < 6; i++) { const u = up ? i * .42 + .2 : -.02, w = (up ? 1 : -1) * i * .55; pile.put('box', i % 2 ? stone : stone2, x + sin(ry) * w, FLOOR + (up ? u / 2 : .03 + i * .02), z + cos(ry) * w, ry ? .56 : 3, up ? u : .1, ry ? 3 : .56) } }
  const S = P.start, sx = X0 + (S.x + S.w / 2) * TILE, sz = Z0 + (S.z + S.d) * TILE - 3.6; stairs(sx, sz, true); L.blocks.push(block(sx, sz + 1.6, 1.5, 1.6, 3)); L.up = new T.Vector3(sx, FLOOR, sz - .9); L.spawn = new T.Vector3(sx, FLOOR, sz - 4)
  L.down = new T.Vector3((bossCave.x0 + bossCave.x1) / 2, FLOOR, bossCave.z0 + 3.2); { const { x, z } = L.down; for (const q of [-1, 1]) { pile.put('box', t.trim, x + q * 2.2, FLOOR + 2.2, z - 1.4, .9, 4.4, .9); pile.put('gem', t.light, x + q * 2.2, FLOOR + 4.9, z - 1.4, .6, .9, .6, 0, 0, 0, true) } pile.put('box', t.trim, x, FLOOR + 4.3, z - 1.4, 5.2, .8, 1); pile.put('box', '#0c0910', x, FLOOR + 2, z - 1.7, 3.6, 4, .2); stairs(x, z - .4, false) }
  L.seal = new T.Mesh(new T.PlaneGeometry(3.5, 4), new T.MeshBasicMaterial({ color: t.light, transparent: true, opacity: .5, side: T.DoubleSide, depthWrite: false })); L.seal.position.set(L.down.x, FLOOR + 2, L.down.z - 1.5); group.add(L.seal)
  pile.bake(group)
  // malmådror, kistor
  const day = s.day, mined = M.mined[f] ??= {}; let n = 0; for (const [kind, c] of F.ore) for (let i = 0; i < c; i++) { const key = kind + i, e = edge(R.pick(rooms.length ? rooms : [P.start])); if (!e) continue; n++; if (mined[key] > day) continue; const m = vein(kind), [x, z, a, b] = e; m.position.set(x - a * .35, FLOOR, z - b * .35); m.rotation.y = R() * TAU; m.scale.setScalar(.9 + R() * .35); group.add(m); const B = block(m.position.x, m.position.z, .55, .55, 1.4); L.blocks.push(B); L.nodes.push({ kind, key, m, pos: m.position, B, hp: HARD[kind] }) } void n
  for (let i = 0; i < 2; i++) { const e = spot(rooms.length ? rooms[(i * 3 + f) % rooms.length] : P.start, .5); if (!e) continue; const c = coffer(); c.position.set(e[0], FLOOR, e[1]); c.rotation.y = R() * TAU; group.add(c); L.blocks.push(block(e[0], e[1], .6, .45, 1.2)); const open = M.loot[f + '.' + i] > day; if (open) c.material.color?.set('#8a8088'); L.chests.push({ m: c, pos: c.position, key: f + '.' + i, open }) }
  // de som bor här
  const pack = []; for (const [type, c] of F.mobs) for (let i = 0; i < c; i++) pack.push(type); rooms.forEach(r => { r.cap = r.w * r.d }); let i = 0; for (const type of pack.sort(() => R() - .5)) { const r = rooms[i++ % max(1, rooms.length)]; if (!r) break; for (let k = 0; k < 20; k++) { const x = X0 + (r.x + .5 + R() * (r.w - 1)) * TILE, z = Z0 + (r.z + .5 + R() * (r.d - 1)) * TILE; if (blocked(x, z, .9)) continue; L.mobs.push({ type, x, z }); break } }
  G.scene.add(group); return L
}

// ---------- In, ned och ut ----------
let Foe = null
export const useEnemy = c => { Foe = c }
function raze() { const L = here; if (!L) return; for (const e of [...G.enemies]) if (e.deep) { e.trail?.remove(); if (e.hare) discard(e.hare); discard(e.rig); G.enemies.splice(G.enemies.indexOf(e), 1) } G.scene.remove(L.group); L.group.traverse(o => { if (o.isInstancedMesh) o.dispose() }); unblock(L.blocks); undeck(L.decks); for (const l of L.lamps) lamps.splice(lamps.indexOf(l), 1); for (const c of [L.cave, L.hall]) caves.splice(caves.indexOf(c), 1); if (G.camp?.fire && below(G.camp.fire.pos)) G.camp.fire.fuel = 0; here = null }
const bossUp = L => { const d = note(L.id).kills[L.f]; return d == null || s.day >= d + 3 }
export function enter(id, f) {
  raze(); const L = build(id, f), p = G.player; G.hud.nap(); p.dismount(); p.place(L.spawn.x, L.spawn.z); p.yaw = PI; G.input.yaw = 0; G.input.pitch = .2
  for (const m of L.mobs) { const e = new Foe(m.type, m.x, m.z, { tier: L.F.k, deep: true }); if (L.F.k > 1) e.name = e.def.name; G.enemies.push(e) }
  if (bossUp(L)) { const e = new Foe(L.F.boss, (L.hall.x0 + L.hall.x1) / 2, L.hall.z0 + 11, { deep: true, guardian: true, yaw: 0 }); G.enemies.push(e); L.boss = e } else L.clear = true
  for (const q of G.fighters) if (q !== p && q.mate != null && !q.rogue) q.place(L.spawn.x + random() * 2 - 1, L.spawn.z + 1.4)
  G.arrive(); G.audio.play('door', p.pos); G.hud.shout(L.D.name, f ? `Floor ${f + 1}` : `“${L.D.line}”`); s.under = { id, f }; save()
}
export function surface() { const id = here?.id ?? s.under?.id, g = gate[id]; raze(); s.under = null; const p = G.player; G.hud.nap(); p.place(g.out.x, g.out.z); p.yaw = g.ry; G.input.yaw = g.ry + PI; for (const q of G.fighters) if (q !== p && q.mate != null && !q.rogue) q.place(g.out.x + random() * 2 - 1, g.out.z + 1); G.arrive(); save() }
/** Väktaren är besegrad: trappan öppnas, och första gången räknas den för alltid. */
G.deepDeath = e => {
  const L = here; if (!L || !e.guardian) return; L.clear = true; const M = note(L.id), first = M.kills[L.f] == null, last = L.f === L.D.floors.length - 1; M.kills[L.f] = s.day; M.max = max(M.max, min(L.f + 1, L.D.floors.length - 1)); if (last) M.done = true; (s.deeds ??= {})[`boss:${L.id}.${L.f}`] = (s.deeds[`boss:${L.id}.${L.f}`] ?? 0) + 1
  G.audio.play('quest'); G.fx.pillar(L.down, 2, 9, L.D.theme.light, 1.6); const g = first ? L.F.gold : Math.round(L.F.gold * .25); s.gold += g; G.hud.system(last ? `${L.D.name} is conquered` : 'The seal breaks', [`<b>${e.name}</b> falls. ${g.toLocaleString('en')} gold lies among the bones.`, last ? 'There is nothing below this. Probably.' : 'The stairs down are open.']); save()
}
export function mineAt(n) { const it = n.kind, M = note(here.id); n.hp--; G.audio.play('stone', n.pos, .8); G.fx.chunk({ x: n.pos.x, y: n.pos.y + .7, z: n.pos.z }, ORES[it], { n: 7, size: .1, speed: 4 }); G.fx.spark({ x: n.pos.x, y: n.pos.y + .8, z: n.pos.z }, '#ffe6a8', { n: 6, speed: 5 }); G.shake = max(G.shake, .05); n.m.scale.multiplyScalar(.94); if (n.hp > 0) return false; here.group.remove(n.m); unblock([n.B]); here.nodes.splice(here.nodes.indexOf(n), 1); M.mined[here.f][n.key] = s.day + 2; return true }
export function loot(c) { if (c.open) return null; c.open = true; note(here.id).loot[c.key] = s.day + 4; const g = Math.round(here.F.gold * range(.12, .24)); s.gold += g; G.audio.play('coin', c.pos); G.fx.spark({ x: c.pos.x, y: c.pos.y + .8, z: c.pos.z }, '#f0d27a', { n: 26, speed: 6 }); c.m.material.userData.u.tint.value.setScalar(.5); G.hud.loot({ name: 'gold' }, g); return here.F }

/** Allt man kan göra här inne, och vid portarna ute. */
export function options(offer, act) {
  const p = G.player.pos; if (here) { const L = here; offer(L.up, 2.8, L.f ? 'Climb to the floor above' : 'Leave the dungeon', () => L.f ? enter(L.id, L.f - 1) : surface()); if (L.f) offer(L.up, 2.8, 'Leave the dungeon', surface, 'o'); if (L.clear && L.f < L.D.floors.length - 1) offer(L.down, 3, `Descend to floor ${L.f + 2}`, () => enter(L.id, L.f + 1)); else if (L.clear) offer(L.down, 3, 'Return to the surface', surface); else if (dist(L.down, p) < 3) offer(L.down, 3, 'Sealed. The guardian still stands', () => G.hud.tell('The seal hums. It will not break while its guardian lives.')); for (const n of L.nodes) if (dist(n.pos, p) < 2) offer(n.pos, 2, `Mine ${n.kind === 'gem' ? 'cave ruby' : n.kind}`, () => act.mine(n)); for (const c of L.chests) if (!c.open && dist(c.pos, p) < 2.2) offer(c.pos, 2.2, 'Open the coffer', () => act.loot(c)); return }
  for (const g of Object.values(gate)) if (dist(g.door, p) < 4.6) offer(g.door, 4.6, `Enter ${DUNGEONS[g.id].name}`, () => act.gate(g.id))
}
/** Kartan ritar sig själv medan man går: rutor man varit nära, i facklornas sken. */
function chart(L) { const p = G.player.pos, i0 = floor((p.x - X0) / TILE), j0 = floor((p.z - Z0) / TILE), S = L.seen ??= new Set(), q = [[i0, j0, 0]], been = new Set(); while (q.length) { const [i, j, d] = q.shift(), k = i * 100 + j; if (been.has(k)) continue; been.add(k); if (!L.P.g[i]?.[j]) continue; S.add(k); if (d < 4) q.push([i + 1, j, d + 1], [i - 1, j, d + 1], [i, j + 1, d + 1], [i, j - 1, d + 1]) } }
export function update(dt) { const L = here; if (!L) return; if ((L.look = (L.look ?? 0) - dt) < 0) { L.look = .3; chart(L) } L.t += dt; L.seal.visible = !L.clear; L.seal.material.opacity = .4 + sin(L.t * 2.4) * .14; L.seal.scale.x = 1 + sin(L.t * 5) * .01; if (!below(G.player.pos)) { raze(); s.under = null } else if (L.boss && !L.met && !L.boss.dead && hallAt(G.player.pos.x, G.player.pos.z) === L.hall) { L.met = true; L.boss.alert(G.player); G.hud.shout(L.boss.name, taunts[L.F.boss] ?? '“…”'); G.audio.play('horn', L.boss.pos, 1.2); G.shake = .4 } }
const taunts = { slimeking: '“Blorp.” It sounds official.', broodqueen: 'Eight eyes open. Then eight more, behind them.', crystaltitan: 'The whole wall stands up.', bonelord: '“AT LAST! A witness! Tell them I was buried WITHOUT MY GOOD BOOTS!”', cantor: '“You are late for choir practice.”', weeper: '“Have you seen my husband? You have his eyes. Give them back.”', lich: '“Sign here. And here. And with your soul, here.”', gorehorn: '“MOO,” it says, and nobody laughs.', asterion: '“Six hundred years, and still they send me children with swords.”', obsidian: 'The floor is getting warmer. The floor has a face.', malgrath: '“I have not slept since your gods were young. Do not bore me.”', heart: '“You came all the way down here. For me. How sweet. How very, very brief.”' }
/** Dit målpilen ska peka för ett uppdrag under jord. */
function goal(key) {
  const [kind, what] = key.split(':'); if (kind === 'boss') { const [id, f] = what.split('.'); if (here?.id === id) return here.f === +f ? (here.boss && !here.boss.dead ? here.boss.pos : here.down) : here.f < +f ? here.down : here.up; return gate[id] && { x: gate[id].door.x, z: gate[id].door.z } }
  const has = F => F.ore.some(o => o[0] === what) || F.mobs.some(m => what === 'silk' && m[0] === 'spider'); if (here && has(here.F)) { const n = here.nodes.filter(q => q.kind === what).sort((a, b) => dist(a.pos, G.player.pos) - dist(b.pos, G.player.pos))[0]; return n?.pos ?? here.down } for (const id in DUNGEONS) if (DUNGEONS[id].floors.some(has)) return gate[id] && { x: gate[id].door.x, z: gate[id].door.z }; return null
}
export const depths = { TILE, X0, Z0, goal, enter, surface, options, update, now, gates, DUNGEONS, note, get here() { return here } }
void fires; void wood; void level; void cos
