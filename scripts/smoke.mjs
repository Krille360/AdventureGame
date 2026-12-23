/**
 * Röktest: startar det byggda spelet i Chrome, använder varje klass alla
 * förmågor, öppnar alla menyer och butiker, besöker alla länder och prövar vakter,
 * sprint, arena och delad skärm. Faller vid minsta undantag.
 *
 *   npm run build && npm test
 *   CHROME=/sökväg/till/chrome npm test
 */
import { chromium } from 'playwright-core'
import { preview } from 'vite'

const server = await preview({ preview: { port: 4179, strictPort: true }, logLevel: 'error' })
const browser = await chromium.launch({ ...(process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: 'chrome' }), args: ['--no-sandbox', '--autoplay-policy=no-user-gesture-required', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 480, height: 270 } }), errors = []
page.on('pageerror', e => errors.push(e.message))
await page.goto('http://localhost:4179/#debug')
await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 120000 })

const report = await page.evaluate(async () => {
  const { G, s, UI, step, library, learn, duel, toggleBuddy, law, map, lairs, catalogue } = window.eldoria, p = G.player, lines = [], bad = []
  G.manual = true; document.querySelector('#start button').click(); s.exp = 30000; s.gold = 1e5
  for (const cls of ['swordsman', 'knight', 'hunter', 'mage', 'alchemist']) {
    document.querySelector('#veil').hidden = true; G.paused = false; s.cls = cls; for (const e of library[cls]) if (!(s.learned[cls] ??= []).includes(e.id)) learn(e); p.setClass(cls); G.hud.refreshSkills(); G.god = true
    const foes = [...new Set(lairs.list.map(r => r.type)), 'dragon']
    library[cls].filter(e => e.slots.length).concat({ id: cls + '.lmb', slots: ['lmb'] }).forEach((e, i) => {
      const t = foes[(i + cls.length) % foes.length], k = e.slots[0]; let foe = G.enemies.find(q => q.dragon && !q.dead); if (t !== 'dragon' || !foe) { const den = lairs.list.find(r => r.type === t && !r.gone && !(r.until > G.time) && !r.e?.dead); if (!den) return; p.place(den.x + 5, den.z); G.arrive(); foe = den.e } if (!foe || foe.dead) { bad.push(`no ${t} to fight`); return }; if (k !== 'lmb') { s.slots[cls] = { [k]: e.id }; G.refit() }
      p.life = p.max; p.alive = true; p.place(foe.pos.x + 5, foe.pos.z); G.input.yaw = Math.atan2(p.pos.x - foe.pos.x, p.pos.z - foe.pos.z); p.res = p.cls.res.max; p.cd = {}; p.action = null; step(1 / 20, 4); p.press(k); step(1 / 20, 9); p.release(k); step(1 / 20, 50)
    })
    // undanmanövern, både som nybörjare och senare
    const xp = s.exp; for (const e of [0, xp]) { s.exp = e; G.refit(); p.place(0, 90); G.input.yaw = 0; step(1 / 20, 8); const x = p.pos.x, z = p.pos.z; p.cd = {}; p.res = p.cls.res.max; p.action = null; p.stun = 0; p.press('dodge'); step(1 / 20, 8); if (Math.hypot(p.pos.x - x, p.pos.z - z) < 1.5) bad.push(`${cls} cannot dodge`) } G.refit()
    lines.push(`${cls}: ${library[cls].length} skills`)
  }
  for (const n of ['menu', 'bag', 'journal', 'map', 'party', 'questBoard', 'character', 'kitchen', 'story', 'knight', 'guard']) { UI[n](); if (!UI.isOpen()) bad.push(n); UI.close() }
  for (const n of ['reception', 'tomes', 'potions', 'weapons', 'armour', 'inn', 'stable', 'trainer', 'arena']) { UI.shop(n); if (!UI.isOpen()) bad.push(n); UI.close() }
  UI.menu(); UI.bag(); UI.character(); UI.back(); if (document.querySelector('#sheet h2').textContent !== 'Bag') bad.push('back button'); UI.close(); lines.push('menus and shops: ok')
  const { sounds, voices } = catalogue
  // all musik och alla ljud, med ljudet igång på riktigt
  const A = G.audio, M = G.music; A.start(); await A.ctx.resume(); if (A.ctx.state !== 'running') bad.push('audio did not start')
  for (const mode of ['town', 'wild', 'night', 'guild', 'peak', 'dragon', 'battle', 'elf', 'beast', 'coast']) { M.mode = mode; M.want = null; M.step = 0; for (let i = 0; i < 192; i++) { M.next = A.ctx.currentTime + .3; try { M.update(mode) } catch (e) { bad.push(`music ${mode}: ${e.message}`); break } } await new Promise(r => setTimeout(r, 60)) }
  for (const n of sounds) try { A.play(n, p.pos) } catch (e) { bad.push(`sound ${n}: ${e.message}`) }
  for (const [v, m] of voices) try { A.voice(v, m, p.pos) } catch (e) { bad.push(`voice ${v} ${m}: ${e.message}`) }
  lines.push(`music and ${sounds.length + voices.length} sounds: ok`)
  // en stadsbo blir slagen: vakterna ska reagera
  p.setClass('swordsman'); p.place(3, 60); G.arrive(); G.input.yaw = 0; step(1 / 20, 20); const v = G.folk.find(f => f.walk && f.role !== 'guard'); v.pos.set(3, 1.2, 58); step(1 / 20, 2); p.press('lmb'); step(1 / 20, 60); if (!law.wanted.has(p) || !G.folk.some(g => g.role === 'guard' && g.foe === p)) bad.push('guards ignore crime'); if (!(law.owed('empire') > 0)) bad.push('no bounty')
  // lämnar man staden ger de upp, och en liten skuld väcker dem inte igen
  p.place(300, 20); step(1 / 10, 430); if (law.wanted.size) bad.push('still wanted far away'); p.place(3, 92); G.arrive(); step(1 / 10, 60); if (law.wanted.size) bad.push('guards attack over a small debt'); s.debts.empire = 300; step(1 / 10, 60); if (!law.wanted.size) bad.push('guards forget a large debt'); law.wanted.clear(); s.debts = {}; lines.push('guards: ok')
  // länderna: folk, vakter, butiker, härskare och egna lagar
  for (const c of map.seats) {
    p.life = p.max; p.alive = true; p.place(c.x + 2, c.z + c.r - 12); G.arrive(); step(1 / 20, 30); if (law.here !== c.id) bad.push(`${c.name} lies in ${law.here}`)
    const F = G.folk.filter(f => f.realm === c.id); if (F.length < 20 || !F.some(f => f.role === 'guard')) bad.push(`${c.name} is empty`)
    for (const k of F.filter(f => f.keeper)) { UI.shop(k.shop, k); if (!UI.isOpen()) bad.push(`${c.name} ${k.shop}`); UI.close() } const king = F.find(f => f.ruler); UI.talk(king); if (!s.met.includes(c.id)) bad.push(`${c.name} ruler`); UI.close()
    G.onAssault(p, F.find(f => f.walk && f.role !== 'guard'), 10); step(1 / 20, 40); if (law.where !== c.id || !law.owed(c.id) || law.owed('empire')) bad.push(`law in ${c.name}`); if (!G.folk.some(g => g.role === 'guard' && g.foe === p)) bad.push(`guards of ${c.name} ignore crime`); law.wanted.clear(); s.debts = {}
  }
  p.place(0, 60); G.arrive(); step(1 / 10, 20); if (G.folk.some(f => f.realm !== 'empire') || G.enemies.length > 80) bad.push('far away creatures are not put away'); lines.push('four countries: ok')
  // gång, sprint och knappar
  const pace = keys => { p.place(0, 90); p.immune = 0; G.input.yaw = 0; step(1 / 20, 10); G.input.keys.clear(); keys.forEach(k => G.input.keys.add(k)); step(1 / 20, 40); G.input.keys.clear(); return p.speed }, walk = pace(['KeyW']), run = pace(['KeyW', 'ShiftLeft']); if (!(walk > 4 && walk < 6.5 && run > walk * 1.5)) bad.push(`walk ${walk} run ${run}`); lines.push(`walk ${walk.toFixed(1)} m/s, sprint ${run.toFixed(1)} m/s`)
  const share = { land: 0 }; for (let x = -1820; x < 1820; x += 20) for (let z = -1820; z < 1820; z += 20) if (map.shore(x, z) > 0) { share.land++; const id = map.realmAt(x, z); share[id] = (share[id] ?? 0) + 1 } const e = share.empire / share.land; if (Math.abs(e - .75) > .02 || !(share.elf > share.beast && share.beast > share.human)) bad.push('country sizes'); lines.push(`empire ${(e * 100).toFixed(0)} % of the land`)
  duel(0); step(1 / 20, 60); G.fighters.filter(f => f.duel != null).forEach(f => { f.leave = 0 }); G.duel = null; toggleBuddy('hunter'); G.buddy.place(40, 60); step(1 / 20, 20); if (!G.split) bad.push('split screen'); toggleBuddy(); lines.push('arena and split screen: ok')
  let wet = 0; for (const [a, b, c, d] of map.roads) for (let t = 0; t <= 1; t += .02) if (map.height(a + (c - a) * t, b + (d - b) * t) < map.WATER + .4) wet++; if (wet) bad.push(`${wet} road points under water`); lines.push(`roads under water: ${wet}`)
  const city = lairs.list.filter(r => map.isSafe(r.e?.pos ?? r)).length; if (city) bad.push(`${city} monsters in towns`); lines.push(`monsters inside towns: ${city} of ${lairs.list.length}`); return { lines, bad }
})
console.log(report.lines.join('\n'))
await browser.close(); await server.close()
if (errors.length || report.bad.length) { console.error([...new Set(errors), ...report.bad].join('\n')); process.exit(1) }
console.log('All good.'); process.exit(0)
