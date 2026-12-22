/**
 * De fem klasserna. Var och en har egen resurs, eget vapen, eget sätt att
 * försvara sig och egna förmågor – inget delas mellan dem.
 * Knappar: lmb, rmb, z, x, c, q (stora anfallet) och shift (förflyttning).
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { V, arc, area, strike, shoot, zone, zonesOf, lob, mid, prey, foes, popup } from './combat.js'
import { height, move } from '../world/map.js'
import { Homunculus } from './fighter.js'
import { slime, quadruped } from '../actors/beasts.js'
import { lathe } from '../gfx/kit.js'
import { toon, flat } from '../gfx/toon.js'
import { sin, cos, PI, TAU, dist, range, max, clamp, hypot, heading, random, abs, angle } from '../core/math.js'

const snd = (n, f, k) => G.audio.play(n, f.pos, k)
const front = (f, d = 1, y = 1.2) => V(f.pos.x + sin(f.yaw) * d, f.pos.y + y, f.pos.z + cos(f.yaw) * d)
const dirTo = (from, to) => to.clone().sub(from).normalize()
const muzzle = f => front(f, .7, 1.45)
/** Mot målet om det finns ett, annars dit kameran pekar. */
const aimAt = f => f.aim.target ? mid(f.aim.target) : f.aim.point.clone()
const groundAim = (f, reach) => { const p = f.aim.target ? f.aim.target.pos.clone() : f.aim.point.clone(), d = hypot(p.x - f.pos.x, p.z - f.pos.z); if (d > reach) { p.x = f.pos.x + (p.x - f.pos.x) * reach / d; p.z = f.pos.z + (p.z - f.pos.z) * reach / d } p.y = height(p.x, p.z); return p }
/** Närstrid: vänd mot närmaste fiende framför och ta ett kliv in. */
function engage(f, reach) {
  let best = null, score = 1e9
  for (const a of prey(f)) { if (a.friendly?.(f) && f.aim.target !== a) continue; const d = dist(a.pos, f.pos) - a.r, off = abs(angle(heading(f.pos, a.pos) - f.aim.yaw)); if (d > reach + 2.2 || off > 1.25) continue; const k = d + off * 2; if (k < score) { score = k; best = a } }
  const yaw = best ? heading(f.pos, best.pos) : f.aim.yaw, d = best ? dist(best.pos, f.pos) - best.r : 9
  if (d > 1.1) f.dashTo(yaw, clamp(d - 1, .5, 1.7), .13)
  return yaw
}
const arrowGeo = (() => { const g = new T.CylinderGeometry(.022, .022, .95, 5).rotateX(PI / 2); return g })(), headGeo = new T.ConeGeometry(.06, .2, 5).rotateX(PI / 2).translate(0, 0, .55), fletch = new T.BoxGeometry(.14, .012, .2).translate(0, 0, -.4)
function arrow(color = '#c5533f', glow) { const g = new T.Group(); g.add(new T.Mesh(arrowGeo, glow ? flat(glow) : toon({ color: '#7a5a40' })), new T.Mesh(headGeo, flat(glow ?? '#d9dde0')), new T.Mesh(fletch, flat(color)), new T.Mesh(fletch.clone().rotateZ(PI / 2), flat(color))); return g }
const flaskGeo = lathe([[0, -.13], [.13, -.09], [.14, .02], [.05, .12], [.05, .22]], 8), orbGeo = new T.IcosahedronGeometry(1, 2)
const orb = (r, color) => { const m = new T.Mesh(orbGeo, flat(color)); m.scale.setScalar(r); return m }
const streak = (color, size = .1) => p => { G.fx.puffs.add({ p: p.pos.clone(), v: V(range(-.4, .4), range(-.2, .5), range(-.4, .4)), size: size * range(.6, 1.3), life: .28, color: Array.isArray(color) ? color[Math.floor(random() * color.length)] : color }) }

// ================= SWORDSMAN =================
/** Snabb duellant. Träffar bygger Spirit, en parering öppnar för ett kritiskt motanfall. */
const swordsman = {
  name: 'Swordsman', tagline: 'Fast blade, perfect timing', role: 'Melee duelist', difficulty: 2, hp: 1.15, speed: 1.08, stance: 'sword', blade: [.25, 1.28], trail: '#cfe6f5',
  res: { name: 'Spirit', color: '#d9694f', max: 100, start: 0, regen: 0 },
  about: 'Chain swift cuts to build Spirit. Parry a blow at the last moment to stagger the attacker and land a guaranteed critical.',
  look: o => ({ outfit: 'swordsman', weapon: 'sword', coat: '#2d4468', cape: '#2d4468', scarf: '#a93a3f', ...o.kit }),
  parried(f, src, at) {
    snd('parry', f, 1.4); G.fx.icon(at, 'star', '#fff6d8', { size: 5, life: .25, rise: 0 }); G.fx.spark(at, '#ffe9a8', { n: 26, speed: 12 }); G.slowmo = .28; f.gain(35); f.critNext = true; f.immune = .5; f.parry = 0; f.action = null; popup(f.pos, 'PARRY!', 'gold'); if (src?.stagger) src.stagger(src.boss ? .7 : 1.8)
  },
  skills: {
    lmb: { name: 'Sword Combo', icon: 'sword', desc: 'Three-hit chain. The third cut hits everything in front of you hard.', use(f) {
      const i = f.comboT > 0 ? f.combo : 0, yaw = engage(f, 2.6); f.combo = (i + 1) % 3; f.comboT = 1; const last = i === 2
      f.act(['slash1', 'slash2', 'slash3'][i], { face: yaw, lock: last ? .5 : .27, walk: .2, at: { [last ? .27 : .13]: () => { snd(last ? 'swingHeavy' : 'swing', f); G.fx.crescent(f.pos, f.yaw, last ? { r: 3, tilt: 1.35, color: '#f7d9a0', h: 1.3, arc: 2.9 } : { r: 2.7, tilt: i ? .28 : -.22, flip: i ? -1 : 1 }); const n = arc(f, last ? 2.9 : 2.6, last ? .9 : 1.15, last ? 44 : 23, { heavy: last, kb: last ? 7 : 2, stun: last ? .5 : .12, blade: true }); if (last && n) G.fx.shock(front(f, 1.8, 0), 2.2) } } })
    } },
    rmb: { name: 'Parry', icon: 'parry', cd: .75, desc: 'A split-second deflection. Succeed and your next hit is a critical.', use(f) { f.act('parry', { lock: .34, walk: .1 }); f.parry = .3; snd('swing', f, .5) } },
    z: { name: 'Flash Step', icon: 'flash', cost: 25, cd: 2.5, desc: 'Dash through enemies, cutting everyone in your path.', use(f) {
      const yaw = f.aim.target ? heading(f.pos, f.aim.target.pos) : f.aim.yaw, hit = new Set(), a = f.pos.clone(); f.dashTo(yaw, 9, .17); f.act('lunge', { face: yaw, lock: .34, walk: 0, immune: .4 }); snd('dash', f); snd('swingHeavy', f); G.fx.speedLines(.8)
      zone({ pos: f.pos, life: .2, every: .016, fn: () => { for (const t of prey(f)) if (!hit.has(t) && dist(t.pos, f.pos) < t.r + 1.7) { hit.add(t); strike(f, t, 52, { heavy: true, stun: .5, skill: true, blade: true }) } }, end: () => { const b = f.pos.clone(); for (const k of [.7, 1.1, 1.5]) G.fx.bolt(V(a.x, a.y + k, a.z), V(b.x, b.y + k, b.z), '#cfe6f5', { jag: .05, width: .025, life: .22, n: 3 }); if (hit.size) G.slowmo = .1 } })
    } },
    x: { name: 'Whirlwind', icon: 'spin', cost: 35, cd: 5, desc: 'Spin through a crowd while you keep moving.', use(f) {
      f.act('spin', { lock: .85, walk: .75, armor: true }); [.1, .33, .56, .78].forEach((t, i) => { f.action.events.push([t, () => { snd('swing', f, 1.2); G.fx.crescent(f.pos, f.yaw + i * 2, { r: 3.4, arc: 5.4, width: .4, life: .26, color: '#cfe6f5' }); area(f, f.pos, 3.2, 27, { kb: 3, stun: .15, skill: true, blade: true }); G.fx.puff(f.pos, '#e5dcc6', { n: 5, size: .25, speed: 4 }) }]) })
    } },
    c: { name: 'Blade Dance', icon: 'dance', cost: 40, cd: 14, desc: 'For 8 seconds you strike 35 % faster and each cut heals you.', use(f) { f.buffs.haste = 8; f.act('roar', { speed: 1.8, lock: .35 }); snd('cast', f); G.fx.rune(f.pos, 2, '#e08a6a', .8); G.fx.pillar(f.pos, .9, 3.5, '#e08a6a', .5) } },
    q: { name: 'Heaven’s Edge', icon: 'heaven', cost: 100, cd: 8, desc: 'Leap skyward and split the ground with a wave of steel. Needs full Spirit.', use(f) {
      const yaw = engage(f, 5); f.vy = 13; f.act('skyfall', { face: yaw, lock: 1.05, walk: .3, immune: 1.1, at: { .05: () => snd('jump', f), .62: () => { f.vy = -30 }, .74: () => {
        const y = f.yaw, o = f.pos.clone(); snd('boom', f, 1.3); snd('swingHeavy', f, 1.5); G.shake = .7; G.slowmo = .14; G.fx.speedLines(1); G.fx.shock(o, 6, '#f7d9a0'); area(f, front(f, 2, 0), 5, 150, { heavy: true, kb: 12, stun: 1.2, skill: true })
        const hit = new Set(); zone({ pos: o.clone(), life: .75, every: .05, i: 0, fn(z) { z.i++; const p = V(o.x + sin(y) * (2 + z.i * 1.9), 0, o.z + cos(y) * (2 + z.i * 1.9)); p.y = height(p.x, p.z); G.fx.crescent(p, y, { r: 2.6, tilt: 1.57, arc: 3, life: .3, color: '#f7d9a0', h: 1.2 }); G.fx.pillar(p, .7, 4.5, '#ffe9b8', .35); G.fx.chunk(p, '#8d7c6b', { n: 3 }); for (const t of prey(f)) if (!hit.has(t) && dist(t.pos, p) < t.r + 2.3) { hit.add(t); strike(f, t, 135, { heavy: true, kb: 9, stun: 1, skill: true }) } } })
      } } })
    } },
    shift: { name: 'Quickstep', icon: 'step', cd: 1.1, desc: 'A short, invulnerable step.', use(f) { step(f, 5.2, .15, .28) } },
  },
}
swordsman.dealt = (f, a, n, o) => { if (!o.skill) f.gain(9); if (f.buffs.haste) f.heal(f.max * .018, true) }

