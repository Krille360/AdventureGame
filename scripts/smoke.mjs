/**
 * Röktest: startar det byggda spelet i Chrome, använder varje klass alla
 * förmågor, öppnar alla menyer och butiker, besöker alla städer, går genom alla
 * slott och prövar vakter, sprint, arena och delad skärm. Faller vid minsta undantag.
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
  const { G, s, UI, step, library, learn, duel, toggleBuddy, law, map, lairs, nav, catalogue } = window.eldoria, p = G.player, lines = [], bad = []
  G.manual = true; document.querySelector('#start button').click(); s.exp = 30000; s.gold = 1e5
  for (const cls of ['swordsman', 'knight', 'hunter', 'mage', 'alchemist', 'smith']) {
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
  for (const n of ['menu', 'bag', 'journal', 'map', 'party', 'questBoard', 'character', 'kitchen', 'story', 'knight', 'guard', 'stats']) { UI[n](); if (!UI.isOpen()) bad.push(n); UI.close() }
  for (const n of ['reception', 'tomes', 'potions', 'weapons', 'armour', 'inn', 'stable', 'trainer', 'arena']) { UI.shop(n); if (!UI.isOpen()) bad.push(n); UI.close() }
  UI.menu(); UI.bag(); UI.back(); if (document.querySelector('#sheet h2').textContent !== 'Paused') bad.push('back button'); UI.close(); UI.stats(); for (const t of ['character', 'bag', 'journal', 'party', 'map', 'stats']) { document.querySelector(`[data-tab=${t}]`).click(); if (UI.tab !== t) bad.push(`tab ${t}`) } const pts = document.querySelectorAll('.ab b')[0].textContent; document.querySelector('[data-a=str]').click(); if (+document.querySelectorAll('.ab b')[0].textContent !== +pts + 1) bad.push('ability points'); UI.close(); lines.push('menus and shops: ok')
  // inget vapen, ingen sköld och ingen mantel får gå in i kroppen, i någon rörelse
  const { person, brute, dressed, classes, Animator, clips, tangled } = window.eldoria.figures; let poses = 0
  for (const c in classes) for (const tier of [1, 6]) for (const o of [{}, { speed: 5.6 }, { speed: 9.6 }, { guard: 1 }, ...Object.keys(clips)]) {
    const clip = typeof o === 'string' ? o : null, rig = person(dressed({ kit: { cape: '#7c2f38', scarf: '#e0a030', helm: true } }, c, { w: tier, a: tier })), a = new Animator(rig, classes[c].stance), worst = {}; if (!rig.bones.scarfF) bad.push(`${c} has no scarf`)
    for (let i = 0; i < 30; i++) a.update(1 / 60, clip ? {} : o); if (clip) a.play(clip); for (let i = 0; i < (clip ? Math.min(120, clips[clip].dur * 60) : 60); i++) { a.update(1 / 60, clip ? {} : o); const t = tangled(rig); poses++; for (const k of ['weapon', 'shield', 'cape']) if (t[k] > (worst[k] ?? .07)) { worst[k] = t[k]; worst.at = t.at } }
    if (worst.at) bad.push(`${c} ${clip ?? JSON.stringify(o)}: ${worst.at} ${Math.max(worst.weapon ?? 0, worst.shield ?? 0, worst.cape ?? 0).toFixed(2)}`)
  }
  for (const [kind, stance] of [['orc', 'axe'], ['orcspear', 'spear'], ['general', 'axe'], ['goblin', 'axe'], ['chief', 'axe']]) for (const o of [{}, { speed: 6 }, 'chop', 'sweep', 'stab', 'hurl', 'leapslam', 'laugh']) {
    const rig = brute(kind), a = new Animator(rig, stance), clip = typeof o === 'string' ? o : null; let worst = .08, at; for (let i = 0; i < 30; i++) a.update(1 / 60, clip ? {} : o); if (clip) a.play(clip); for (let i = 0; i < 90; i++) { a.update(1 / 60, clip ? {} : o); const t = tangled(rig); poses++; if (t.weapon > worst) { worst = t.weapon; at = t.at } } if (at) bad.push(`${kind} ${clip ?? JSON.stringify(o)}: ${at} ${worst.toFixed(2)}`)
  } lines.push(`clothes and weapons clear of the body in ${poses} poses: ok`)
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
  p.place(420, 20); step(1 / 10, 430); if (law.wanted.size) bad.push('still wanted far away'); p.place(3, 146); G.arrive(); step(1 / 10, 60); if (law.wanted.size) bad.push('guards attack over a small debt'); s.debts.empire = 300; step(1 / 10, 60); if (!law.wanted.size) bad.push('guards forget a large debt'); law.wanted.clear(); s.debts = {}; lines.push('guards: ok')
  // städerna: folk, vakter, butiker, slott, härskare och egna lagar
  for (const c of map.seats) {
    p.life = p.max; p.alive = true; law.wanted.clear(); s.debts = {}; p.place(c.x + 2, c.z + c.r - 14); G.arrive(); step(1 / 20, 30); if (law.here !== c.realm) bad.push(`${c.name} lies in ${law.here}`)
    p.place(c.x + 2, c.z + 8); G.arrive(); step(1 / 20, 10); const F = G.folk.filter(f => f.realm === c.realm); if (new Set(F.map(f => f.look?.coat)).size < 5) bad.push(`everyone in ${c.name} looks the same`); if (F.length < 20 || !F.some(f => f.role === 'guard')) bad.push(`${c.name} is empty`)
    for (const k of F.filter(f => f.keeper)) { UI.shop(k.shop, k); if (!UI.isOpen()) bad.push(`${c.name} ${k.shop}`); UI.close() } const king = F.find(f => f.ruler === c.id); if (!king) bad.push(`${c.name} has no ruler`); else { UI.talk(king); if (!s.met.includes(c.id)) bad.push(`${c.name} ruler`); UI.close() }
    G.onAssault(p, F.find(f => f.walk && f.role !== 'guard'), 10); step(1 / 20, 40); if (law.where !== c.realm || !law.owed(c.realm)) bad.push(`law in ${c.name}`); if (!G.folk.some(g => g.role === 'guard' && g.foe === p)) bad.push(`guards of ${c.name} ignore crime`); law.wanted.clear(); s.debts = {}
  }
  // slotten: utan lov blir man jagad, med lov får man vara i fred, och man kan gå hela vägen till tronen
  const court = [['empire', 0, -157, 0, -238], ...map.seats.map(c => [c.id, c.x, c.z - c.core - 5, c.x, c.z - c.core - 22])]
  for (const [id, x, z, tx, tz] of court) {
    s.passes = {}; law.wanted.clear(); s.debts = {}; p.life = p.max; p.alive = true; const K = map.seatOf(id), inside = id === 'empire' ? [0, -165] : [K.x, map.rooms.find(q => q.court === id).z1 - 3]
    p.place(...inside); G.arrive(); step(1 / 20, 40); if (law.wanted.has(p)) bad.push(`${id}: no warning before the chase`); step(1 / 20, 80); if (!law.wanted.has(p)) bad.push(`${id}: trespassing is ignored`)
    s.passes[id] = true; law.wanted.clear(); s.debts = {}; p.life = p.max; p.alive = true; p.place(...inside); step(1 / 20, 160); if (law.wanted.has(p)) bad.push(`${id}: chased in spite of permission`)
    const w = { pos: p.pos }; p.place(x, z); let t = 0; for (; t < 60 && Math.hypot(p.pos.x - tx, p.pos.z - tz) > 1.6; t += .05) { nav.refresh(); const y = nav.steer(w, { x: tx, z: tz }, .05); map.move(p.pos, Math.sin(y) * .27, Math.cos(y) * .27, .36) } if (t >= 60) bad.push(`${id}: cannot walk to the throne, stuck at ${p.pos.x.toFixed(0)}, ${p.pos.z.toFixed(0)}`)
  } s.passes = {}; lines.push(`${map.seats.length + 1} cities and ${map.rooms.length} castle rooms: ok`)
  // ingen går igenom någon, alla går att prata med, och alla är olika
  { p.place(0, 60); G.arrive(); step(1 / 30, 20); const f = G.folk.filter(f => f.active && f.walk && f.role !== 'guard').sort((a, b) => Math.hypot(a.pos.x, a.pos.z - 60) - Math.hypot(b.pos.x, b.pos.z - 60))[0]; f.pause = 99; p.place(f.pos.x - 2.5, f.pos.z); let near = 9; for (let i = 0; i < 70; i++) { p.update(1 / 60, { x: 1, z: 0 }); step(1 / 60); near = Math.min(near, Math.hypot(p.pos.x - f.pos.x, p.pos.z - f.pos.z)) } if (near < .7) bad.push(`walked through a townsperson, ${near.toFixed(2)} m apart`)
    if (!p.rig.bones.gripR || !p.rig.bones.fingL && !p.rig.bones.gripL) bad.push('hands without fingers'); const said = new Set(), regard = {}
    for (const id of ['elf', 'beast']) { const c = map.seatOf(id); p.place(c.x, c.z + 12); G.arrive(); step(1 / 20, 10); const L = G.folk.filter(f => f.active && f.realm === id && f.walk && f.role !== 'guard'); regard[id] = L.map(f => window.eldoria.minds.regard(f)); for (const n of L.slice(0, 8)) { UI.chat(n); said.add(document.querySelector('.says').textContent); if (document.querySelectorAll('.opts button').length < 2) bad.push('conversation without answers'); UI.close() } if (regard[id].filter(r => r < -12).length < L.length * .35) bad.push(`${id} like humans too much`); if (!regard[id].some(r => r > 0)) bad.push(`no ${id} tolerates humans`) } if (said.size < 6) bad.push('everyone says the same')
    lines.push(`people: solid, ${said.size} different greetings, elves ${Math.min(...regard.elf).toFixed(0)} to ${Math.max(...regard.elf).toFixed(0)}, beastfolk ${Math.min(...regard.beast).toFixed(0)} to ${Math.max(...regard.beast).toFixed(0)}`) }
  // drakar: talar med den de tål, anfaller den som slår först
  { const d = G.enemies.find(e => e.dragon && e.index === 2); s.wyrms = { 2: { r: 60, met: 1 } }; p.place(d.pos.x + 14, d.pos.z); G.arrive(); step(1 / 30, 60); if (d.state !== 'parley') bad.push(`friendly dragon is in ${d.state}`); UI.wyrm(d); if (!document.querySelector('.says')) bad.push('dragon will not talk'); UI.close(); d.take(10, { src: p }); if (d.state !== 'fight') bad.push('dragon ignores a stab in the back'); d.reset(); s.wyrms = { 1: { r: -90, met: 1 } }; const e = G.enemies.find(e => e.dragon && e.index === 1); p.place(e.pos.x + 14, e.pos.z); G.arrive(); step(1 / 30, 30); if (!['wake', 'fight'].includes(e.state)) bad.push('hostile dragon does not attack'); e.reset(); s.wyrms = {}; lines.push('dragons talk or fight: ok') }
  // träning, sparring, arena och de andra äventyrarna
  { const { spar, challenge, watch, recs } = window.eldoria.arena, D = G.animals.filter(a => a.dummy); if (D.filter(d => d.target === true).length < 6) bad.push('targets missing'); const run = t => { let k = 0; while (G.bout && k < t) { k += 1 / 30; const foe = G.bout.two.find(f => f !== p); if (G.bout.two.includes(p) && p.alive) p.update(1 / 30, window.eldoria.brain.duelist(p, foe, 1 / 30, { skill: .95, learn: false })); step(1 / 30) } return k }
    G.stay = true; const god = G.god; G.god = false; p.life = p.max; spar(0); run(120); if (G.bout) bad.push('sparring never ends'); if (!p.alive) bad.push('killed while sparring'); step(1 / 30, 90); const n = (s.duels?.w ?? 0) + (s.duels?.l ?? 0); challenge(recs[0]); run(150); if (G.bout || (s.duels?.w ?? 0) + (s.duels?.l ?? 0) !== n + 1) bad.push('ranked duel has no result'); if (!Object.keys(s.brains ?? {}).length) bad.push('opponents learn nothing'); if (!p.alive) { p.alive = true; p.anim.stop() } p.life = p.max; watch(recs[2], recs[3]); run(200); if (G.bout) bad.push('watched match never ends'); G.god = god; G.stay = false; step(1 / 20, 200); lines.push('sparring, ranked duel and watched match: ok') }
  // en vakt som jagat någon ut genom fel sida ska gå hem genom porten
  p.place(0, 140); G.arrive(); step(1 / 20, 20); const g = G.folk.find(f => f.role === 'guard' && f.home.x < -3 && f.home.x > -7 && f.home.z > 150); let crossed = null; g.pos.set(-70, 1.2, 172); for (let i = 0; i < 1400 && Math.hypot(g.pos.x - g.home.x, g.pos.z - g.home.z) > 1.4; i++) { step(1 / 20); if (crossed == null && g.pos.z < 158) crossed = g.pos.x } if (Math.hypot(g.pos.x - g.home.x, g.pos.z - g.home.z) > 1.5) bad.push('guard never came home'); if (!(Math.abs(crossed ?? 99) < 8)) bad.push(`guard passed the wall at x ${crossed}`); lines.push('guard walks home through the gate: ok')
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
