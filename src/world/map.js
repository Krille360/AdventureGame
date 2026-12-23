/** Kartans fasta punkter: städer, vägar, berg, byar, läger, naturtyper och fredade zoner. */
import { hypot, clamp, sin, cos, min, max, abs, smooth, noise } from '../core/math.js'
import { RADIUS, SIZE, realms, realmAt, frontier, shore, rolling } from './realms.js'
import { ranges, capitals, towns, newCamps, wilds, newRuins, newChests, newRoads } from './lands.js'
export { RADIUS, SIZE, realms, realmAt, frontier, shore, ranges, newRuins }

// ---------- Lightholm, huvudstaden ----------
export const CITY = { x0: -150, x1: 150, z0: -150, z1: 158, back: -268, h: 1.2 }
export const PLAZA = { x: 0, z: 10, r: 19 }
/** Gator: [x1, z1, x2, z2, halv bredd] */
export const streets = [[0, 168, 0, -158, 4.8], [-160, 10, 160, 10, 4.2], [-132, 58, 132, 58, 2.7], [-132, -42, 132, -42, 2.7], [-57, -96, -57, 108, 2.7], [57, -96, 57, 108, 2.7], [-106, -118, -106, 130, 2.7], [106, -118, 106, 130, 2.7], [-132, 108, 132, 108, 2.7], [-132, -96, 132, -96, 2.7]]
/** Byggnader man kan gå in i. ry vrider dörren: 0 söder, PI/2 öster, PI norr, -PI/2 väster. */
const Q = Math.PI / 2
export const halls = [
  { id: 'guild', name: 'Adventure Guild', x: -20.5, z: 43, w: 20, d: 26, h: 6.4, up: 4.4, ry: Q, roof: '#35507f', wall: '#e9dcc0' },
  { id: 'tomes', name: 'The Inkwell Arcanum', sub: 'Magic Tomes', x: 13.500, z: 43, w: 14, d: 13, h: 5.4, ry: -Q, roof: '#5b4a86', wall: '#ddd3e0' },
  { id: 'potions', name: 'The Bubbling Cauldron', sub: 'Potions', x: 31, z: -.8, w: 13, d: 12, h: 5, ry: 0, roof: '#4d7a5a', wall: '#e4e0c4' },
  { id: 'weapons', name: 'Ironheart Arms', sub: 'Weapons', x: -31, z: -.8, w: 14, d: 12, h: 5, ry: 0, roof: '#7a3f3a', wall: '#dccbb4' },
  { id: 'armour', name: 'Plate & Thread', sub: 'Armour', x: -34, z: 20.8, w: 13, d: 12, h: 5, ry: Q * 2, roof: '#6b7280', wall: '#e2d6c0' },
  { id: 'inn', name: 'The Sleeping Griffin', sub: 'Inn & Kitchen', x: 33, z: 20.8, w: 15, d: 12, h: 5.2, ry: Q * 2, roof: '#a8643c', wall: '#ecd9b2' },
  // tomma lokaler att hyra
  { id: 'lot1', lot: true, name: 'Vacant Shop', sub: 'To let', x: 67.5, z: -70, w: 14, d: 12, h: 5, ry: -Q, roof: '#7a5a3d', wall: '#dcd2bd' }, { id: 'lot2', lot: true, name: 'Vacant Shop', sub: 'To let', x: -67.5, z: -70, w: 14, d: 12, h: 5, ry: Q, roof: '#5e7f4d', wall: '#e2d6c0' }, { id: 'lot3', lot: true, name: 'Vacant Shop', sub: 'To let', x: -67.5, z: 84, w: 14, d: 12, h: 5, ry: Q, roof: '#7a5276', wall: '#e6dccb' },
]
/** Öppna platser i staden: [namn, x, z, halv bredd, halvt djup] */
export const YARD = { x: 31, z: 80, a: 17, b: 15 }, ARENA = { x: -33, z: 81, r: 15 }, STABLE = { x: 76, z: 24, a: 11, b: 8 }, GAOL = { x: 34, z: -62, a: 7, b: 6 },
  MARKET = { x: -82, z: -19, r: 11 }, CHAPEL = { x: 82, z: -19, a: 9, b: 14 }, PARK = { x: -82, z: 34, a: 17, b: 15 }

