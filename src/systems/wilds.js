/** Livet i det vilda: plocka, hugga, tända eld, slå läger, fiska och klara natten. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save, level, perk, rank } from '../core/state.js'
import { height, WATER, blocked, block, unblock, sanctuary, below, inCity, hallAt, seats, biome } from '../world/map.js'
import { growing, fell, regrow, TREES } from '../world/flora.js'
import { fires, spots } from '../world/build.js'
import { Kit } from '../gfx/kit.js'
import { toon, flat } from '../gfx/toon.js'
import { textiles } from '../gfx/textiles.js'
import { items, FISH, graded } from './goods.js'
import { mineAt, loot } from '../world/depths.js'
import { give, have } from './larder.js'
import { slake } from './needs.js'
import { wield, toolTip } from '../actors/props.js'
import { Enemy, tierAt } from '../actors/enemies.js'
import { discard } from '../gfx/kit.js'
import { sin, cos, dist, hypot, random, range, floor, PI, TAU, clamp, max, min, pick, heading } from '../core/math.js'

// ---------- Verktyg ----------
/** Köps hos smeden. kraft = hur få hugg som behövs. */
export const TOOLS = { knife: { name: 'Hunting Knife', price: 45, desc: 'Cuts leaves cleanly and strips bark.' }, axe: { name: 'Woodcutter’s Axe', price: 120, desc: 'Fells trees and splits bark.' }, saw: { name: 'Two-hand Saw', price: 260, desc: 'Fells trees twice as fast, with no wasted wood.' }, pickaxe: { name: 'Pickaxe', price: 180, desc: 'For ore, crystals and stubborn doors.' }, waterskin: { name: 'Extra Waterskin', price: 60, desc: 'Three more sips on the road.' } }
export const RODS = [
  { name: 'Crooked Stick Rod', price: 350, color: '#8a6a4c', desc: 'It is a stick. It has opinions about fish.' }, { name: 'Willow Rod', price: 9500, color: '#a8794a', desc: 'Light, quick, honest. Reaches salmon and eel.' }, { name: 'Masterwork Ash Rod', price: 240000, color: '#c9a56a', desc: 'Golden carp have been known to swim towards it.' },
  { name: 'Moonsilver Rod', price: 3500000, color: '#cfd8f0', desc: 'The line is spun from a dragon’s sigh. Allegedly.' }, { name: 'Leviathan’s Spine', price: 38000000, color: '#2f8f84', desc: 'It is not for fishing. It is for negotiating with the sea.' },
]
const lucky = n => floor(n * perk.luck() + random())
const busy = p => p.busy || p.mount || !p.alive || p.air > .2
/** Tar fram verktyget, spelar rörelsen och lägger tillbaka vapnet. */
function work(clip, tool, n, onHit, done) {
  const p = G.player; if (busy(p)) return; if (tool) wield(p.rig, tool); const c = p.anim.play(clip), beat = c.dur, at = {}; for (let i = 0; i < n; i++) at[(i * beat + c.hit).toFixed(3)] = () => onHit(i)
  p.act(clip, { face: p.yaw, walk: 0, still: true, lock: n * beat, at }); p.action.dur = n * beat; p.action.cancel = () => { if (tool) wield(p.rig, null) }; p.action.events.push([n * beat - .02, () => { p.anim.stop(); if (tool) wield(p.rig, null); done?.() }])
}

