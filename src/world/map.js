/** Kartans fasta punkter: städer, vägar, berg, byar, läger, naturtyper och fredade zoner. */
import { hypot, clamp, sin, cos, min, max, abs, smooth, noise } from '../core/math.js'
import { RADIUS, SIZE, realms, realmAt, frontier, shore, rolling } from './realms.js'
import { ranges, capitals, towns, newCamps, wilds, newRuins, newChests, newRoads } from './lands.js'
export { RADIUS, SIZE, realms, realmAt, frontier, shore, ranges, newRuins }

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
export const roads = 'S-K E-B W-D E-F F-B S-Wm S-B Wm-W F-G G-N2 G-N1 B-H H-I I-N2 H-J J-K K-L L-M Wm-M M-O O-D D-Q Q-N1 K-P P-J Q-R R-N1 H-T'.split(' ').map(s => { const [a, b] = s.split('-'); return [...N[a], ...N[b]] }).concat(newRoads)

/** Drakarnas berg. `flat` är platån på toppen, `slope` hur långt sluttningen når. */
export const peaks = [
  { x: 284, z: -348, h: 78, flat: 26, slope: 112 },
  { x: -362, z: 258, h: 70, flat: 26, slope: 108 },
  { x: 40, z: -438, h: 54, flat: 25, slope: 92 },
  { x: -200, z: -112, h: 30, flat: 25, slope: 62 },
]
/** Byar. Monster kommer inte in här. */
const place = (p, name, realm = 'empire') => Object.assign([...p], { name, realm })
export const stops = [place(N.H, 'East Camp'), place(N.J, 'Sunfield'), place(N.O, 'Orc Pass'), place(N.K, 'Pine Heath'), place(N.Q, 'Trollwood'), place(N.P, 'Saltwharf'), place(N.R, 'Fernhollow'), place(N.T, 'Amberford'), ...towns.map(t => place([t.x, t.z], t.name, t.realm))]
/** De andra ländernas huvudstäder är runda. r är muren, core är torget. */
export const seats = [{ id: 'elf', ...capitals.elf, r: 66, core: 17 }, { id: 'beast', ...capitals.beast, r: 58, core: 15 }, { id: 'human', ...capitals.human, r: 48, core: 12 }].map(c => ({ ...c, name: realms[c.id].capital }))
export const camps = [
  { id: 'krigslager', name: 'Bloodtusk Warcamp', kind: 'orc', x: 120, z: 240, r: 25, count: 30, boss: 'general', bossName: 'General Bloodtusk' },
  { id: 'askhuggare', name: 'Ashcleaver Camp', kind: 'orc', x: -296, z: 96, r: 23, count: 22, boss: 'general', bossName: 'General Ashcleaver' },
  { id: 'goblinbo', name: 'Goblin Warren', kind: 'goblin', x: 226, z: -196, r: 18, count: 14, boss: 'chief', bossName: 'Chief Snagrat' },
  { id: 'banditer', name: 'Redscarf Hideout', kind: 'bandit', x: 312, z: -20, r: 19, count: 14, boss: 'banditking', bossName: 'Redscarf Rosalind' },
  { id: 'skallhuggare', name: 'Skullbreaker Hold', kind: 'orc', x: -424, z: -206, r: 25, count: 26, boss: 'general', bossName: 'General Skullbreaker' },
  { id: 'lerbo', name: 'Mudfang Burrow', kind: 'goblin', x: -196, z: 474, r: 18, count: 18, boss: 'chief', bossName: 'Chief Mudfang' },
  ...newCamps,
]
export const shrines = [['Lightholm', 11, 25], ['Westwood', -136, 18], ['Sun Coast', 178, 82], ['Crystal Grove', 122, -92], ['Windmeadow', -150, 142], ['King’s Castle', 9, -94], ['Ash Ruins', -140, -66],
  ['Frostcrest', 200, -276], ['Ember Mountain', -286, 210], ['Orc Pass', -420, -34], ['Sunfield', 224, 328], ['Pine Heath', 2, 374], ['East Camp', 362, 108], ['Moon Mountain', 66, -340], ['Trollwood', -264, -274], ['Saltwharf', 150, 474], ['Fernhollow', -250, -404], ['Amberford', 482, 178],
  ...seats.map(c => [c.name, c.x + 9, c.z + 9]), ...towns.map(t => [t.name, t.x, t.z]), ...wilds]
export const chests = [[-138,140],[182,64],[140,-116],[0,-128],[-186,-132],[68,72],[-128,-30],[-21,49],[14,190],[144,140],[302,-358],[72,-428],[-378,260],[-234,-282],[420,-148],[344,136],[-422,-72],[-160,356],[256,320],[4,456],[168,490],[-262,-420],[492,166],[312,-36],[-432,-210],[-200,488],[506,-60],[-504,120],[330,346],[-90,-508], ...newChests]