function step(f, d, t, immune, clip) {
  const yaw = f.wish ? Math.atan2(f.wish.x, f.wish.z) : f.yaw; f.action = null; f.guard = 0; f.dashTo(yaw, d, t); f.immune = max(f.immune, immune); snd('dash', f); if (clip) { f.act(clip, { face: yaw, lock: t + .1, walk: .4 }) } else f.yaw = yaw; G.fx.puff(f.pos, '#e5dcc6', { n: 7, size: .24, speed: 2 }); if (f === G.player) G.fx.speedLines(.35)
}

// ================= HEAVY KNIGHT =================
/** Muren. Långsam och orubblig, blir starkare av att ta emot stryk. */
const knight = {
  name: 'Heavy Knight', tagline: 'The wall that hits back', role: 'Tank', difficulty: 1, hp: 1.75, speed: .8, stance: 'hammer', blade: [.75, 1.35], trail: '#f0c987', armor: .28, sturdy: true, guardWalk: .5,
  res: { name: 'Resolve', color: '#d9a441', max: 100, start: 20, regen: 1.5 },
  about: 'Raise the tower shield and let them come. Every blow you block or endure becomes Resolve for your hammer.',
  look: o => ({ outfit: 'knight', helm: true, weapon: 'hammer', shield: 'tower', coat: '#35507f', cape: '#7c2f38', shieldColor: '#35507f', ...o.kit, ...(o.kit ? { scarf: undefined } : {}) }),
  dealt: (f, a, n, o) => { if (!o.skill) f.gain(6) }, hit: (f, n) => f.gain(10 + n / f.max * 60), blocked: (f, n) => f.gain(8 + n / f.max * 90),
  tick(f, dt) { const want = f.held.rmb != null && !f.busy && f.alive ? 1 : 0; f.guard = want ? Math.min(1, (f.guard ?? 0) + dt * 8) : max(0, (f.guard ?? 0) - dt * 9) },
  skills: {
    lmb: { name: 'Hammer Blow', icon: 'hammer', desc: 'Two slow, crushing swings. While guarding, slams with the shield instead.', use(f) {
      if (f.guard > .5) { f.act('bash', { face: engage(f, 1.6), lock: .42, armor: true, at: { .2: () => { snd('clang', f); if (arc(f, 2.1, .9, 20, { kb: 13, stun: 1.1, heavy: true })) f.gain(8); G.fx.crescent(f.pos, f.yaw, { r: 2, arc: 1.7, color: '#f0dcae', life: .16 }) } } }); return }
      const i = f.comboT > 0 ? f.combo : 0; f.combo = (i + 1) % 2; f.comboT = 1.6
      f.act(i ? 'heavy2' : 'heavy1', { face: engage(f, 2.8), lock: i ? .95 : .72, walk: .15, armor: true, at: { [i ? .4 : .28]: () => snd('swingHeavy', f, 1.2), [i ? .58 : .46]: () => { if (i) { const p = front(f, 2.1, 0); G.fx.shock(p, 3); snd('hitHeavy', f); G.shake = max(G.shake, .25); area(f, p, 2.6, 78, { heavy: true, kb: 6, stun: .9, blunt: true }) } else { G.fx.crescent(f.pos, f.yaw, { r: 3, arc: 3, color: '#f0c987', width: .5 }); arc(f, 2.9, 1.3, 48, { heavy: true, kb: 9, stun: .5, blunt: true }) } } } })
    } },
    rmb: { name: 'Tower Shield', icon: 'shield', instant: true, desc: 'Hold to block nearly all damage from the front, even dragonfire hurts less.', use(f) { snd('land', f) } },
    z: { name: 'Shield Charge', icon: 'charge', cost: 20, cd: 5, desc: 'Plough forward, sweep enemies along and slam them down.', use(f) {
      const yaw = f.aim.yaw, caught = new Set(); f.dash = { x: sin(yaw) * 17, z: cos(yaw) * 17, t: .7 }; f.act('charge', { face: yaw, lock: .74, walk: 0, armor: true, immune: .3 }); snd('dash', f); zone({ pos: f.pos, life: .7, every: .03, fn() { G.fx.puff(f.pos, '#cbb99c', { n: 1, size: .35 }); for (const t of prey(f)) if (dist(t.pos, f.pos) < t.r + 1.5) { if (!caught.has(t)) { caught.add(t); strike(f, t, 26, { kb: 0, stun: .8, skill: true }) } if (!t.boss && t.r < 1.4) { t.push?.set(sin(yaw) * 19, 0, cos(yaw) * 19) } } }, end() { const p = front(f, 1.3, 0); G.fx.shock(p, 3.6); snd('hitHeavy', f, 1.3); G.shake = max(G.shake, .35); area(f, p, 3, 45, { heavy: true, stun: 1.6, kb: 5, skill: true }) } })
    } },
    x: { name: 'Earthshaker', icon: 'quake', cost: 35, cd: 8, desc: 'Break the ground in a line. Knocks everyone into the air.', use(f) {
      const yaw = engage(f, 3); f.act('heavy2', { face: yaw, lock: 1, walk: 0, armor: true, at: { .58: () => { const o = f.pos.clone(); snd('boom', f, 1.2); G.shake = .55; const hit = new Set(); zone({ pos: o, life: .55, every: .055, i: 0, fn(z) { z.i++; const p = V(o.x + sin(yaw) * z.i * 1.5, 0, o.z + cos(yaw) * z.i * 1.5); p.y = height(p.x, p.z); spikes(p, yaw); G.fx.chunk(p, '#7d6e63', { n: 5, size: .2, speed: 6 }); for (const t of prey(f)) if (!hit.has(t) && dist(t.pos, p) < t.r + 1.9) { hit.add(t); strike(f, t, 82, { heavy: true, stun: 1.3, lift: 7, kb: 2, skill: true, blunt: true }) } } }) } } })
    } },
    c: { name: 'Iron Oath', icon: 'oath', cost: 30, cd: 16, desc: 'Challenge every enemy nearby. They attack you, you take half damage and cannot be staggered.', use(f) { f.act('roar', { lock: .7, armor: true, at: { .32: () => { f.buffs.oath = 8; G.audio.play('horn', f.pos, .8); G.audio.voice('human', 'attack', f.pos, 1.4); G.fx.shock(f.pos, 16, '#f0c987', .7); G.fx.rune(f.pos, 2.4, '#e0b45c', 8, 'magic', .5); for (const a of foes(f)) if (dist(a.pos, f.pos) < 17) { a.tauntBy = f; a.tauntT = 8; a.alert?.(f); G.fx.icon({ x: a.pos.x, y: a.pos.y + a.height + .4, z: a.pos.z }, 'claw', '#e2493c', { size: .8, life: .8, pop: true }) } } } }) } },
    q: { name: 'Judgement', icon: 'judge', cost: 90, cd: 12, desc: 'Call down a spectral hammer the size of a house.', use(f) {
      const p = groundAim(f, 12); f.act('raise', { lock: .9, walk: 0, armor: true, speed: .8 }); snd('cast', f); G.fx.rune(p, 7, '#f0c987', 1.7)
      const g = new T.Group(), m = flat('#f3d48f', { transparent: true, opacity: .85 }), head = new T.Mesh(new T.BoxGeometry(4.4, 4.4, 7), m), haft = new T.Mesh(new T.CylinderGeometry(.5, .5, 13, 8), m), band = new T.Mesh(new T.BoxGeometry(4.8, 4.8, 1), flat('#fff4d4')); haft.position.y = 8; g.add(head, haft, band); g.rotation.y = f.yaw + PI / 2
      G.fx.mesh(g, 1.5, t => { const k = t < .6 ? 1 : max(0, 1 - ((t - .6) / .09) ** 2); g.position.set(p.x, p.y + 2.2 + k * 15 + (t < .6 ? sin(t * 5) : 0), p.z); g.scale.setScalar(clamp(t * 5)); m.opacity = t > .8 ? (1 - t) * 4 : .85 }, false)
      zone({ pos: p, life: 1.04, every: 9, end() { G.audio.play('boom', p, 1.7); G.shake = 1; G.slowmo = .16; G.fx.shock(p, 9, '#ffe2a0', .6); G.fx.explode(V(p.x, p.y + .6, p.z), 4, ['#fff4cf', '#f0c987', '#b98a52', '#7d6e63']); G.fx.chunk(p, '#7d6e63', { n: 26, size: .34, speed: 11, life: 1.6 }); area(f, p, 7.5, 290, { heavy: true, stun: 2.4, kb: 10, lift: 9, falloff: true, skill: true, blunt: true }) } })
    } },
    shift: { name: 'Shoulder Barge', icon: 'barge', cd: 2.2, desc: 'A short, heavy shove. No dodge, but nothing stops it.', use(f) { const yaw = f.wish ? Math.atan2(f.wish.x, f.wish.z) : f.aim.yaw; f.guard = 0; f.dashTo(yaw, 4, .22); f.act('charge', { face: yaw, lock: .32, walk: 0, speed: 2.2, armor: true, immune: .16 }); snd('dash', f); zone({ pos: f.pos, life: .22, every: 9, end() { if (arc(f, 1.8, 1.2, 16, { kb: 11, stun: .5, skill: true })) snd('hitHeavy', f, .7) } }) } },
  },
}
function spikes(p, yaw) { const m = new T.Mesh(new T.DodecahedronGeometry(1.1), toon({ color: '#85776c' })); m.rotation.set(range(-.5, .5), yaw + range(-.6, .6), range(-.5, .5)); G.fx.mesh(m, 1.5, t => { const k = t < .06 ? t / .06 : t > .7 ? 1 - (t - .7) / .3 : 1; m.position.set(p.x, p.y - 1 + k * 1.1, p.z); m.scale.set(1, max(.05, k * 1.5), .8) }) }