// ---------- Plocka och hugga ----------
const face = t => { const p = G.player; p.yaw = heading(p.pos, t) }
export function forage(t) {
  const p = G.player; if (busy(p)) return; face(t)
  if (t.kind === 'bush') return p.act('gather', { face: p.yaw, walk: 0, still: true, at: { .6: () => { t.e.picked = s.day; const b = biome(t.x, t.z), n = lucky(1 + random()); give('herb', n); if (random() < .5) give('berries', 1 + floor(random() * 3)); if (random() < .5) give('leaf', 2); if (random() < .4) give('button', 1 + floor(random() * 2)); if (b === 'deep' && random() < .3) give('shroom', 1); G.audio.play('pickup', p.pos); save() } } })
  if (t.kind === 'shroom') return p.act('gather', { face: p.yaw, walk: 0, still: true, at: { .6: () => { t.e.picked = s.day; give('shroom', lucky(1)); if (random() < .6) give('button', lucky(2)); G.audio.play('pickup', p.pos); save() } } })
  if (t.kind === 'rock') return p.act('gather', { face: p.yaw, walk: 0, still: true, at: { .6: () => { t.e.taken = (t.e.taken ?? 0) + 1; give('stone', lucky(2)); G.audio.play('stone', p.pos, .5); save() } } })
  // träd: löv för hand eller med kniv, bark kräver kniv eller yxa
  const blade = s.tools.knife ? 'knife' : s.tools.axe ? 'axe' : null; t.e.picks = (t.e.picks ?? 0) + 1
  p.act('pick', { face: p.yaw, walk: 0, still: true, at: { .7: () => { give('leaf', lucky(blade === 'knife' ? 3 : 2)); if (random() < .55) give('stick', 1); if (blade) give('bark', lucky(blade === 'knife' ? 2 : 1)); else G.hud.hint('bark', 'Bark needs a knife or an axe. The smith sells both.'); G.audio.play('pickup', p.pos); G.fx.puff({ x: t.x, y: p.pos.y + 1.8, z: t.z }, ['#7fa356', '#93b052'], { n: 8, size: .14, speed: 1.4 }); save() } } })
}
const fallen = []
export function chop(t) {
  const p = G.player, tool = s.tools.saw ? 'saw' : s.tools.axe ? 'axe' : null; if (!tool) return G.hud.tell('You need an axe or a saw. Hakon at Ironheart Arms sells both.'); face(t); const saw = tool === 'saw'
  work(saw ? 'sawing' : 'chopwood', tool, saw ? 4 : 5, () => { G.audio.play('chop', p.pos); G.fx.chunk({ x: p.pos.x + sin(p.yaw) * .7, y: p.pos.y + 1, z: p.pos.z + cos(p.yaw) * .7 }, '#c9a06a', { n: 5, size: .07, speed: 3, life: .7 }) }, () => {
    if (t.e.gone) return; const F = fell(t), g = new T.Group(); for (const [geo, mat, solid] of F.parts) { const m = new T.Mesh(geo, mat.clone()); m.material.onBeforeCompile = mat.onBeforeCompile; m.material.customProgramCacheKey = mat.customProgramCacheKey; m.material.color.set(solid ?? F.color); m.castShadow = true; g.add(m) }
    g.position.set(t.x, height(t.x, t.z), t.z); g.scale.setScalar(F.size); g.rotation.set(0, F.turn, 0); const pivot = new T.Group(); pivot.position.copy(g.position); g.position.set(0, 0, 0); pivot.add(g); G.scene.add(pivot); const y = p.yaw; pivot.userData = { t: 0, axis: new T.Vector3(cos(y), 0, -sin(y)) }; fallen.push({ g: pivot, t: 0, tree: t, day: s.day + 3, yaw: y }); G.audio.play('timber', p.pos)
    give('log', lucky(saw ? 3 : 2)); give('stick', lucky(4)); give('bark', lucky(2)); give('leaf', 3); save()
  })
}
/** Hacka loss malm. Smeden får ut mer. */
export function dig(n) {
  const p = G.player; if (!s.tools.pickaxe) return G.hud.tell('You need a pickaxe. Hakon at Ironheart Arms sells them.'); if (busy(p)) return; face(n.pos); let got = false
  work('mine', 'pickaxe', n.hp, () => { if (!got && mineAt(n)) { got = true; give(n.kind, lucky(p.clsId === 'smith' ? 3 : 2)); if (n.kind !== 'gem' && random() < .06 * perk.luck()) { give('gem', 1); G.hud.tell('Something red falls out of the rock.') } G.earn(ORE_XP[n.kind] ?? 20); save() } }, () => {})
}
const ORE_XP = { coal: 6, copper: 10, iron: 22, silver: 60, mythril: 180, adamant: 460, orichalcum: 1100, gem: 90 }
/** Kistor under jord: guld och något användbart från våningen. */
export function openCoffer(c) { const p = G.player; if (busy(p)) return; face(c.pos); p.act('gather', { face: p.yaw, walk: 0, still: true, at: { .5: () => { const F = loot(c); if (!F) return; const o = pick(F.ore)[0]; give(o, 1 + floor(random() * 3)); if (random() < .5) give(graded(pick(['potion', 'mana', 'potion2', 'mana2', 'might']), random() < .3 ? 2 : 1), 1); save() } } }) }
/** Avbruten av ett slag? Lägg tillbaka vapnet. */
function tidy() { const p = G.player; if (p.rig.tool && !p.action && !angling) wield(p.rig, null) }