export function street(x, z) {
  let d = hypot(x - PLAZA.x, z - PLAZA.z) - PLAZA.r
  for (const [a, b, c, e, w] of streets) { const u = c - a, v = e - b, t = clamp(((x - a) * u + (z - b) * v) / (u * u + v * v)); d = min(d, hypot(x - a - u * t, z - b - v * t) - w) }
  return d
}
export const inCity = (x, z, m = 0) => x > CITY.x0 - m && x < CITY.x1 + m && z > CITY.back - m && z < CITY.z1 + m

// ---------- Landet utanför ----------
const N = { S: [0, 172], Sc: [180, 180], E: [164, 10], W: [-164, 10], B: [212, 86], D: [-250, -92], F: [218, -130], Wm: [-200, 176], G: [178, -244], N1: [40, -438], N2: [284, -348], H: [362, 108], I: [416, -138], J: [224, 328], K: [2, 374], L: [-212, 380], M: [-362, 258], O: [-420, -34], Q: [-264, -274], P: [150, 474], R: [-250, -404], T: [482, 178] }
const trails = 'S-K E-B W-D E-F F-B S-Wm S-Sc Sc-B Wm-W F-G G-N2 G-N1 B-H H-I I-N2 H-J J-K K-L L-M Wm-M M-O O-D D-Q Q-N1 K-P P-J Q-R R-N1 H-T'.split(' ').map(s => { const [a, b] = s.split('-'); return [...N[a], ...N[b]] }).concat(newRoads)

/**
 * Drakarnas berg, minst ett i varje land. `flat` är platån på toppen, `slope`
 * hur långt sluttningen når. Ordningen är drakens nummer i sparfilen.
 */
export const peaks = [
  { x: -420, z: -1540, h: 82, flat: 26, slope: 112, name: 'Isryn' }, // Kejsardömets snöiga norr
  { x: 1300, z: 900, h: 70, flat: 26, slope: 108, name: 'Rauk' }, // Rukhara
  { x: 760, z: -1180, h: 58, flat: 25, slope: 96, name: 'Lumi' }, // Elowyn
  { x: -268, z: -112, h: 30, flat: 25, slope: 62, name: 'Vesper' }, // Ash Mountain, nära huvudstaden
  { x: 40, z: -438, h: 66, flat: 27, slope: 98, name: 'Aurelion' }, // berget bakom kungens slott
  { x: 1500, z: 480, h: 38, flat: 25, slope: 74, name: 'Thalassa' }, // Lastlight, vid världens ände
  { x: -560, z: 560, h: 20, flat: 26, slope: 56, name: 'Brack' }, // myren i väster
  { x: -1300, z: 620, h: 88, flat: 25, slope: 118, name: 'Zephyrine' }, // stormhornet
]
/** De runda städerna: ländernas huvudstäder och de byar som vuxit till städer. r är muren, core är torget. */
export const seats = [
  { id: 'elf', realm: 'elf', name: realms.elf.capital, ...capitals.elf, r: 88, core: 18, capital: true }, { id: 'beast', realm: 'beast', name: realms.beast.capital, ...capitals.beast, r: 78, core: 16, capital: true }, { id: 'human', realm: 'human', name: realms.human.capital, ...capitals.human, r: 62, core: 13, capital: true },
  ...[['Wintermere', 'snow'], ['Goosegate', 'west'], ['Barley Cross', 'south'], ['Whitby Hollow', 'east'], ['Lunareth', 'moon']].map(([name, style]) => { const t = towns.find(q => q.name === name); return { id: name.toLowerCase().replace(/\W+/g, '-'), realm: t.realm, name, style, x: t.x, z: t.z, r: t.realm === 'elf' ? 54 : 58, core: 13 } }),
]
const grown = name => seats.find(c => c.name === name)
/** Byar. Monster kommer inte in här. */
const place = (p, name, realm = 'empire') => Object.assign([...p], { name, realm })
export const stops = [place(N.H, 'East Camp'), place(N.J, 'Sunfield'), place(N.O, 'Orc Pass'), place(N.K, 'Pine Heath'), place(N.Q, 'Trollwood'), place(N.P, 'Saltwharf'), place(N.R, 'Fernhollow'), place(N.T, 'Amberford'), ...towns.filter(t => !grown(t.name)).map(t => place([t.x, t.z], t.name, t.realm))]

