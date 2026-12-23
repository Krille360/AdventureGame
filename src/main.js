import * as T from 'three'
import { G } from './core/game.js'
import { s, save, level, open as openHero } from './core/state.js'
import { note } from './core/account.js'
import { slotsFor, library, learn } from './combat/book.js' // före allt som läser klasserna
import { front, curtain } from './ui/title.js'
import { Input } from './core/input.js'
import { uniforms } from './gfx/toon.js'
import { createPost } from './gfx/post.js'
import { FX } from './gfx/fx.js'
import { updateWater } from './gfx/water.js'
import * as weather from './world/weather.js'
import * as umbrella from './systems/umbrella.js'
import * as outcast from './systems/outcast.js'
import { buildGround, buildSky } from './world/ground.js'
import { buildTowns } from './world/town.js'
import { buildFlora } from './world/flora.js'
import { buildThings, updateThings, boxes, stones, openChest } from './world/things.js'
import { height, blocksNear, isSafe, hallAt, street, inCity, peaks, CITY } from './world/map.js'
import * as worldMap from './world/map.js'
import { doors, swings, spots } from './world/town.js'
import { Dummies } from './actors/dummy.js'
import { nameOf, fame } from './systems/minds.js'
import { attitude } from './systems/wyrms.js'
import { spar, challenge, watch, versus, tournament, partners } from './systems/party.js'
import { recs, ladder } from './systems/rivals.js'
import { duelist, snapshot, forget, verdict } from './combat/brain.js'
import { habits } from './combat/habits.js'
import * as minds from './systems/minds.js'
import { solid } from './systems/solid.js'
import { breathe } from './gfx/breath.js'
import { Mood } from './world/mood.js'
import { Fighter } from './combat/fighter.js'
import { updateCombat, clearCombat, prey, mid } from './combat/combat.js'
import { populate, updateEnemies, lairs } from './actors/enemies.js'
import { awaken, wrath } from './actors/dragon.js'
import { stockWildlife, updateWildlife, herds } from './actors/wildlife.js'
import { gather, updateParty, villagers, resting, keepers, duel, toggleBuddy, syncTeam } from './systems/party.js'
import { crowd } from './actors/townsfolk.js'
import { refresh } from './actors/nav.js'
import * as nav from './actors/nav.js'
import { person, brute } from './actors/humanoid.js'
import { Animator, clips } from './actors/animator.js'
import { tangled } from './actors/tangle.js'
import { netClash } from './actors/drape.js'
import { hairClash } from './actors/hair.js'
import { dressed } from './ui/portrait.js'
import { classes } from './combat/classes.js'
import { law } from './systems/law.js'
import { updateNeeds } from './systems/needs.js'
import { updateWilds, chances, fishing } from './systems/wilds.js'
import { updateTrade } from './systems/trade.js'
import { updatePremises, options } from './systems/premises.js'
import * as premises from './systems/premises.js'
import { dig, openCoffer } from './systems/wilds.js'
import { birth, bury } from './systems/life.js'
import * as market from './ui/market.js'
import * as wilds from './systems/wilds.js'
import * as flora from './world/flora.js'
import * as trade from './systems/trade.js'
import * as craft from './systems/craft.js'
import * as life from './systems/life.js'
import * as guild from './systems/guild.js'
import * as larder from './systems/larder.js'
import * as goods from './systems/goods.js'
import * as gifts from './systems/gifts.js'
import { depths } from './world/depths.js'
import { redraw } from './systems/quests.js'
import { Ambience } from './audio/ambience.js'
import { butcher, updateFires, nearFire, give } from './systems/larder.js'
import { Audio, catalogue } from './audio/audio.js'
import { Music } from './audio/music.js'
import { HUD } from './ui/hud.js'
import { paper } from './ui/atlas.js'
import * as UI from './ui/panels.js'
import { sin, cos, damp, hypot, dist, max, min, random, abs, angle, heading, nearest } from './core/math.js'

const $ = q => document.querySelector(q), next = () => new Promise(r => setTimeout(r, 16)), say = t => { $('#loading').textContent = t; return next() }
G.quality = { grass: true, shadows: true, ink: true, scale: 1.5, cap: 2.6e6 }

