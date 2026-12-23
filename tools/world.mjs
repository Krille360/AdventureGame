/** Carries the built world of the first game over to Rust, piece by piece: every wall, lamp, sign and collision box.
 *  Runs the JavaScript version in Chrome and writes game/assets/world.bin and game/src/world/places.rs.
 *
 *    JS=/path/to/a/checkout/of/eldoria-3 CHROME=/path/to/chrome node tools/world.mjs */
import { createRequire } from 'node:module'
import { writeFileSync, mkdirSync } from 'node:fs'
import { deflateRawSync } from 'node:zlib'
import { pathToFileURL } from 'node:url'
const JS = process.env.JS ?? '../adventuregame', need = createRequire(JS + '/package.json'), at = n => import(pathToFileURL(need.resolve(n)))
const { createServer } = await at('vite'), { chromium } = need('playwright-core')

// a few functions in the game remember what they were asked to build
const spy = { name: 'spy', enforce: 'pre', transform(code, id) {
  const put = (a, b) => { if (!code.includes(a)) throw Error(`${id}: ${a}`); code = code.replace(a, b) }, X = '(globalThis.__X ??= { banners: [], signs: [], hangs: [], basins: [], spires: [] })'
  if (id.endsWith('/world/build.js')) {
    put('export function banner(x, y, z, c, scale = 1) {', `export function banner(x, y, z, c, scale = 1) { { const p = world(x + .05, z, y + 3.95 * scale); ${X}.banners.push([p.x, p.y, p.z, turnY, scale, c]) }`)
    put('export function sign(text, sub, x, y, z, w, h, ry = 0) {', `export function sign(text, sub, x, y, z, w, h, ry = 0) { { const p = world(x, z, y); ${X}.signs.push([text, sub ?? '', p.x, p.y, p.z, turnY + ry, w, h]) }`)
    put('export function hangSign(icon, x, y, z, c) {', `export function hangSign(icon, x, y, z, c) { { const p = world(x, z + .85, y); ${X}.hangs.push([icon, p.x, p.y, p.z, turnY + Q, c]) }`)
  }
  if (id.endsWith('/gfx/water.js')) put('export function fountain(at, o) {', `export function fountain(at, o) { ${X}.basins.push({ x: at.x, y: at.y, z: at.z, ox: 1, oz: 1, foam: .5, ...o });`)
  if (id.endsWith('/world/abroad.js')) put('export function raiseSpires() {', `export function raiseSpires() { ${X}.spires = spires.map(s => [s[0].x, s[0].y, s[0].z, s[1], s[2], s[3]]); ${X}.spire = spire;`)
  if (id.endsWith('/world/town.js')) { put('raiseSpires(); finish(); buildWaters()', 'raiseSpires(); finish(); buildWaters(); globalThis.__X.solid = __b.length; globalThis.__X.decks = [...__d]'); code += "\nimport { blocks as __b, decks as __d } from './map.js'\n" }
  return code
} }
const server = await createServer({ root: JS, plugins: [spy], server: { port: 4190, strictPort: true }, cacheDir: '/tmp/spy', logLevel: 'error' }); await server.listen()
const browser = await chromium.launch({ executablePath: process.env.CHROME ?? '/opt/pw-browsers/chromium', args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 320, height: 180 } }); page.on('pageerror', e => { console.error(e); process.exit(1) })
await page.goto('http://localhost:4190/#debug'); await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 200000 })
const W = await page.evaluate(async () => {
  const { G, T, map, spots } = window.eldoria, X = globalThis.__X, { shapes } = await import('/src/gfx/kit.js'), B = await import('/src/world/build.js'); G.manual = true
  const names = Object.keys(shapes), of = new Map(names.map((n, i) => [shapes[n], i])), parts = [], m = new T.Matrix4(), p = new T.Vector3(), q = new T.Quaternion(), s = new T.Vector3(), c = new T.Color(), r = v => +v.toFixed(4)
  G.scene.traverse(o => { if (!o.isInstancedMesh || !of.has(o.geometry)) return; const lit = +!!o.material.customProgramCacheKey && !o.castShadow; for (let i = 0; i < o.count; i++) { o.getMatrixAt(i, m); o.getColorAt(i, c); m.decompose(p, q, s); parts.push([of.get(o.geometry), +lit, c.getHex(), r(p.x), r(p.y), r(p.z), r(q.x), r(q.y), r(q.z), r(q.w), r(s.x), r(s.y), r(s.z)]) } })
  const geo = g => { const P = g.attributes.position, N = g.attributes.normal, I = g.index; return { p: [...P.array].map(r), n: [...N.array].map(r), i: I ? [...I.array] : Array.from({ length: P.count }, (_, i) => i) } }
  const hx = v => '#' + new T.Color(v).getHexString(); for (const s of X.spires) s[5] = hx(s[5]); for (const b of X.banners) b[5] = hx(b[5]); for (const h of X.hangs) h[5] = hx(h[5])
  const flat = [], walk = (o, k) => { if (o == null || typeof o !== 'object') return; if (Array.isArray(o)) { if (o.length > 1 && typeof o[0] === 'number') flat.push([k, o[0], 0, o[1], 0]); else o.forEach((v, i) => walk(v, k + '.' + i)); return } if (typeof o.x === 'number' && typeof o.z === 'number') flat.push([k, o.x, o.y ?? 0, o.z, o.yaw ?? o.ry ?? 0, o.r ?? 0]); for (const [n, v] of Object.entries(o)) if (typeof v === 'object') walk(v, k ? k + '.' + n : n) }
  walk(spots, '')
  const V = v => [v.x, v.y, v.z].map(r)
  return { names, shapes: names.map(n => geo(shapes[n])), spire: geo(X.spire), parts, spires: X.spires, banners: X.banners, signs: X.signs, hangs: X.hangs, basins: X.basins, flat,
    blocks: map.blocks.slice(0, X.solid).map(b => [b.x, b.z, b.a, b.b, b.h, +!!b.round, +!!b.open].map(r)), decks: X.decks.map(d => ({ ...d })), rooms: map.rooms.map(q => ({ ...q })), halls: map.halls.map(q => ({ ...q })),
    lamps: B.lamps.map(l => [...V(l.pos), l.street ? 1 : 0, l.hall ? 1 : 0]), fires: B.fires.map(f => [...V(f.pos), f.size, +!!f.hearth, +!!f.village, f.camp?.id ?? '']), chimneys: B.chimneys.map(V), porches: B.porches.map(V), trees: B.cityTrees.map(t => t.slice(0, 2)),
    doors: B.doors.map(d => { const w = d.g.children[0].scale; return [...V(d.g.position), d.base, d.s, w.x, w.y, w.z, d.g.children[0].material.color.getHex(), ...V(d.pos)].map(v => +v) }), mills: B.mills.map(g => V(g.position)), camps: map.camps.map(c => ({ ...c, pos: 0 })), walls: map.walls.map(w => ({ id: w.id, gates: w.gates })), beam: V(G.beam.position) }
})
await browser.close(); await server.close()
if (process.env.PEEK) writeFileSync(process.env.PEEK, JSON.stringify(W))

