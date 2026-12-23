/**
 * Kartritaren: placerar berg, byar, läger, kistor och ruiner i de nya
 * länderna och drar vägar runt berg och vatten. Skriver src/world/lands.js.
 *
 *   node scripts/chart.mjs
 */
import { writeFileSync } from 'node:fs'
import { realmAt, frontier, shore, rolling, RADIUS } from '../src/world/realms.js'
import { rng, hypot, clamp, smooth } from '../src/core/math.js'

const R = rng(20261), dist = (a, b) => hypot(a[0] - b[0], a[1] - b[1]), r0 = Math.round
const OLD = 640 // innanför den här radien ligger det gamla landet orört

// ---------- Berg utan drakar ----------
const ranges = []
const tryRange = (x, z, h, flat, slope, ok) => { if (shore(x, z) < slope * .75 || hypot(x, z) < OLD + slope || !ok(x, z) || [[1050, -540], [1040, 800], [1560, 30]].some(p => dist(p, [x, z]) < flat + slope + 95) || ranges.some(q => dist([q.x, q.z], [x, z]) < (q.slope + slope) * .72)) return false; ranges.push({ x: r0(x), z: r0(z), h: r0(h), flat: r0(flat), slope: r0(slope) }); return true }
const fill = (n, area, ok, big = 1) => { for (let i = 0, k = 0; i < 4000 && k < n; i++) { const [x0, x1, z0, z1] = area; if (tryRange(R.range(x0, x1), R.range(z0, z1), R.range(38, 86) * big, R.range(5, 16), R.range(92, 150), ok)) k++ } }
const in_ = id => (x, z) => realmAt(x, z) === id && frontier(x, z) > 60
fill(7, [-1100, 500, -1700, -980], in_('empire'), 1.15)   // norra snöbergen
fill(4, [-1700, -900, -500, 700], in_('empire'))
fill(3, [-900, 500, 900, 1600], in_('empire'), .8)
fill(3, [780, 1500, -1500, 100], in_('elf'), .9)
fill(3, [780, 1500, 250, 1500], in_('beast'), .75)

// ---------- Städer och byar ----------
const old = { I: [416, -138], T: [482, 178], P: [150, 474], K: [2, 374], L: [-212, 380], M: [-362, 258], O: [-420, -34], Q: [-264, -274], R: [-250, -404], N1: [40, -438], N2: [284, -348], J: [224, 328] }
const capitals = { elf: [1050, -540], beast: [1040, 800], human: [1560, 30] }
const names = {
  empire: ['Snowhaven', 'Northlantern', 'Wintermere', 'Ravensford', 'Stonebridge', 'Kingsferry', 'Greywatch', 'Millrace', 'Copperfield', 'Cinderbeck', 'Hollowbrook', 'Goosegate', 'Pinereach', 'Dawnmarket', 'Whitby Hollow', 'Barley Cross', 'Old Tallow', 'Marrowmill', 'Thistledown', 'Fallowmoor'],
  elf: ['Lunareth', 'Willowmere', 'Starfall Glade', 'Ithilune', 'Mirrorpool'], beast: ['Ashpaw', 'Redmane Rise', 'Drumhollow', 'Longtooth'], human: ['Gullrest', 'Farwick'],
}
// namnen delas ut från norr till söder, så att snön hamnar rätt
const slopeAt = (x, z) => ranges.reduce((m, p) => Math.max(m, 1 - smooth((hypot(x - p.x, z - p.z) - p.flat) / p.slope)), 0)
const towns = []
for (const id in names) for (const name of names[id]) {
  const gap = { empire: 330, elf: 255, beast: 255, human: 190 }[id]
  for (let i = 0; i < 9000; i++) {
    const g = gap * (1 - i / 14000), x = R.range(-1750, 1750), z = R.range(-1750, 1750)
    if (realmAt(x, z) !== id || shore(x, z) < 60 || frontier(x, z) < 65 || slopeAt(x, z) > .02 || rolling(x, z) < 1.5 || id === 'empire' && hypot(x, z) < OLD + 60) continue
    if ([...towns.map(t => [t.x, t.z]), ...Object.values(old), ...Object.values(capitals)].some(p => dist(p, [x, z]) < g)) continue
    towns.push({ name, realm: id, x: r0(x), z: r0(z) }); break
  }
}

