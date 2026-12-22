/**
 * Röktest: startar det byggda spelet i Chrome och låter varje klass använda
 * alla sina förmågor mot varje monstertyp. Faller vid minsta undantag.
 *
 *   npm run build && npm test
 *   CHROME=/sökväg/till/chrome npm test
 */
import { chromium } from 'playwright-core'
import { preview } from 'vite'

const server = await preview({ preview: { port: 4179, strictPort: true }, logLevel: 'error' })
const browser = await chromium.launch({ ...(process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: 'chrome' }), args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
const page = await browser.newPage({ viewport: { width: 480, height: 270 } }), errors = []
page.on('pageerror', e => errors.push(e.message))
await page.goto('http://localhost:4179/#debug')
await page.waitForFunction(() => window.eldoria && !document.querySelector('#start').hidden, null, { timeout: 120000 })

const report = await page.evaluate(() => {
  const { G, s, UI, step } = window.eldoria, p = G.player, lines = []
  G.manual = true; document.querySelector('#start button').click(); s.exp = 9000
  for (const cls of ['swordsman', 'knight', 'hunter', 'mage', 'alchemist']) {
    UI.close(); document.querySelector('#veil').hidden = true; G.paused = false; s.cls = cls; p.setClass(cls); G.hud.refreshSkills()
    for (const type of [...new Set(G.enemies.map(e => e.type ?? 'dragon'))]) {
      const foe = G.enemies.find(e => (e.type ?? 'dragon') === type && !e.dead); if (!foe) continue
      p.life = p.max; p.alive = true; p.place(foe.pos.x + 5, foe.pos.z); G.god = true
      for (const k of ['lmb', 'rmb', 'z', 'x', 'c', 'q', 'shift', 'lmb']) { G.input.yaw = Math.atan2(p.pos.x - foe.pos.x, p.pos.z - foe.pos.z); p.res = p.cls.res.max; p.cd = {}; p.action = null; p.press(k); step(1 / 20, 9); p.release(k); step(1 / 20, 14) }
    }
    lines.push(`${cls}: ok`)
  }
  for (const n of ['menu', 'bag', 'board', 'map', 'party', 'guild', 'character', 'kitchen', 'knight']) { UI[n](); UI.close() }
  const city = G.enemies.filter(e => !e.dragon && !e.dead && Math.abs(e.pos.x) < 22 && e.pos.z > -76 && e.pos.z < 44).length
  lines.push(`monsters inside Lightholm: ${city}`); return { lines, city }
})
console.log(report.lines.join('\n'))
await browser.close(); await server.close()
if (errors.length || report.city) { console.error([...new Set(errors)].join('\n') || 'Monsters in town!'); process.exit(1) }
console.log('All good.'); process.exit(0)
