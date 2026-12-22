import * as T from 'three'
import { G } from './core/game.js'
import { s, save, level } from './core/state.js'
import { Input } from './core/input.js'
import { uniforms } from './gfx/toon.js'
import { createPost } from './gfx/post.js'
import { FX } from './gfx/fx.js'
import { buildGround, buildSky } from './world/ground.js'
import { buildTowns } from './world/town.js'
import { buildFlora } from './world/flora.js'
import { buildThings, updateThings, boxes, stones, openChest } from './world/things.js'
import { height, blocksNear, isSafe } from './world/map.js'
import { Fighter } from './combat/fighter.js'
import { updateCombat, clearCombat, prey, mid } from './combat/combat.js'
import { populate, updateEnemies } from './actors/enemies.js'
import { awaken } from './actors/dragon.js'
import { stockWildlife, updateWildlife } from './actors/wildlife.js'
import { gather, updateParty, villagers, resting } from './systems/party.js'
import { butcher, updateFires, nearFire, give } from './systems/larder.js'
import { Audio } from './audio/audio.js'
import { Music } from './audio/music.js'
import { HUD } from './ui/hud.js'
import * as UI from './ui/panels.js'
import { sin, cos, damp, hypot, dist, max, min, random, abs, angle, heading } from './core/math.js'

const $ = q => document.querySelector(q), next = () => new Promise(r => setTimeout(r, 16)), say = t => { $('#loading').textContent = t; return next() }
G.quality = { grass: true, shadows: true, ink: true, scale: 1.5 }

async function boot() {
  const canvas = $('#view')
  try { G.renderer = new T.WebGLRenderer({ canvas, antialias: false, powerPreference: 'high-performance' }) } catch { $('#loading').textContent = 'Eldoria needs WebGL 2. Open it in a browser with hardware acceleration turned on.'; return }
  const r = G.renderer; r.shadowMap.enabled = true; r.shadowMap.type = T.PCFShadowMap; G.scene = new T.Scene(); G.scene.fog = new T.FogExp2('#c3dcdf', .0042); G.camera = new T.PerspectiveCamera(56, 1, .12, 1100); G.post = createPost(); addEventListener('resize', resize)
  await say('Inking the mountains…'); buildGround(); const sky = buildSky()
  await say('Raising the castle…'); buildTowns(); await say('Planting trees…'); const grass = buildFlora(); buildThings(); G.fx = new FX(); G.audio = new Audio(); G.audio.volume = s.volume; G.audio.music = s.music; G.music = new Music(G.audio)
  await say('Dressing the hero…'); const p = G.player = new Fighter({ name: 'Kai', cls: s.cls ?? 'swordsman' }); G.fighters.push(p); p.life = s.life > 0 ? min(s.life, p.max) : p.max; s.x != null && isFinite(s.x) ? p.place(s.x, s.z) : p.place(0, 41); p.yaw = Math.PI; G.hud = new HUD(); G.input = new Input(); G.input.yaw = s.yaw ?? 0
  await say('Waking the monsters…'); gather(); populate(); awaken(); stockWildlife()

  G.applyQuality = () => { const q = s.quality; Object.assign(G.quality, { high: { grass: true, shadows: true, ink: true, scale: 1.5 }, medium: { grass: true, shadows: true, ink: true, scale: 1 }, low: { grass: false, shadows: false, ink: false, scale: .75 } }[q]); G.sun.castShadow = G.quality.shadows; G.post.u.ink.value = G.quality.ink ? 1 : 0; resize() }
  G.applyQuality(); for (let i = 0; i < 2; i++) { step(1 / 60, sky, grass) } camera(1); G.post.render(); await next()
  $('#loading').hidden = true; const st = $('#start'); st.hidden = false
  const go = () => { G.audio.start(); G.running = true; $('#title').classList.add('go'); $('#hud').hidden = false; setTimeout(() => $('#title')?.remove(), 800); s.cls ? (G.input.resume(), G.input.lockBtn.hidden = false, G.input.grab()) : UI.chooseClass(true) }
  const b = document.createElement('button'); b.textContent = s.cls ? 'Continue' : 'Start'; b.onclick = go; st.append(b); const n = document.createElement('p'); n.className = 'soft'; n.textContent = 'Best with mouse, keyboard and sound. Progress is saved in this browser.'; st.append(n)
  addEventListener('pagehide', persist); let last = performance.now(), saveT = 6
  let slow = 0
  const loop = now => { requestAnimationFrame(loop); const raw = min(.05, (now - last) / 1000); last = now; if (G.manual) return
    // hackar det i flera sekunder sänks kvaliteten ett steg
    if (G.running && !G.paused && !document.hidden) { slow = raw > .031 ? slow + raw : max(0, slow - raw * 2); if (slow > 5 && s.quality !== 'low') { slow = -8; s.quality = s.quality === 'high' ? 'medium' : 'low'; G.applyQuality(); G.hud.tell(`Graphics lowered to ${s.quality} to keep things smooth. Change it in the menu.`) } }
    G.music.update(mood()); if (G.running && !G.paused) { step(raw, sky, grass); if ((saveT -= raw) < 0) { saveT = 6; persist() } } camera(raw); G.post.render() }
  G.debug = { step: (dt, n = 1) => { for (let i = 0; i < n; i++) { step(dt, sky, grass); camera(dt) } }, draw: () => G.post.render(), G, s, UI, prey, give, T }; if (import.meta.env.DEV || location.hash === '#debug') window.eldoria = G.debug
  requestAnimationFrame(loop)
}
const persist = () => { if (G.player.alive) save({ x: G.player.pos.x, z: G.player.pos.z, yaw: G.input.yaw, life: G.player.life }) }
function resize() { const w = innerWidth, h = innerHeight, q = G.quality.scale, d = min(devicePixelRatio || 1, q) * (q < 1 ? q : 1), k = min(d, Math.sqrt(2.6e6 / (w * h))); G.camera.aspect = w / h; G.camera.updateProjectionMatrix(); G.renderer.setPixelRatio(k); G.renderer.setSize(w, h, false); G.post.resize(Math.round(w * k), Math.round(h * k)) }
const mood = () => G.boss ? 'battle' : isSafe(G.player.pos) ? 'town' : G.day > .66 && G.day < .92 ? 'night' : 'wild'