async function boot() {
  const canvas = $('#view')
  try { G.renderer = new T.WebGLRenderer({ canvas, antialias: false, powerPreference: 'high-performance' }) } catch { $('#loading').textContent = 'Eldoria needs WebGL 2. Open it in a browser with hardware acceleration turned on.'; return }
  const r = G.renderer; r.shadowMap.enabled = true; r.shadowMap.type = T.PCFShadowMap; G.scene = new T.Scene(); G.scene.fog = new T.FogExp2('#c3dcdf', .0034); G.camera = new T.PerspectiveCamera(56, 1, .12, 1600); G.cam2 = new T.PerspectiveCamera(56, 1, .12, 1600); G.post = createPost(); addEventListener('resize', resize)
  resize(); let sky = null
  // världen byggs medan spelaren loggar in och skapar sin hjälte
  G.fx = new FX(); const built = (async () => { await say('Inking the mountains…'); await Promise.race([Promise.all([document.fonts.load('40px "RocknRoll One"'), document.fonts.load('800 30px "M PLUS Rounded 1c"')]), new Promise(f => setTimeout(f, 2500))]).catch(() => {}); await buildGround(say); sky = buildSky(); await say('Raising the castles…'); buildTowns(); await say('Planting trees…'); buildFlora(); paper(); await say('Waking the monsters…'); return true })()
  const test = location.hash === '#debug'; let chosen = null; if (test) await built; else chosen = await front(built)
  openHero(chosen?.key ?? null, chosen?.data ?? { cls: 'swordsman' }, chosen && (() => note(chosen.user, chosen.hero, { level: level(), cls: s.cls, at: worldMap.zoneName(G.player.pos) }))); s.cls ??= 'swordsman'
  buildThings(); G.audio = new Audio(); G.audio.volume = s.volume; G.audio.music = s.music; G.music = new Music(G.audio); ambience = new Ambience(G.audio); if (!test) G.audio.start()
  G.perma = !!chosen; G.who = chosen; const p = G.player = new Fighter({ name: s.hero.name, cls: s.cls, look: s.hero.look }); G.fighters.push(p); p.life = s.life > 0 && s.x != null ? min(s.life, p.max) : p.max; const here = s.x != null && isFinite(s.x) && !worldMap.blocked(s.x, s.z, .3); { const H = !here && G.outcast && outcast.banish() ? spots.hollow.spawn : null; here ? p.place(s.x, s.z) : H ? p.place(H.x, H.z) : p.place(0, 88) } p.yaw = Math.PI; G.hud = new HUD(); G.input = new Input(); G.input.yaw = s.yaw ?? 0
  gather(); dummies = new Dummies(); populate(); awaken(); stockWildlife(); moodFx = new Mood(); redraw(); const born = G.perma && birth(p)

  G.applyQuality = () => { const q = s.quality; Object.assign(G.quality, { ultra: { grass: true, shadows: true, ink: true, scale: 2.5, cap: 9e6 }, high: { grass: true, shadows: true, ink: true, scale: 1.5, cap: 2.6e6 }, medium: { grass: true, shadows: true, ink: true, scale: 1, cap: 2.6e6 }, low: { grass: false, shadows: false, ink: false, scale: .75, cap: 2.6e6 } }[q] ?? {}); G.sun.castShadow = G.quality.shadows; G.post.u.ink.value = G.quality.ink ? 1 : 0; G.post.u.rich.value = q === 'high' || q === 'ultra' ? 1 : 0; resize() }
  G.time = 0; G.day = s.clock ?? .08; G.applyQuality(); for (let i = 0; i < 2; i++) { step(1 / 60, sky) } G.arrive(); camera(1); draw(); await next(); curtain()
  $('#loading').hidden = true
  const go = () => { G.audio.start(); G.running = true; $('#title').classList.add('go'); $('#hud').hidden = false; setTimeout(() => $('#title')?.remove(), 800); G.input.resume(); G.input.lockBtn.hidden = false; G.input.grab(); if (!s.exp && !s.quest && !born) G.hud.tell(G.outcast ? 'Cinderhollow, camp of the outcasts. Follow the yellow marker to Rook.' : 'Follow the yellow marker to the Adventure Guild. The door is open.'); persist(); if (born) market.crystal() }
  if (test) { const st = $('#start'), b = document.createElement('button'); st.hidden = false; b.textContent = 'Start'; b.onclick = go; st.append(b) } else go()
  addEventListener('pagehide', persist); let last = performance.now(), saveT = 6
  let slow = 0
  const loop = now => { requestAnimationFrame(loop); const raw = min(.05, (now - last) / 1000); last = now; if (G.manual) return
    // grafiken sänks bara om spelaren själv slagit på det i menyn
    if (s.autoGfx && G.running && !G.paused && !document.hidden) { slow = raw > .031 ? slow + raw : max(0, slow - raw * 2); if (slow > 5 && s.quality !== 'low') { slow = -8; s.quality = { ultra: 'high', high: 'medium' }[s.quality] ?? 'low'; G.applyQuality(); G.hud.tell(`Graphics lowered to ${s.quality} to keep things smooth. Change it in the menu.`) } }
    G.music.update(mood()); if (G.running && !G.paused) { step(raw, sky); if ((saveT -= raw) < 0) { saveT = 6; persist() } } camera(raw); draw() }
  G.debug = { step: (dt, n = 1) => { for (let i = 0; i < n; i++) { step(dt, sky); camera(dt) } }, draw, G, s, UI, prey, give, T, library, learn, duel, toggleBuddy, law, map: worldMap, spots, lairs, nav, catalogue, figures: { person, brute, dressed, classes, Animator, clips, tangled, netClash, hairClash }, arena: { spar, challenge, watch, versus, tournament, recs, ladder, partners }, brain: { duelist, snapshot, forget, verdict }, Fighter, updateCombat, clearCombat, habits, minds, sys: { wilds, flora, trade, craft, life, guild, goods, premises, gifts, depths, market, larder, weather, umbrella, outcast } }; if (import.meta.env.DEV || location.hash === '#debug') window.eldoria = G.debug
  requestAnimationFrame(loop)
}
let ambience, dummies, moodFx
/** Avstånd till närmaste människa vid tangentbordet. */
G.syncTeam = syncTeam
G.dread = outcast.dread; G.patrol = outcast.patrol; G.kindred = outcast.kindred
G.near = p => G.buddy ? min(dist(p, G.player.pos), dist(p, G.buddy.pos)) : dist(p, G.player.pos)
G.paved = p => inCity(p.x, p.z) && street(p.x, p.z) < 0
G.refit = () => { G.player.slots = slotsFor(G.player); G.hud.refreshSkills(); save() }
/** Under jord sparas ingången, inte platsen: våningen byggs om nästa gång. */
const spotOf = p => { if (p.pos.x < 2600) return p.pos; const n = depths.now(), g = n && depths.gates().find(q => q.id === n.id); return g ? g.out : { x: spots.guild.stairs.x + 1, z: spots.guild.stairs.z } }
G.whereAt = () => { const q = spotOf(G.player); return { x: q.x, z: q.z } }
const persist = () => { if (G.player.alive && !G.over) save({ ...G.whereAt(), yaw: G.input.yaw, life: G.player.life, clock: G.day }) }
function resize() { const w = innerWidth, h = innerHeight, q = G.quality.scale, d = min(devicePixelRatio || 1, q) * (q < 1 ? q : 1), k = min(d, Math.sqrt(G.quality.cap / (w * h))); G.camera.aspect = w / h * (G.split ? .5 : 1); G.camera.updateProjectionMatrix(); G.cam2.aspect = w / h / 2; G.cam2.updateProjectionMatrix(); G.renderer.setPixelRatio(k); G.renderer.setSize(w, h, false); G.post.resize(Math.round(w * k), Math.round(h * k)) }
const mood = () => G.boss?.dragon ? 'dragon' : G.boss || law.wanted.size ? 'battle' : ['guild', 'inn'].includes(hallAt(G.player.pos.x, G.player.pos.z)?.id) ? 'guild' : peaks.some(p => dist(p, G.player.pos) < p.flat + 45) ? 'peak' : law.here !== 'empire' ? { elf: 'elf', beast: 'beast', human: 'coast' }[law.here] : isSafe(G.player.pos) ? 'town' : G.day > .66 && G.day < .92 ? 'night' : 'wild'

