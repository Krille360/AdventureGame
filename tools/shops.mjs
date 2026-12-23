/** Carries the shops one can rent, everything to put in them, and the small pictures of goods over to Rust.
 *  Writes game/src/play/furniture.rs and game/src/play/icons.rs.
 *
 *    JS=/path/to/a/checkout/of/eldoria-3 CHROME=/path/to/chrome node tools/shops.mjs */
import { createRequire } from 'node:module'
import { writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
const JS = process.env.JS ?? '../adventuregame', need = createRequire(JS + '/package.json'), at = n => import(pathToFileURL(need.resolve(n)))
const { createServer } = await at('vite'), { chromium } = need('playwright-core')
const server = await createServer({ root: JS, server: { port: 4192, strictPort: true }, cacheDir: '/tmp/spy3', logLevel: 'error' }); await server.listen()
const browser = await chromium.launch({ executablePath: process.env.CHROME ?? '/opt/pw-browsers/chromium', args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 320, height: 180 } }); page.on('pageerror', e => { console.error(e); process.exit(1) })
await page.goto('http://localhost:4192/#debug'); await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 200000 })
const D = await page.evaluate(async () => {
  const { G, spots } = window.eldoria; G.manual = true
  const F = await import('/src/systems/furniture.js'), I = await import('/src/ui/icons.js'), M = await import('/src/world/map.js'), out = {}
  const lots = spots.lots.map(L => ({ id: L.id, city: L.city, hall: !!L.hall, x: L.x, z: L.z, ry: L.ry, a: L.a, b: L.b, y: L.y, rent: L.rent, deposit: L.deposit, door: [L.door.x, L.door.z], out: [L.out.x, L.out.z], name: M.seats.find(c => c.id === L.city)?.name ?? 'Lightholm' }))
  const sizes = [...new Set(lots.map(L => L.a + ',' + L.b))].map(t => t.split(',').map(Number))
  for (const [k, P] of Object.entries(F.PLANS)) out[k] = { ...P, list: sizes.map(([a, b]) => ({ a, b, l: P.list(a, b) })) }
  const kinds = {}; for (const [id, it] of Object.entries((await import('/src/systems/goods.js')).items)) kinds[id] = it.kind
  const art = {}; for (const k of new Set([...Object.values(kinds), 'gem'])) for (const big of [false, true]) art[k + (big ? '+' : '')] = I.itemIcon({ kind: k, color: '{c}', big })
  return { lots, sizes, plans: out, F: F.FURNITURE, CLOTHS: F.CLOTHS, WOODS: F.WOODS, KINDS: F.KINDS, FLOORS: F.FLOORS, WALLS: F.WALLS, art, paths: I.paths }
})
await browser.close(); await server.close()
const q = v => JSON.stringify(v ?? ''), f = v => { const t = String(+(+v).toFixed(4)); return /[.e]/.test(t) ? t : t + '.' }, hex = c => '0x' + c.slice(1), table = (name, type, rows) => `pub static ${name}: [${type}; ${rows.length}] = [\n${rows.map(r => '    ' + r + ',').join('\n')}\n];\n`
let o = `//! Shops to let and everything one can furnish them with. Made by tools/shops.mjs.

pub struct Furniture {
    pub id: &'static str,
    pub kind: &'static str,
    pub name: &'static str,
    pub price: u32,
    pub size: [f32; 2],
    pub charm: f32,
    pub desc: &'static str,
    /// How many goods it holds.
    pub room: u32,
    /// How high on the wall it hangs, or below zero for things that stand.
    pub on_wall: f32,
    pub high: f32,
    pub top: f32,
    pub lamp: f32,
    pub fire: f32,
    pub hang: bool,
    pub flat: bool,
    pub small: bool,
    pub back: bool,
    pub step: bool,
    /// What one can do at it.
    pub what: &'static str,
}
pub struct Lot {
    pub id: &'static str,
    pub city: &'static str,
    pub place: &'static str,
    pub hall: bool,
    pub x: f32,
    pub z: f32,
    pub ry: f32,
    pub a: f32,
    pub b: f32,
    pub y: f32,
    pub rent: u32,
    pub deposit: u32,
    pub door: [f32; 2],
    pub out: [f32; 2],
}
pub struct Plan {
    pub id: &'static str,
    pub name: &'static str,
    pub wood: usize,
    pub cloth: usize,
    pub floor: &'static str,
    pub wall: &'static str,
    /// For a room of a certain size: what, where, which way and how high.
    #[allow(clippy::type_complexity)]
    pub list: &'static [(f32, f32, &'static [(&'static str, f32, f32, f32, f32)])],
}
`
o += table('FURNITURE', 'Furniture', Object.entries(D.F).map(([id, v]) => `Furniture { id: ${q(id)}, kind: ${q(v.kind)}, name: ${q(v.name)}, price: ${v.price}, size: [${v.size.map(f)}], charm: ${f(v.charm ?? 0)}, desc: ${q(v.desc)}, room: ${v.room ?? 0}, on_wall: ${f(v.wall ?? -1)}, high: ${f(v.high ?? 0)}, top: ${f(v.top ?? 0)}, lamp: ${f(v.lamp ?? -1)}, fire: ${f(typeof v.fire === 'number' ? v.fire : -1)}, hang: ${!!v.hang}, flat: ${!!v.flat}, small: ${!!v.small}, back: ${!!v.back}, step: ${!!v.step}, what: ${q(v.use)} }`))
o += `/// What to lay on the floor: id, name, price, charm.\n` + table('FLOORS', '(&str, &str, u32, f32)', Object.entries(D.FLOORS).map(([k, v]) => `(${q(k)}, ${q(v.name)}, ${v.price}, ${f(v.charm ?? 0)})`)) + table('WALLS', '(&str, &str, u32, f32)', Object.entries(D.WALLS).map(([k, v]) => `(${q(k)}, ${q(v.name)}, ${v.price}, ${f(v.charm ?? 0)})`))
o += table('CLOTHS', '(&str, u32)', D.CLOTHS.map(c => `(${q(c.name)}, ${hex(c.c)})`)) + table('WOODS', '(&str, u32)', D.WOODS.map(c => `(${q(c.name)}, ${hex(c.b)})`)) + table('KINDS', '(&str, &str)', D.KINDS.map(k => `(${q(k[0])}, ${q(k[1])})`))
o += table('PLANS', 'Plan', Object.entries(D.plans).map(([k, p]) => `Plan { id: ${q(k)}, name: ${q(p.name)}, wood: ${p.wood}, cloth: ${p.cloth}, floor: ${q(p.floor)}, wall: ${q(p.wall)}, list: &[${p.list.map(s => `(${f(s.a)}, ${f(s.b)}, &[${s.l.map(i => `(${q(i[0])}, ${f(i[1])}, ${f(i[2])}, ${f(i[3] ?? 0)}, ${f(i[4] ?? -1)})`).join(', ')}])`).join(', ')}] }`))
o += table('LOTS', 'Lot', D.lots.map(L => `Lot { id: ${q(L.id)}, city: ${q(L.city)}, place: ${q(L.name)}, hall: ${L.hall}, x: ${f(L.x)}, z: ${f(L.z)}, ry: ${f(L.ry)}, a: ${f(L.a)}, b: ${f(L.b)}, y: ${f(L.y)}, rent: ${L.rent}, deposit: ${L.deposit}, door: [${L.door.map(f)}], out: [${L.out.map(f)}] }`))
writeFileSync('game/src/play/furniture.rs', o)
const row = ([k, v]) => `    (${q(k)}, ${q(v)}),`
writeFileSync('game/src/play/icons.rs', `//! Small pictures. Made by tools/shops.mjs from the first game's icons.

/// A line drawing on a grid of 32 by 32.
pub fn line(name: &str) -> &'static str {
    LINES.iter().find(|l| l.0 == name).map_or(LINES[0].1, |l| l.1)
}
/// A picture of some goods, on a grid of 38 by 38. \`{c}\` stands for its colour.
pub fn art(kind: &str, big: bool) -> &'static str {
    let of = |k: &str| ART.iter().find(|l| l.0 == k).map(|l| l.1);
    big.then(|| of(&format!("{kind}+"))).flatten().or_else(|| of(kind)).or_else(|| of("gem")).unwrap_or("")
}
${table('LINES', '(&str, &str)', Object.entries(D.paths).map(e => row(e).trim().slice(0, -1)))}${table('ART', '(&str, &str)', Object.entries(D.art).filter(([k, v]) => !k.endsWith('+') || v !== D.art[k.slice(0, -1)]).map(e => row(e).trim().slice(0, -1)))}`)
console.log(D.lots.length, 'shops,', Object.keys(D.F).length, 'pieces of furniture,', Object.keys(D.paths).length, 'icons,', Object.keys(D.art).length / 2, 'pictures', D.sizes)