/** Vägavstånd ligger förberäknat i ett rutnät, det slås upp tusentals gånger. Längre bort än FAR räknas som långt. */
const CELL = 2.5, GN = Math.floor(SIZE / CELL) + 1, FAR = 72, grid = new Float32Array(GN * GN).fill(FAR * FAR)
for (const [a, b, c, e] of roads) {
  const u = c - a, v = e - b, l = u * u + v * v || 1, at = q => (q + SIZE / 2) / CELL, i0 = max(0, Math.floor(at(min(a, c) - FAR))), i1 = min(GN - 1, Math.ceil(at(max(a, c) + FAR))), j0 = max(0, Math.floor(at(min(b, e) - FAR))), j1 = min(GN - 1, Math.ceil(at(max(b, e) + FAR)))
  for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) { const x = i * CELL - SIZE / 2 - a, z = j * CELL - SIZE / 2 - b, t = clamp((x * u + z * v) / l), d = (x - u * t) ** 2 + (z - v * t) ** 2, k = j * GN + i; if (d < grid[k]) grid[k] = d }
}
for (let i = 0; i < grid.length; i++) grid[i] = Math.sqrt(grid[i])
export function road(x, z) {
  const u = clamp((x + SIZE / 2) / CELL, 0, GN - 1.001), v = clamp((z + SIZE / 2) / CELL, 0, GN - 1.001), i = u | 0, j = v | 0, a = u - i, b = v - j, k = j * GN + i
  return (grid[k] * (1 - a) + grid[k + 1] * a) * (1 - b) + (grid[k + GN] * (1 - a) + grid[k + GN + 1] * a) * b
}

// Marken jämnas ut under läger, byar och städer
const flats = [...camps.map(c => ({ x: c.x, z: c.z, r: c.r + 2, camp: c })), ...stops.map(p => ({ x: p[0], z: p[1], r: 16, stop: p })), ...seats.map(c => ({ x: c.x, z: c.z, r: c.r + 6, seat: c }))]
flats.forEach(f => { f.h = max(1.4, rolling(f.x, f.z)) })
const cityBlend = (x, z) => { if (abs(x) > 150 || z < -215 || z > 150) return 0; const dx = max(CITY.x0 - 8 - x, 0, x - CITY.x1 - 8), dz = max(CITY.back - 6 - z, 0, z - CITY.z1 - 8); return 1 - smooth(hypot(dx, dz) / 34) }
/** Vad som formar marken i varje ruta om 64 m, så att höjden går fort att räkna ut. */
const shapes = new Map(), KEY = (i, j) => (i + 60) * 256 + j + 60, EMPTY = { flats: [], hills: [] }
const spread = (list, kind, reach) => { for (const f of list) { const l = reach(f); for (let i = Math.floor((f.x - l) / 64); i <= Math.floor((f.x + l) / 64); i++) for (let j = Math.floor((f.z - l) / 64); j <= Math.floor((f.z + l) / 64); j++) { const k = KEY(i, j); if (!shapes.has(k)) shapes.set(k, { flats: [], hills: [] }); shapes.get(k)[kind].push(f) } } }
spread(flats, 'flats', f => f.r + 16); spread([...peaks, ...ranges], 'hills', p => p.flat + p.slope)
export const shape = (x, z) => shapes.get(KEY(Math.floor(x / 64), Math.floor(z / 64))) ?? EMPTY