for (const id in names) { const L = towns.filter(t => t.realm === id).sort((a, b) => a.z - b.z); L.forEach((t, i) => { t.name = names[id][i] }) }

// ---------- Vägar: billigaste stigen över ett rutnät ----------
const C = 26, n = Math.ceil(RADIUS * 2 / C) + 1, X = i => i * C - RADIUS, base = new Float32Array(n * n), paved = new Uint8Array(n * n)
for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const x = X(i), z = X(j), h = rolling(x, z), k = slopeAt(x, z), sh = shore(x, z), lone = hypot(x, z) < 470; base[j * n + i] = 1 + k * 22 + (h < -1.4 ? 2.6 : 0) + (sh < 40 ? 60 : 0) + (lone ? 30 : 0) + (hypot(x, z) < 200 ? 400 : 0) }
const cell = p => [clamp(r0((p[0] + RADIUS) / C), 0, n - 1), clamp(r0((p[1] + RADIUS) / C), 0, n - 1)]
function path(a, b) {
  const [ai, aj] = cell(a), [bi, bj] = cell(b), D = new Float32Array(n * n).fill(1e9), from = new Int32Array(n * n).fill(-1), H = [], push = (f, k) => { H.push([f, k]); let i = H.length - 1; while (i && H[(i - 1) >> 1][0] > H[i][0]) { [H[i], H[(i - 1) >> 1]] = [H[(i - 1) >> 1], H[i]]; i = (i - 1) >> 1 } }
  const pop = () => { const t = H[0], l = H.pop(); if (H.length) { H[0] = l; let i = 0; for (;;) { let c = i * 2 + 1; if (c >= H.length) break; if (c + 1 < H.length && H[c + 1][0] < H[c][0]) c++; if (H[c][0] >= H[i][0]) break; [H[i], H[c]] = [H[c], H[i]]; i = c } } return t }
  D[aj * n + ai] = 0; push(0, aj * n + ai); const goal = bj * n + bi
  while (H.length) {
    const [, k] = pop(); if (k === goal) break; const i = k % n, j = (k / n) | 0
    for (let dj = -1; dj <= 1; dj++) for (let di = -1; di <= 1; di++) { if (!di && !dj) continue; const u = i + di, v = j + dj; if (u < 0 || v < 0 || u >= n || v >= n) continue; const q = v * n + u, w = D[k] + hypot(di, dj) * base[q] * (paved[q] ? .34 : 1); if (w < D[q] - 1e-4) { D[q] = w; from[q] = k; push(w + hypot(u - bi, v - bj) * .34, q) } }
  }
  const P = []; for (let k = goal; k >= 0; k = from[k]) P.push([X(k % n), X((k / n) | 0)]); P.reverse(); for (const p of P) { const [i, j] = cell(p); paved[j * n + i] = 1 } P[0] = a; P[P.length - 1] = b; return P
}
const thin = (P, tol) => { if (P.length < 3) return P; const [a, b] = [P[0], P.at(-1)]; let m = 0, at = 0; P.forEach((p, i) => { const u = b[0] - a[0], v = b[1] - a[1], t = clamp(((p[0] - a[0]) * u + (p[1] - a[1]) * v) / (u * u + v * v || 1)), d = hypot(p[0] - a[0] - u * t, p[1] - a[1] - v * t); if (d > m) { m = d; at = i } }); return m < tol ? [a, b] : [...thin(P.slice(0, at + 1), tol).slice(0, -1), ...thin(P.slice(at), tol)] }
/** Mjukar upp hörnen en gång. */
const round = P => P.length < 3 ? P : [P[0], ...P.slice(0, -1).flatMap((p, i) => { const q = P[i + 1], m = k => [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k]; return i === 0 ? [m(.78)] : i === P.length - 2 ? [m(.22)] : [m(.22), m(.78)] }), P.at(-1)]
const nodes = [...Object.entries(old).map(([id, p]) => ({ id, p, old: 1 })), ...Object.entries(capitals).map(([id, p]) => ({ id: 'cap-' + id, p })), ...towns.map(t => ({ id: t.name, p: [t.x, t.z] }))]
const pairs = []; nodes.forEach((a, i) => nodes.slice(i + 1).forEach(b => { if (!(a.old && b.old)) pairs.push([dist(a.p, b.p), a, b]) })); pairs.sort((a, b) => a[0] - b[0])
const root = new Map(nodes.map(q => [q, q.old ? 'old' : q.id])), links = [], deg = new Map(nodes.map(q => [q, q.old ? 2 : 0]))
for (const [d, a, b] of pairs) if (root.get(a) !== root.get(b)) { const x = root.get(a), y = root.get(b); for (const [k, v] of root) if (v === x) root.set(k, y); links.push([a, b, d]); deg.set(a, deg.get(a) + 1); deg.set(b, deg.get(b) + 1) }
for (const [d, a, b] of pairs) if (d < 620 && (deg.get(a) < 2 || deg.get(b) < 2) && !links.some(([p, q]) => p === a && q === b || p === b && q === a)) { links.push([a, b, d]); deg.set(a, deg.get(a) + 1); deg.set(b, deg.get(b) + 1) }
const by = id => nodes.find(q => q.id === id), join = (a, b) => links.push([by(a), by(b), 2000 - links.length])
const closest = (id, realm) => towns.filter(t => t.realm === realm).sort((a, b) => dist([a.x, a.z], by(id).p) - dist([b.x, b.z], by(id).p))[0].name
join('I', closest('I', 'elf')); join('T', closest('T', 'beast')); join('cap-human', closest('cap-human', 'beast')); join('cap-elf', closest('cap-elf', 'empire')); join('cap-beast', closest('cap-beast', 'human')); join('M', closest('M', 'empire')); join('R', closest('R', 'empire')); join('Dawnmarket', 'Barley Cross')
const seen = new Set(), roads = []
for (const [a, b] of links.sort((p, q) => q[2] - p[2])) { const P = path(a.p, b.p), S = round(thin(P, 9)).map(p => p.map(r0)); for (let i = 1; i < S.length; i++) { const k = [S[i - 1], S[i]].map(String).sort().join('|'); if (!seen.has(k)) { seen.add(k); roads.push([...S[i - 1], ...S[i]]) } } }
const road = (x, z) => { let m = 1e9; for (const [a, b, c, e] of roads) { const u = c - a, v = e - b, t = clamp(((x - a) * u + (z - b) * v) / (u * u + v * v || 1)); m = Math.min(m, hypot(x - a - u * t, z - b - v * t)) } return m }