/** Vägarna får inte gå genom stadsmurar. De leds runt muren till närmaste port och rakt in till torget. */
export const roads = (() => {
  const L = []; for (const seg of trails) { let parts = [seg]
    for (const c of seats) { const R = c.r + 11; parts = parts.flatMap(([a, b, x, z]) => {
      const u = x - a, v = z - b, A = u * u + v * v, B = 2 * ((a - c.x) * u + (b - c.z) * v), C = (a - c.x) ** 2 + (b - c.z) ** 2 - R * R, D = B * B - 4 * A * C; if (D <= 0) return [[a, b, x, z]]
      const q = Math.sqrt(D), t0 = (-B - q) / 2 / A, t1 = (-B + q) / 2 / A; if (t1 <= 0 || t0 >= 1) return [[a, b, x, z]]
      const at = t => [a + u * t, b + v * t], out = []; if (t0 > 0) { out.push([a, b, ...at(t0)]); (c.ends ??= []).push(at(t0)) } if (t1 < 1) { out.push([...at(t1), x, z]); (c.ends ??= []).push(at(t1)) } return out
    }) } L.push(...parts) }
  for (const c of seats) { const R = c.r + 11, used = new Set()
    for (const [x, z] of c.ends ?? []) { let a = Math.atan2(x - c.x, z - c.z); const g = [0, Math.PI / 2, -Math.PI / 2].reduce((p, q) => abs(Math.atan2(sin(q - a), cos(q - a))) < abs(Math.atan2(sin(p - a), cos(p - a))) ? q : p), d = Math.atan2(sin(g - a), cos(g - a)), n = Math.ceil(abs(d) / .22); used.add(g); let px = x, pz = z; for (let i = 1; i <= n; i++) { const b = a + d * i / n, X = c.x + sin(b) * R, Z = c.z + cos(b) * R; L.push([px, pz, X, Z]); px = X; pz = Z } }
    for (const g of used) L.push([c.x + sin(g) * R, c.z + cos(g) * R, c.x + sin(g) * c.core * .9, c.z + cos(g) * c.core * .9]); delete c.ends }
  return L
})()
/** De utstöttas läger, långt från vägar och murar. Här börjar demoner och orcher. */
export const HOLLOW = { x: -430, z: 110, r: 17, name: 'Cinderhollow' }
export const camps = [
  { id: 'krigslager', name: 'Bloodtusk Warcamp', kind: 'orc', x: 120, z: 240, r: 25, count: 30, boss: 'general', bossName: 'General Bloodtusk' },
  { id: 'askhuggare', name: 'Ashcleaver Camp', kind: 'orc', x: -296, z: 96, r: 23, count: 22, boss: 'general', bossName: 'General Ashcleaver' },
  { id: 'goblinbo', name: 'Goblin Warren', kind: 'goblin', x: 226, z: -196, r: 18, count: 14, boss: 'chief', bossName: 'Chief Snagrat' },
  { id: 'banditer', name: 'Redscarf Hideout', kind: 'bandit', x: 312, z: -20, r: 19, count: 14, boss: 'banditking', bossName: 'Redscarf Rosalind' },
  { id: 'skallhuggare', name: 'Skullbreaker Hold', kind: 'orc', x: -424, z: -206, r: 25, count: 26, boss: 'general', bossName: 'General Skullbreaker' },
  { id: 'lerbo', name: 'Mudfang Burrow', kind: 'goblin', x: -196, z: 474, r: 18, count: 18, boss: 'chief', bossName: 'Chief Mudfang' },
  ...newCamps,
]
export const shrines = [['Lightholm', 11, 25], ['Westwood', -192, 24], ['Sun Coast', 212, 98], ['Crystal Grove', 210, -118], ['Windmeadow', -204, 186], ['King’s Castle', 12, -138], ['Ash Ruins', -206, -72],
  ['Frostcrest', -486, -1478], ['Ember Mountain', 1376, 852], ['Orc Pass', -420, -34], ['Sunfield', 224, 328], ['Pine Heath', 2, 374], ['East Camp', 362, 108], ['Moon Mountain', 786, -1082], ['Trollwood', -264, -274], ['Saltwharf', 150, 474], ['Fernhollow', -250, -404], ['Amberford', 482, 178],
  ...seats.map(c => [c.name, c.x + 9, c.z + 9]), ...towns.map(t => { const g = grown(t.name); return [t.name, t.x + (g ? 8 : 0), t.z + (g ? 8 : 0)] }), ...wilds, ['The King’s Shoulder', 66, -340], ['Saltscale Rock', 1436, 540], ['The Black Mire', -482, 606], ['Stormhorn', -1214, 582], [HOLLOW.name, HOLLOW.x + 11, HOLLOW.z + 6]]
