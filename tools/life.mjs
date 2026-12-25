/** Carries everyone who lives in the first game, and every floor of its dungeons, over to Rust.
 *  Writes game/assets/depths.bin and game/src/play/people.rs.
 *
 *    JS=/path/to/a/checkout/of/eldoria-3 CHROME=/path/to/chrome node tools/life.mjs */
import { createRequire } from 'node:module'
import { writeFileSync } from 'node:fs'
import { deflateRawSync } from 'node:zlib'
import { pathToFileURL } from 'node:url'
const JS = process.env.JS ?? '../adventuregame', need = createRequire(JS + '/package.json'), at = n => import(pathToFileURL(need.resolve(n)))
const { createServer } = await at('vite'), { chromium } = need('playwright-core')
const server = await createServer({ root: JS, server: { port: 4191, strictPort: true }, cacheDir: '/tmp/spy2', logLevel: 'error' }); await server.listen()
const browser = await chromium.launch({ executablePath: process.env.CHROME ?? '/opt/pw-browsers/chromium', args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 320, height: 180 } }); page.on('pageerror', e => { console.error(e); process.exit(1) })
await page.goto('http://localhost:4191/#debug'); await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 200000 })
const L = await page.evaluate(async () => {
  const { G, T } = window.eldoria, D = await import('/src/world/depths.js'), TF = await import('/src/actors/townsfolk.js'), K = await import('/src/gfx/kit.js'), M = await import('/src/world/map.js')
  G.manual = true
  const seen = new Map(), clean = (o, d = 0) => { if (o == null || typeof o === 'number' || typeof o === 'string' || typeof o === 'boolean') return o; if (typeof o === 'function') return '@fn'; if (d > 5) return null; if (Array.isArray(o)) return o.map(v => clean(v, d + 1)); if (o.isObject3D || o.isMaterial) return '@3d'; const r = {}; for (const k in o) { const v = clean(o[k], d + 1); if (v !== undefined) r[k] = v } return r }
  const crowd = TF.crowd.list.map(r => ({ x: r.x, z: r.z, o: clean(r.o), lists: r.lists?.length, born: r.born ? r.born.toString() : null }))
  const folk = G.folk.map(f => ({ o: clean(f.o0 ?? {}), x: f.pos.x, z: f.pos.z, y: f.pos.y, yaw: f.yaw, name: f.name, realm: f.realm, net: f.net_ }))
  const nets = {}; for (const r of [...TF.crowd.list]) { const id = r.o.net ?? r.o.realm ?? 'empire'; if (nets[id]) continue; const t = new TF.Townsman(r.o); if (t.net) nets[id] = clean(t.net) }
  const names = Object.keys(K.shapes), of = new Map(names.map((n, i) => [K.shapes[n], i]))
  const out = {}, m = new T.Matrix4(), ps = new T.Vector3(), q = new T.Quaternion(), s = new T.Vector3(), c = new T.Color(), r = v => +v.toFixed(4)
  const B = await import('/src/world/build.js')
  for (const id in D.DUNGEONS) out[id] = D.DUNGEONS[id].floors.map((F, f) => {
    const n0 = B.lamps.length; D.enter(id, f); const L = D.depths.here, parts = []
    L.group.traverse(o => { if (!o.isInstancedMesh) return; const lit = +(o.material !== undefined && !!o.material.userData?.lit); const k = of.get(o.geometry); for (let i = 0; i < o.count; i++) { o.getMatrixAt(i, m); o.getColorAt(i, c); m.decompose(ps, q, s); parts.push([k, o.material.uuid, c.getHex(), ...[ps.x, ps.y, ps.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(r)]) } })
    const V = v => [v.x, v.y, v.z].map(r)
    return { parts, blocks: L.blocks.filter(b => b && !L.nodes.some(n => n.B === b)).map(b => [b.x, b.z, b.a, b.b, b.h, +!!b.round].map(r)), lamps: L.lamps.map(l => V(l.pos)), nodes: L.nodes.map(n => [n.kind, ...V(n.pos), r(n.m.rotation.y), r(n.m.scale.x)]), chests: L.chests.map(c => [...V(c.pos), r(c.m.rotation.y)]), mobs: L.mobs.map(m => [m.type, r(m.x), r(m.z)]), up: V(L.up), spawn: V(L.spawn), down: V(L.down), seal: V(L.seal.position), hall: [L.hall.x0, L.hall.x1, L.hall.z0, L.hall.z1], g: L.P.g.map(a => [...a].join('')).join('/') }
  })
  return { crowd, folk, nets, names, depths: out, gates: D.gates().map(g => clean(g)), uniq: null }
})
await browser.close(); await server.close()

// ---------- the dungeons ----------
const out = [], num = (n, w) => { const b = Buffer.alloc(w); w === 1 ? b.writeUInt8(n) : w === 2 ? b.writeInt16LE(n) : b.writeInt32LE(n); out.push(b) }, f32 = v => { const b = Buffer.alloc(4); b.writeFloatLE(v); out.push(b) }, str = v => { const b = Buffer.from(v); num(b.length, 2); out.push(b) }
const table = (L, row) => { num(L.length, 4); for (const v of L) row(v) }, floats = L => table(L, r => r.forEach(f32))
for (const id in L.depths) for (const F of L.depths[id]) {
  // two materials: one that shines and one that does not. The first gem of the pillar by the gate shines
  const lit = new Set(F.parts.filter(p => L.names[p[0]] === 'gem' && p[2] === 0xfff2c8).map(p => p[1])), P = F.parts.map(p => [p[0], +lit.has(p[1]), p[2], ...p.slice(3)])
  P.sort((a, b) => a[0] - b[0] || a[1] - b[1] || Math.floor(a[3] / 16) - Math.floor(b[3] / 16) || Math.floor(a[5] / 16) - Math.floor(b[5] / 16) || a[2] - b[2])
  num(P.length, 4); for (const p of P) num(p[0] * 2 + p[1], 1); for (const p of P) num(p[2], 4)
  for (const k of [3, 4, 5]) for (const p of P) num(Math.round(p[k] * 500), 4); for (const k of [6, 7, 8, 9]) for (const p of P) num(Math.round(p[k] * 32767), 2); for (const k of [10, 11, 12]) for (const p of P) num(Math.round(p[k] * 1000), 4)
  floats(F.blocks); floats(F.lamps); table(F.nodes, n => { str(n[0]); n.slice(1).forEach(f32) }); floats(F.chests); table(F.mobs, m => { str(m[0]); f32(m[1]); f32(m[2]) }); for (const k of ['up', 'spawn', 'down', 'seal', 'hall']) F[k].forEach(f32); str(F.g)
}
const raw = Buffer.concat(out), z = deflateRawSync(raw, { level: 9 }), size = Buffer.alloc(4); size.writeUInt32LE(raw.length); writeFileSync('game/assets/depths.bin', Buffer.concat([size, z])); console.log('depths.bin', raw.length, '→', z.length)

// ---------- the people ----------
const q = v => JSON.stringify(v ?? ''), n = v => { const t = (+(v ?? 0)).toFixed(3).replace(/0+$/, ''); return t }, hx = (c, d) => '0x' + (c ?? d).replace('#', '').replace(/^(.)(.)(.)$/, '$1$1$2$2$3$3').slice(0, 6)
const style = h => ({ tail: 'Ponytail', side: 'Ponytail', twin: 'Ponytail', lowtwin: 'Braid', drill: 'Ponytail', halfup: 'Long', braid: 'Braid', crown: 'Braid', long: 'Long', layers: 'Long', wavy: 'Long', flow: 'Long', hime: 'Long', bob: 'Bob', bun: 'Bun', chignon: 'Bun', short: 'Short', slick: 'Swept', spiky: 'Wild', messy: 'Wild', wolf: 'Wild', bald: 'Bald' })[h] ?? 'Short'
const uniq = [], seen = new Map()
const look = o => {
  const l = o.look, f = l.sex ? l.sex === 'f' : !!l.soft, race = l.elf ? 'Elf' : l.orc ? 'Orc' : l.demon ? 'Demon' : l.beast ? 'Beast' : 'Human', mini = ['mini', 'skater', 'plaid', 'shorts', 'cheeky', 'layers'].includes(l.bottom)
  const fit = l.apron && o.name?.includes('Smith') ? 'Smith' : l.outfit === 'knight' ? o.role === 'guard' ? 'Guard' : 'Knight' : l.outfit === 'mage' ? 'Mage' : l.outfit === 'regalia' ? 'Gown' : l.outfit === 'hunter' ? 'Ranger' : l.outfit === 'swordsman' ? o.role === 'guard' ? 'Raider' : 'Traveller' : l.outfit === 'alchemist' ? 'Mage' : f && mini ? 'Miss' : f && ['leather', 'trousers'].includes(l.bottom) ? 'Ranger' : ['coat', 'jacket'].includes(l.top) || l.outfit === 'guild' ? f ? 'Miss' : 'Coat' : 'Villager'
  const kin = ['cat', 'wolf', 'fox', 'hare', 'bear', 'lion'].indexOf(l.beast) + 1, b = l.build ?? [1, 1], tall = Math.max(0, Math.min(1, .45 + (b[1] - 1) * 4 + (f ? -.1 : .1)))
  const t = `L { race: Race::${race}, kin: ${kin}, female: ${f}, skin: ${hx(l.skin, '#f2c7a0')}, hair: ${hx(l.hairColor, '#6b4538')}, iris: ${hx(l.eyes, '#7a5a3a')}, style: Style::${style(l.hair)}, outfit: Outfit::${fit}, main: ${hx(l.coat, '#5b6a88')}, second: ${hx(l.cape ?? l.accent ?? l.trim, '#6b4538')}, bust: ${n(Math.min(1, (l.bust ?? .4) / 1.4))}, hips: ${n(l.hips ?? .5)}, seat: ${n(Math.min(1, (l.butt ?? .5) / 1.3))}, muscle: ${n(Math.min(1, l.muscle ?? .2))}, tall: ${n(tall)}, crown: ${!!(l.crown || o.ruler)}, helm: ${!!l.helm}, fine: ${!!(o.named || o.ruler || o.keeper)}, beard: ${!!l.beard} }`
  if (!seen.has(t)) { seen.set(t, uniq.length); uniq.push(t) } return seen.get(t)
}
const all = [...L.folk.map(f => ({ ...f.o, x: f.x, z: f.z, y: f.y, yaw: f.yaw, realm: f.realm, net: f.net })), ...L.crowd.map(r => ({ y: 0, yaw: 0, realm: 'empire', ...r.o, net: r.o.net ?? r.o.realm ?? 'empire' }))]
const lines = all.map(o => `    F { name: ${q(o.name ?? 'Townsperson')}, title: ${q(o.title)}, shop: ${q(o.shop)}, sign: ${q(o.sign)}, role: ${q(o.role)}, realm: ${q(o.realm)}, net: ${q(o.net)}, walk: ${q(o.walk)}, job: ${q(o.job)}, stance: ${q(o.look.weapon ?? o.stance)}, ruler: ${q(o.ruler)}, court: ${q(o.court)}, elder: ${q(o.elder)}, x: ${n(o.x)}, z: ${n(o.z)}, y: ${n(o.up)}, yaw: ${n(o.yaw)}, pace: ${n(o.pace ?? 1.7)}, keeper: ${!!o.keeper}, named: ${!!o.named}, always: ${!!o.always}, sit: ${!!o.sit}, royal: ${!!o.royal}, hollow: ${!!o.hollow}, look: ${look(o)} },`)
// Append to preserve the identifiers of previously discovered shops.
for (const [name, title, shop, job, x, z, yaw, pace, look] of [
  ["Bruni", "Forge · weapons", "weapons", "smith", -1585, 1587, 1.571, 1.7, 9],
  ["Alda", "Armour", "armour", "wipe", -1589, 1577, 1.571, 1.7, 10],
  ["Hilda", "Copper Kettle · hot meals", "stewpot", "stir", -1555, 1587, -1.571, 1.7, 11],
  ["Torin", "Remedies", "potions", "write", -1551, 1577, -1.571, 1.7, 8],
  ["Orla", "Hearth bread", "bakery", "wipe", -1551, 1562, -1.571, 1.7, 10],
  ["Keld", "Forge master", "lessons", "smith", -1589, 1562, 1.571, 1.7, 12],
  ["Dagna", "", "", "", -1582, 1587, 0.0, 1.65, 8],
  ["Borin", "", "", "", -1586, 1577, 0.0, 1.65, 9],
  ["Edda", "", "", "", -1586, 1562, 0.0, 1.65, 10],
  ["Odrin", "", "", "", -1576, 1551, 0.0, 1.65, 11],
  ["Inga", "", "", "", -1563, 1551, 0.0, 1.65, 12],
  ["Dori", "", "", "", -1554, 1562, 0.0, 1.65, 8],
  ["Kora", "", "", "", -1554, 1577, 0.0, 1.65, 9],
  ["Thrain", "", "", "", -1558, 1587, 0.0, 1.65, 10],
  ["Vera", "", "", "", -1570, 1582, 0.0, 1.65, 11],
]) {
  lines.push(`    F { name: ${q(name)}, title: ${q(title)}, shop: ${q(shop)}, sign: ${q(title)}, role: "", realm: "dwarf", net: "empire", walk: "", job: ${q(job)}, stance: "", ruler: "", court: "", elder: "", x: ${n(x)}, z: ${n(z)}, y: 0., yaw: ${n(yaw)}, pace: ${n(pace)}, keeper: ${!!shop}, named: false, always: false, sit: false, royal: false, hollow: false, look: ${look} },`)
}
const nets = Object.entries(L.nets).map(([id, N]) => { const k = Object.keys(N.N); return `    Net { id: ${q(id)}, at: &[${k.map(a => `(${q(a)}, ${n(N.N[a][0])}, ${n(N.N[a][1])}, &[${(N.links[a] ?? []).map(b => k.indexOf(b)).join(', ')}])`).join(', ')}] },` })
writeFileSync('game/src/play/people.rs', `//! Everyone who lives in the world, where they stand and what they look like. Made by tools/life.mjs.\n\nuse super::folk::{F, L, Net};\nuse crate::actors::{body::Race, hair::Style, outfit::Outfit};\n\npub static PEOPLE: [F; ${lines.length}] = [\n${lines.join('\n')}\n];\npub static LOOKS: [L; ${uniq.length}] = [\n${uniq.map(u => '    ' + u + ',').join('\n')}\n];\npub static NETS: [Net; ${nets.length}] = [\n${nets.join('\n')}\n];\n`)
console.log(lines.length, 'people,', uniq.length, 'looks,', nets.length, 'nets'); process.exit()