// ================= HUNTER =================
/** Avstånd, fällor och tålamod. Styr skottets kraft med hur länge du spänner. */
function loose(f, dir, { dmg, speed = 62, pierce = false, glow, color, fx, g = 7, r = .28, ghost, onHit } = {}) {
  shoot({ team: 'f', src: f, pos: muzzle(f), vel: dir.clone().multiplyScalar(speed), g, r, life: 2.2, pierce, ghost, stick: !glow, mesh: arrow(color, glow), fly: fx, onHit(a, p) { const head = p.pos.y > a.pos.y + a.height * .72; strike(f, a, dmg * (head ? 1.5 : 1) * (a.marked > 0 ? 1.35 : 1), { kb: 2.5, stun: .12, arrow: true, crit2: head, at: p.pos.clone() }); if (head) popup(a.pos, 'HEADSHOT', 'gold'); onHit?.(a, p); G.audio.play('thunk', a.pos) }, onGround(p) { G.audio.play('thunk', p.pos, .5) } })
}
const hunter = {
  name: 'Hunter', tagline: 'Patience, traps and one clean shot', role: 'Ranged', difficulty: 2, hp: 1.02, speed: 1.1, stance: 'bow', trail: '#d9e6c0',
  res: { name: 'Focus', color: '#8fb95a', max: 100, regen: 9 },
  about: 'Hold to draw, aim for the head. Set traps, track prey on the map, and carve twice as much meat from every kill.',
  look: o => ({ outfit: 'hunter', weapon: 'bow', coat: '#4c6b48', cape: '#3e5a41', sleeve: '#e6dcc8', scarf: '#a93a3f', ...o.kit }),
  dealt: (f, a, n, o) => { if (o.arrow) f.gain(4) },
  tick(f) { if (f.held.draw != null && f.drawn !== 1 && f.held.draw > .55) { f.drawn = 1; if (f === G.player) { G.fx.icon(muzzle(f), 'star', '#fff4cf', { size: .8, life: .18, rise: 0 }); G.audio.play('pickup', null, .5) } } },
  skills: {
    lmb: { name: 'Longbow', icon: 'bow', desc: 'Hold to draw for up to three times the damage. Headshots hurt most.', use(f) { f.act('draw', { lock: 0, walk: 1 }); f.held.draw = 0; f.drawn = 0; snd('draw', f, .6) },
      release(f) { const h = f.held.draw; delete f.held.draw; if (h == null || !f.alive || f.stun > 0) return; const k = clamp((h - .08) / .47), d = dirTo(muzzle(f), aimAt(f)); if (f.aim.target) d.y += dist(f.pos, f.aim.target.pos) * .0011 / (.5 + k); f.act('loose', { lock: .16, walk: .8 }); snd('arrow', f, .7 + k * .5); loose(f, d.normalize(), { dmg: 26 + k * 50, speed: 40 + k * 38, color: '#c5533f', fx: k > .95 ? streak('#f3ead0', .07) : null }); f.cd.lmb = .14; if (k > .95) G.shake = max(G.shake, .08) } },
    rmb: { name: 'Triple Shot', icon: 'triple', cost: 22, cd: 1.4, desc: 'Three arrows in a fan. Devastating up close.', use(f) { f.act('loose', { lock: .3, walk: .6 }); snd('arrow', f, 1.2); const d = dirTo(muzzle(f), aimAt(f)); for (const a of [-.11, 0, .11]) loose(f, d.clone().applyAxisAngle(V(0, 1, 0), a), { dmg: 31, color: '#e3c35a' }) } },
    z: { name: 'Bear Trap', icon: 'trap', cost: 20, cd: 6, desc: 'Snaps shut on the first enemy to step in it. Holds for 3.5 seconds.', use(f) { f.act('drop', { lock: .4, walk: .1, at: { .25: () => bearTrap(f) } }) } },
    x: { name: 'Rain of Arrows', icon: 'rain', cost: 40, cd: 10, desc: 'Darken the sky over an area.', use(f) {
      const p = groundAim(f, 34); f.act('loose', { lock: .4, at: { .1: () => { snd('arrow', f, 1.3); for (let i = 0; i < 4; i++) { const m = arrow('#c5533f'), o = muzzle(f), dx = range(-2, 2); G.fx.mesh(m, .4, t => { m.position.set(o.x + dx * t, o.y + t * 26, o.z + dx * t); m.rotation.x = -PI / 2 }, false) } } } })
      const mark = G.fx.warn('fill', p, 5.5, 3.6, { color: '#8fae62', alpha: .5 }); zone({ pos: p, life: 3.6, every: .27, t0: 0, fx: mark, fn(z) { if (z.t < .5) return; G.audio.play('thunk', p, .8); for (let i = 0; i < 5; i++) { const a = random() * TAU, r = Math.sqrt(random()) * 5.4, x = p.x + sin(a) * r, y = p.z + cos(a) * r, m = arrow('#c5533f'), h = height(x, y); G.fx.mesh(m, 1.3, t => { m.position.set(x, h + max(.2, 14 - t * 90), y); m.rotation.set(PI / 2 - .12, 0, 0) }, false) } area(f, p, 5.5, 15, { stun: .1, arrow: true }) } })
    } },
    c: { name: 'Falcon Mark', icon: 'falcon', cost: 25, cd: 9, desc: 'Send a falcon to mark a target. Your arrows deal 35 % more to it, and it is slowed.', use(f) { const t = f.aim.target; if (!t) { if (f === G.player) popup(f.pos, 'Aim at a target', 'dim'); return false } f.act('bolt2', { lock: .25 }); G.audio.voice('hare', 'alert', f.pos, .8); const b = falcon(); shoot({ team: 'f', src: f, pos: muzzle(f), vel: dirTo(muzzle(f), mid(t)).multiplyScalar(26).add(V(0, 5, 0)), homing: t, steer: 7, r: .5, life: 4, mesh: b, ghost: true, fly: () => { b.children.forEach((w, i) => { if (i) w.rotation.z = (i === 1 ? 1 : -1) * sin(G.time * 22) * .8 }) }, onHit(a) { if (a !== t) return 'pass'; a.marked = 12; a.apply?.('slow', 5); strike(f, a, 24, { stun: .3 }); G.fx.icon({ x: a.pos.x, y: a.pos.y + a.height + .6, z: a.pos.z }, 'ring', '#e2493c', { size: 1.4, life: .8, pop: true }) } }) } },
    q: { name: 'Phoenix Arrow', icon: 'phoenix', cost: 80, cd: 22, desc: 'One burning arrow that pierces everything and bursts where it lands.', use(f) {
      f.act('draw', { lock: .75, walk: .1 }); snd('draw', f); snd('cast', f); G.fx.rune(f.pos, 2.2, '#f2a03d', .9); f.action.events.push([.7, () => { const d = dirTo(muzzle(f), aimAt(f)); f.act('loose', { lock: .35 }); snd('arrow', f, 1.5); snd('fire', f, 1.6); G.shake = .4; G.fx.speedLines(.9); const b = phoenix(); const burst = p => { G.audio.play('boom', p.pos, 1.4); G.fx.explode(p.pos, 5); G.fx.shock(V(p.pos.x, height(p.pos.x, p.pos.z), p.pos.z), 7, '#f5b45c', .5); area(f, p.pos, 6.5, 150, { heavy: true, kb: 9, stun: 1, elem: 'fire', falloff: true }); G.shake = max(G.shake, .5) }
        shoot({ team: 'f', src: f, pos: muzzle(f), vel: d.multiplyScalar(40), r: 1.5, life: 1.5, pierce: true, mesh: b, fly(p) { b.children.forEach((w, i) => { if (i > 1) w.rotation.z = (i === 2 ? 1 : -1) * (.25 + sin(G.time * 16) * .35) }); for (let i = 0; i < 3; i++) streak(['#fff0b0', '#f2a03d', '#d2553a'], .45)(p) }, onHit(a) { strike(f, a, 150, { heavy: true, elem: 'fire', kb: 5, stun: .6 }) }, end: burst }) }])
    } },
    shift: { name: 'Leap', icon: 'leap', cd: 1.5, desc: 'Roll clear. Restores a little Focus.', use(f) { delete f.held.draw; step(f, 6, .3, .36, 'roll'); f.gain(8) } },
  },
}
function falcon() { const g = new T.Group(), c = toon({ color: '#6d5644', side: T.DoubleSide }); const body = new T.Mesh(new T.ConeGeometry(.16, .8, 6).rotateX(PI / 2), c); g.add(body); for (const i of [1, -1]) { const w = new T.Group(), m = new T.Mesh(new T.BoxGeometry(.85, .03, .3), c); m.position.x = i * .45; w.add(m); g.add(w) } return g }
function phoenix() { const g = new T.Group(), a = flat('#fff0b0'), b = flat('#f2a03d', { side: T.DoubleSide }); g.add(new T.Mesh(new T.ConeGeometry(.5, 2.8, 7).rotateX(PI / 2), a), new T.Mesh(new T.ConeGeometry(.75, 2, 7, 1, true).rotateX(-PI / 2).translate(0, 0, -1.6), b)); for (const i of [1, -1]) { const w = new T.Group(), s2 = new T.BufferGeometry(); s2.setAttribute('position', new T.Float32BufferAttribute([0, 0, .8, i * 3, .5, -.3, i * 2, 0, -1.6, 0, 0, -.9], 3)); s2.setIndex([0, 1, 2, 0, 2, 3]); w.add(new T.Mesh(s2, b)); g.add(w) } return g }
function bearTrap(f) {
  const g = new T.Group(), iron = toon({ color: '#6f7480', side: T.DoubleSide }), jaws = [0, 1].map(i => { const j = new T.Group(), r = new T.Mesh(new T.TorusGeometry(.62, .05, 5, 14, PI), iron); j.add(r); for (let k = 0; k < 7; k++) { const a = (k + .5) / 7 * PI, t = new T.Mesh(new T.ConeGeometry(.06, .22, 4), iron); t.position.set(cos(a) * .62, sin(a) * .62, .08); t.rotation.x = PI / 2; j.add(t) } j.rotation.y = i * PI; j.rotation.x = -1.45 * (i ? 1 : 1); g.add(j); return j }); g.add(new T.Mesh(new T.CylinderGeometry(.25, .25, .06, 10), flat('#c5533f')))
  const p = front(f, 1.2, 0); p.y = height(p.x, p.z) + .08; g.position.copy(p); G.scene.add(g); G.audio.play('clang', p, .4)
  zone({ pos: p, life: 40, every: .05, fn(z) { if (z.t < .4 || z.shut) return; const a = prey(f).find(a => dist(a.pos, p) < a.r + .75 && a.pos.y - p.y < 1.5); if (!a) return; z.shut = true; z.life = z.t + 3.6; jaws.forEach(j => { j.rotation.x = -.12 }); G.audio.play('clang', p, 1.3); strike(f, a, 58, { stun: a.boss ? .6 : 3.5, root: 3.5, heavy: true, kb: 0, blood: true }) }, end() { G.scene.remove(g) } })
}