export const chests = [[-190,152],[214,70],[228,-142],[0,-255.5],[-254,-150],[72,72],[-124,-28],[-21,49],[14,206],[126,140],[302,-358],[72,-428],[-378,260],[-234,-282],[420,-148],[344,136],[-422,-72],[-160,356],[256,320],[4,456],[168,490],[-262,-420],[492,166],[312,-36],[-432,-210],[-200,488],[506,-60],[-504,120],[330,346],[-90,-508], ...newChests]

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
const flats = [...camps.map(c => ({ x: c.x, z: c.z, r: c.r + 2, camp: c })), ...stops.map(p => ({ x: p[0], z: p[1], r: 16, stop: p })), { x: HOLLOW.x, z: HOLLOW.z, r: HOLLOW.r + 2, camp: HOLLOW }, ...seats.map(c => ({ x: c.x, z: c.z, r: c.r + 6, seat: c }))]
flats.forEach(f => { f.h = max(1.4, rolling(f.x, f.z)) })
const cityBlend = (x, z) => { if (abs(x) > 200 || z < -315 || z > 205) return 0; const dx = max(CITY.x0 - 8 - x, 0, x - CITY.x1 - 8), dz = max(CITY.back - 6 - z, 0, z - CITY.z1 - 8); return 1 - smooth(hypot(dx, dz) / 34) }
/** Vad som formar marken i varje ruta om 64 m, så att höjden går fort att räkna ut. */
const shapes = new Map(), KEY = (i, j) => (i + 60) * 256 + j + 60, EMPTY = { flats: [], hills: [] }
const spread = (list, kind, reach) => { for (const f of list) { const l = reach(f); for (let i = Math.floor((f.x - l) / 64); i <= Math.floor((f.x + l) / 64); i++) for (let j = Math.floor((f.z - l) / 64); j <= Math.floor((f.z + l) / 64); j++) { const k = KEY(i, j); if (!shapes.has(k)) shapes.set(k, { flats: [], hills: [] }); shapes.get(k)[kind].push(f) } } }
spread(flats, 'flats', f => f.r + 16); spread([...peaks, ...ranges], 'hills', p => p.flat + p.slope)
export const shape = (x, z) => shapes.get(KEY(Math.floor(x / 64), Math.floor(z / 64))) ?? EMPTY