export function height(x, z) {
  const city = cityBlend(x, z); if (city >= 1) return CITY.h
  let h = rolling(x, z); const S = shape(x, z)
  for (const f of S.flats) { const d = hypot(x - f.x, z - f.z); if (d < f.r + 16) h += (f.h - h) * (1 - smooth((d - f.r) / 16)) }
  for (const p of S.hills) {
    const d = hypot(x - p.x, z - p.z); if (d > p.flat + p.slope) continue
    const k = 1 - smooth((d - p.flat) / p.slope)
    h = h * (1 - k * .8) + p.h * k + sin(x * .5) * cos(z * .43) * 1.6 * k * smooth((d - p.flat) / 12)
  }
  // vägar går alltid på torr mark, som en låg vall genom sankmark
  if (h < 0) { const d = road(x, z); if (d < 13) h += (-.25 - min(h, -.25)) * (1 - smooth((d - 5) / 8)) }
  const e = abs(x) < 1000 && abs(z) < 1000 ? 99 : shore(x, z)
  if (e > 0 && h < -2.4) h = -2.4 - (1 - Math.exp((h + 2.4) * .8)) * .9 // sjöarna är grunda nog att vada i
  h += (CITY.h - h) * city
  return e > 24 ? h : h * clamp((e + 6) / 24) - max(0, -e - 6) * .5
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
  for (const [a, b] of stops) { if (abs(x - a) > 25 + d || abs(z - b) > 25 + d) continue; const l = hypot(x - a, z - b); if (l - 25 < d) { d = l - 25; nx = (x - a) / (l || 1); nz = (z - b) / (l || 1) } }
  for (const c of seats) { if (abs(x - c.x) > c.r + 5 + d || abs(z - c.z) > c.r + 5 + d) continue; const l = hypot(x - c.x, z - c.z); if (l - c.r - 5 < d) { d = l - c.r - 5; nx = (x - c.x) / (l || 1); nz = (z - c.z) / (l || 1) } }
  return { d, nx, nz }
}
export const isSafe = p => sanctuary(p.x, p.z).d < 0

/** Vilken huvudstad står punkten i? Returnerar landets id. */
export const cityAt = (x, z, m = 0) => inCity(x, z, m) ? 'empire' : seats.find(c => hypot(x - c.x, z - c.z) < c.r + m)?.id ?? null
export const seatOf = id => id === 'empire' ? { id, name: 'Lightholm', x: 0, z: 10, r: 105 } : seats.find(c => c.id === id)

/** Naturtyp: styr markens färg, träden, gräset och bladen i luften. */
export function biome(x, z) {
  const r = realmAt(x, z); if (r !== 'empire') return { elf: 'elven', beast: 'savanna', human: 'coast' }[r]
  const wx = x + (noise(x * .02, z * .02) - .5) * 130, wz = z + (noise(x * .02 + 40, z * .02) - .5) * 130, d = hypot(x, z)
  if (d < 640) return d > 215 && wx > 110 && wz > 130 ? 'autumn' : d > 200 && wx < -100 ? 'deep' : wx > 90 && wz < -50 ? 'mint' : 'meadow'
  if (wz < -960) return 'snow'
  const n = noise(wx * .0026 + 8, wz * .0026 + 3) + (wz > 700 ? .12 : 0) - (wx < -900 ? .12 : 0)
  return n < .36 ? 'deep' : n < .5 ? 'meadow' : n < .62 ? 'mint' : n < .78 ? 'wheat' : 'autumn'
}
const wildNames = { snow: 'The Northern Snows', deep: 'The Deepwood', meadow: 'The Open Meadows', mint: 'The Blossom Downs', wheat: 'The Golden Fields', autumn: 'The Amber Hills', elven: 'The Silver Forest', savanna: 'The Rukhara Plains', coast: 'Lastlight Heath' }
export function zoneName(p) {
  const { x, z } = p, camp = camps.find(c => hypot(x - c.x, z - c.z) < c.r + 6)
  if (camp) return camp.name
  if (inCity(x, z)) return hypot(x - ARENA.x, z - ARENA.z) < ARENA.r ? 'The Arena' : abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b ? 'Training Yard' : z < -88 ? 'King’s Castle' : 'Lightholm'
  const c = seats.find(c => hypot(x - c.x, z - c.z) < c.r + 6); if (c) return c.name
  if (hypot(x + 200, z + 112) < 70) return 'Ash Mountain'
  if (hypot(x, z) < 165) return x > 60 && z < -40 ? 'Crystal Grove' : x < -60 && z < 60 ? 'Westwood' : x > 90 ? 'Sun Coast' : 'Windmeadow'
  let b = null, l = hypot(x, z) < 600 ? 260 : 85; for (const q of shrines.slice(7)) { const d = hypot(q[1] - x, q[2] - z); if (d < l) { l = d; b = q } }
  return b?.[0] ?? wildNames[biome(x, z)]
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
  // havet tar emot, men det går att vada en bit ut
  if (abs(pos.x) > 1000 || abs(pos.z) > 1000) for (let i = 0; i < 40 && shore(pos.x, pos.z) < -9; i++) { const l = hypot(pos.x, pos.z); pos.x -= pos.x / l * .5; pos.z -= pos.z / l * .5 }
  pos.y = height(pos.x, pos.z)
  return hit
}
/** Vilken hall står punkten i? */
export function hallAt(x, z) {
  for (const h of halls) { const s = abs(Math.round(h.ry / Q)) % 2, a = (s ? h.d : h.w) / 2, b = (s ? h.w : h.d) / 2; if (abs(x - h.x) < a && abs(z - h.z) < b) return h }
  return null
}