// ---------- Läger ----------
export const NEEDS = { fire: { stick: 3, stone: 4 }, tent: { hide: 3, stick: 5 } }
const kindling = () => have('leaf') + have('bark')
export const can = k => Object.entries(NEEDS[k]).every(([id, n]) => have(id) >= n) && (k !== 'fire' || kindling() >= 2 || G.player.clsId === 'mage')
const camp = G.camp = { fire: null, tent: null }
const inFront = d => { const p = G.player; return [p.pos.x + sin(p.yaw) * d, p.pos.z + cos(p.yaw) * d] }
export function buildFire() {
  const p = G.player; if (p.calm < 3 || busy(p)) return G.hud.tell('Not now.'); if (!can('fire')) return G.hud.tell('A fire needs 3 sticks, 4 stones and 2 leaves or bark to light it.'); const [x, z] = inFront(1.5); if (height(x, z) < WATER + .1) return G.hud.tell('Fire and water. Pick one.'); if (inCity(x, z) || hallAt(x, z) && !below(p.pos)) return G.hud.tell('The guards take a dim view of campfires in the street.')
  p.act('gather', { face: p.yaw, walk: 0, still: true, speed: .7, at: { .6: () => {
    for (const k in NEEDS.fire) give(k, -NEEDS.fire[k]); if (p.clsId !== 'mage') { let n = 2; for (const k of ['leaf', 'bark']) { const u = min(n, have(k)); if (u) give(k, -u); n -= u } } if (camp.fire) douse(); const g = new T.Group(); for (let i = 0; i < 4; i++) { const m = new T.Mesh(new T.CylinderGeometry(.05, .06, .85, 7), toon({ color: '#6b4538' })); m.position.y = .2; m.rotation.set(1.15, i * .8, 0); g.add(m) } for (let i = 0; i < 9; i++) { const m = new T.Mesh(new T.DodecahedronGeometry(.13), toon({ color: ['#77707f', '#8d8a90'][i % 2] })); m.position.set(sin(i * .7) * .5, .05, cos(i * .7) * .5); g.add(m) }
    g.position.set(x, height(x, z), z); G.scene.add(g); camp.fire = { pos: g.position, size: .62, own: true, g, fuel: 420 }; fires.push(camp.fire); G.audio.play('fire', p.pos); G.fx.explode({ x, y: g.position.y + .3, z }, .6); G.hud.tell('The fire catches. Keep it fed with sticks or logs.'); save() } } })
}
export function feedFire() { const f = camp.fire, id = have('log') ? 'log' : 'stick'; if (!f || !have(id)) return G.hud.tell('You have nothing to burn.'); give(id, -1); f.fuel = min(900, f.fuel + (id === 'log' ? 260 : 80)); G.audio.play('fire', f.pos, .7); G.fx.spark({ x: f.pos.x, y: f.pos.y + .4, z: f.pos.z }, '#f7b45c', { n: 12, speed: 4, g: -1 }) }
function douse() { const f = camp.fire; G.scene.remove(f.g); if (f.flame) G.scene.remove(f.flame); fires.splice(fires.indexOf(f), 1); camp.fire = null; G.fx.puff(f.pos, '#9a94a0', { n: 10, size: .4, rise: 1.5 }) }
let tentModel
function tentMesh() {
  tentModel ??= (() => { const k = new Kit(); k.bone('b', null, 0, 0, 0); const H = 2.35, W = 1.45, L = 1.6, hides = ['#9a7b58', '#8c6a4c', '#a58a66', '#7d6148']
    for (const s of [-1, 1]) { for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) { const z0 = -L + i * L / 2, z1 = z0 + L / 2 + .03, y0 = j / 3, y1 = (j + 1) / 3 + .02, P = (y, z) => [s * W * (1 - y) + s * .03 * sin(j * 2 + i), H * y + .02, z]; k.cloak('leather', 1, 1); k.cloth('b', 2, 2, (a, b) => [...P(a ? y0 : y1, b ? z1 : z0), { b: 1 }], hides[(i + j * 2 + (s > 0 ? 1 : 0)) % 4]); k.cloak(null) } for (const z of [-L, L]) k.add('b', 'cyl', '#6b4538', [s * W * .47, H * .52, z], [.07, H * 1.2, .07], [0, 0, s * .555]) }
    k.add('b', 'cyl', '#6b4538', [0, H + .02, 0], [.08, L * 2.3, .08], [PI / 2, 0, 0]); k.cloth('b', 2, 2, (a, b) => [(b ? 1 : -1) * (a ? W : .02), a ? .02 : H, -L + .03, { b: 1 }], '#7d6148'); for (const s of [-1, 1]) k.cloth('b', 2, 2, (a, b) => [s * (a ? (b ? W : W * .62) : .02), a ? .02 : H, L - (b ? 0 : -.18), { b: 1 }], '#a58a66'); k.add('b', 'box', '#8a4f47', [0, .08, -.1], [1.1, .12, 2.4]).add('b', 'round', '#e6dcc8', [0, .2, -1.1], [.7, .2, .36]); return k.bake(3) })()
  const m = new T.Mesh(tentModel.geometry, toon({ vertexColors: true, side: T.DoubleSide }, { fabric: textiles() })); m.castShadow = m.receiveShadow = true; return m
}
function pitch(x, z, yaw) { const m = tentMesh(), y = min(...[[-1, -1], [1, -1], [-1, 1], [1, 1], [0, 0]].map(([a, b]) => height(x + a, z + b))); m.position.set(x, y + .02, z); m.rotation.y = yaw; G.scene.add(m); const B = [-1, 1].map(q => block(x + cos(yaw) * q * 1.25, z - sin(yaw) * q * 1.25, .28 + Math.abs(sin(yaw)) * 1.1, .28 + Math.abs(cos(yaw)) * 1.1, 1.4)); camp.tent = { x, z, m, B } }
export function buildTent() {
  const p = G.player; if (p.calm < 3 || busy(p)) return G.hud.tell('Not now.'); if (!can('tent')) return G.hud.tell('A tent needs 3 hides and 5 sticks.'); const [x, z] = inFront(2.6); if (sanctuary(x, z).d < -2 || below(p.pos) || blocked(x, z, 1.6) || height(x, z) < WATER + .3) return G.hud.tell('There is no room for a tent here.')
  p.act('gather', { face: p.yaw, walk: 0, still: true, speed: .6, at: { .6: () => { for (const k in NEEDS.tent) give(k, -NEEDS.tent[k]); if (camp.tent) strike(false); pitch(x, z, p.yaw + PI); s.tent = { x, z, r: p.yaw + PI }; G.audio.play('land', p.pos); G.fx.puff({ x, y: height(x, z) + .5, z }, '#cbb99c', { n: 14, size: .5, speed: 2 }); G.hud.tell('Your tent is up. Step inside to keep warm, or sleep until morning.'); save() } } })
}
/** Packar ihop. Skinnen går att använda igen. */
export function strike(refund = true) { const t = camp.tent; if (!t) return; G.scene.remove(t.m); unblock(t.B); camp.tent = null; s.tent = null; if (refund) { give('hide', 3); give('stick', 4) } save() }
export function sleep(where = 'tent') {
  const p = G.player; if (G.enemies.some(e => !e.dead && e.active && e.state === 'fight')) return G.hud.tell('Not while something is trying to eat you.'); G.hud.nap(); const from = G.day, hours = ((1.0 - from) * 24 + 24) % 24
  setTimeout(() => { if (where === 'tent' && !camp.fire && random() < .22) { G.day = .75; G.hud.tell('Something is outside the tent.'); prowl(3); return } G.dawn?.(); G.day = .02; s.food = max(4, s.food - hours * 1.6); s.water = max(4, s.water - hours * 2); s.warmth = 100; p.life = p.max; p.res = p.pool; p.buffs.rested = 600; G.hud.tell('You sleep until morning. Rested, and a little hungry.'); save() }, 650)
}