// ---------- one small file, columns first so that it packs well ----------
const out = [], num = (n, w) => { const b = Buffer.alloc(w); w === 1 ? b.writeUInt8(n) : w === 2 ? b.writeInt16LE(n) : b.writeInt32LE(n); out.push(b) }, f32 = v => { const b = Buffer.alloc(4); b.writeFloatLE(v); out.push(b) }, str = v => { const b = Buffer.from(String(v)); num(b.length, 2); out.push(b) }, col = v => num(typeof v === 'number' ? v : v ? parseInt(v.slice(1), 16) : 0, 4)
const table = (L, row) => { num(L.length, 4); for (const v of L) row(v) }, floats = L => table(L, r => r.forEach(f32))
const shape = g => { num(g.p.length / 3, 4); g.p.forEach(f32); g.n.forEach(f32); num(g.i.length, 4); g.i.forEach(i => num(i, 2)) }
W.parts.sort((a, b) => a[0] - b[0] || a[1] - b[1] || Math.floor(a[3] / 48) - Math.floor(b[3] / 48) || Math.floor(a[5] / 48) - Math.floor(b[5] / 48) || a[2] - b[2])
num(W.parts.length, 4); for (const p of W.parts) num(p[0] * 2 + p[1], 1); for (const p of W.parts) num(p[2], 4)
for (const k of [3, 4, 5]) for (const p of W.parts) num(Math.round(p[k] * 500), 4); for (const k of [6, 7, 8, 9]) for (const p of W.parts) num(Math.round(p[k] * 32767), 2); for (const k of [10, 11, 12]) for (const p of W.parts) num(Math.round(p[k] * 1000), 4)
shape(W.spire); table(W.spires, s => { s.slice(0, 5).forEach(f32); col(s[5]) }); table(W.banners, b => { b.slice(0, 5).forEach(f32); col(b[5]) }); table(W.signs, s => { str(s[0]); str(s[1]); s.slice(2).forEach(f32) }); table(W.hangs, h => { str(h[0]); h.slice(1, 5).forEach(f32); col(h[5]) })
floats(W.blocks); table(W.decks, d => [d.x0, d.x1, d.z0, d.z1, d.h, d.to ?? d.h].forEach(f32)); table(W.rooms, q => { str(q.key); str(q.name); str(q.court ?? ''); [q.x0, q.x1, q.z0, q.z1, q.y, q.h].forEach(f32) })
floats(W.lamps); table(W.fires, f => { f.slice(0, 6).forEach(f32); str(f[6]) }); floats(W.chimneys); floats(W.porches); floats(W.trees); table(W.doors, d => { d.slice(0, 8).forEach(f32); num(d[8], 4); d.slice(9).forEach(f32) }); floats(W.mills); W.beam.forEach(f32)
table(W.basins, b => { [b.x, b.y, b.z, b.ox, b.oz, b.foam, b.R, b.level].forEach(f32); table(b.bowls ?? [], r => r.forEach(f32)); table(b.jets ?? [], r => [...r, b.level].slice(0, 6).forEach(f32)) })
table(W.flat, s => { str(s[0]); [s[1], s[2], s[3], s[4], s[5] ?? 0].forEach(f32) })
const raw = Buffer.concat(out), z = deflateRawSync(raw, { level: 9 }), head = Buffer.alloc(4); head.writeUInt32LE(raw.length); writeFileSync('game/assets/world.bin', Buffer.concat([head, z])); console.log('world.bin', raw.length, '→', z.length); process.exit(0)
