/** Kartans fasta punkter: vägar, berg, byar, läger och fredade zoner. */
import { hypot, clamp, sin, cos, min, max, abs, smooth } from '../core/math.js'

export const RADIUS = 280

export const roads = [[0,69,0,-66],[0,6,56,4],[56,4,91,37],[0,7,-54,5],[-54,5,-91,-51],[0,-36,58,-52],[58,-52,91,37],[0,54,-75,67],[0,54,91,37],[-75,67,-54,5],
  [0,-66,46,-113],[46,-113,142,-174],[46,-113,20,-219],[91,37,181,54],[181,54,208,-69],[208,-69,142,-174],[181,54,112,164],[112,164,1,187],[0,69,1,187],[1,187,-106,190],[-106,190,-181,129],[-75,67,-181,129],[-181,129,-210,-17],[-210,-17,-91,-51],[-91,-51,-132,-137],[-132,-137,20,-219]]

/** Drakarnas berg. `flat` är platån på toppen, `slope` hur långt sluttningen når. */
export const peaks = [
  { x: 142, z: -174, h: 55, flat: 19, slope: 74 },
  { x: -181, z: 129, h: 48, flat: 19, slope: 74 },
  { x: 20, z: -219, h: 35, flat: 19, slope: 72 },
  { x: -98, z: -58, h: 19, flat: 20, slope: 40 },
]

/** Byar. Monster kommer inte in här. */
export const stops = [[181, 54], [112, 164], [-210, -17], [1, 187], [-132, -137]]

export const camps = [
  { id: 'krigslager', name: 'Bloodtusk Warcamp', kind: 'orc', x: 60, z: 122, r: 25, count: 30, boss: 'general', bossName: 'General Bloodtusk' },
  { id: 'askhuggare', name: 'Ashcleaver Camp', kind: 'orc', x: -150, z: 45, r: 23, count: 22, boss: 'general', bossName: 'General Ashcleaver' },
  { id: 'goblinbo', name: 'Goblin Warren', kind: 'goblin', x: 112, z: -100, r: 18, count: 14, boss: 'chief', bossName: 'Chief Snagrat' },
]

export const shrines = [['The Guild', 0, 27], ['Westwood', -54, 5], ['Sun Coast', 89, 35], ['Crystal Grove', 58, -48], ['Windmeadow', -75, 67], ['King’s Castle', 0, -45], ['Ash Ruins', -66, -30],
  ['Frostcrest', 98, -140], ['Ember Mountain', -140, 100], ['Orc Pass', -210, -17], ['Sunfield', 112, 164], ['Pine Heath', 1, 187], ['East Camp', 181, 54], ['Moon Mountain', 24, -168], ['Trollwood', -132, -137]]

export const chests = [[-69,70],[91,35],[60,-58],[0,-65],[-93,-66],[34,33],[-37,-15],[-4.5,18],[0,97],[72,70],[151,-179],[36,-214],[-189,130],[-117,-141],[210,-74],[172,68],[-211,-36],[-80,178],[128,160],[2,228]]

export function road(x, z) {
  let d = 999
  for (const [a, b, c, e] of roads) { const u = c - a, v = e - b, t = clamp(((x - a) * u + (z - b) * v) / (u * u + v * v)); d = min(d, hypot(x - a - u * t, z - b - v * t)) }
  return d
}

function rolling(x, z) {
  const r = hypot(x, z), blend = clamp((r - 92) / 40)
  let h = (sin(x * .09) * 2.1 + cos(z * .1) * 1.6 + sin((x + z) * .17) * .65) * clamp((abs(x) - 15) / 22) * clamp((r - 23) / 20) + min(6, max(0, -z - 35) * .09)
  h += blend * (3 + sin(x * .043) * 3.2 + cos(z * .052) * 3.5 + sin(x * .14 - z * .086) * 1.15)
  return h
}
// Marken jämnas ut under läger och byar
const flats = [...camps.map(c => ({ x: c.x, z: c.z, r: c.r + 2 })), ...stops.map(([x, z]) => ({ x, z, r: 14 }))]
flats.forEach(f => { f.h = max(1.2, rolling(f.x, f.z)) })