// ---------- Vatten ----------
/** Vatten inom räckhåll: { x, z, y, clean } */
export function waterNear(r = 2.6) { const p = G.player; for (const w of spots.wells ?? []) if (dist(w, p.pos) < (w.r ?? 1) + 1.9) return { ...w, clean: true }; for (let d = .8; d <= r; d += .6) { const x = p.pos.x + sin(p.yaw) * d, z = p.pos.z + cos(p.yaw) * d; if (!below({ x }) && height(x, z) < WATER - .15) return { x, z, y: WATER } } return null }
export const skinMax = () => 3 * (s.skins ?? 1)
export function drinkFrom(w) { const p = G.player; if (busy(p)) return; p.act('gather', { face: heading(p.pos, w), walk: 0, still: true, at: { .6: () => { slake(60); G.audio.play('splash', p.pos, .6); G.ripple?.(w.x, w.z, .5); if (s.skin < skinMax()) { s.skin = skinMax(); G.hud.tell('You drink, and fill your waterskins.') } if (!w.clean && random() < .12) { p.sick = 5; G.hud.tell('That tasted of frog.') } save() } } }) }
export function sip() { const p = G.player; if (busy(p)) return; if (!s.skin) return G.hud.tell('Your waterskin is empty. Fill it at a well, a fountain or a lake.'); p.anim.what = { id: 'waterskin' }; p.act('drink', { face: null, walk: .7, lock: .8, speed: 1.2, at: { .9: () => { s.skin--; slake(34); G.audio.play('bubble', p.pos, .5); save() } } }) }

