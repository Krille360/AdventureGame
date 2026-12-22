/** Kartans fasta punkter: huvudstad, vägar, berg, byar, läger och fredade zoner. */
import { hypot, clamp, sin, cos, min, max, abs, smooth, noise } from '../core/math.js'

export const RADIUS = 560, SIZE = 1180

// ---------- Lightholm, huvudstaden ----------
export const CITY = { x0: -98, x1: 98, z0: -100, z1: 104, back: -168, h: 1.2 }
export const PLAZA = { x: 0, z: 10, r: 19 }
/** Gator: [x1, z1, x2, z2, halv bredd] */
export const streets = [[0, 112, 0, -108, 4.8], [-106, 10, 106, 10, 4.2], [-80, 58, 80, 58, 2.7], [-80, -42, 80, -42, 2.7], [-57, -42, -57, 58, 2.7], [57, -42, 57, 58, 2.7]]
/** Byggnader man kan gå in i. ry vrider dörren: 0 söder, PI/2 öster, PI norr, -PI/2 väster. */
const Q = Math.PI / 2
export const halls = [
  { id: 'guild', name: 'Adventure Guild', x: -16, z: 43, w: 20, d: 17, h: 6.4, ry: Q, roof: '#35507f', wall: '#e9dcc0' },
  { id: 'tomes', name: 'The Inkwell Arcanum', sub: 'Magic Tomes', x: 13.500, z: 43, w: 14, d: 13, h: 5.4, ry: -Q, roof: '#5b4a86', wall: '#ddd3e0' },
  { id: 'potions', name: 'The Bubbling Cauldron', sub: 'Potions', x: 31, z: -.8, w: 13, d: 12, h: 5, ry: 0, roof: '#4d7a5a', wall: '#e4e0c4' },
  { id: 'weapons', name: 'Ironheart Arms', sub: 'Weapons', x: -31, z: -.8, w: 14, d: 12, h: 5, ry: 0, roof: '#7a3f3a', wall: '#dccbb4' },
  { id: 'armour', name: 'Plate & Thread', sub: 'Armour', x: -34, z: 20.8, w: 13, d: 12, h: 5, ry: Q * 2, roof: '#6b7280', wall: '#e2d6c0' },
  { id: 'inn', name: 'The Sleeping Griffin', sub: 'Inn & Kitchen', x: 33, z: 20.8, w: 15, d: 12, h: 5.2, ry: Q * 2, roof: '#a8643c', wall: '#ecd9b2' },
]
/** Öppna platser i staden: [namn, x, z, halv bredd, halvt djup] */
export const YARD = { x: 31, z: 80, a: 17, b: 15 }, ARENA = { x: -33, z: 81, r: 15 }, STABLE = { x: 76, z: 24, a: 11, b: 8 }, GAOL = { x: 34, z: -62, a: 7, b: 6 }

export function street(x, z) {
  let d = hypot(x - PLAZA.x, z - PLAZA.z) - PLAZA.r
  for (const [a, b, c, e, w] of streets) { const u = c - a, v = e - b, t = clamp(((x - a) * u + (z - b) * v) / (u * u + v * v)); d = min(d, hypot(x - a - u * t, z - b - v * t) - w) }
  return d
}
export const inCity = (x, z, m = 0) => x > CITY.x0 - m && x < CITY.x1 + m && z > CITY.back - m && z < CITY.z1 + m

// ---------- Landet utanför ----------
const N = { S: [0, 106], E: [100, 10], W: [-100, 10], B: [182, 74], D: [-182, -92], F: [130, -104], Wm: [-150, 134], G: [96, -236], N1: [40, -438], N2: [284, -348], H: [362, 108], I: [416, -138], J: [224, 328], K: [2, 374], L: [-212, 380], M: [-362, 258], O: [-420, -34], Q: [-264, -274], P: [150, 474], R: [-250, -404], T: [482, 178] }
export const roads = 'S-K E-B W-D E-F F-B S-Wm S-B Wm-W F-G G-N2 G-N1 B-H H-I I-N2 H-J J-K K-L L-M Wm-M M-O O-D D-Q Q-N1 K-P P-J Q-R R-N1 H-T'.split(' ').map(s => { const [a, b] = s.split('-'); return [...N[a], ...N[b]] })