// ================= MAGE =================
/** Glaskanon. Kraften kommer med kasttid och tar slut. */
const mage = {
  name: 'Mage', tagline: 'Fragile hands, falling stars', role: 'Burst caster', difficulty: 3, hp: .92, speed: 1, stance: 'staff', trail: '#cfd6ff',
  res: { name: 'Mana', color: '#6d9bd1', max: 120, regen: 7, rest: 2.4 },
  about: 'Fire, frost and lightning. Freeze a crowd, then drop the sky on it. If anything reaches you, blink away.',
  look: o => ({ outfit: 'mage', weapon: 'staff', coat: '#4a4377', scarf: undefined, ...o.kit }),
  skills: {
    lmb: { name: 'Fireball', icon: 'fire', desc: 'Small, quick fireballs that curve toward enemies and set them alight.', use(f) { f.combo ^= 1; f.act(f.combo ? 'bolt1' : 'bolt2', { lock: .25, walk: .7, at: { .12: () => { const o = muzzle(f), d = dirTo(o, aimAt(f)); snd('fire', f, .8); G.fx.icon(o, 'burst', '#ffd99a', { size: .9, life: .1, rise: 0 }); shoot({ team: 'f', src: f, pos: o, vel: d.multiplyScalar(31), homing: f.aim.target, steer: 6, r: .35, life: 1.8, mesh: orb(.2, '#fff0b0'), fly: streak(['#f2a03d', '#d2553a', '#fff0b0'], .2), onHit(a, p) { strike(f, a, 29, { elem: 'fire', kb: 3, stun: .16, at: p.pos.clone() }); G.fx.explode(p.pos, .8) }, onGround(p) { G.fx.explode(p.pos, .6) } }) } } }) } },
    rmb: { name: 'Chain Lightning', icon: 'bolt', cost: 24, cd: 2.2, desc: 'Leaps between up to five enemies.', use(f) {
      const first = f.aim.target ?? foes(f).filter(a => dist(a.pos, f.pos) < 16).sort((a, b) => dist(a.pos, f.pos) - dist(b.pos, f.pos))[0]; if (!first || dist(first.pos, f.pos) > 26 + first.r) { if (f === G.player) popup(f.pos, 'No target in reach', 'dim'); return false }
      f.act('bolt1', { lock: .32, face: heading(f.pos, first.pos), at: { .12: () => { let from = muzzle(f), a = first; const hit = new Set(); for (let i = 0; i < 5 && a; i++) { hit.add(a); const to = mid(a); G.fx.bolt(from, to, '#8fb8f0', { life: .26 }); snd('zap', f, 1.1 - i * .15); strike(f, a, 46 * .82 ** i, { stun: .5, elem: 'shock' }); from = to; a = foes(f).filter(b => !hit.has(b) && dist(b.pos, to) < 9).sort((p, q) => dist(p.pos, to) - dist(q.pos, to))[0] } } } })
    } },
    z: { name: 'Frost Nova', icon: 'nova', cost: 30, cd: 8, desc: 'Freezes everything around you solid.', use(f) { f.act('slam', { lock: .6, walk: 0, at: { .36: () => { snd('ice', f, 1.4); G.fx.ice(f.pos, 6, 26); G.fx.shock(f.pos, 7, '#cfeaf0'); G.shake = max(G.shake, .25); area(f, f.pos, 6.5, 38, { elem: 'ice', freeze: 2.8, kb: 1 }) } } }) } },
    x: { name: 'Meteor', icon: 'meteor', cost: 42, cd: 9, desc: 'A slow, enormous boulder of fire. Lead your target.', use(f) { const p = groundAim(f, 32); f.act('raise', { lock: .75, walk: 0 }); snd('cast', f); meteor(f, p, 5, 165, 1.15) } },
    c: { name: 'Arcane Ward', icon: 'ward', cost: 35, cd: 14, desc: 'A shell that absorbs damage equal to 45 % of your life.', use(f) { f.shield = f.max * .45; f.act('raise', { lock: .3, speed: 1.6, walk: .5 }); snd('heal', f); G.fx.rune(f.pos, 1.9, '#8fb8f0', 1.2) } },
    q: { name: 'Starfall', icon: 'stars', cost: 85, cd: 28, desc: 'Channel the night sky. A storm of stars seeks out your enemies.', use(f) {
      const c = groundAim(f, 24); f.act('channel', { lock: 2.1, walk: 0, armor: true, immune: .6, still: true }); snd('cast', f, 1.4); G.fx.rune(f.pos, 3, '#c5b3f0', 2.6); G.fx.rune(c, 12, '#c5b3f0', 4, 'magic', .35); G.hud.dim(3.4)
      zone({ pos: c, life: 3.7, every: .16, fn(z) { if (z.t < .7) return; const L = foes(f).filter(a => dist(a.pos, c) < 12), t = random() < .75 && L.length ? L[Math.floor(random() * L.length)].pos : null, a = random() * TAU, r = Math.sqrt(random()) * 11, p = t ? V(t.x + range(-1, 1), 0, t.z + range(-1, 1)) : V(c.x + sin(a) * r, 0, c.z + cos(a) * r); p.y = height(p.x, p.z); star(f, p) } })
    } },
    shift: { name: 'Blink', icon: 'blink', cost: 12, cd: 2, desc: 'Vanish and appear eight metres away.', use(f) { const y = f.wish ? Math.atan2(f.wish.x, f.wish.z) : f.aim.yaw, o = f.pos.clone(); f.action = null; G.fx.puff(V(o.x, o.y + 1, o.z), ['#c5b3f0', '#8fb8f0', '#fff'], { n: 16, size: .3, spread: .5, speed: 2 }); snd('blink', f); move(f.pos, sin(y) * 8, cos(y) * 8, .37); f.pos.y += f.air; f.yaw = y; f.immune = .3; G.fx.puff(V(f.pos.x, f.pos.y + 1, f.pos.z), ['#c5b3f0', '#8fb8f0', '#fff'], { n: 16, size: .3, spread: .5, speed: 2 }) } },
  },
}
function meteor(f, p, r, dmg, delay) { G.fx.rune(p, r, '#f0924a', delay + .15); const m = new T.Group(); m.add(new T.Mesh(new T.DodecahedronGeometry(1.5, 1), toon({ color: '#5b4350' })), new T.Mesh(new T.IcosahedronGeometry(1.75, 1), flat('#f2a03d', { transparent: true, opacity: .55, side: T.BackSide }))); const from = V(p.x - 9, p.y + 30, p.z - 7); zone({ pos: p, life: delay, every: 9, each(z) { const t = clamp(z.t / delay) ** 1.6; m.position.lerpVectors(from, p, t); m.rotation.x += .1; for (let i = 0; i < 2; i++) streak(['#fff0b0', '#f2a03d', '#d2553a', '#5b4350'], 1)({ pos: m.position }) }, end() { G.scene.remove(m); G.audio.play('boom', p, 1.5); G.fx.explode(V(p.x, p.y + .8, p.z), r * .9); G.fx.shock(p, r * 1.4, '#f5b45c', .5); G.fx.chunk(p, '#5b4350', { n: 16, size: .3, speed: 9 }); G.shake = max(G.shake, .6); area(f, p, r, dmg, { heavy: true, elem: 'fire', stun: 1, kb: 9, lift: 4, falloff: true }); burnPool(f, p, r * .7, 3) } }); G.scene.add(m) }
function star(f, p) { const m = new T.Mesh(new T.OctahedronGeometry(.45), flat('#fff6d8')), from = V(p.x + 5, p.y + 20, p.z + 3); G.fx.mesh(m, .34, t => { m.position.lerpVectors(from, p, t); streak(['#c5b3f0', '#fff6d8', '#8fb8f0'], .35)({ pos: m.position }) }); zone({ pos: p, life: .34, every: 9, end() { G.audio.play('hitHeavy', p, .8); G.fx.icon(V(p.x, p.y + .8, p.z), 'star', '#fff6d8', { size: 4, life: .2, rise: 0, rot: random() }); G.fx.shock(p, 2.4, '#c5b3f0', .3); G.shake = max(G.shake, .16); area(f, p, 2.3, 44, { stun: .4, kb: 3 }) } }) }
const burnPool = (f, p, r, life) => zone({ kind: 'fire', pos: p.clone(), r, life, every: .5, fx: G.fx.ground('pool', p, r, '#d2653a', { life }), each(z, dt) { if (random() < dt * 14) { const a = random() * TAU, d = random() * r; G.fx.puff(V(p.x + sin(a) * d, height(p.x + sin(a) * d, p.z + cos(a) * d) + .2, p.z + cos(a) * d), ['#fff0b0', '#f2a03d', '#d2553a'], { size: .3, rise: 2.2, speed: .3 }) } }, fn() { area(f, p, r, 9, { elem: 'fire', dot: true }) } })