function step(raw, sky) {
  // korta frysningar gör tunga träffar kännbara
  G.slowmo = max(0, G.slowmo - raw); const dt = raw * (G.slowmo > 0 ? .18 : 1); G.time += dt; uniforms.time.value = G.time; const p = G.player; uniforms.push.value.copy(p.pos); const pts = G.buddy ? [p.pos, G.buddy.pos] : [p.pos]
  // går Kai och Sora isär delas skärmen, ingen dras med mot sin vilja
  const apart = G.buddy ? dist(p.pos, G.buddy.pos) : 0, was = !!G.split; G.split = !!G.buddy && apart > (was ? 13 : 17); if (G.split !== was) resize()
  refresh(); if (G.hazards.length) G.hazards = G.hazards.filter(h => h.until > G.time)
  weather.updateWeather(dt); umbrella.updateUmbrellas(); const I = G.input; aim(p); p.wish = p.alive ? G.input.move(raw) : null; p.sprint = I.sprint && !!p.wish && !p.guard && p.held.draw == null; p.update(dt, p.wish); updateParty(dt); law.update(dt); dummies.update(dt); updateEnemies(dt); updateWildlife(dt); solid(); updateCombat(dt); updateFires(dt); updateNeeds(dt); updateWilds(dt); updateTrade(dt); updatePremises(); depths.update(dt); wrath(dt); updateThings(dt); G.fx.update(dt); breathe(dt); sky(dt); updateWater(dt); G.terrain(pts); moodFx.update(dt); ambience.update(raw); ajar(dt); prompt(); G.hud.update(raw)
  G.shake = max(0, G.shake - raw * 1.7); G.post.u.speed.value = G.fx.speed = max(0, (G.fx.speed ?? 0) - raw * 2.6)
}