/** Drakarnas berg. `flat` är platån på toppen, `slope` hur långt sluttningen når. */
export const peaks = [
  { x: 284, z: -348, h: 78, flat: 26, slope: 112 },
  { x: -362, z: 258, h: 70, flat: 26, slope: 108 },
  { x: 40, z: -438, h: 54, flat: 25, slope: 92 },
  { x: -200, z: -112, h: 30, flat: 25, slope: 62 },
]
/** Byar. Monster kommer inte in här. */
export const stops = [N.H, N.J, N.O, N.K, N.Q, N.P, N.R, N.T]
export const camps = [
  { id: 'krigslager', name: 'Bloodtusk Warcamp', kind: 'orc', x: 120, z: 240, r: 25, count: 30, boss: 'general', bossName: 'General Bloodtusk' },
  { id: 'askhuggare', name: 'Ashcleaver Camp', kind: 'orc', x: -296, z: 96, r: 23, count: 22, boss: 'general', bossName: 'General Ashcleaver' },
  { id: 'goblinbo', name: 'Goblin Warren', kind: 'goblin', x: 226, z: -196, r: 18, count: 14, boss: 'chief', bossName: 'Chief Snagrat' },
  { id: 'banditer', name: 'Redscarf Hideout', kind: 'bandit', x: 312, z: -20, r: 19, count: 14, boss: 'banditking', bossName: 'Redscarf Rosalind' },
  { id: 'skallhuggare', name: 'Skullbreaker Hold', kind: 'orc', x: -424, z: -206, r: 25, count: 26, boss: 'general', bossName: 'General Skullbreaker' },
  { id: 'lerbo', name: 'Mudfang Burrow', kind: 'goblin', x: -196, z: 474, r: 18, count: 18, boss: 'chief', bossName: 'Chief Mudfang' },
]
export const shrines = [['Lightholm', 11, 25], ['Westwood', -136, 18], ['Sun Coast', 178, 82], ['Crystal Grove', 122, -92], ['Windmeadow', -150, 142], ['King’s Castle', 9, -94], ['Ash Ruins', -140, -66],
  ['Frostcrest', 200, -276], ['Ember Mountain', -286, 210], ['Orc Pass', -420, -34], ['Sunfield', 224, 328], ['Pine Heath', 2, 374], ['East Camp', 362, 108], ['Moon Mountain', 66, -340], ['Trollwood', -264, -274], ['Saltwharf', 150, 474], ['Fernhollow', -250, -404], ['Amberford', 482, 178]]
export const chests = [[-138,140],[182,64],[140,-116],[0,-128],[-186,-132],[68,72],[-128,-30],[-21,49],[14,190],[144,140],[302,-358],[72,-428],[-378,260],[-234,-282],[420,-148],[344,136],[-422,-72],[-160,356],[256,320],[4,456],[168,490],[-262,-420],[492,166],[312,-36],[-432,-210],[-200,488],[506,-60],[-504,120],[330,346],[-90,-508]]

/** Vägavstånd ligger förberäknat i ett rutnät, det slås upp tusentals gånger. */
const CELL = 2, GN = SIZE / CELL + 1, grid = new Float32Array(GN * GN)
for (let j = 0; j < GN; j++) for (let i = 0; i < GN; i++) {
  const x = i * CELL - SIZE / 2, z = j * CELL - SIZE / 2; let d = 999
  for (const [a, b, c, e] of roads) { const u = c - a, v = e - b, t = clamp(((x - a) * u + (z - b) * v) / (u * u + v * v)); d = min(d, (x - a - u * t) ** 2 + (z - b - v * t) ** 2) }
  grid[j * GN + i] = Math.sqrt(d)
}
export function road(x, z) {
  const u = clamp((x + SIZE / 2) / CELL, 0, GN - 1.001), v = clamp((z + SIZE / 2) / CELL, 0, GN - 1.001), i = u | 0, j = v | 0, a = u - i, b = v - j, k = j * GN + i
  return (grid[k] * (1 - a) + grid[k + 1] * a) * (1 - b) + (grid[k + GN] * (1 - a) + grid[k + GN + 1] * a) * b
}

function rolling(x, z) {
  let h = 2.6 + sin(x * .043) * 2.7 + cos(z * .05) * 2.9 + sin(x * .13 - z * .086) * 1.1 + sin((x + z) * .017 + 1) * 3.2
  h += (noise(x * .011 + 5, z * .011) - .42) * 13
  return h
}
// Marken jämnas ut under läger och byar
const flats = [...camps.map(c => ({ x: c.x, z: c.z, r: c.r + 2 })), ...stops.map(([x, z]) => ({ x, z, r: 16 }))]
flats.forEach(f => { f.h = max(1.4, rolling(f.x, f.z)) })
const cityBlend = (x, z) => { const dx = max(CITY.x0 - 8 - x, 0, x - CITY.x1 - 8), dz = max(CITY.back - 6 - z, 0, z - CITY.z1 - 8); return 1 - smooth(hypot(dx, dz) / 34) }

