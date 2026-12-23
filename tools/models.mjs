/** Carries animals, monsters, weapons, tools and furniture of the first game over to Rust, with bones and colours.
 *
 *    JS=/path/to/a/checkout/of/eldoria-3 node tools/models.mjs */
import { createRequire } from 'node:module'
import { writeFileSync } from 'node:fs'
import { deflateRawSync } from 'node:zlib'
import { pathToFileURL } from 'node:url'
const JS = process.env.JS ?? '../adventuregame', need = createRequire(JS + '/package.json'), { createServer } = await import(pathToFileURL(need.resolve('vite'))), { chromium } = need('playwright-core')
const spy = { name: 'spy', enforce: 'pre', transform(code, id) {
  if (id.endsWith('/gfx/kit.js')) return code.replace('const model = { geometry: g, bones: this.bones, radius }', 'const model = { geometry: g, bones: this.bones, radius }; globalThis.__model = model; (globalThis.__models ??= new WeakMap()).set(g, model)')
  if (id.endsWith('/actors/props.js')) return code + '\nexport { tools as __tools, make as __held }'
  if (id.endsWith('/actors/dummy.js')) return code + '\nexport { build as __dummy }'
  if (id.endsWith('/actors/humanoid.js')) return code + '\nexport { skeleton as __skeleton }'
  if (id.endsWith('/world/depths.js')) return code + '\nexport { vein as __vein, coffer as __coffer }'
  if (id.endsWith('/systems/umbrella.js')) return code + '\nexport { build as __umbrella }'
} }
const server = await createServer({ root: JS, plugins: [spy], server: { port: 4191, strictPort: true }, cacheDir: '/tmp/spy2', logLevel: 'error' }); await server.listen()
const browser = await chromium.launch({ executablePath: process.env.CHROME ?? '/opt/pw-browsers/chromium', args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 320, height: 180 } }); page.on('pageerror', e => { console.error(e); process.exit(1) })
await page.goto('http://localhost:4191/#debug'); await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 200000 })
const L = await page.evaluate(async () => {
  const { T, G } = window.eldoria, im = p => import('/src/' + p); G.manual = true
  const [{ Kit }, B, F, H, P, D, gear, Fu, De, U] = await Promise.all(['gfx/kit.js', 'actors/beasts.js', 'actors/fiends.js', 'actors/humanoid.js', 'actors/props.js', 'actors/dummy.js', 'core/gear.js', 'systems/furniture.js', 'world/depths.js', 'systems/umbrella.js'].map(im))
  const out = [], r = v => +v.toFixed(4), hex = c => new T.Color(c).getHex()
  /** One shape and all the colours it comes in. */
  const pack = (name, list, extra = [1, 1, 1]) => {
    const g = list[0].geometry, n = g.attributes.position.count, at = (a, i, k) => a.array instanceof Uint16Array && a.isFloat16BufferAttribute ? T.DataUtils.fromHalfFloat(a.array[i * a.itemSize + k]) : [a.getX, a.getY, a.getZ, a.getW][k].call(a, i), col = m => { const c = m.geometry.attributes.color, q = new T.Color(), o = []; for (let i = 0; i < n; i++) o.push(q.setRGB(at(c, i, 0), at(c, i, 1), at(c, i, 2)).getHex()); return o }
    const C = list.map(m => { if (m.geometry.attributes.position.count !== n) throw Error(name + ' varies in shape'); return col(m) }), rows = new Map(), pal = [], idx = []; for (let i = 0; i < n; i++) { const k = C.map(c => c[i]).join(); if (!rows.has(k)) { rows.set(k, pal.length); pal.push(C.map(c => c[i])) } idx.push(rows.get(k)) }
    const A = g.attributes, q = (a, k) => Array.from({ length: n }, (_, i) => Array.from({ length: k }, (_, j) => r(at(a, i, j)))).flat()
    out.push({ name, bones: list[0].bones.map(b => [b.name, b.parent, ...b.l.map(r)]), p: q(A.position, 3), n: q(A.normal, 3), glow: A.glow ? q(A.glow, 1) : Array(n).fill(0), si: q(A.skinIndex, 4), sw: q(A.skinWeight, 4), part: A.fab ? Array.from({ length: n }, (_, i) => Math.round(at(A.fab, i, 2))) : Array(n).fill(0), pal, idx, tri: [...g.index.array], extra })
  }
  const last = f => { globalThis.__model = null; const rig = f(); return { ...(rig?.mesh ? globalThis.__models.get(rig.mesh.geometry) : globalThis.__model), height: rig?.height, scale: rig?.scale } }, made = (name, fs) => { const l = fs.map(last); pack(name, l, [l[0].height ?? 1, l[0].scale ?? 1, 1]) }
  const kit = f => () => { const k = new Kit(); f(k); k.bake(2) }
  made('slime', ['#5b9ec4', '#6bb0a0', '#8f86c9', '#7a4fc0', '#a9cf5c'].map(c => () => B.slime(c)))
  for (const n of ['Wolf', 'Deer', 'Fox', 'Hare', 'Boar']) made(n.toLowerCase(), [() => B.quadruped(n)])
  made('horse', ['#8a5234', '#3a3540', '#e6dfd0', '#a5714a', '#6b5a4c', '#c9a06a'].map(c => () => B.quadruped('Horse', c)))
  made('spider', [() => F.spider({})]); made('broodqueen', [() => F.spider({ color: '#6a3f3f', queen: true })]); made('wraith', [() => F.wraith({}), () => F.wraith({ color: '#5a3f5a', glow: '#ff9ad8' })])
  made('dragon', Object.keys(B.dragonKinds).map(k => () => B.dragon(k)))
  for (const [n, o] of Object.entries({ skeleton: {}, skeletonhelm: { helm: true }, skeletonarcher: { gear: 'bow' }, bonelord: { helm: true, wt: 4, glow: '#ff8a5a' }, cantor: { gear: 'staff', robe: '#4a2f5a', glow: '#b0ff8a' }, lich: { gear: 'staff', robe: '#2a2f4a', crown: true, glow: '#7affc8', tone: '#d8d2c0' } })) made(n, [() => F.bones(o)])
  made('minotaur', [() => F.minotaur({}), () => F.minotaur({ color: '#7a5a3a' })]); made('asterion', [() => F.minotaur({ boss: true, color: '#4a3a3a' })])
  for (const k of ['rune', 'crystal', 'obsidian']) made('golem' + k, [() => H.golem(k)])
  // weapons, measured from the grip
  for (const [n, w] of [['sword', 14], ['hammer', 14], ['staff', 14], ['bow', 14], ['flask', 1], ['axe', 1], ['spear', 1], ['dagger', 1], ['greataxe', 1]]) for (let t = 0; t < w; t++) made(n + (w > 1 ? t : ''), [kit(k => { k.bone('hand', null, 0, .04, n === 'bow' ? 0 : -.02); if (n === 'bow') k.bones[0].l = k.bones[0].w = [0, .05, 0]; if (n === 'flask') k.bones[0].l = k.bones[0].w = [0, .1, -.04]; H.weapons[n](k, 'hand', gear.LOOK[t], t) })])
  for (const id of Object.keys(P.__tools)) made('tool.' + id, [kit(k => { k.bone('wpn', null, 0, 0, 0).bone('t', 'wpn', 0, 0, 0); P.__tools[id](k, undefined) })])
  for (const id of ['dummy', 'disc', 'crystal', 'spinner']) made('yard.' + id, [() => { const m = D.__dummy(id); globalThis.__model ??= m }])
  for (const id of Object.keys(De.ORES)) made('vein.' + id, [() => ({ mesh: De.__vein(id) })]); made('coffer', [() => ({ mesh: De.__coffer() })])
  const kinds = []; for (const id of Object.keys(Fu.FURNITURE)) { made('home.' + id, [...Fu.WOODS.map((_, w) => kit(k => Fu.shape(k, id, w, 0))), ...Fu.CLOTHS.map((_, c) => kit(k => Fu.shape(k, id, 0, c)))]); kinds.push(id) }
  // things built as groups of small meshes: what people hold, and umbrellas
  const flat = (name, g) => { const pos = [], nor = [], col = [], tri = []; g.updateMatrixWorld(true); g.traverse(o => { if (!o.isMesh) return; const G2 = o.geometry, P2 = G2.attributes.position, N2 = G2.attributes.normal, b = pos.length / 3, nm = new T.Matrix3().getNormalMatrix(o.matrixWorld), v = new T.Vector3(); for (let i = 0; i < P2.count; i++) { v.fromBufferAttribute(P2, i).applyMatrix4(o.matrixWorld); pos.push(v.x, v.y, v.z); v.fromBufferAttribute(N2, i).applyMatrix3(nm).normalize(); nor.push(v.x, v.y, v.z); col.push(o.material.color.r, o.material.color.g, o.material.color.b) } const I = G2.index; for (let i = 0; i < (I ? I.count : P2.count); i++) tri.push(b + (I ? I.getX(i) : i)) }); const f = (a, k) => new T.Float32BufferAttribute(a, k), n = pos.length / 3
    const geometry = { attributes: { position: f(pos, 3), normal: f(nor, 3), color: f(col, 3), skinIndex: f(Array(n * 4).fill(0), 4), skinWeight: f(Array.from({ length: n }, () => [1, 0, 0, 0]).flat(), 4) }, index: { array: tri } }; pack(name, [{ geometry, bones: [{ name: 'b', parent: -1, l: [0, 0, 0] }] }], [P.__held[name.slice(5)]?.top ?? 0, P.__held[name.slice(5)]?.curl ?? 1, 1]) }
  for (const [id, h] of Object.entries(P.__held)) { const g = new T.Group(); h.build(g); flat('held.' + id, g) }
  const dat = { furniture: Object.fromEntries(Object.entries(Fu.FURNITURE).map(([k, v]) => [k, Object.fromEntries(Object.entries(v).filter(e => typeof e[1] !== 'function'))])), CLOTHS: Fu.CLOTHS, WOODS: Fu.WOODS, KINDS: Fu.KINDS, FLOORS: Fu.FLOORS, WALLS: Fu.WALLS, PLANS: Fu.PLANS, skel: null }
  globalThis.__dat = dat; return out
})
const dat = await page.evaluate(() => JSON.parse(JSON.stringify(globalThis.__dat)))
await browser.close(); await server.close(); writeFileSync('/tmp/xp/furniture.json', JSON.stringify(dat, null, 1)); if (process.env.PEEK) writeFileSync(process.env.PEEK, JSON.stringify(L))
const out = [], num = (n, w) => { const b = Buffer.alloc(w); w === 1 ? b.writeInt8(n > 127 ? n - 256 : n) : w === 2 ? b.writeUInt16LE(n & 65535) : b.writeInt32LE(n); out.push(b) }, f32 = v => { const b = Buffer.alloc(4); b.writeFloatLE(v); out.push(b) }, str = v => { const b = Buffer.from(v); num(b.length, 2); out.push(b) }
num(L.length, 4); let tris = 0
for (const m of L) {
  const n = m.p.length / 3; if (n > 65535) throw Error(m.name); tris += m.tri.length / 3; str(m.name); m.extra.forEach(f32); num(m.bones.length, 4); for (const [k, p, x, y, z] of m.bones) { str(k); num(p, 2); f32(x); f32(y); f32(z) }
  num(n, 4); for (let k = 0; k < 3; k++) for (let i = 0; i < n; i++) num(Math.round(m.p[i * 3 + k] * 2500), 2); for (let k = 0; k < 3; k++) for (let i = 0; i < n; i++) num(Math.round(m.n[i * 3 + k] * 127), 1)
  for (let i = 0; i < n; i++) num(Math.round(m.glow[i] * 100), 1); for (let i = 0; i < n; i++) num(m.part[i], 1); const one = m.bones.length === 1; if (!one) { for (let k = 0; k < 4; k++) for (let i = 0; i < n; i++) num(m.si[i * 4 + k], 1); for (let k = 0; k < 4; k++) for (let i = 0; i < n; i++) num(Math.round(m.sw[i * 4 + k] * 255), 1) }
  num(m.pal.length, 4); num(m.pal[0].length, 4); for (const p of m.pal) for (const c of p) num(c, 4); for (const i of m.idx) num(i, 2); num(m.tri.length, 4); m.tri.forEach(i => num(i, 2))
}
const raw = Buffer.concat(out), z = deflateRawSync(raw, { level: 9 }), head = Buffer.alloc(4); head.writeUInt32LE(raw.length); writeFileSync('game/assets/models.bin', Buffer.concat([head, z])); console.log(L.length, 'models', Math.round(tris), 'triangles', raw.length, '→', z.length); process.exit(0)