/** Dörrar öppnar sig för den som kommer. Skyltar gungar. */
function ajar(dt) {
  for (const d of doors) { const near = G.near(d.pos) < 4.2 || G.near(d.pos) < 40 && G.folk.some(f => f.active && !f.dead && dist(f.pos, d.pos) < 2.4), o = d.o ?? 0; if (near && !d.was && d.s > 0) G.audio.play('door', d.pos); d.was = near; d.o = damp(o, near ? 1 : 0, 5, dt); d.g.rotation.y = d.base - d.s * d.o * 1.7 }
  swings.forEach((m, i) => { m.rotation.z = sin(G.time * 1.3 + i * 2) * .06 })
}
/** Ritar en eller två vyer till samma bild, sedan tusch och papper över alltihop. */
function draw() {
  const views = G.split ? [[G.camera, G.player, 0], [G.cam2, G.buddy, 1]] : [[G.camera, G.player, 0]]
  // den som står i vägen för kameran ritas inte
  const veiled = [...G.folk, ...G.fighters].filter(f => f !== G.player && f.rig.root.visible && dist(f.pos, G.camera.position) < 1.7 && abs(f.pos.y + 1.4 - G.camera.position.y) < 1.8); for (const f of veiled) f.rig.root.visible = false
  G.post.render(views.map(([cam, f, i]) => ({ cam, x: i / 2, w: views.length > 1 ? .5 : 1, before() { G.lightFor(f.pos, cam) } }))); for (const f of veiled) f.rig.root.visible = true
}