function step(raw, sky, grass) {
  // korta frysningar gör tunga träffar kännbara
  G.slowmo = max(0, G.slowmo - raw); const dt = raw * (G.slowmo > 0 ? .18 : 1); G.time += dt; uniforms.time.value = G.time; const p = G.player; uniforms.push.value.copy(p.pos)
  aim(p); p.wish = p.alive ? G.input.move(raw) : null; p.update(dt, p.wish); updateParty(dt); updateEnemies(dt); updateWildlife(dt); updateCombat(dt); updateFires(dt); updateThings(dt); G.fx.update(dt); sky(dt); grass(p.pos); prompt(); G.hud.update(raw)
  G.shake = max(0, G.shake - raw * 1.7); G.post.u.speed.value = G.fx.speed = max(0, (G.fx.speed ?? 0) - raw * 2.6)
}

// ---------- Kamera och sikte ----------
const eye = new T.Vector3(), look = new T.Vector3(), dir = new T.Vector3(), ray = new T.Vector3(), tmp = new T.Vector3()
let dist0 = 6
function camera(dt) {
  const p = G.player, I = G.input, c = G.camera, yaw = I.yaw; look.set(p.pos.x, p.pos.y + 1.75 - p.air * .3, p.pos.z); let want = I.zoom + (G.boss?.dragon ? 5 : G.boss ? 2 : 0) - (p.held.draw != null ? 2.2 : 0)
  if (G.buddy) { look.lerp(tmp.set(G.buddy.pos.x, G.buddy.pos.y + 1.7, G.buddy.pos.z), .5); want += dist(p.pos, G.buddy.pos) * .8 } else { const side = p.held.draw != null ? 1 : .62; look.x += cos(yaw) * side; look.z -= sin(yaw) * side }
  dir.set(sin(yaw) * cos(I.pitch), sin(I.pitch), cos(yaw) * cos(I.pitch)); let len = want
  for (let d = .6; d < want; d += .35) { const x = look.x + dir.x * d, y = look.y + dir.y * d, z = look.z + dir.z * d; if (y < height(x, z) + .3 || blocksNear(x, z).some(b => b.a > .9 && abs(x - b.x) < b.a + .2 && abs(z - b.z) < b.b + .2 && y < height(b.x, b.z) + b.h)) { len = max(.8, d - .4); break } }
  dist0 = len < dist0 ? damp(dist0, len, 22, dt) : damp(dist0, len, 4, dt); eye.copy(look).addScaledVector(dir, dist0); eye.y = max(eye.y, height(eye.x, eye.z) + .4); c.position.copy(eye); const k = G.shake * G.shake * .9 + G.shake * .12; c.lookAt(look); c.position.x += (random() - .5) * k; c.position.y += (random() - .5) * k; c.rotation.z += (random() - .5) * k * .03; const fov = 56 + (G.fx?.speed ?? 0) * 9; if (abs(c.fov - fov) > .05) { c.fov = damp(c.fov, fov, 14, dt); c.updateProjectionMatrix() } c.updateMatrixWorld(); p.rig.root.visible = dist0 > 1.2
}
function aim(p) {
  const c = G.camera, A = p.aim; A.yaw = G.input.yaw + Math.PI; let best = null, score = .11, near = null, nd = 1e9
  for (const a of prey()) { tmp.copy(mid(a)); const d = dist(a.pos, p.pos); if (d > 65) continue; const off = abs(angle(heading(p.pos, a.pos) - A.yaw)); if (off < 1.4 && d < 24 && d + off * 6 < nd) { nd = d + off * 6; near = a } tmp.project(c); if (tmp.z > 1) continue; const e = max(0, hypot(tmp.x * c.aspect, tmp.y) - (a.r + .5) / max(4, d) * 1.4); if (e < score) { score = e; best = a } }
  A.near = near; A.target = best ?? (G.input.touch ? near : null); ray.set(0, 0, -1).applyQuaternion(c.quaternion); A.point.copy(c.position).addScaledVector(ray, 60)
  for (let d = 4; d < 60; d += 1.2) { tmp.copy(c.position).addScaledVector(ray, d); if (tmp.y < height(tmp.x, tmp.z)) { A.point.copy(tmp); break } }
}