/** Marken själv, utan golv och trappor. */
export function soil(x, z) {
  if (x > DEPTH) return -30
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
/**
 * Golv, trappor och podier ovanpå marken. Med `to` blir ytan en ramp längs z,
 * från h vid z0 till `to` vid z1.
 */
/** Runda fläckar där inget gräs får växa, som golven i husen. */
export const bare = []
export const decks = []
const deckCells = new Map()
export function deck(d) { decks.push(d); for (let i = Math.floor(d.x0 / 32); i <= Math.floor(d.x1 / 32); i++) for (let j = Math.floor(d.z0 / 32); j <= Math.floor(d.z1 / 32); j++) { const k = KEY(i, j); deckCells.has(k) ? deckCells.get(k).push(d) : deckCells.set(k, [d]) } }
export function height(x, z) {
  const h = soil(x, z), L = deckCells.get(KEY(Math.floor(x / 32), Math.floor(z / 32))); if (!L) return h
  let top = h; for (const d of L) if (x > d.x0 && x < d.x1 && z > d.z0 && z < d.z1) top = max(top, d.to == null ? d.h : d.h + (d.to - d.h) * (z - d.z0) / (d.z1 - d.z0)); return top
}
export const WATER = -2.5
export const wet = (x, z) => height(x, z) < WATER + .1

// ---------- Fredade zoner ----------
/** Avstånd till närmaste stad eller by. Negativt innebär att man är innanför. */
const havens = [...stops, [HOLLOW.x, HOLLOW.z]]
export function sanctuary(x, z) {
  if (x > 2600) return { d: 99, nx: 1, nz: 0 }
  const m = 6, dx = max(CITY.x0 - m - x, x - CITY.x1 - m), dz = max(CITY.back - m - z, z - CITY.z1 - m)
  let d, nx, nz
  if (dx <= 0 && dz <= 0) { d = max(dx, dz); dx > dz ? (nx = Math.sign(x), nz = 0) : (nx = 0, nz = z > -30 ? 1 : -1) }
  else { const a = max(dx, 0) * Math.sign(x), b = max(dz, 0) * (z > -30 ? 1 : -1); d = hypot(a, b); nx = a / d; nz = b / d }
  for (const [a, b] of havens) { if (abs(x - a) > 25 + d || abs(z - b) > 25 + d) continue; const l = hypot(x - a, z - b); if (l - 25 < d) { d = l - 25; nx = (x - a) / (l || 1); nz = (z - b) / (l || 1) } }
  for (const c of seats) { if (abs(x - c.x) > c.r + 5 + d || abs(z - c.z) > c.r + 5 + d) continue; const l = hypot(x - c.x, z - c.z); if (l - c.r - 5 < d) { d = l - c.r - 5; nx = (x - c.x) / (l || 1); nz = (z - c.z) / (l || 1) } }
  return { d, nx, nz }
}
export const isSafe = p => p.x > 2600 ? !!hallAt(p.x, p.z)?.calm : sanctuary(p.x, p.z).d < 0

/** Vilken huvudstad står punkten i? Returnerar landets id. */
export const cityAt = (x, z, m = 0) => inCity(x, z, m) ? 'empire' : seats.find(c => hypot(x - c.x, z - c.z) < c.r + m)?.realm ?? null
/** Själva staden, inte bara landet. */
export const townHere = (x, z, m = 0) => inCity(x, z, m) ? LIGHTHOLM : seats.find(c => hypot(x - c.x, z - c.z) < c.r + m) ?? null
export const LIGHTHOLM = { id: 'empire', realm: 'empire', name: 'Lightholm', x: 0, z: 10, r: 160, capital: true }
export const seatOf = id => id === 'empire' ? LIGHTHOLM : seats.find(c => c.id === id)

/** Naturtyp: styr markens färg, träden, gräset och bladen i luften. */
export function biome(x, z) {
  const r = realmAt(x, z); if (r !== 'empire') return { elf: 'elven', beast: 'savanna', human: 'coast' }[r]
  const wx = x + (noise(x * .02, z * .02) - .5) * 130, wz = z + (noise(x * .02 + 40, z * .02) - .5) * 130, far = (noise(x * .0042 + 21, z * .0042 + 5) - .5) * 420
  if (wz + far * .8 < -960) return 'snow'
  // trakten kring huvudstaden är öppen äng, och löses upp i samma mönster som resten av landet
  const home = max(0, 1 - hypot(x, z) / (330 + far)), n = noise(wx * .0026 + 8, wz * .0026 + 3) + (wz > 700 ? .12 : 0) - (wx < -900 ? .12 : 0), k = n + (.43 - n) * min(1, home * 2.2)
  return k < .36 ? 'deep' : k < .5 ? 'meadow' : k < .62 ? 'mint' : k < .78 ? 'wheat' : 'autumn'
}
const wildNames = { snow: 'The Northern Snows', deep: 'The Deepwood', meadow: 'The Open Meadows', mint: 'The Blossom Downs', wheat: 'The Golden Fields', autumn: 'The Amber Hills', elven: 'The Silver Forest', savanna: 'The Rukhara Plains', coast: 'Lastlight Heath' }
export function zoneName(p) {
  const { x, z } = p; if (x > DEPTH) return hallAt(x, z)?.name ?? 'The Deep'; const camp = camps.find(c => hypot(x - c.x, z - c.z) < c.r + 6)
  if (camp) return camp.name; if (hypot(x - HOLLOW.x, z - HOLLOW.z) < HOLLOW.r + 8) return HOLLOW.name
  if (inCity(x, z)) return hypot(x - ARENA.x, z - ARENA.z) < ARENA.r ? 'The Arena' : abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b ? 'Training Yard' : z < -152 ? rooms.find(q => q.court === 'empire' && x > q.x0 && x < q.x1 && z > q.z0 && z < q.z1)?.name ?? 'King’s Castle' : 'Lightholm'
  const c = seats.find(c => hypot(x - c.x, z - c.z) < c.r + 6); if (c) return hallAt(x, z)?.name ?? c.name
  if (hypot(x - peaks[3].x, z - peaks[3].z) < 70) return 'Ash Mountain'
  if (hypot(x, z) < 245) return x > 60 && z < -60 ? 'Crystal Grove' : x < -60 && z < 90 ? 'Westwood' : x > 90 ? 'Sun Coast' : 'Windmeadow'
  let b = null, l = hypot(x, z) < 600 ? 260 : 85; for (const q of shrines.slice(7)) { const d = hypot(q[1] - x, q[2] - z); if (d < l) { l = d; b = q } }
  return b?.[0] ?? wildNames[biome(x, z)]
}

// ---------- Kollisioner ----------
export const blocks = [], onBlock = []
const cells = new Map()
/** h = höjd, base = underkant över marken (för valv och dörröverstycken) */
export function block(x, z, a, b, h = 6) {
  const o = { x, z, a, b, h }
  blocks.push(o); for (const f of onBlock) f(o)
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
/** Allt öster om den här linjen ligger under jord: dungeons och rum som inte får plats i världen. */
export const DEPTH = 2600
export const below = p => p.x > DEPTH
export function move(pos, x, z, r = .37) {
  // korta steg så att snabba rörelser inte hoppar genom väggar
  const n = Math.max(1, Math.ceil(hypot(x, z) / .3))
  let hit = false
  for (let i = 0; i < n; i++) {
    pos.x += x / n; pos.z += z / n
    for (const b of blocksNear(pos.x, pos.z)) {
      const q = pos.x - b.x, f = pos.z - b.z, u = b.a + r - abs(q), v = b.b + r - abs(f)
      if (b.round && !b.open) { const d = hypot(q, f), R = b.a + r; if (d < R) { hit = true; pos.x = b.x + (d ? q / d : 1) * R; pos.z = b.z + (d ? f / d : 0) * R } continue } // stenar är runda: man glider längs dem
      if (u > 0 && v > 0 && !b.open) { hit = true; if (u < v) pos.x += Math.sign(q || 1) * u; else pos.z += Math.sign(f || 1) * v }
    }
  }
  // havet tar emot, men det går att vada en bit ut
  if (pos.x < DEPTH && (abs(pos.x) > 1000 || abs(pos.z) > 1000)) for (let i = 0; i < 40 && shore(pos.x, pos.z) < -9; i++) { const l = hypot(pos.x, pos.z); pos.x -= pos.x / l * .5; pos.z -= pos.z / l * .5 }
  pos.y = height(pos.x, pos.z)
  return hit
}
/** Rum i slotten. De ritas och fylls av palace.js men beter sig som andra byggnader man går in i. */
export const rooms = []
/** Våningar under jord, och andra rum som ligger för sig själva. */
export const caves = []
export function undeck(L) { for (const d of L) { const i = decks.indexOf(d); if (i >= 0) decks.splice(i, 1); for (const c of deckCells.values()) { const j = c.indexOf(d); if (j >= 0) c.splice(j, 1) } } }
export function unblock(L) { for (const o of L) { const i = blocks.indexOf(o); if (i >= 0) blocks.splice(i, 1); for (let a = Math.floor((o.x - o.a - 3) / 12); a <= Math.floor((o.x + o.a + 3) / 12); a++) for (let b = Math.floor((o.z - o.b - 3) / 12); b <= Math.floor((o.z + o.b + 3) / 12); b++) { const c = cells.get(a * 1000 + b), j = c ? c.indexOf(o) : -1; if (j >= 0) c.splice(j, 1) } } }
/** Vilken hall eller vilket rum står punkten i? */
export function hallAt(x, z) {
  for (const h of halls) { const s = abs(Math.round(h.ry / Q)) % 2, a = (s ? h.d : h.w) / 2, b = (s ? h.w : h.d) / 2; if (abs(x - h.x) < a && abs(z - h.z) < b) return h }
  if (x > DEPTH) return caves.find(q => x > q.x0 && x < q.x1 && z > q.z0 && z < q.z1) ?? null
  for (const q of rooms) if (x > q.x0 && x < q.x1 && z > q.z0 && z < q.z1) return q
  return null
}

// ---------- Murar och portar ----------
/** Allt som omges av en mur. Den som ska in eller ut måste ta en av portarna. */
export const walls = []
export const enclose = w => { walls.push(w); return w }
enclose({ id: 'lightholm', has: (x, z) => x > CITY.x0 && x < CITY.x1 && z > CITY.z0 && z < CITY.z1, gates: [[0, CITY.z1, 0, 1], [CITY.x0, 10, -1, 0], [CITY.x1, 10, 1, 0], [0, CITY.z0, 0, -1]] })
enclose({ id: 'castle', has: (x, z) => abs(x) < 64 && z < CITY.z0 && z > CITY.back, gates: [[0, CITY.z0, 0, 1]] })
for (const c of seats) enclose({ id: c.id, has: (x, z) => hypot(x - c.x, z - c.z) < c.r, gates: [[c.x, c.z + c.r, 0, 1], [c.x + c.r, c.z, 1, 0], [c.x - c.r, c.z, -1, 0]] })