// ---------- Kamera och sikte ----------
const eye = new T.Vector3(), look = new T.Vector3(), dir = new T.Vector3(), ray = new T.Vector3(), tmp = new T.Vector3(), rigs = [{ d: 6 }, { d: 6 }]
function follow(dt, c, R, p, yaw, pitch, want, solo) {
  const hall = hallAt(p.pos.x, p.pos.z), up = (p.mount ? 1.1 : 0) + (p.buffs.giant ? .9 : 0); look.set(p.pos.x, p.pos.y + 1.75 + up - p.air * .3, p.pos.z); if (hall) want = min(want, 5.2)
  if (!solo) { look.lerp(tmp.set(G.buddy.pos.x, G.buddy.pos.y + 1.7, G.buddy.pos.z), .5); want += dist(p.pos, G.buddy.pos) * .8 } else { const side = p.held.draw != null ? 1 : .62; look.x += cos(yaw) * side; look.z -= sin(yaw) * side }
  // tittar man uppåt stannar kameran nere vid marken och vrider sig mot himlen i stället
  const low = -.42, tip = max(0, low - pitch); pitch = max(low, pitch); dir.set(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch)); let len = want
  for (let d = .5; d < want; d += .28) { const x = look.x + dir.x * d, y = look.y + dir.y * d, z = look.z + dir.z * d; if (hall && y > (hall.y ?? CITY.h) + hall.h - .5 || y < height(x, z) + .3 || blocksNear(x, z).some(b => max(b.a, b.b) > .9 && abs(x - b.x) < b.a + .2 && abs(z - b.z) < b.b + .2 && y < height(b.x, b.z) + b.h)) { len = max(.7, d - .35); break } }
  R.d = len < R.d ? damp(R.d, len, 22, dt) : damp(R.d, len, 4, dt); eye.copy(look).addScaledVector(dir, R.d); eye.y = max(eye.y, height(eye.x, eye.z) + .4); c.position.copy(eye); const k = G.shake * G.shake * .9 + G.shake * .12; c.lookAt(look); if (tip) c.rotateX(tip); c.position.x += (random() - .5) * k; c.position.y += (random() - .5) * k; c.rotation.z += (random() - .5) * k * .03
  // andning och steg ger kameran lite liv
  c.position.y += sin(G.time * 1.1) * .012 + (p.speed > 6 && !p.air ? abs(sin(p.anim.phase)) * .03 : 0); const fov = (G.split ? 64 : 56) + (G.fx?.speed ?? 0) * 9 + (p.mount && p.speed > 13 ? 8 : p === G.player && p.sprint && p.speed > 7 ? 4 : 0); if (abs(c.fov - fov) > .05) { c.fov = damp(c.fov, fov, 9, dt); c.updateProjectionMatrix() } c.updateMatrixWorld(); return R.d
}
/** Förstaperson: kameran sitter i ögonhöjd, huvudet göms men händer, vapen och kropp syns. */
function eyes(dt, c, p, yaw, pitch) {
  const r = p.rig, k = r.root.scale.y; r.bones.head.updateWorldMatrix(true, false); eye.setFromMatrixPosition(r.bones.head.matrixWorld); const y = eye.y + .13 * k; headY.y = abs(headY.y - y) > .6 ? y : damp(headY.y, y, 26, dt)
  eye.set(p.pos.x - sin(yaw) * .13, headY.y, p.pos.z - cos(yaw) * .13); dir.set(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch)); const q = G.shake * G.shake * .4 + G.shake * .05
  c.position.copy(eye); look.copy(eye).sub(dir); c.lookAt(look); c.rotation.z += (random() - .5) * q * .06; c.position.y += (random() - .5) * q; const fov = 74 + (p.sprint && p.speed > 7 ? 5 : 0) - (p.held.draw != null ? 14 : 0); if (abs(c.fov - fov) > .05) { c.fov = damp(c.fov, fov, 9, dt); c.updateProjectionMatrix() } c.updateMatrixWorld()
}
const headY = { y: 0 }
function camera(dt) {
  if (G.decor) { G.decor.camera(G.camera, dt); G.decor?.tick(dt); return } if (G.camera.view?.enabled) { G.camera.clearViewOffset(); G.camera.near = .12 }
  const p = G.player, I = G.input, first = p.firstPerson = !!s.first && !G.split && !G.buddy && !p.buffs.giant; if (p.rig.mask) p.rig.mask.visible = !first; if (p.rig.wasFirst !== first) { p.rig.wasFirst = first; p.rig.bones.head.scale.setScalar(first ? .001 : p.rig.headSize ?? 1) }
  if (first) { eyes(dt, G.camera, p, I.yaw, I.pitch); p.rig.root.visible = true; return }
  const want = I.zoom + (G.boss?.dragon ? 6 : G.boss ? 2 : 0) + (p.mount ? 1.6 : 0) - (p.held.draw != null ? 2.2 : 0), solo = !G.buddy || G.split
  const d = follow(dt, G.camera, rigs[0], p, I.yaw, I.pitch, want, solo); p.rig.root.visible = G.split || d > 1.2; if (G.split) follow(dt, G.cam2, rigs[1], G.buddy, G.buddy.camYaw, .22, 6.6, true)
}
function aim(p) {
  const c = G.camera, A = p.aim; A.yaw = G.input.yaw + Math.PI; let best = null, score = .11, near = null, nd = 1e9
  for (const a of prey(p)) { tmp.copy(mid(a)); const d = dist(a.pos, p.pos); if (d > 65) continue; const off = abs(angle(heading(p.pos, a.pos) - A.yaw)); if (off < 1.4 && d < 24 && !a.friendly?.(p) && d + off * 6 < nd) { nd = d + off * 6; near = a } tmp.project(c); if (tmp.z > 1) continue; const e = (a.friendly?.(p) ? .035 : 0) + max(0, hypot(tmp.x * c.aspect, tmp.y) - (a.r + .5) / max(4, d) * 1.4); if (e < score) { score = e; best = a } }
  A.near = near; A.target = best ?? (G.input.touch ? near : null); ray.set(0, 0, -1).applyQuaternion(c.quaternion); A.point.copy(c.position).addScaledVector(ray, 60)
  for (let d = 4; d < 60; d += 1.2) { tmp.copy(c.position).addScaledVector(ray, d); if (tmp.y < height(tmp.x, tmp.z)) { A.point.copy(tmp); break } }
}

