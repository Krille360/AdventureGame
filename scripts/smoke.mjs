/**
 * Röktest: startar det byggda spelet i Chrome, använder varje klass alla
 * förmågor, öppnar alla menyer och butiker, och prövar vakter, arena och
 * delad skärm. Faller vid minsta undantag.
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
  const { G, s, UI, step, library, learn, duel, toggleBuddy, law, map, catalogue } = window.eldoria, p = G.player, lines = [], bad = []
  G.manual = true; document.querySelector('#start button').click(); s.exp = 30000; s.gold = 1e5
  for (const cls of ['swordsman', 'knight', 'hunter', 'mage', 'alchemist']) {
    document.querySelector('#veil').hidden = true; G.paused = false; s.cls = cls; for (const e of library[cls]) if (!(s.learned[cls] ??= []).includes(e.id)) learn(e); p.setClass(cls); G.hud.refreshSkills(); G.god = true
    const foes = [...new Set(G.enemies.map(e => e.type ?? 'dragon'))].map(t => G.enemies.find(e => (e.type ?? 'dragon') === t && !e.dead)).filter(Boolean)
    library[cls].filter(e => e.slots.length).concat({ id: cls + '.lmb', slots: ['lmb'] }).forEach((e, i) => {
      const foe = foes[i % foes.length], k = e.slots[0]; if (foe.dead) return; if (k !== 'lmb') { s.slots[cls] = { [k]: e.id }; G.refit() }
      p.life = p.max; p.alive = true; p.place(foe.pos.x + 5, foe.pos.z); G.input.yaw = Math.atan2(p.pos.x - foe.pos.x, p.pos.z - foe.pos.z); p.res = p.cls.res.max; p.cd = {}; p.action = null; step(1 / 20, 4); p.press(k); step(1 / 20, 9); p.release(k); step(1 / 20, 50)
    }); lines.push(`${cls}: ${library[cls].length} skills`)
  }
  for (const n of ['menu', 'bag', 'journal', 'map', 'party', 'questBoard', 'character', 'kitchen', 'story', 'knight', 'guard']) { UI[n](); if (!UI.isOpen()) bad.push(n); UI.close() }
  for (const n of ['reception', 'tomes', 'potions', 'weapons', 'armour', 'inn', 'stable', 'trainer', 'arena']) { UI.shop(n); if (!UI.isOpen()) bad.push(n); UI.close() }
  UI.menu(); UI.bag(); UI.character(); UI.back(); if (document.querySelector('#sheet h2').textContent !== 'Bag') bad.push('back button'); UI.close(); lines.push('menus and shops: ok')
  const { sounds, voices } = catalogue
  // all musik och alla ljud, med ljudet igång på riktigt
  const A = G.audio, M = G.music; A.start(); await A.ctx.resume(); if (A.ctx.state !== 'running') bad.push('audio did not start')
  for (const mode of ['town', 'wild', 'night', 'guild', 'peak', 'dragon', 'battle']) { M.mode = mode; M.want = null; M.step = 0; for (let i = 0; i < 192; i++) { M.next = A.ctx.currentTime + .3; try { M.update(mode) } catch (e) { bad.push(`music ${mode}: ${e.message}`); break } } await new Promise(r => setTimeout(r, 60)) }
  for (const n of sounds) try { A.play(n, p.pos) } catch (e) { bad.push(`sound ${n}: ${e.message}`) }
  for (const [v, m] of voices) try { A.voice(v, m, p.pos) } catch (e) { bad.push(`voice ${v} ${m}: ${e.message}`) }
  lines.push(`music and ${sounds.length + voices.length} sounds: ok`)
  // en stadsbo blir slagen: vakterna ska reagera
  p.setClass('swordsman'); p.place(3, 60); G.input.yaw = 0; step(1 / 20, 20); const v = G.folk.find(f => f.walk && f.role !== 'guard'); v.pos.set(3, 1.2, 58); step(1 / 20, 2); p.press('lmb'); step(1 / 20, 60); if (!law.wanted.has(p) || !G.folk.some(g => g.role === 'guard' && g.foe === p)) bad.push('guards ignore crime'); law.wanted.clear(); s.bounty = 0; lines.push('guards: ok')
  duel(0); step(1 / 20, 60); G.fighters.filter(f => f.duel != null).forEach(f => { f.leave = 0 }); G.duel = null; toggleBuddy('hunter'); G.buddy.place(40, 60); step(1 / 20, 20); if (!G.split) bad.push('split screen'); toggleBuddy(); lines.push('arena and split screen: ok')
  let wet = 0; for (const [a, b, c, d] of map.roads) for (let t = 0; t <= 1; t += .01) if (map.height(a + (c - a) * t, b + (d - b) * t) < map.WATER + .4) wet++; if (wet) bad.push(`${wet} road points under water`); lines.push(`roads under water: ${wet}`)
  const city = G.enemies.filter(e => !e.dragon && !e.dead && map.inCity(e.pos.x, e.pos.z)).length; if (city) bad.push(`${city} monsters in town`); lines.push(`monsters inside Lightholm: ${city}`); return { lines, bad }
})
console.log(report.lines.join('\n'))
await browser.close(); await server.close()
if (errors.length || report.bad.length) { console.error([...new Set(errors), ...report.bad].join('\n')); process.exit(1) }
console.log('All good.'); process.exit(0)