export function height(x, z) {
  const r = hypot(x, z)
  let h = rolling(x, z)
  for (const f of flats) { const d = hypot(x - f.x, z - f.z); if (d < f.r + 14) h += (f.h - h) * (1 - smooth((d - f.r) / 14)) }
  for (const p of peaks) {
    const d = hypot(x - p.x, z - p.z)
    if (d > p.flat + p.slope) continue
    const k = 1 - smooth((d - p.flat) / p.slope)
    h = h * (1 - k * .8) + p.h * k + sin(x * .5) * cos(z * .43) * 1.6 * k * smooth((d - p.flat) / 12)
  }
  if (r < 270 && h < -2.4) h = -2.4 - (1 - Math.exp((h + 2.4) * .8)) * .9 // sjöarna är grunda nog att vada i
  return h * clamp((280 - r) / 16) - max(0, r - 280) * 1.08
}

// ---------- Fredade zoner ----------
const seg = (x, z, ax, az, bx, bz) => { const u = bx - ax, v = bz - az, t = clamp(((x - ax) * u + (z - az) * v) / (u * u + v * v)); return [ax + u * t, az + v * t] }

/** Avstånd till närmaste stad eller by. Negativt innebär att man är innanför. */
export function sanctuary(x, z) {
  let [cx, cz] = seg(x, z, 0, -76, 0, 44), d = hypot(x - cx, z - cz) - 31, out = [cx, cz]
  for (const [a, b] of stops) { const l = hypot(x - a, z - b) - 23; if (l < d) { d = l; out = [a, b] } }
  const l = hypot(x - out[0], z - out[1]) || 1
  return { d, nx: (x - out[0]) / l, nz: (z - out[1]) / l }
}
export const isSafe = p => sanctuary(p.x, p.z).d < 0

export function zoneName(p) {
  const camp = camps.find(c => hypot(p.x - c.x, p.z - c.z) < c.r + 6)
  if (camp) return camp.name
  const { x, z } = p
  if (hypot(x + 98, z + 58) < 48) return 'Ash Mountain'
  if (hypot(x, z) > 117) return shrines.slice(7).reduce((a, b) => hypot(b[1] - x, b[2] - z) < hypot(a[1] - x, a[2] - z) ? b : a)[0]
  if (z < -36 && abs(x) < 27) return 'King’s Castle'
  if (x > 35 && z < -20) return 'Crystal Grove'
  if (abs(x) < 23 && z < 46) return 'Lightholm'
  if (x < -24 && z < 35) return 'Westwood'
  return x > 57 ? 'Sun Coast' : 'Windmeadow'
}

// ---------- Kollisioner ----------
export const blocks = []
const cells = new Map()
export function block(x, z, a, b, h = 6) {
  const o = { x, z, a, b, h }
  blocks.push(o)
  for (let i = Math.floor((x - a - 3) / 12); i <= Math.floor((x + a + 3) / 12); i++)
    for (let j = Math.floor((z - b - 3) / 12); j <= Math.floor((z + b + 3) / 12); j++) {
      const k = i * 1000 + j
      cells.has(k) ? cells.get(k).push(o) : cells.set(k, [o])
    }
}
export const blocksNear = (x, z) => cells.get(Math.floor(x / 12) * 1000 + Math.floor(z / 12)) ?? []
export const blocked = (x, z, r = 0) => blocksNear(x, z).some(b => abs(x - b.x) < b.a + r && abs(z - b.z) < b.b + r)

/** Flyttar en punkt med krockar mot hus, träd och havet. Returnerar true vid stopp. */
export function move(pos, x, z, r = .37) {
  // korta steg så att snabba rörelser inte hoppar genom väggar
  const n = Math.max(1, Math.ceil(hypot(x, z) / .45))
  let hit = false
  for (let i = 0; i < n; i++) {
    pos.x += x / n; pos.z += z / n
    for (const b of blocksNear(pos.x, pos.z)) {
      const q = pos.x - b.x, f = pos.z - b.z, u = b.a + r - abs(q), v = b.b + r - abs(f)
      if (u > 0 && v > 0) { hit = true; if (u < v) pos.x += Math.sign(q || 1) * u; else pos.z += Math.sign(f || 1) * v }
    }
  }
  const l = hypot(pos.x, pos.z)
  if (l > RADIUS - 3) { pos.x *= (RADIUS - 3) / l; pos.z *= (RADIUS - 3) / l }
  pos.y = height(pos.x, pos.z)
  return hit
}