// ---------- Vad E gör just nu ----------
function prompt() {
  const p = G.player; let d0 = 9, text, fn, t2, f2; if (fishing()) return G.hud.prompt(null); const offer = (pos, r, t, f, alt) => { const d = dist(pos, p.pos); if (alt) { if (d < r && !f2) { t2 = t; f2 = f } } else if (d < r && d < d0) { d0 = d; text = t; fn = f } }
  if (p.alive) {
    if (p.calm > 1.5) chances(offer); if (premises.lots().length) options(offer, market.shopUi); depths.options(offer, { mine: dig, loot: openCoffer, gate: market.gateway }); const up = n => !n.dead && n.state !== 'flee', B = G.questBoard
    if (up(G.npcs.mira)) offer(G.npcs.mira.pos, 3.4, 'Talk to Mira', UI.story); if (up(G.npcs.leon)) offer(G.npcs.leon.pos, 4, 'Talk to Sir Leon', UI.knight); offer(B.pos, 3.2, 'Read the quest board', UI.questBoard); offer(spots.hollow.board, 2.8, 'Read the notes', UI.questBoard); for (const v of villagers) if (up(v)) offer(v.pos, v.ruler || v.queen ? 5 : 3.5, `Talk to ${v.name}`, () => UI.talk(v)); for (const r of resting) if (!r.away && up(r)) offer(r.pos, 2.4, `Talk to ${r.name}`, UI.party)
    { const S = spots.guild, O = spots.office, W = G.npcs.master; if (p.pos.x > 2600) { if (hallAt(p.pos.x, p.pos.z)?.id === 'office') { offer(O.door, 2.2, 'Go downstairs', () => G.climb(false)); if (up(W)) offer(W.pos, 4.4, `Talk to ${W.name}`, UI.guildmaster) } } else { offer(S.stairs, 1.8, s.upstairs === 'open' ? 'Go up to the guildmaster' : 'The stairs', UI.upstairs); offer(S.bunk, 1.7, 'Rest on a bunk', () => market.rest('inn')) } }
    for (const k of keepers) if (up(k) && k.shop) offer(k.pos, 3.9, `${k.name}, ${k.title}`, () => UI.shop(k.shop, k)); if (law.owed() && !law.wanted.has(p)) for (const g of G.folk) if (g.role === 'guard' && g.realm === law.here && g.active && up(g)) offer(g.pos, 3, 'Pay your fine', UI.guard); if (law.wanted.has(p) && p.calm > 1.5) for (const g of G.folk) if (g.role === 'guard' && g.active && up(g)) offer(g.pos, 5, 'Surrender', UI.guard)
    for (const q of p.mount ? [] : spots.stalls4 ?? []) if (dist(q, p.pos) < 2.4) offer(q, 2.4, 'Pat the horse', () => { p.act('bolt2', { lock: .4 }); G.audio.play('snort', q); G.fx.icon({ x: q.x, y: q.y + 2.6, z: q.z }, 'heart', '#d9737c', { size: .6, life: 1 }) })
    if (!fn || d0 > 2) for (const n of G.folk) if (n.active && !n.keeper && !villagers.includes(n) && !resting.includes(n) && n !== G.npcs.mira && n !== G.npcs.leon && !n.indoors && up(n) && !n.foe && n.state === 'calm' && dist(n.pos, p.pos) < 2.6) { const y = abs(angle(heading(p.pos, n.pos) - (G.input.yaw + Math.PI))); if (y < 1.2) offer(n.pos, 2.6, `Talk to ${nameOf(n)}`, () => { n.yaw = heading(n.pos, p.pos); UI.chat(n) }) }
    for (const a of G.enemies) if (a.dragon && a.state === 'parley' && !a.dead) offer({ x: p.pos.x + max(0, dist(a.pos, p.pos) - 14), z: p.pos.z }, 8, `Speak with ${a.name.split(',')[0]}`, () => UI.wyrm(a))
    for (const f of G.fighters) if (f.rival && f.alive && !f.rogue && !f.bout && !f.foe && dist(f.pos, p.pos) < 3) offer(f.pos, 3, `Talk to ${f.name}`, () => UI.adventurer(f.rival))
    for (const b of boxes) if (!b.open) offer(b.pos, 3, 'Open chest', () => openChest(b)); for (const w of stones) if (s.found.includes(w.i)) offer(w.pos, 3, 'Travel by waystone', UI.map)
    for (const a of [...G.enemies, ...G.animals]) { if (a.lootable) offer(a.dragon ? { x: p.pos.x + max(0, dist(a.pos, p.pos) - 6), z: p.pos.z } : a.pos, 2.6 + a.r, `Carve ${a.name}`, () => butcher(a)) }
    const f = nearFire(); if (f) offer(f.pos, 5, f.own || f.village || f.camp ? 'Cook and rest' : 'Cook', () => UI.kitchen()); if (s.accepted.includes(4)) for (const a of G.animals) if (!a.dead && a.active && ['Hare', 'Fox', 'Deer'].includes(a.name) && !s.observed.includes(a.name)) offer(a.pos, 8, `Sketch the ${a.name.toLowerCase()}`, () => { s.observed.push(a.name); G.earn(25); G.audio.play('quest'); G.hud.tell(`Sketched: ${a.name}`) })
  }
  G.hud.prompt(text, fn, t2, f2)
}