// ================= ALCHEMIST =================
/**
 * Planerar striden i förväg. Pölarna på marken är halva vapnet:
 * eld på syra exploderar, frost på syra kristalliserar.
 */
const brews = [{ id: 'acid', name: 'Acid', color: '#9fc84f' }, { id: 'fire', name: 'Fire', color: '#e07a45' }, { id: 'frost', name: 'Frost', color: '#86c5df' }]
const alchemist = {
  name: 'Alchemist', tagline: 'Everything is an ingredient', role: 'Control & support', difficulty: 3, hp: 1, speed: 1.02, stance: 'flask', trail: '#d9f0b0', brews,
  res: { name: 'Reagents', color: '#b78bc9', max: 100, regen: 5, rest: 1.6 },
  about: 'Throw flasks that leave pools, then mix them: fire on acid explodes, frost on acid crystallises. Heal friends, brew elixirs from monster parts and turn orcs into hares.',
  look: o => ({ outfit: 'alchemist', weapon: 'flask', coat: '#7a5a3d', sleeve: '#e6dcc8', scarf: '#a93a3f', ...o.kit }),
  dealt: (f, a, n, o) => { if (o.flask) f.gain(3) },
  skills: {
    lmb: { name: 'Throw Flask', icon: 'flask', desc: 'Lobs the chosen flask. Pools linger and react with each other.', use(f) { const L = f.brews ?? brews, b = L[(f.brew ?? 0) % L.length], p = groundAim(f, 26); f.act('throw', { lock: .32, walk: .6, at: { .17: () => { const o = muzzle(f), t = clamp(dist(o, p) / 24, .28, .95); snd('swing', f, .7); const m = new T.Mesh(flaskGeo, flat(b.color)); shoot({ team: 'f', src: f, pos: o, vel: lob(o, V(p.x, p.y + (f.aim.target ? .8 : 0), p.z), t), g: 20, r: .35, life: 3, spin: 14, mesh: m, fly: streak(b.color, .08), onHit(a, q) { splash(f, b.id, V(q.pos.x, height(q.pos.x, q.pos.z), q.pos.z), a) }, onGround(q) { splash(f, b.id, V(q.pos.x, height(q.pos.x, q.pos.z), q.pos.z)) } }) } } }) } },
    rmb: { name: 'Switch Flask', icon: 'swap', cd: .15, instant: true, desc: 'Cycle between acid, fire and frost.', use(f) { const L = f.brews ?? brews; if (L.length < 2) { if (f === G.player) popup(f.pos, 'You only know Acid', 'dim'); return false } f.brew = ((f.brew ?? 0) + 1) % L.length; const b = L[f.brew]; snd('bubble', f, .8); if (f === G.player) { popup(f.pos, b.name, 'dim'); G.hud?.refreshSkills?.() } } },
    z: { name: 'Healing Mist', icon: 'mist', cost: 35, cd: 9, desc: 'A cloud that mends you and your party.', use(f) { f.act('drop', { lock: .4, at: { .25: () => { const p = f.pos.clone(); snd('glass', f); snd('heal', f); G.fx.rune(p, 4.5, '#8fc987', 5, 'alchemy', .4); zone({ pos: p, life: 5, every: .6, each(z, dt) { if (random() < dt * 22) { const a = random() * TAU, d = random() * 4.2; G.fx.puff(V(p.x + sin(a) * d, p.y + .3, p.z + cos(a) * d), ['#cfe8b0', '#8fc987'], { size: .4, rise: 1, speed: .3, life: 1 }) } }, fn() { for (const a of G.fighters) if (a.alive && a.heal && dist(a.pos, p) < 4.7) { a.heal(a.max * .06); a.burn = a.sick = 0; G.fx.icon(V(a.pos.x, a.pos.y + 1.6, a.pos.z), 'cross', '#a6d98f', { size: .5, spread: .4 }) } } }) } } }) } },
    x: { name: 'Homunculus', icon: 'golem', cost: 45, cd: 20, desc: 'Grow a loyal little creature that taunts enemies and bites.', use(f) { for (const a of [...G.fighters]) if (a.minion && a.owner === f) a.end(); f.act('drop', { lock: .5, at: { .25: () => { const p = front(f, 1.6, 0); snd('bubble', f, 1.4); G.fx.rune(p, 1.8, '#b5d56a', 1, 'alchemy'); G.fx.explode(V(p.x, p.y + .5, p.z), 1.2, ['#eef5c8', '#b5d56a', '#7e9f45']); G.fighters.push(new Homunculus(f, slime('#a9cf5c'), p.x, p.z)) } } }) } },
    c: { name: 'Transmute', icon: 'hare', cost: 40, cd: 13, desc: 'Turns a wounded foe into a harmless hare for 6 seconds. Bosses are weakened instead.', use(f) { const t = f.aim.target; if (!t || t.kind === 'animal' || dist(t.pos, f.pos) > 24 + t.r) { if (f === G.player) popup(f.pos, 'Aim at an enemy', 'dim'); return false } f.act('clap', { lock: .8, walk: 0, at: { .5: () => { snd('cast', f, 1.3); G.fx.rune(t.pos, 2.4 + t.r, '#d8a6e0', 1.1, 'alchemy', 3); G.fx.pillar(t.pos, .8 + t.r, 6, '#e6c3ea'); t.transmute(f) } } }) } },
    q: { name: 'Magnum Opus', icon: 'opus', cost: 90, cd: 26, desc: 'Draw the great circle. Acid, frost and fire in turn, and what dies leaves gold.', use(f) {
      const p = groundAim(f, 20), R = 9; f.act('clap', { lock: 1.1, walk: 0, armor: true, immune: .5, speed: .8 }); snd('cast', f, 1.5); G.fx.rune(p, R, '#e3c35a', 3.4, 'alchemy', .7); G.fx.rune(p, R * .55, '#d8a6e0', 3.4, 'alchemy', -1.6)
      const beat = [[.9, '#9fc84f', 'acid', 45], [1.6, '#86c5df', 'ice', 45], [2.3, '#e07a45', 'fire', 60], [3.2, '#e3c35a', null, 190]]; beat.forEach(([t, c, e, d], i) => zone({ pos: p, life: t, every: 9, end() { const big = i === 3; G.audio.play(big ? 'boom' : e === 'ice' ? 'ice' : 'glass', p, 1.4); G.fx.shock(p, R, c, .5); if (e === 'ice') G.fx.ice(p, R * .8, 26); else for (let k = 0; k < (big ? 9 : 6); k++) { const a = random() * TAU, r = Math.sqrt(random()) * R, q = V(p.x + sin(a) * r, 0, p.z + cos(a) * r); q.y = height(q.x, q.z); G.fx.pillar(q, big ? 1 : .6, big ? 9 : 4, c, .6); G.fx.explode(V(q.x, q.y + .5, q.z), big ? 1.8 : 1.1, ['#fffbe0', c, c, '#5b4350']) } G.shake = max(G.shake, big ? .8 : .25); area(f, p, R, d, { elem: e, freeze: e === 'ice' ? 1.2 : 0, stun: big ? 1.5 : .3, heavy: big, kb: big ? 6 : 0, midas: true }) } }))
    } },
    shift: { name: 'Smoke Bomb', icon: 'smoke', cd: 3.4, desc: 'Dash inside a cloud. Enemies lose sight of you for a moment.', use(f) { snd('glass', f, .7); G.fx.puff(V(f.pos.x, f.pos.y + .8, f.pos.z), ['#8c8496', '#b5adba', '#6d6478'], { n: 26, size: .75, speed: 3, spread: .5, life: 1.3 }); step(f, 6.5, .2, .4); f.hidden = 1.6 } },
  },
}
function splash(f, kind, p, direct) {
  const near = zonesOf('acid').find(z => hypot(z.pos.x - p.x, z.pos.z - p.z) < z.r + 1.6); G.audio.play('glass', p, .9)
  if (direct) strike(f, direct, 18, { elem: { acid: 'acid', fire: 'fire', frost: 'ice' }[kind], flask: true, stun: .1 })
  if (kind === 'acid') { G.audio.play('bubble', p, .7); G.fx.puff(V(p.x, p.y + .3, p.z), ['#cfe48a', '#9fc84f'], { n: 9, size: .28, speed: 3 }); const old = zonesOf('acid').filter(z => z.owner === f); if (old.length > 3) old[0].gone = true; zone({ kind: 'acid', owner: f, pos: p.clone(), r: 2.6, life: 7, every: .5, fx: G.fx.ground('pool', p, 2.6, '#9fc84f', { life: 7 }), fn() { area(f, p, 2.6, 8, { elem: 'acid', dot: true }) } }) }
  if (kind === 'fire') {
    if (near) { near.gone = true; const c = near.pos; G.audio.play('boom', c, 1.2); G.fx.explode(V(c.x, c.y + .5, c.z), 3.6, ['#fdf6c0', '#c9dc62', '#f0924a', '#6b5a3d']); G.fx.shock(c, 6, '#d8e58a', .45); G.shake = max(G.shake, .45); popup(c, 'REACTION!', 'gold'); area(f, c, 5, 98, { heavy: true, elem: 'fire', kb: 9, stun: .8, falloff: true }) }
    else { G.audio.play('fire', p); G.fx.explode(V(p.x, p.y + .3, p.z), 1.7); area(f, p, 2.4, 26, { elem: 'fire', flask: true, kb: 3 }); burnPool(f, p, 1.9, 3.5) }
  }
  if (kind === 'frost') {
    G.audio.play('ice', p, .8)
    if (near) { near.gone = true; const c = near.pos; G.fx.ice(c, 4, 22, '#cfe6b8'); popup(c, 'CRYSTALLISE!', 'gold'); area(f, c, 4.4, 42, { elem: 'ice', freeze: 3.4 }) }
    else { G.fx.ice(p, 1.8, 8); area(f, p, 2.6, 17, { elem: 'ice', flask: true, freeze: .5 }) }
  }
}

