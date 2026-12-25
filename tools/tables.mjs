/** Carries the tables of the first game over to Rust: monsters, where they live, classes, skills, goods, recipes and quests.
 *
 *    JS=/path/to/a/checkout/of/eldoria-3 node tools/tables.mjs */
import { createRequire } from 'node:module'
import { writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
const JS = process.env.JS ?? '../adventuregame', need = createRequire(JS + '/package.json'), { createServer } = await import(pathToFileURL(need.resolve('vite'))), { chromium } = need('playwright-core')
const spy = { name: 'spy', enforce: 'pre', transform(code, id) {
  if (id.endsWith('/systems/quests.js')) return code + '\nexport { hunts as __hunts }'
  if (id.endsWith('/actors/enemies.js')) return code + '\nexport { wits as __wits }'
  if (id.endsWith('/combat/classes.js')) return code + '\nexport { brews as __brews }'
} }
const server = await createServer({ root: JS, plugins: [spy], server: { port: 4192, strictPort: true }, cacheDir: '/tmp/spy3', logLevel: 'error' }); await server.listen()
const browser = await chromium.launch({ executablePath: process.env.CHROME ?? '/opt/pw-browsers/chromium', args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 320, height: 180 } }); page.on('pageerror', e => { console.error(e); process.exit(1) })
await page.goto('http://localhost:4192/#debug'); await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 200000 })
const D = JSON.parse(await page.evaluate(async () => {
  const im = p => import('/src/' + p), [E, W, C, B, G2, I, Q, K, U, De, M, L] = await Promise.all(['actors/enemies.js', 'actors/wildlife.js', 'combat/classes.js', 'combat/book.js', 'core/gear.js', 'systems/goods.js', 'systems/quests.js', 'systems/craft.js', 'systems/umbrella.js', 'world/depths.js', 'world/map.js', 'core/state.js'].map(im))
  const { G } = window.eldoria; G.manual = true; const data = o => Object.fromEntries(Object.entries(o).filter(([, v]) => typeof v !== 'function')), skill = s => data({ name: s.name, icon: s.icon, cost: s.cost, cd: s.cd, desc: s.desc, support: s.support, ult: s.ult, instant: s.instant, passive: s.passive })
  return JSON.stringify({
    types: Object.entries(E.types).map(([id, t]) => ({ id, ...data(t), wit: E.__wits[id] ?? 1 })), lairs: E.lairs.list.map(r => ({ ...data(r), e: 0, extra: { ...r.extra, camp: r.extra?.camp?.id } })), herds: W.herds.list.map(r => ({ ...data(r), e: 0 })),
    classes: C.order.map(id => { const c = C.classes[id]; return { id, ...data({ ...c, skills: 0 }), basic: skill(c.skills.lmb), dodge: skill(c.skills.dodge) } }), library: C.order.flatMap(id => B.library[id].map(e => ({ ...data(e), skill: skill(e.skill), brew: e.brew?.id }))),
    gear: { COST: G2.COST, LEVEL: G2.LEVEL, ORE: G2.ORE, weapons: G2.weapons, armours: G2.armours, DR: G2.DR, HP: G2.HP, SCALES: G2.SCALES, steel: G2.COST.map((_, t) => G2.weaponPower('knight', t)), focus: G2.COST.map((_, t) => G2.weaponPower('mage', t)), LOOK: G2.LOOK }, crafts: L.crafts,
    items: Object.entries(I.items).filter(([k]) => !k.includes('~') && !/^[wa]\./.test(k)).map(([id, i]) => ({ id, ...data(i), use: !!i.use })), fish: Object.entries(I.FISH), jobs: Q.jobs, hunts: Q.__hunts, brews: K.BREWS, dishes: K.DISHES, umbrellas: Object.entries(U.UMBRELLAS), dungeons: De.DUNGEONS, hard: De.HARD, ores: De.ORES, chests: M.chests, realms: M.realms, seats: M.seats.map(s => ({ ...s })), hollow: M.HOLLOW })
}))
await browser.close(); await server.close(); if (process.env.PEEK) writeFileSync(process.env.PEEK, JSON.stringify(D))
const f = v => { const s = String(+(+(v ?? 0)).toFixed(4)); return /[.e]/.test(s) ? s : s + '.' }, q = v => JSON.stringify(v ?? ''), c = v => typeof v === 'string' && v[0] === '#' ? '0x' + v.slice(1) : '0', b = v => String(!!v), int = v => String(Math.round(v ?? 0))
let out = '// Written by tools/tables.mjs. Change the numbers there, not here.\nuse crate::kinds::*;\n\n'
const list = (name, type, L, row) => { out += `pub static ${name}: [${type}; ${L.length}] = [\n${L.map(o => '    ' + row(o)).join('\n')}\n];\n` }
const attack = a => `Attack { clip: ${q(a.clip)}, id: ${q(a.id ?? a.clip)}, speed: ${f(a.speed ?? 1)}, range: ${f(a.range)}, min: ${f(a.min)}, reach: ${f(a.reach)}, half: ${f(a.half)}, dmg: ${f(a.dmg)}, dur: ${f(a.dur)}, hit: ${f(a.hit)}, cd: ${f(a.cd)}, kb: ${f(a.kb)}, lunge: ${f(a.lunge)}, shock: ${f(a.shock === true ? -1 : a.shock)}, ranged: ${q(a.ranged)}, chain: ${q(a.chain)}, fan: ${int(a.fan ?? 1)}, brood: (${q(a.brood?.[0])}, ${int(a.brood?.[1])}), leap: ${b(a.leap)}, whirl: ${b(a.whirl)}, warn: ${b(a.warn)}, jumpable: ${b(a.jumpable)} }`
list('TYPES', 'Kind', D.types, t => `Kind { id: ${q(t.id)}, name: ${q(t.name)}, rank: ${q(t.rank)}, stance: ${q(t.stance)}, max: ${f(t.max)}, r: ${f(t.r)}, speed: ${f(t.speed)}, sight: ${f(t.sight)}, xp: ${int(t.xp)}, gold: ${int(t.gold)}, voice: ${q(t.voice)}, size: ${f(t.size ?? 1)}, blood: ${c(t.blood ?? '#8c3a3a')}, yields: &[${(t.yields ?? []).map(y => `(${q(y[0])}, ${y[1]}, ${y[2]})`).join(', ')}], weight: ${f(t.weight ?? 1)}, armor: ${f(t.armor)}, circle: ${f(t.circle)}, keep: ${f(t.keep)}, stride: ${f(t.stride ?? 1)}, blade: [${f(t.blade?.[0])}, ${f(t.blade?.[1])}], boss: ${b(t.boss)}, leader: ${b(t.leader)}, wit: ${t.wit}, attacks: &[${t.attacks.map(attack).join(', ')}] },`)
// Append new lairs so old server keys keep their meaning.
for (const [x, z, type] of [
  [-1700, 1580, "slime"],
  [-1580, 1430, "slime"],
  [-1440, 1610, "goblin"],
  [-1600, 1730, "goblin"],
  [-1390, 1480, "wolf"],
  [-1770, 1520, "wolf"],
  [-1510, 1820, "bandit"],
  [-1640, 1280, "wolf"],
  [-1300, 1740, "wolf"],
  [-1550, 2020, "golem"],
  [-1810, 1910, "golem"],
  [-1870, 1370, "orc"],
  [-2000, 1560, "orc"],
  [-2050, 1400, "wolf"],
  [-1670, 2150, "orc"],
  [-2100, 1820, "golem"],
  [-1400, 2250, "golem"],
  [-1180, 1990, "bandit"],
  [-1080, 1500, "bandit"],
  [-980, 1330, "wolf"],
  [-1210, 1320, "goblin"],
  [-2330, 1560, "golem"],
  [-1950, 2140, "wolf"],
  [-1050, 1820, "wolf"],
  [-1400, 1200, "goblin"],
  [-1180, 1640, "wolf"],
]) {
  for (const [dx, dz] of [[-8,-2],[0,5],[6,-3],[12,4]]) {
    D.lairs.push({ type, x: x + dx, z: z + dz, yaw: 0, extra: {}, boss: false })
  }
}
list('LAIRS', 'Lair', D.lairs, r => `Lair { kind: ${q(r.type)}, x: ${f(r.x)}, z: ${f(r.z)}, yaw: ${f(r.yaw)}, camp: ${q(r.extra.camp)}, tier: ${int(r.extra.tier)}, post: ${q(r.extra.post)}, facing: ${f(r.extra.facing)}, boss: ${b(r.boss)}, name: ${q(r.extra.name)} },`)
list('HERDS', '(&str, f32, f32)', D.herds, r => `(${q(r.name)}, ${f(r.x)}, ${f(r.z)}),`)
const sk = s => `Skill { name: ${q(s.name)}, icon: ${q(s.icon)}, cost: ${f(s.cost)}, cd: ${f(s.cd)}, desc: ${q(s.desc)}, support: ${b(s.support)}, ult: ${b(s.ult)}, instant: ${b(s.instant)}, passive: ${b(s.passive)} }`
Object.assign(D.classes.find(c => c.id === 'knight').dodge, {
  name: 'Bastion', icon: 'shield', cd: 20,
  desc: 'Brace for 7 seconds. Hold your shield high and take 80% less damage from every direction.'
})
list('CLASSES', 'ClassDef', D.classes, k => `ClassDef { id: ${q(k.id)}, name: ${q(k.name)}, tagline: ${q(k.tagline)}, role: ${q(k.role)}, difficulty: ${int(k.difficulty)}, about: ${q(k.about)}, hp: ${f(k.hp)}, speed: ${f(k.speed)}, stance: ${q(k.stance)}, blade: [${f(k.blade?.[0])}, ${f(k.blade?.[1])}], trail: ${c(k.trail)}, armor: ${f(k.armor)}, sturdy: ${b(k.sturdy)}, guard_walk: ${f(k.guardWalk ?? .4)}, res: ${q(k.res.name)}, res_colour: ${c(k.res.color)}, res_max: ${f(k.res.max)}, res_start: ${f(k.res.start ?? -1)}, regen: ${f(k.res.regen)}, rest: ${f(k.res.rest ?? 1)}, basic: ${sk(k.basic)}, dodge: ${sk(k.dodge)}, craft: ${q(D.crafts[k.id])}, weapons: &[${D.gear.weapons[k.id].map(q).join(', ')}], armours: &[${D.gear.armours[k.id].map(q).join(', ')}] },`)
list('LIBRARY', 'Tome', D.library, e => `Tome { id: ${q(e.id)}, k: ${q(e.k)}, cls: ${q(e.cls)}, skill: ${sk(e.skill)}, slots: &[${e.slots.map(q).join(', ')}], brew: ${q(e.brew)}, master: ${q(e.master)}, gold: ${int(e.need.gold)}, lv: ${int(e.need.lv)}, prac: ${int(e.need.prac)} },`)
const g = D.gear; for (const [n, t] of [['COST', 'u32'], ['LEVEL', 'u32'], ['SCALES', 'u32']]) list(n, t, g[n], v => int(v) + ','); for (const n of ['DR', 'HP']) list(n, 'f32', g[n], v => f(v) + ','); list('STEEL', 'f32', g.steel, v => f(v) + ','); list('FOCUS', 'f32', g.focus, v => f(v) + ','); list('ORE', '&str', g.ORE, v => q(v) + ',')
const need_ = n => `&[${Object.entries(n).map(([k, v]) => `(${q(k)}, ${v})`).join(', ')}]`, buff = v => `(${q(v?.[0])}, ${f(v?.[1])})`
list('ITEMS', 'Item', D.items, i => `Item { id: ${q(i.id)}, name: ${q(i.name)}, kind: ${q(i.kind)}, colour: ${c(i.color)}, desc: ${q(i.desc)}, price: ${int(i.price)}, sell: ${int(i.sell)}, heal: ${f(i.heal)}, food: ${f(i.food)}, drink: ${f(i.drink)}, buff: ${buff(i.buff)}, also: ${buff(i.also)}, raw: ${b(i.raw)}, cook: ${q(i.cook)}, fish: ${b(i.fish)}, uses: ${b(i.use)}, heals: ${b(i.heals)}, big: ${b(i.big)}, lv: ${int(i.lv)} },`)
list('FISH', '(&str, f32, f32, u32)', D.fish, ([id, v]) => `(${q(id)}, ${f(v[3])}, ${f(v[4])}, ${v[5]}),`)
list('JOBS', 'Job', D.jobs, j => `Job { id: ${j.id}, title: ${q(j.title)}, npc: ${q(j.npc)}, text: ${q(j.text)}, action: ${q(j.action)}, key: ${q(j.key)}, n: ${j.n}, gold: ${int(j.gold)}, rank: ${q(j.rank)}, lv: ${j.lv}, k: ${f(j.k)} },`)
list('HUNTS', '(&str, &str, u32, &str, u32, &str, &str)', D.hunts, h => `(${q(h[0])}, ${q(h[1])}, ${h[2]}, ${q(h[4])}, ${h[5]}, ${q(h[6])}, ${q(h[7])}),`)
list('BREWS', 'Recipe', D.brews, r => `Recipe { id: ${q(r.id)}, need: ${need_(r.need)}, lv: ${r.lv}, n: ${r.n}, simple: false },`); list('DISHES', 'Recipe', D.dishes, r => `Recipe { id: ${q(r.id)}, need: ${need_(r.need)}, lv: 0, n: ${r.n ?? 1}, simple: ${b(r.simple)} },`)
list('UMBRELLAS', '(&str, &str, u32, u32, u32, &str, &str)', D.umbrellas, ([id, u]) => `(${q(id)}, ${q(u.name)}, ${u.price}, ${c(u.paper)}, ${c(u.ring)}, ${q(u.mark)}, ${q(u.desc)}),`)
writeFileSync('lore/src/data.rs', out); console.log(out.length, D.lairs.length, D.herds.length); process.exit(0)