// ---------- Belöningar, död och resor ----------
G.earn = n => { const l = level(); s.exp += n; const now = level(); if (now > l) { const p = G.player; p.life = p.max; G.audio.play('level'); G.hud.system('Level up', [`${s.hero.name} has reached <b>level ${now}</b>.`, `<b>+${(now - l) * 3}</b> ability points. Open Stats with <kbd>I</kbd>.`]); G.fx.pillar(p.pos, 1.2, 7, '#f0d27a', .9); G.fx.rune(p.pos, 2.4, '#f0d27a', 1.4); if (now === 5 && p.clsId === 'mage') G.refit(); redraw(); if (now === 5 && p.clsId === 'mage') G.hud.tell('Your sidestep has become Blink.') } }
G.onKill = (a, src, o) => {
  // en annan äventyrares byte: du får din del om du hjälpte till
  if (src?.rival && !(src.follow > G.time)) { src.rival.m.xp += (a.xp ?? 0) * .5; const part = min(1, (a.byPlayer ?? 0) / a.max); if (part < .15) return; a = Object.assign(Object.create(a), { xp: Math.round((a.xp ?? 0) * part), gold: Math.round((a.gold ?? 0) * part) }) }
  if (src?.kind === 'monster') return // vargen tog den, inte du
  if (o.midas) { const g = Math.round((a.gold ?? 5) * 1.5); s.gold += g; G.fx.spark(a.pos, '#f0d27a', { n: 14 }) } if (G.player.clsId === 'alchemist') G.player.gain(14)
  { const k = G.player.buffs.midas ? 2 : 1; if (a.gold) a = Object.assign(Object.create(a), { gold: a.gold * k }); if (k > 1 && a.gold) G.fx.spark(a.pos, '#f0d27a', { n: 16 }) } s.gold += a.gold ?? 0; G.earn(a.xp ?? 0); if (a.gold) G.hud.loot({ name: `gold, ${a.xp} XP` }, a.gold)
  if (a.kind === 'folk') { fame(a.realm ?? 'empire', -8); return } if (a.kind === 'monster') fame(law.here ?? 'empire', a.boss ? 4 : .12)
  if (a.kind === 'animal') { s.totals.animal = (s.totals.animal ?? 0) + 1; return } s.totals[a.type ?? 'dragon'] = (s.totals[a.type ?? 'dragon'] ?? 0) + 1; if (a.type === 'slime') s.kills++; if (a.type === 'golem') s.run++
  if (a.dragon) { if (a.index === 3) { give('dragon', 2); give('scale', 3); G.hud.shout('Vesper', '“Enough. You fight like someone who returns things. Bring me my child.” She leaves a shed tail behind.') } else { G.hud.tell(`${a.name} is slain. The whole continent felt it.`); if (a.index === 4) { s.pact = null; G.hud.system('The sky is empty', ['<b>Aurelion</b> is dead. The mountain above Lightholm is quiet for the first time in four hundred years.', 'Nobody in the city is quite sure whether to cheer.']) } } } save()
}
G.respawn = () => {
  const p = G.player; if (G.manual && G.stay) return
  if (p.mercy) { p.mercy = false; p.life = p.max; p.immune = 2; G.hud.risen(); return }
  if (p.arrested) { p.arrested = false; const fine = Math.min(s.gold, law.owed(law.where)); s.gold -= fine; delete s.debts[law.where]; law.wanted.clear(); clearCombat(); p.life = Math.round(p.max * .6); p.burn = p.sick = p.slow = 0; G.jail(p); G.input.yaw = 0; G.hud.risen(); G.arrive(); G.hud.tell(G.outcast ? 'They throw you out through the gate. Something hits the ground beside you. It is you.' : law.where === 'empire' ? `You wake up in the City Gaol. They kept ${fine} gold and your dignity.` : `You wake up outside the gates of ${worldMap.seatOf(law.where).name}. They kept ${fine} gold.`); save(); return }
  if (G.perma) { G.over = true; p.alive = false; p.downT = 1e9; const by = nameOfFoe(p.lastFoe), end = () => { bury(G.who, by); location.reload() }; G.paused = true; return market.legend(by, end) }
  const lost = Math.round(s.gold * .08); s.gold -= lost; clearCombat(); p.life = p.max; p.sick = p.burn = p.slow = 0; const home = hypot(p.pos.x, p.pos.z) < 620, stone = !home && nearest(s.found.map(i => ({ x: worldMap.shrines[i][1] + 3, z: worldMap.shrines[i][2] + 2.5, name: worldMap.shrines[i][0] })), p.pos), bed = G.outcast ? spots.hollow.spawn : home ? spots.guild.inside : stone; p.place(bed.x, bed.z); G.arrive(); G.input.yaw = Math.PI / 2; G.hud.risen(); G.hud.tell(`${G.outcast ? 'Rook drags you back to Cinderhollow.' : home ? 'Mira drags you home to the Guild.' : `A passing merchant drops you off at ${stone.name}.`}${lost ? ` Carrying fee: ${lost} gold.` : ''}`); for (const e of G.enemies) if (e.state === 'fight' && !e.dragon) e.state = 'return'; save() }