// ---------- Fiske ----------
let angling = null
export const fishing = () => angling
const line = (() => { let L; return () => { if (L) return L; const g = new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute(new Array(36).fill(0), 3)); L = new T.Line(g, new T.LineBasicMaterial({ color: '#f3ead6' })); L.frustumCulled = false; L.visible = false; G.scene.add(L); return L } })()
let bob
export function castLine(w) {
  const p = G.player, r = RODS[s.rod]; if (!r) return G.hud.tell('You need a fishing rod. Fishmongers sell them, at prices that make grown men weep.'); if (busy(p) || angling) return; const y = heading(p.pos, w); let d = 3; while (d < 9 && height(p.pos.x + sin(y) * d, p.pos.z + cos(y) * d) < WATER - .3) d += .5; const x = p.pos.x + sin(y) * d, z = p.pos.z + cos(y) * d
  p.yaw = y; wield(p.rig, 'rod', r.color); p.act('cast', { face: y, walk: 0, still: true, lock: .9, at: { .5: () => { G.audio.play('swing', p.pos, .6) } } }); bob ??= (() => { const g = new T.Group(), a = new T.Mesh(new T.SphereGeometry(.07, 10, 8), toon({ color: '#c8504a' })), b = new T.Mesh(new T.SphereGeometry(.072, 10, 8, 0, TAU, 0, PI / 2), toon({ color: '#f3ead6' })); g.add(a, b); G.scene.add(g); return g })(); bob.visible = true
  angling = { x, z, y: WATER, t: 0, state: 'fly', wait: range(3.5, 11) / (1 + s.rod * .22) / perk.luck() ** .4, yaw: y, act: p.action, reel: 0 }
}
function hook() { const L = Object.entries(FISH).filter(([, f]) => f[5] <= s.rod), w = L.map(([, f]) => f[3] ** (1 / (1 + s.rod * .12)) * (f[3] < 10 ? perk.luck() : 1)); let r = random() * w.reduce((a, b) => a + b, 0); for (let i = 0; i < L.length; i++) if ((r -= w[i]) <= 0) return L[i][0]; return 'roach' }
export function endFishing(text) { if (!angling) return; angling = null; bob.visible = false; line().visible = false; const p = G.player; p.anim.stop(); wield(p.rig, null); if (text) G.hud.tell(text) }
/** Rycket och dragkampen. Håll in för att veva, släpp när linan spänns för hårt. */
export function tug() { const a = angling; if (!a) return false; if (a.state === 'bite') { a.state = 'fight'; a.fish = hook(); const f = FISH[a.fish]; a.power = clamp(f[4] - s.rod * .07 + .1, .12, .95); a.tension = .3; a.reel = .12; a.dir = 1; G.player.anim.play('reel'); G.audio.play('splash', a, 1); G.ripple?.(a.x, a.z, 1); return true } if (a.state === 'wait') { endFishing('You reel in an empty hook.'); return true } return a.state !== 'fly' }
const tp = new T.Vector3()
function fish(dt) {
  const a = angling, p = G.player; if (!a) return; a.t += dt; if (!p.alive || p.stun > 0 || p.wish && a.state !== 'fight' || dist(p.pos, a) > 13 || p.action && p.action !== a.act) return endFishing(a.state === 'fight' ? 'You let go. The fish does not.' : null); p.yaw = a.yaw; p.calm = max(p.calm, 1)
  if (a.state === 'fly') { if (a.t > .95) { a.state = 'wait'; a.t = 0; p.anim.play('angle'); G.audio.play('splash', a, .5); G.ripple?.(a.x, a.z, .5) } }
  else if (a.state === 'wait') { if (random() < dt * .3) G.ripple?.(a.x, a.z, .15); if (a.t > a.wait) { a.state = 'bite'; a.t = 0; G.audio.play('splash', a, .9); G.ripple?.(a.x, a.z, .8); G.hud.popup({ x: a.x, y: WATER + .5, z: a.z }, '!', 'alarm'); G.audio.play('quest', null, .4) } }
  else if (a.state === 'bite') { if (a.t > .95 + s.rod * .18) { a.state = 'wait'; a.t = 0; a.wait = range(4, 10); G.hud.tell('It got away with your bait. Press E, or attack, the moment it bites.') } }
  else { const hold = G.input.reeling; a.surge = (a.surge ?? 0) - dt; if (a.surge < 0) { a.surge = range(.5, 1.6); a.dir = random() < a.power ? 1.5 : .4 } a.tension = clamp(a.tension + (hold ? dt * (.34 + a.power * a.dir * .62) : -dt * (.75 - a.power * .25)), 0, 1.02); a.reel = clamp(a.reel + (hold ? dt * (.26 - a.power * .12 + s.rod * .02) : -dt * a.power * .12), 0, 1); if (random() < dt * 5) G.ripple?.(a.x + range(-.5, .5), a.z + range(-.5, .5), .4)
    if (a.tension >= 1) return endFishing('SNAP. The line breaks. Let go of the button when it strains.'); if (a.reel <= 0) return endFishing('The hook comes loose.')
    if (a.reel >= 1) { const id = a.fish; endFishing(); give(id, 1); G.audio.play('quest'); G.fx.spark({ x: p.pos.x, y: p.pos.y + 1.4, z: p.pos.z }, '#cfe8ea', { n: 16, speed: 4 }); s.catch ??= {}; s.catch[id] = (s.catch[id] ?? 0) + 1; G.earn(6 + Math.round(items[id].sell ** .5 * 4)); if (items[id].sell > 1000) G.hud.system('A rare catch', [`<b>${items[id].name}</b>, worth ${items[id].sell.toLocaleString('en')} gold.`]); else G.hud.tell(`You land a ${items[id].name}.`); save(); return } }
  const k = a.state === 'fly' ? clamp((a.t - .5) / .45) : 1, tip = p.rig.tool ? toolTip(p.rig, 2.2, tp) : tp.copy(p.pos); const f = a.state === 'fight', bx = tip.x + (a.x + (f ? sin(G.time * 3) * 1.2 : 0) - tip.x) * k, bz = tip.z + (a.z + (f ? cos(G.time * 2.3) * 1.2 : 0) - tip.z) * k, by = k < 1 ? tip.y + (WATER - tip.y) * k + sin(k * PI) * 1.6 : WATER + (a.state === 'bite' ? -.12 : .03 + sin(G.time * 2) * .02); bob.position.set(bx, by, bz)
  const L = line(), P = L.geometry.attributes.position, sag = f ? .05 : .6; L.visible = true; for (let i = 0; i < 12; i++) { const u = i / 11; P.setXYZ(i, tip.x + (bx - tip.x) * u, tip.y + (by - tip.y) * u - sin(u * PI) * sag, tip.z + (bz - tip.z) * u) } P.needsUpdate = true
}