// ---------- Läger ----------
const plan = [
  ['empire', 'orc', 24, 28, 'general', [['Gorefield Camp', 'General Gorefist'], ['Ironjaw Warcamp', 'General Ironjaw'], ['Frostmaul Hold', 'General Frostmaul'], ['Blackpit Camp', 'General Mograth'], ['Bonegate', 'General Splitskull'], ['Wartusk Hollow', 'General Wartusk']]],
  ['empire', 'goblin', 18, 18, 'chief', [['Rustbucket Warren', 'Chief Grizzik'], ['Mould Burrow', 'Chief Pockle'], ['Tin Hat Den', 'Chief Nobb'], ['Snotwood', 'Chief Wheezle'], ['Fishbone Warren', 'Chief Gribbet']]],
  ['empire', 'bandit', 19, 16, 'banditking', [['Crow’s Toll', 'Black Annick'], ['Gallows Rest', 'Cutpurse Marlow'], ['The Winter Den', 'Silver Ysolde'], ['Foxglove Hideout', 'Lady Foxglove']]],
  ['elf', 'orc', 25, 28, 'general', [['The Felled Grove', 'General Treeburner']]], ['elf', 'goblin', 18, 18, 'chief', [['Lantern Thieves', 'Chief Moonsnatch']]],
  ['beast', 'orc', 25, 30, 'general', [['Chainbreaker Pit', 'General Karkus']]], ['beast', 'bandit', 19, 18, 'banditking', [['Poachers’ Rest', 'Trapper Queen Vale']]],
  ['human', 'bandit', 18, 14, 'banditking', [['Wreckers’ Cove', 'Captain Saltblood']]],
]
const camps = []
for (const [realm, kind, r, count, boss, L] of plan) for (const [name, bossName] of L) for (let i = 0; i < 20000; i++) {
  const x = R.range(-1750, 1750), z = R.range(-1750, 1750); if (realmAt(x, z) !== realm || frontier(x, z) < r + 22 || shore(x, z) < 45 || realm === 'empire' && hypot(x, z) < OLD || slopeAt(x, z) > .02) continue
  if (towns.some(t => dist([t.x, t.z], [x, z]) < 100) || Object.values(capitals).some(p => dist(p, [x, z]) < 165) || camps.some(c => dist([c.x, c.z], [x, z]) < 200 - i / 200) || Object.values(old).some(p => dist(p, [x, z]) < 120)) continue
  const d = road(x, z); if (d < r + 14 || d > r + 42) continue
  camps.push({ id: name.toLowerCase().replace(/[^a-z]+/g, '-'), name, kind, x: r0(x), z: r0(z), r, count, boss, bossName, realm }); break
}