const nameOfFoe = f => f?.name ?? 'the wild'
/** Trappan mellan gillet och gillesmästarens kontor. */
G.climb = (up, led) => { const p = G.player, O = spots.office, S = spots.guild; G.hud.nap(); p.place(...up ? [O.door.x, O.door.z - .8] : [S.stairs.x + 1, S.stairs.z]); G.arrive(); p.yaw = up ? Math.PI : Math.PI / 2; G.input.yaw = up ? 0 : -Math.PI / 2; G.audio.play('door', p.pos); if (led) setTimeout(() => { G.hud.shout('Elsie', '“This is the one,” she says, and closes the door very quietly.') }, 900); save() }
G.W = { attitude }; G.lairs = lairs
G.dragons = () => G.enemies.filter(e => e.dragon).map(e => ({ name: e.name, dead: e.dead && !!s.slain[e.index], friend: attitude(e.index) === 'friend' && (s.wyrms?.[e.index]?.met ?? 0) > 0 }))
G.nearCamp = P => worldMap.camps.filter(c => dist(c, P) < 420).sort((a, b) => dist(a, P) - dist(b, P))[0]
/** Efter en resa byggs allt kring spelaren klart direkt, i stället för att växa fram. */
G.arrive = () => { G.terrain([G.player.pos], Infinity); for (const d of [crowd, lairs, herds]) d.update(0, true) }
// bara de som står bredvid följer med genom stenen
G.travel = (x, z) => { if (G.player.pos.x > 2600) return G.hud.tell('The waystones cannot hear you down here.'); const mates = G.fighters.filter(f => f !== G.player && f.mate != null && !f.rogue).map(f => [f, dist(f.pos, G.player.pos) < 14]); G.player.dismount(); G.hud.nap(); G.player.place(x, z); G.arrive(); G.input.yaw = 0; G.fx.pillar(G.player.pos, 1, 6, '#8fd0ea', .6); G.audio.play('blink'); for (const [f, near] of mates) if (near) f.place(x + random() * 2 - 1, z + 1.5) }
boot()