// ---------- Natten ----------
let next = 40; const packs = []
/** Det som bara rör sig när solen är nere. Eld håller dem på avstånd. */
export function prowl(n = 2 + (random() < .4 ? 1 : 0)) { const p = G.player, a = random() * TAU; for (let i = 0; i < n; i++) { const r = range(22, 28), x = p.pos.x + sin(a + i * .35) * r, z = p.pos.z + cos(a + i * .35) * r; if (blocked(x, z, 1) || height(x, z) < WATER || sanctuary(x, z).d < 6) continue; const e = new Enemy('stalker', x, z, { tier: tierAt(x, z), prowler: true }); G.enemies.push(e); packs.push(e); e.alert(p, i > 0) } }
function night(dt) {
  const p = G.player, dark = (G.night ?? 0) > .6 && !below(p.pos); for (const e of [...packs]) { const d = dist(e.pos, p.pos), f = !e.dead && fires.find(f => dist(f.pos, e.pos) < 8.5 + f.size); if (f) { e.scare = f; e.state = 'flee'; e.t = 1.2 } if (d > 90 || !dark && !e.dead && d > 12 || e.dead && e.corpseT <= 0) { e.trail?.remove(); discard(e.rig); const i = G.enemies.indexOf(e); if (i >= 0) G.enemies.splice(i, 1); packs.splice(packs.indexOf(e), 1) } }
  if (!dark || !p.alive || G.god || G.manual && !G.nightTest) return; if (sanctuary(p.pos.x, p.pos.z).d < 14 || fires.some(f => dist(f.pos, p.pos) < 13) || packs.filter(e => !e.dead).length > 4) { next = max(next, 12); return } if ((next -= dt) < 0) { next = range(38, 80); prowl(); G.audio.voice('wolf', 'alert', p.pos, .7); G.hud.hint('night', 'Something is hunting you. Fire keeps the night away.') }
}