// ---------- Vägstenar i vildmarken, kistor, ruiner ----------
const open = (x, z, m) => shore(x, z) > 25 && rolling(x, z) > .5 && hypot(x, z) > OLD - 60 && !camps.some(c => dist([c.x, c.z], [x, z]) < c.r + m) && !Object.values(capitals).some(p => dist(p, [x, z]) < 100)
const wilds = []
for (const [name, realm] of [['Lonely Oak', 'empire'], ['Giant’s Table', 'empire'], ['Whitecap Pass', 'empire'], ['Merrow Marsh', 'empire'], ['Sleeping Hills', 'empire'], ['Westernmost Rock', 'empire'], ['Border Stones', 'empire'], ['Moonpetal Path', 'elf'], ['Hunters’ Horizon', 'beast'], ['The Last Milestone', 'human']]) for (let i = 0; i < 9000; i++) { const x = R.range(-1750, 1750), z = R.range(-1750, 1750), d = road(x, z); if (realmAt(x, z) !== realm || d < 5 || d > 11 || !open(x, z, 40) || slopeAt(x, z) > .3 || [...towns.map(t => [t.x, t.z]), ...wilds.map(w => [w[1], w[2]])].some(p => dist(p, [x, z]) < 190)) continue; wilds.push([name, r0(x), r0(z)]); break }
const ruins = [], chests = []
for (let i = 0; i < 20000 && ruins.length < 56; i++) { const x = R.range(-1750, 1750), z = R.range(-1750, 1750), d = road(x, z); if (d < 13 || d > 60 || !open(x, z, 20) || slopeAt(x, z) > .15 || towns.some(t => dist([t.x, t.z], [x, z]) < 42) || ruins.some(q => dist(q, [x, z]) < 150)) continue; ruins.push([r0(x), r0(z)]) }
ruins.forEach((q, i) => { if (i % 2) chests.push([q[0] + 2, q[1] - 2]) }); camps.forEach(c => chests.push([c.x + 7, c.z - 5])); ranges.forEach((p, i) => { if (i % 2) chests.push([p.x, p.z]) }); for (let i = 0; i < 9000 && chests.length < 80; i++) { const x = R.range(-1750, 1750), z = R.range(-1750, 1750); if (open(x, z, 12) && slopeAt(x, z) < .2 && road(x, z) > 20 && chests.every(q => dist(q, [x, z]) > 170)) chests.push([r0(x), r0(z)]) }

const J = v => JSON.stringify(v), rows = L => '[\n' + L.map(v => '  ' + J(v)).join(',\n') + ',\n]'
writeFileSync(new URL('../src/world/lands.js', import.meta.url), `/** Skapad av scripts/chart.mjs. Ändra där och kör om i stället för att ändra här. */
export const ranges = ${rows(ranges)}
export const capitals = ${J(Object.fromEntries(Object.entries(capitals).map(([k, p]) => [k, { x: p[0], z: p[1] }])))}
export const towns = ${rows(towns)}
export const newCamps = ${rows(camps)}
export const wilds = ${rows(wilds)}
export const newRuins = ${J(ruins)}
export const newChests = ${J(chests)}
export const newRoads = ${J(roads)}
`)
// kontroll: ytor
let land = 0; const area = {}; for (let x = -1820; x < 1820; x += 10) for (let z = -1820; z < 1820; z += 10) if (shore(x, z) > 0) { land++; const id = realmAt(x, z); area[id] = (area[id] ?? 0) + 1 }
console.log({ km2: land / 1e4, ganger: land * 100 / (Math.PI * 551 ** 2), andel: Object.fromEntries(Object.entries(area).map(([k, v]) => [k, +(v / land * 100).toFixed(1)])), berg: ranges.length, byar: towns.length, lager: camps.length, vagar: roads.length, wilds: wilds.length, ruiner: ruins.length, kistor: chests.length })
console.log('saknas', Object.values(names).flat().filter(q => !towns.some(t => t.name === q)))