// ---------- Vad E gör just nu ----------
function prompt() {
  const p = G.player; let d0 = 9, text, fn; const offer = (pos, r, t, f) => { const d = dist(pos, p.pos); if (d < r && d < d0) { d0 = d; text = t; fn = f } }
  if (p.alive) {
    offer(G.npcs.mira.pos, 4, 'Mira, Adventurers’ Guild', UI.guild); offer(G.npcs.leon.pos, 4, 'Talk to Sir Leon', UI.knight); for (const v of villagers) offer(v.pos, 3.5, `Talk to ${v.name}`, () => UI.talk(v)); for (const r of resting) if (!r.away) offer(r.pos, 2.4, `Talk to ${r.name}`, UI.party)
    for (const b of boxes) if (!b.open) offer(b.pos, 3, 'Open chest', () => openChest(b)); for (const w of stones) if (s.found.includes(w.i)) offer(w.pos, 3, 'Travel by waystone', UI.map)
    for (const a of [...G.enemies, ...G.animals]) { if (a.lootable) offer(a.dragon ? { x: p.pos.x + max(0, dist(a.pos, p.pos) - 6), z: p.pos.z } : a.pos, 2.6 + a.r, `Carve ${a.name}`, () => butcher(a)) }
    const f = nearFire(); if (f) offer(f.pos, 5, f.own || f.village || f.camp ? 'Cook and rest' : 'Cook', UI.kitchen); if (s.track === 4) for (const a of G.animals) if (!a.dead && a.active && ['Hare', 'Fox', 'Deer'].includes(a.name) && !s.observed.includes(a.name)) offer(a.pos, 8, `Sketch the ${a.name.toLowerCase()}`, () => { s.observed.push(a.name); G.earn(25); G.audio.play('quest'); G.hud.tell(`Sketched: ${a.name}`) })
  }
  G.hud.prompt(text, fn)
}

// ---------- Belöningar, död och resor ----------
G.earn = n => { const l = level(); s.exp += n; const now = level(); if (now > l) { const p = G.player; p.life = p.max; G.audio.play('level'); G.fx.pillar(p.pos, 1.2, 7, '#f0d27a', .9); G.fx.rune(p.pos, 2.4, '#f0d27a', 1.4); G.hud.tell(`Level ${now}! More life, stronger attacks.`) } }
G.onKill = (a, src, o) => {
  if (o.midas) { const g = Math.round((a.gold ?? 5) * 1.5); s.gold += g; G.fx.spark(a.pos, '#f0d27a', { n: 14 }) } if (G.player.clsId === 'alchemist') G.player.gain(14)
  s.gold += a.gold ?? 0; G.earn(a.xp ?? 0); if (a.gold) G.hud.loot({ name: `gold, ${a.xp} XP` }, a.gold)
  if (a.kind === 'animal') { s.totals.animal = (s.totals.animal ?? 0) + 1; return } s.totals[a.type ?? 'dragon'] = (s.totals[a.type ?? 'dragon'] ?? 0) + 1; if (a.type === 'slime') s.kills++; if (a.type === 'golem') s.run++
  if (a.dragon) { if (a.index === 3) { give('dragon', 2); give('scale', 3); G.hud.shout('Vesper', '“Enough. You fight like someone who returns things. Bring me my child.” She leaves a shed tail behind.') } else G.hud.tell(`${a.name} is slain. The whole island felt it.`) } save()
}
G.respawn = () => { if (G.manual && G.stay) return; const lost = Math.round(s.gold * .08); s.gold -= lost; clearCombat(); const p = G.player; p.life = p.max; p.sick = p.burn = p.slow = 0; p.place(0, 28); G.input.yaw = 0; G.hud.risen(); G.hud.tell(`Mira drags you home to the Guild.${lost ? ` Carrying fee: ${lost} gold.` : ''}`); for (const e of G.enemies) if (e.state === 'fight' && !e.dragon) e.state = 'return'; save() }
G.travel = (x, z) => { G.player.place(x, z); G.input.yaw = 0; G.fx.pillar(G.player.pos, 1, 6, '#8fd0ea', .6); G.audio.play('blink'); for (const f of G.fighters) if (f !== G.player && !f.minion) f.place(x + random() * 2 - 1, z + 1.5) }
boot()