/** Brunnar, ståndsmärken och annat som behöver räknas varje bild. */
export function updateWilds(dt) {
  tidy(); fish(dt); night(dt)
  if (camp.fire && !below(camp.fire.pos)) { camp.fire.fuel -= dt; if (camp.fire.fuel < 0) { douse(); G.hud.tell('Your fire has burned out.') } } else if (camp.fire && (camp.fire.fuel -= dt) < 0) douse()
  if (s.tent && !camp.tent) pitch(s.tent.x, s.tent.z, s.tent.r)
  for (const f of [...fallen]) { f.t += dt; const g = f.g, a = min(1, f.t / 1.3), k = a * a * 1.45; g.quaternion.setFromAxisAngle(g.userData.axis, k); if (a >= 1 && !f.down) { f.down = true; G.audio.play('boom', g.position, .5); G.shake = max(G.shake, .15); G.fx.puff({ x: g.position.x + sin(f.yaw) * 3, y: g.position.y + .4, z: g.position.z + cos(f.yaw) * 3 }, ['#7fa356', '#cbb99c'], { n: 22, size: .5, speed: 4 }) } if (f.t > 4) g.position.y -= dt * .6; if (f.t > 6.5 && g.parent) g.removeFromParent(); if (s.day >= f.day && dist(f.tree, G.player.pos) > 40) { regrow(f.tree); fallen.splice(fallen.indexOf(f), 1) } }
}
/** Vad som finns att göra just här. offer(pos, räckvidd, text, funktion, tangent) */
export function chances(offer) {
  const p = G.player.pos; if (angling || G.player.mount) return; const wild = !inCity(p.x, p.z) && !hallAt(p.x, p.z) && !below(G.player.pos)
  if (camp.tent && dist(camp.tent, p) < 2.6) { offer(camp.tent, 2.6, 'Sleep in the tent', () => sleep('tent')); offer(camp.tent, 2.6, 'Pack up the tent', () => strike(), 'o') }
  const w = waterNear(); if (w) { offer(w, 9, w.clean ? 'Drink and fill your waterskins' : 'Drink from the water', () => drinkFrom(w)); if (!w.clean && s.rod != null) offer(w, 9, 'Cast your line', () => castLine(w), 'o') }
  if (!wild) return; const t = growing(p, 1.9, TREES); if (t) { if ((t.e.picks ?? 0) < 4) offer(t, 9, s.tools.knife || s.tools.axe ? 'Gather leaves and bark' : 'Pick leaves', () => forage(t)); offer(t, 9, s.tools.saw ? 'Saw down the tree' : 'Chop down the tree', () => chop(t), 'o'); return }
  const b = growing(p, 1.7, ['bush', 'shroom']); if (b && b.e.picked !== s.day) return offer(b, 9, b.kind === 'bush' ? 'Search the bush for herbs' : 'Pick the glowcap', () => forage(b)); const r = growing(p, 1.5, ['rock']); if (r && (r.e.taken ?? 0) < 4) offer(r, 9, 'Pick up stones', () => forage(r))
}
void flat; void pick; void hypot; void seats; void level; void rank