// ================= FÖRMÅGOR ATT LÄRA SIG =================
const wallOf = (f, p, yaw, n = 5) => { for (let i = -n; i <= n; i++) { const q = V(p.x + cos(yaw) * i * 1.1, 0, p.z - sin(yaw) * i * 1.1); q.y = height(q.x, q.z); zone({ kind: 'fire', pos: q, r: 1.1, life: 6, every: .5, each(z, dt) { if (random() < dt * 9) G.fx.puff(V(q.x + range(-.5, .5), q.y + .3, q.z + range(-.5, .5)), ['#fff0b0', '#f2a03d', '#d2553a'], { size: .5, rise: 3.2, speed: .3, life: .7 }) }, fn() { area(f, q, 1.2, 11, { elem: 'fire', dot: true }) } }) } }
/** Extra förmågor per klass. Köps som tomes eller lärs av tränaren. */
export const extras = {
  mage: {
    lance: { name: 'Ice Lance', icon: 'lance', cost: 18, cd: 1.7, desc: 'A spear of ice that pierces a whole line and chills it.', use(f) { f.act('bolt1', { lock: .3, walk: .4, at: { .12: () => { const o = muzzle(f), d = dirTo(o, aimAt(f)), m = new T.Mesh(new T.ConeGeometry(.17, 2.1, 6).rotateX(PI / 2), flat('#dff3f7')); snd('ice', f); shoot({ team: 'f', src: f, pos: o, vel: d.multiplyScalar(54), r: .55, life: 1, pierce: true, mesh: m, fly: streak(['#eef9fb', '#bfe3ec'], .16), onHit(a, p) { strike(f, a, 58, { elem: 'ice', kb: 3, stun: .25, freeze: .7, at: p.pos.clone() }) }, onGround(p) { G.fx.chunk(p.pos, '#cfeaf0', { n: 8 }); G.audio.play('glass', p.pos) } }) } } }) } },
    wall: { name: 'Flame Wall', icon: 'wall', cost: 30, cd: 11, desc: 'A curtain of fire that burns whatever walks through it.', use(f) { const p = groundAim(f, 20), y = heading(f.pos, p); f.act('raise', { lock: .55, walk: 0, at: { .4: () => { snd('fire', f, 1.6); wallOf(f, p, y); G.fx.shock(p, 5, '#f5b45c') } } }) } },
    well: { name: 'Gravity Well', icon: 'well', cost: 38, cd: 14, desc: 'Drags enemies into a point, then collapses.', use(f) { const p = groundAim(f, 24); f.act('raise', { lock: .6, walk: 0 }); snd('cast', f, 1.3); const m = orb(.7, '#3a2a5a'); m.position.set(p.x, p.y + 1.6, p.z); G.fx.mesh(m, 3.1, t => m.scale.setScalar(.35 + sin(t * PI) * .8 + sin(t * 60) * .05), false); G.fx.rune(p, 7, '#9a7fe0', 3.1, 'magic', 3); zone({ pos: p, life: 3, every: .5, each(z, dt) { for (const a of foes(f)) { const d = dist(a.pos, p); if (d < 9 && !a.boss) a.push?.add(V(p.x - a.pos.x, 0, p.z - a.pos.z).normalize().multiplyScalar(dt * 42 / (a.weight ?? 1))) } if (random() < dt * 40) { const a = random() * TAU, r = range(3, 7); G.fx.sparks.add({ p: V(p.x + sin(a) * r, p.y + range(.3, 2.5), p.z + cos(a) * r), v: V(-sin(a) * 11, 0, -cos(a) * 11), size: .06, life: r / 12, color: '#c5b3f0' }) } }, fn() { area(f, p, 5, 9, { dot: true }) }, end() { G.audio.play('boom', p, 1.2); G.fx.explode(V(p.x, p.y + 1.4, p.z), 3.4, ['#f0e8ff', '#b79cf0', '#6d55a8', '#3a2a5a']); G.shake = max(G.shake, .4); area(f, p, 6, 98, { heavy: true, kb: 8, stun: .9, lift: 5 }) } }) } },
    mend: { name: 'Mend', icon: 'heart2', cost: 36, cd: 9, desc: 'Closes wounds. Heals you and allies nearby for 30 %.', use(f) { f.act('raise', { lock: .5, walk: .3, speed: 1.3 }); snd('heal', f, 1.2); for (const a of G.fighters) if (a.alive && a.heal && !a.rogue && dist(a.pos, f.pos) < 9) { a.heal(a.max * .3 * f.m); a.burn = a.sick = 0; G.fx.rune(a.pos, 1.8, '#a6d98f', 1.2); for (let i = 0; i < 7; i++) G.fx.icon(V(a.pos.x, a.pos.y + 1, a.pos.z), 'cross', '#a6d98f', { size: .4, spread: .8, life: 1 }) } } },
    tempest: { name: 'Tempest', icon: 'storm', cost: 90, cd: 30, ult: true, desc: 'Become the eye of a thunderstorm for seven seconds. You can keep moving and casting.', use(f) { f.act('channel', { lock: .8, speed: 1.6, walk: 0, immune: .4 }); snd('cast', f, 1.5); G.hud.dim(7); zone({ pos: f.pos, life: 7, every: .24, each(z, dt) { if (random() < dt * 30) { const a = random() * TAU, r = range(4, 9); G.fx.puff(V(f.pos.x + sin(a) * r, f.pos.y + range(6, 8), f.pos.z + cos(a) * r), ['#5b5878', '#77739a'], { size: 1.2, speed: .5, rise: 0, life: .9 }) } }, fn(z) { if (z.t < .5) return; const L = foes(f).filter(a => dist(a.pos, f.pos) < 13), a = L[Math.floor(random() * L.length)], t = random() * TAU, q = a ? mid(a) : V(f.pos.x + sin(t) * range(3, 9), f.pos.y, f.pos.z + cos(t) * range(3, 9)); G.fx.bolt(V(q.x + range(-2, 2), f.pos.y + 11, q.z + range(-2, 2)), q, '#a8c8ff', { life: .18, jag: .8, n: 7 }); snd('zap', f, .9); if (a) strike(f, a, 50, { elem: 'shock', stun: .35 }) } }) } },
  },
  swordsman: {
    moon: { name: 'Rising Moon', icon: 'moon', cost: 25, cd: 4.5, desc: 'An upward cut that throws enemies into the air. Follow up while they fall.', use(f) { const y = engage(f, 2.8); f.act('rising', { face: y, lock: .4, walk: 0, at: { .14: () => { snd('swingHeavy', f, 1.2); f.vy = 7; f.jumps = 1; G.fx.crescent(f.pos, f.yaw, { r: 3.2, tilt: -1.45, arc: 3.2, color: '#f0e6c0', h: 1.7, life: .3 }); arc(f, 3.1, 1.1, 58, { heavy: true, lift: 10, kb: 1, stun: .9, skill: true, blade: true }) } } }) } },
    cuts: { name: 'Thousand Cuts', icon: 'cuts', cost: 100, cd: 14, ult: true, desc: 'Vanish and strike every enemy around you, again and again.', use(f) { const L = foes(f).filter(a => dist(a.pos, f.pos) < 15); if (!L.length) { if (f === G.player) popup(f.pos, 'No enemies near', 'dim'); return false } f.act('lunge', { lock: 1.7, speed: .4, walk: 0, immune: 1.9 }); f.hidden = 1.6; G.hud.dim(1.6); snd('blink', f); const home = f.pos.clone(); let i = 0; zone({ pos: f.pos, life: 1.6, every: .1, fn() { const a = L.filter(q => !q.dead)[i++ % Math.max(1, L.filter(q => !q.dead).length)]; if (!a) return; const t = random() * TAU, o = f.pos.clone(); f.pos.x = a.pos.x + sin(t) * (a.r + 1); f.pos.z = a.pos.z + cos(t) * (a.r + 1); f.yaw = t + PI; G.fx.bolt(V(o.x, o.y + 1.2, o.z), V(f.pos.x, f.pos.y + 1.2, f.pos.z), '#cfe6f5', { jag: 0, width: .03, life: .2, n: 2 }); G.fx.crescent(a.pos, random() * TAU, { r: a.r + 1.8, tilt: range(-1, 1), color: '#cfe6f5', life: .2 }); snd('swing', f, 1.2); strike(f, a, 42, { skill: true, blade: true, stun: .3 }) }, end() { f.pos.copy(home); f.pos.y = height(home.x, home.z); snd('parry', f); G.slowmo = .2; for (const a of L) if (!a.dead) strike(f, a, 60, { heavy: true, stun: .8, kb: 5, skill: true, blade: true }) } }) } },
  },
  knight: {
    disc: { name: 'Shield Throw', icon: 'disc', cost: 20, cd: 6, desc: 'Hurl the tower shield. It bounces between four enemies and comes back.', use(f) { f.act('hurl', { speed: 1.5, lock: .5, walk: .1, armor: true, at: { .37: () => { const m = new T.Group(), a = new T.Mesh(new T.CylinderGeometry(.75, .75, .12, 8), toon({ color: '#35507f' })), b = new T.Mesh(new T.CylinderGeometry(.85, .85, .07, 8), toon({ color: '#d9a441' })); m.add(a, b); snd('swingHeavy', f, 1.3); f.rig.bones.shield?.scale.setScalar(.01); const hit = new Set(); let n = 0; const to = f.aim.target; const next = p => foes(f).filter(q => !hit.has(q) && dist(q.pos, p) < 12).sort((q, w) => dist(q.pos, p) - dist(w.pos, p))[0]; shoot({ team: 'f', src: f, pos: muzzle(f), vel: dirTo(muzzle(f), aimAt(f)).multiplyScalar(26), r: .7, life: 4, pierce: true, ghost: true, homing: to, steer: 12, mesh: m, spin: .001, fly(p, dt) { m.rotation.set(.2, p.t * 22, 0); if (p.back) { p.vel.copy(dirTo(p.pos, mid(f)).multiplyScalar(30)); if (p.pos.distanceTo(mid(f)) < 1.4) p.t = 99 } else if (!p.homing && p.t > .55) p.back = true }, onHit(a, p) { hit.add(a); n++; snd('clang', f); strike(f, a, 46, { heavy: true, stun: .8, kb: 4, skill: true, blunt: true }); const q = n < 4 && next(a.pos); p.t = Math.min(p.t, .3); if (q) { p.homing = q; p.vel.copy(dirTo(p.pos, mid(q)).multiplyScalar(28)) } else { p.homing = null; p.back = true } }, end() { f.rig.bones.shield?.scale.setScalar(1); f.gain(6) } }); } } }) } },
    banner: { name: 'Rallying Banner', icon: 'flag', cost: 40, cd: 20, desc: 'Plant a banner for ten seconds. Allies near it hit harder and slowly heal.', use(f) { const p = front(f, 1.4, 0); p.y = height(p.x, p.z); f.act('slam', { lock: .6, walk: 0, armor: true, at: { .36: () => { snd('hitHeavy', f); G.audio.play('horn', p, .7); G.fx.shock(p, 9, '#f0c987', .6); const g = new T.Group(), pole = new T.Mesh(new T.CylinderGeometry(.06, .06, 4.4, 6), toon({ color: '#6b4538' })), c = new T.Mesh(new T.PlaneGeometry(1.5, 1.9, 6, 2), toon({ color: '#a93a3f', side: T.DoubleSide }, { wind: .06 })); pole.position.y = 2.2; c.position.set(.8, 3.2, 0); g.add(pole, c); g.position.copy(p); G.fx.mesh(g, 10, null, false); G.fx.rune(p, 9, '#f0c987', 10, 'magic', .2); zone({ pos: p, life: 10, every: .5, fn() { for (const a of G.fighters) if (a.alive && a.heal && !a.rogue && dist(a.pos, p) < 9) { a.heal(a.max * .012, true); a.buffs.might = 1 } } }) } } }) } },
  },
  hunter: {
    bomb: { name: 'Blast Arrow', icon: 'bomb', cost: 30, cd: 5, desc: 'An arrow with a short fuse and poor manners.', use(f) { f.act('loose', { lock: .3, walk: .6 }); snd('arrow', f, 1.2); const d = dirTo(muzzle(f), aimAt(f)), boom = p => { G.audio.play('boom', p, 1.1); G.fx.explode(p, 3); G.fx.shock(V(p.x, height(p.x, p.z), p.z), 4.6, '#f5b45c', .4); G.shake = max(G.shake, .35); area(f, p, 4.4, 88, { heavy: true, kb: 9, stun: .6, elem: 'fire', falloff: true }) }; shoot({ team: 'f', src: f, pos: muzzle(f), vel: d.multiplyScalar(48), g: 9, r: .35, life: 2, mesh: arrow('#e07a45', '#f2a03d'), fly: streak(['#fff0b0', '#f2a03d'], .1), onHit(a, p) { boom(p.pos.clone()) }, onGround(p) { boom(p.pos.clone()) } }) } },
    wolf: { name: 'Call the Wolf', icon: 'wolf', cost: 45, cd: 24, desc: 'A grey wolf answers your whistle and fights beside you for 30 seconds.', use(f) { for (const a of [...G.fighters]) if (a.minion && a.owner === f) a.end(); f.act('bolt2', { lock: .4 }); G.audio.voice('wolf', 'alert', f.pos); const p = front(f, -3, 0); G.fx.puff(V(p.x, height(p.x, p.z) + .6, p.z), '#cbb99c', { n: 14, size: .5, speed: 2 }); G.fighters.push(new Homunculus(f, quadruped('Wolf'), p.x, p.z, 'wolf')) } },
  },
  alchemist: {
    cask: { name: 'Volatile Cask', icon: 'bomb', cost: 32, cd: 9, desc: 'Roll a barrel of everything. It bursts into all your brews at once.', use(f) { const y = f.aim.yaw; f.act('drop', { lock: .4, at: { .25: () => { const m = new T.Mesh(new T.CylinderGeometry(.5, .5, 1.1, 10).rotateZ(PI / 2), toon({ color: '#7a5140' })), p = front(f, 1.3, 0); G.scene.add(m); snd('land', f, 1.4); zone({ pos: p, life: 1.5, every: .03, each(z, dt) { move(p, sin(y) * 11 * dt, cos(y) * 11 * dt, .5); m.position.set(p.x, p.y + .5, p.z); m.rotation.set(z.t * 16, 0, 0); m.rotation.order = 'YXZ'; m.rotation.y = y }, fn(z) { if (foes(f).some(a => dist(a.pos, p) < a.r + .9)) z.t = 9 }, end() { G.scene.remove(m); G.audio.play('boom', p, 1.3); G.audio.play('glass', p); G.fx.explode(V(p.x, p.y + .6, p.z), 3.6, ['#fdf6c0', '#c9dc62', '#e07a45', '#5b4350']); G.shake = max(G.shake, .45); area(f, p, 5, 92, { heavy: true, elem: 'fire', kb: 8, stun: .8, falloff: true }); for (let i = 0; i < 3; i++) { const a = i * 2.1; splash(f, 'acid', V(p.x + sin(a) * 2.2, height(p.x + sin(a) * 2.2, p.z + cos(a) * 2.2), p.z + cos(a) * 2.2)) } } }) } } }) } },
    mutagen: { name: 'Mutagen', icon: 'giant', cost: 45, cd: 28, desc: 'Drink something you should not. Twelve seconds of being very large, very strong and hard to stop.', use(f) { f.act('eat', { speed: 1.8, lock: .6, at: { .5: () => { snd('bubble', f, 1.5); G.audio.voice('orc', 'alert', f.pos, 1.2); G.fx.explode(V(f.pos.x, f.pos.y + 1, f.pos.z), 1.8, ['#eef5c8', '#b5d56a', '#7e9f45']); f.buffs.giant = 12; f.buffs.might = 12; f.buffs.hide = 12 } } }) } },
  },
}
export const brewList = brews

export const classes = { swordsman, knight, hunter, mage, alchemist }
export const order = ['swordsman', 'knight', 'hunter', 'mage', 'alchemist']