export function height(x, z) {
  const r = hypot(x, z), city = cityBlend(x, z); if (city >= 1) return CITY.h
  let h = rolling(x, z)
  for (const f of flats) { const d = hypot(x - f.x, z - f.z); if (d < f.r + 16) h += (f.h - h) * (1 - smooth((d - f.r) / 16)) }
  for (const p of peaks) {
    const d = hypot(x - p.x, z - p.z); if (d > p.flat + p.slope) continue
    const k = 1 - smooth((d - p.flat) / p.slope)
    h = h * (1 - k * .8) + p.h * k + sin(x * .5) * cos(z * .43) * 1.6 * k * smooth((d - p.flat) / 12)
  }
  // vägar går alltid på torr mark, som en låg vall genom sankmark
  if (h < 0) { const d = road(x, z); if (d < 13) h += (-.25 - min(h, -.25)) * (1 - smooth((d - 5) / 8)) }
  if (r < RADIUS - 10 && h < -2.4) h = -2.4 - (1 - Math.exp((h + 2.4) * .8)) * .9 // sjöarna är grunda nog att vada i
  h += (CITY.h - h) * city
  return h * clamp((RADIUS - r) / 18) - max(0, r - RADIUS) * 1.08
}
export const WATER = -2.5
export const wet = (x, z) => height(x, z) < WATER + .1

// ---------- Fredade zoner ----------
/** Avstånd till närmaste stad eller by. Negativt innebär att man är innanför. */
export function sanctuary(x, z) {
  const m = 6, dx = max(CITY.x0 - m - x, x - CITY.x1 - m), dz = max(CITY.back - m - z, z - CITY.z1 - m)
  let d, nx, nz
  if (dx <= 0 && dz <= 0) { d = max(dx, dz); dx > dz ? (nx = Math.sign(x), nz = 0) : (nx = 0, nz = z > -30 ? 1 : -1) }
  else { const a = max(dx, 0) * Math.sign(x), b = max(dz, 0) * (z > -30 ? 1 : -1); d = hypot(a, b); nx = a / d; nz = b / d }
  for (const [a, b] of stops) { const l = hypot(x - a, z - b); if (l - 25 < d) { d = l - 25; nx = (x - a) / (l || 1); nz = (z - b) / (l || 1) } }
  return { d, nx, nz }
}
export const isSafe = p => sanctuary(p.x, p.z).d < 0

export function zoneName(p) {
  const { x, z } = p, camp = camps.find(c => hypot(x - c.x, z - c.z) < c.r + 6)
  if (camp) return camp.name
  if (inCity(x, z)) return hypot(x - ARENA.x, z - ARENA.z) < ARENA.r ? 'The Arena' : abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b ? 'Training Yard' : z < -88 ? 'King’s Castle' : 'Lightholm'
  if (hypot(x + 200, z + 112) < 70) return 'Ash Mountain'
  if (hypot(x, z) < 165) return x > 60 && z < -40 ? 'Crystal Grove' : x < -60 && z < 60 ? 'Westwood' : x > 90 ? 'Sun Coast' : 'Windmeadow'
  return shrines.slice(7).reduce((a, b) => hypot(b[1] - x, b[2] - z) < hypot(a[1] - x, a[2] - z) ? b : a)[0]
}

// ---------- Kollisioner ----------
export const blocks = []
const cells = new Map()
/** h = höjd, base = underkant över marken (för valv och dörröverstycken) */
export function block(x, z, a, b, h = 6) {
  const o = { x, z, a, b, h }
  blocks.push(o)
  for (let i = Math.floor((x - a - 3) / 12); i <= Math.floor((x + a + 3) / 12); i++)
    for (let j = Math.floor((z - b - 3) / 12); j <= Math.floor((z + b + 3) / 12); j++) {
      const k = i * 1000 + j
      cells.has(k) ? cells.get(k).push(o) : cells.set(k, [o])
    }
  return o
}
export const blocksNear = (x, z) => cells.get(Math.floor(x / 12) * 1000 + Math.floor(z / 12)) ?? []
export const blocked = (x, z, r = 0) => blocksNear(x, z).some(b => abs(x - b.x) < b.a + r && abs(z - b.z) < b.b + r)

/** Flyttar en punkt med krockar mot hus, träd och havet. Returnerar true vid stopp. */
export function move(pos, x, z, r = .37) {
  // korta steg så att snabba rörelser inte hoppar genom väggar
  const n = Math.max(1, Math.ceil(hypot(x, z) / .3))
  let hit = false
  for (let i = 0; i < n; i++) {
    pos.x += x / n; pos.z += z / n
    for (const b of blocksNear(pos.x, pos.z)) {
      const q = pos.x - b.x, f = pos.z - b.z, u = b.a + r - abs(q), v = b.b + r - abs(f)
      if (u > 0 && v > 0 && !b.open) { hit = true; if (u < v) pos.x += Math.sign(q || 1) * u; else pos.z += Math.sign(f || 1) * v }
    }
  }
  const l = hypot(pos.x, pos.z)
  if (l > RADIUS - 3) { pos.x *= (RADIUS - 3) / l; pos.z *= (RADIUS - 3) / l }
  pos.y = height(pos.x, pos.z)
  return hit
}
/** Vilken hall står punkten i? */
export function hallAt(x, z) {
  for (const h of halls) { const s = abs(Math.round(h.ry / Q)) % 2, a = (s ? h.d : h.w) / 2, b = (s ? h.w : h.d) / 2; if (abs(x - h.x) < a && abs(z - h.z) < b) return h }
  return null
}
