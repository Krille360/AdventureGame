/** En kämpe: spelaren, Sora, följeslagarna. Yrket avgör allt den kan göra. */
import { discard } from '../gfx/kit.js'
import { G } from '../core/game.js'
import { s, level, power, mastery, gearOf, perk, craft, hone } from '../core/state.js'
import { person } from '../actors/humanoid.js'
import { Animator } from '../actors/animator.js'
import { Trail } from '../gfx/fx.js'
import { height, move, isSafe, WATER, hallAt } from '../world/map.js'
import { slotsFor } from './book.js'
import { DR, HP } from '../core/gear.js'
import { classes } from './classes.js'
import { giftPower } from '../systems/gifts.js'
import * as T from 'three'
import { EDGES, V, popup } from './combat.js'
import { clamp, damp, sin, cos, atan2, hypot, max, turn, angle, abs, heading, range, random } from '../core/math.js'

/** Spelarens fart till fots, i meter per sekund. */
export const WALK = 5.2, SPRINT = 8.9
export class Fighter {
  constructor({ name, cls, look = {}, ai = false, max: base = 100 }) {
    Object.assign(this, { name, look, ai, base, kind: 'fighter', st: {}, m: 1, casts: 0, weight: 1, anger: 0, r: .4, height: 2.2, yaw: 0, air: 0, vy: 0, jumps: 0, alive: true, cd: {}, buffs: {}, res: 0, push: V(0, 0, 0), immune: 0, stun: 0, slow: 0, burn: 0, sick: 0, combo: 0, comboT: 0, aim: { yaw: 0, point: V(0, 0, 0), target: null }, speed: 0, held: {}, shield: 0, hidden: 0, calm: 99, stepT: 0, pos: V(0, 0, 0) })
    this.setClass(cls)
  }
  /** Så mycket mana, fokus eller ilska som ryms. Intelligens ger mer. */
  get pool() { return this.cls.res.max + (this === G.player ? perk.pool() : 0) }
  get max() { return Math.round((this.base + (level() - 1) * 12 + (this === G.player ? s.vigor + perk.life() : 0) + (this.ai ? level() * 4 : HP[gearOf(this.clsId).a])) * this.cls.hp) }
  get power() { return this.ai ? .75 + level() * .13 : power(this.clsId) }
  get dead() { return !this.alive }
  get active() { return true }
  /** Är den här kämpen på f:s sida? */
  friendly(f) { return !this.rogue && !f?.rogue }
  get busy() { return !!this.action && this.action.t < this.action.lock }

  setClass(id) {
    const old = this.rig, c = this.cls = classes[id]; this.clsId = id
    const g = this.ai ? { w: 1, a: 1 } : gearOf(id); this.rig = person({ fine: !this.ai, hair: 'messy', hairColor: '#2a2434', ...this.look, ...c.look(this.look), wt: g.w, at: g.a }); this.slots = slotsFor(this); this.mount = null; this.anim = new Animator(this.rig, c.stance)
    if (old) { old.parasol?.g.removeFromParent(); discard(old); this.trail?.remove() }
    this.rig.root.position.copy(this.pos); this.pos = this.rig.root.position; G.scene.add(this.rig.root)
    this.trail = new Trail(c.trail); this.res = c.res.start ?? this.pool; this.cd = {}; this.guard = 0; this.action = null; this.held = {}; this.buffer = null; this.life = this.life == null ? this.max : clamp(this.life, 1, this.max)
  }
  place(x, z) { this.pos.set(x, height(x, z), z); this.air = this.vy = 0; this.push.set(0, 0, 0); this.immune = 1.5; this.action = null }

  /**
   * Utför en rörelse. at: { tid: funktion }, lock: hur länge man är låst,
   * walk: hur mycket man kan gå under tiden.
   */
  act(clip, { at = {}, lock, walk = .25, speed = 1, face = this.aim.yaw, immune = 0, armor = false, still = false } = {}) {
    speed *= (this.buffs.haste ? 1.35 : 1) * (this === G.player ? perk.haste() : 1)
    const c = this.anim.play(clip, { speed })
    if (face != null) this.yaw = face
    this.action = { t: 0, events: Object.entries(at).map(([t, fn]) => [+t / speed, fn]).sort((a, b) => a[0] - b[0]), lock: (lock ?? c.dur * .8) / speed, dur: c.dur / speed, walk, armor, still }
    if (immune) this.immune = max(this.immune, immune)
  }
  dashTo(yaw, d, t = .16) { this.dash = { x: sin(yaw) * d / t, z: cos(yaw) * d / t, t } }

  press(key) {
    if (!this.alive || this.stun > 0) return
    if (this.mount) { if (key === 'dodge') return; this.dismount() }
    const k = this.slots[key]; if (!k) { if (this === G.player) { G.audio.play('deny'); G.hud.hint('empty' + key, this.clsId === 'mage' || this.clsId === 'alchemist' ? 'Nothing learned for that key yet. The Inkwell Arcanum in Lightholm sells magic tomes.' : 'Nothing learned for that key yet. Captain Hild teaches techniques at the Training Yard.') } return }
    this.held[key] = 0
    if (key !== 'dodge' && this.busy && !k.instant) { this.buffer = { key, t: .28 }; return }
    if (this.cd[key] > 0) { if (this === G.player && key !== 'lmb') { G.audio.play('deny'); popup(this.pos, 'Not ready', 'dim') } return }
    const free = this.buffs.overload > 0; if (k.cost && this.res < k.cost && !free) { if (this === G.player) { G.audio.play('deny'); popup(this.pos, 'Need ' + this.cls.res.name, 'dim') } return }
    this.using = k.id; this.usingName = k.name; this.casts++; this.m = this.ai ? 1 + level() * .012 : (1 + mastery(k.id).l * .07) * giftPower(k.id)
    if (k.use(this) === false) return
    if (k.cost && !free) this.res -= k.cost
    if (k.cd) this.cd[key] = k.cd * (free && !k.ult ? .33 : 1) * (this === G.player ? perk.cooldown() : 1)
    this.calm = 0
  }
  release(key) { const h = this.held[key]; if (h == null) return; delete this.held[key]; if (this.buffer?.key === key && this.slots[key]?.release) this.buffer = null; this.slots[key]?.release?.(this, h) }
  gain(n) { this.res = clamp(this.res + n, 0, this.pool) }
  onDealt(a, n, o) { this.cls.dealt?.(this, a, n, o) }
  heal(n, quiet) { if (!this.alive) return; const m = Math.round(Math.min(n, this.max - this.life)); this.life += m; if (m > 0 && !quiet) popup(this.pos, '+' + m, 'heal') }
  jump() { if (!this.alive || this.stun > 0 || this.guard) return; if (this.jumps < (this.buffs.feather ? 3 : 2)) { this.vy = (this.jumps ? 8.6 : 9.4) * (this.buffs.bounce ? 1.3 : this.buffs.feather ? 1.15 : 1); this.jumps++; G.audio.play('jump', this.pos); if (this.jumps > 1) { G.fx.puff(this.pos, '#f1ead8', { n: 6, size: .22, speed: 2 }); if (!this.busy && !this.mount) this.anim.play('flip') } } }

  /** Träffad av en annan spelare. Skadan dämpas så att dueller hinner bli dueller. */
  take(n, o = {}) {
    const src = o.src, r = this.hurt(n * (this.ai && !this.rogue ? .8 : .42), { src, kb: o.kb ?? 2, stun: Math.min(.4, o.stun ?? 0), elem: { acid: 'poison' }[o.elem] ?? o.elem, dir: o.dir }); if (r === 'miss' || r === 'parry') return false
    if (o.lift) this.vy = Math.max(this.vy, o.lift * .8); G.fx.hit(V(this.pos.x, this.pos.y + 1.2, this.pos.z), '#fff2d0', { heavy: o.heavy, dir: o.dir }); G.audio.play(o.heavy ? 'hitHeavy' : 'hit', this.pos); G.onAssault?.(src, this, n); return n
  }
  apply(k, t) { if (k === 'slow') this.slow = Math.max(this.slow, t * .6) }
  stagger(t) { this.stun = Math.max(this.stun, t * .5); this.action = null }
  transmute(f) { this.take(70 * power(), { src: f, heavy: true, stun: .4 }) }
  dismount() { if (!this.mount) return; G.scene.remove(this.mount.root); this.mount = null; this.rig.mesh.position.y = this.rig.line.position.y = 0; this.anim.stop(); G.fx.puff(this.pos, '#cbb99c', { n: 8, size: .4 }) }

  /** Returnerar 'parry', 'block', 'miss' eller 'hit'. Den som klarar sig undan lär sig försvara sig. */
  hurt(n, o = {}) {
    const rolling = this.immune > 0 && ['roll', 'flip'].includes(this.anim.name), r = this.#hurt(n, o); if (this === G.player && o.src && o.src.pos && (r === 'parry' || r === 'block' || r === 'miss' && rolling && !G.god)) { if (G.time - (this.lesson ?? -9) > .5) { this.lesson = G.time; const h = hone('defence', (o.src.spar ? 3 : o.src.dummy ? 1.8 : .7) * (r === 'parry' ? 1.4 : 1)); if (h) { G.audio.play('level', null, .8); G.hud.tell(`Defence is now ${h}. You take ${(h * .8).toFixed(0)} % less damage.`) } } } return r
  }
  #hurt(n, { src, kb = 4, elem, unblockable = false, dir, stun = 0, from } = {}) {
    if (!this.alive || this.immune > 0 || G.god) return 'miss'
    if (this.buffs.tiny && random() < .45) { popup(this.pos, 'Too small', 'dim'); return 'miss' }
    if (this.mount) this.dismount(); this.lastFoe = src
    const o = from ?? src?.pos, front = o ? abs(angle(heading(this.pos, o) - this.yaw)) < 1.35 : true, c = this.cls; dir ??= o ? V(this.pos.x - o.x, 0, this.pos.z - o.z).normalize() : V(0, 0, 0)
    const at = V(this.pos.x, this.pos.y + 1.3, this.pos.z); this.calm = 0
    if (this.parry > 0 && front && !unblockable) { c.parried?.(this, src, at); return 'parry' }
    if (this.guard > .5 && front) {
      const taken = unblockable ? .45 : .06; G.audio.play('clang', this.pos); G.fx.spark(at.addScaledVector(dir, -.6), '#ffe6a8', { n: 14, speed: 8 }); this.push.addScaledVector(dir, kb * .4); G.shake = max(G.shake, .12); c.blocked?.(this, n, src); n *= taken; kb = 0; stun = 0; if (n < 2) { popup(this.pos, 'Blocked', 'dim'); return 'block' }
    }
    n *= (1 - (c.armor ?? 0)) * (1 - (this.ai ? Math.min(.25, level() * .01) : DR[gearOf(this.clsId).a])); if (this === G.player) n *= (1 - craft('defence').l * .008) * (1 - perk.tough()); if (this.buffs.ward) n *= .7; if (this.buffs.oath) n *= .5; if (this.buffs.stone) n *= .55; if (this.buffs.hide) n *= .8; if (this.buffs.bryn) n *= .75
    if (this.shield > 0) { const a = Math.min(this.shield, n); this.shield -= a; n -= a; G.fx.spark(at, '#bfe3ff', { n: 10 }); G.audio.play('glass', this.pos, .6); if (n < 1) { popup(this.pos, 'Absorbed', 'dim'); return 'block' } }
    n = Math.max(1, Math.round(n)); this.life -= n; this.immune = .32; popup(this.pos, '-' + n, this === G.player ? 'pain' : 'dim'); c.hit?.(this, n)
    if (elem === 'fire') this.burn = 3; if (elem === 'ice') this.slow = 2.5; if (elem === 'poison') this.sick = 4
    G.fx.hit(at, '#ff9b7d', { dir }); G.audio.play('hurt', this.pos, this === G.player ? 1 : .5); this.rig.mat.userData.u.flash.value = 1; this.anim.express(3, .4)
    if (this === G.player) { G.shake = max(G.shake, clamp(n / this.max * 1.6, .16, .7)); G.hud.pain(clamp(n / this.max * 3, .35, 1)); G.input?.rumble?.() }
    const sturdy = this.action?.armor || this.buffs.oath || this.buffs.stone || c.sturdy && n < this.max * .22
    if (!sturdy) { this.push.addScaledVector(dir, kb); if (n > this.max * .08 || stun) { this.action = null; this.anim.play('hurt'); this.stun = max(this.stun, stun || .16) } }
    if (this.life <= 0 && this === G.player && s.bag.phoenix > 0) { if (--s.bag.phoenix <= 0) delete s.bag.phoenix; this.life = Math.round(this.max * .5); this.immune = 3; G.audio.play('fire'); G.audio.play('learn'); G.fx.pillar(this.pos, 1.4, 9, '#f2a03d', 1.2); G.fx.explode(at, 3); G.hud.tell('The Phoenix Tear burns away, and you do not.') }
    if (this.life <= 0) this.down()
    return 'hit'
  }
  down() {
    this.life = 0; this.alive = false; this.action = null; this.guard = 0; this.anim.play('die'); this.burn = this.sick = 0; this.dismount(); this.arrested = this.lastFoe?.role === 'guard'; const ring = !!(G.duel || G.bout?.two.includes(this) || this.lastFoe?.sparring); this.downT = this !== G.player ? 9 : ring || this.arrested ? 1.9 : 3.4
    // i ringen förlorar man, vakterna sätter en i finkan. Bara ute i världen dör man på riktigt.
    if (this === G.player) { if (ring) G.hud.lost(); else if (this.arrested) { G.audio.play('deny'); G.hud.lost('Arrested') } else { G.audio.play('death'); G.hud.fallen() } } else if (!this.rogue) G.hud?.tell(this.name + ' is down! They will recover in a moment.')
  }

  /** want: önskad riktning {x,z} i världen, längd 0–1 */
  update(dt, want) {
    const c = this.cls, r = this.rig
    this.immune -= dt; this.stun -= dt; this.slow -= dt; this.parry -= dt; this.comboT -= dt; this.hidden -= dt; this.calm += dt
    for (const k in this.cd) this.cd[k] -= dt
    for (const k in this.buffs) { this.buffs[k] -= dt; if (this.buffs[k] <= 0) delete this.buffs[k] }
    for (const k in this.held) this.held[k] += dt
    r.mat.userData.u.flash.value = max(0, r.mat.userData.u.flash.value - dt * 7)
    if (!this.alive) {
      this.downT -= dt; this.anim.update(dt); this.trail.update(dt, false)
      if (this.downT <= 0) { this.alive = true; this.anim.stop(); this.immune = 2; if (this === G.player) G.respawn(); else { this.life = this.max * .5; if (this.rogue) this.gone = true; if (this.arrested && this === G.buddy) G.jail(this) } }
      return
    }
    for (const [k, col, n] of [['burn', '#f0924a', .022], ['sick', '#9fb24a', .012]]) if (this[k] > 0) { this[k] -= dt; this.dot = (this.dot ?? 0) + dt; if (this.dot > .5) { this.dot = 0; const d = Math.max(1, Math.round(this.max * n)); this.life = Math.max(1, this.life - d); popup(this.pos, '-' + d, 'dim'); G.fx.puff({ x: this.pos.x, y: this.pos.y + 1.2, z: this.pos.z }, col, { n: 3, size: .16, rise: 2 }) } }
    if (this.buffs.flow) this.gain(this.pool * .08 * dt)
    this.gain((c.res.regen ?? 0) * (this === G.player ? perk.regen() : 1) * dt * (this.calm > 5 ? c.res.rest ?? 1 : 1))
    if (this.calm > 7 && !(this === G.player && (s.food < 20 || s.water < 20))) this.heal(this.max * .012 * dt * 4 * (this === G.player ? perk.mend() : 1), true); if (this.buffs.renew) this.life = Math.min(this.max, this.life + this.max * .035 * dt); if (this.buffs.fed) { this.life = Math.min(this.max, this.life + this.max * .02 * dt) }
    if (this.buffer && (this.buffer.t -= dt) > 0 && !this.busy) { const b = this.buffer; this.buffer = null; this.press(b.key); if (this !== G.player) delete this.held[b.key] }

    // rörelse
    const a = this.action; let walk = 1, m = want ? Math.min(1, hypot(want.x, want.z)) : 0
    if (a) { a.t += dt; while (a.events.length && a.t >= a.events[0][0]) { a.events.shift()[1](this); if (this.action !== a) break } if (this.action === a) { if (a.t < a.lock) walk = a.walk; if (a.t >= a.dur) this.action = null } }
    if (this.stun > 0) walk = 0; if (this.guard) walk *= c.guardWalk ?? .4; if (this.held.draw) walk *= .5; if (this.buffs.float && this.pos.y - this.air < WATER + .02 && this.speed > .5 && random() < dt * 9) G.ripple?.(this.pos.x, this.pos.z, .3); const wade = this.pos.y < WATER - .25 && !this.air; if (wade) walk *= .72
    const top = (this.mount ? (this.ai ? 15.5 : this.sprint ? 18 : 11.5) / c.speed : this.ai ? this.hurry ? 10.5 : 7.6 : this === G.player ? this.sprint ? SPRINT : WALK : 7) * c.speed * (this === G.player ? perk.speed() : 1) * (this.buffs.haste2 ? 1.25 : 1) * (this.slow > 0 ? .5 : 1) * (this.sick > 0 ? .75 : 1) * (this.buffs.swift ? 1.15 : 1) * (this === G.player && s.boots ? 1.12 : 1) * walk, vx = m ? want.x * top : 0, vz = m ? want.z * top : 0
    this.vx = damp(this.vx ?? 0, vx, 13, dt); this.vz = damp(this.vz ?? 0, vz, 13, dt)
    let mx = this.vx + this.push.x, mz = this.vz + this.push.z; this.push.multiplyScalar(Math.exp(-7 * dt))
    if (this.dash) { mx = this.dash.x; mz = this.dash.z; if ((this.dash.t -= dt) <= 0) { this.dash = null; this.vx *= .4 } }
    const y0 = this.pos.y - this.air; move(this.pos, mx * dt, mz * dt, this.r * .9); if (this.buffs.float) this.pos.y = max(this.pos.y, WATER + .14); const ground = this.pos.y
    if (this.air > 0) this.air = max(0, this.air + (y0 - ground) * .6) // håll höjden när marken lutar
    this.vy -= 25 * dt * (this.buffs.feather && this.vy < 0 ? .22 : 1); const was = this.air; this.air = max(0, this.air + this.vy * dt); if (!this.air) { if (was > .4) { G.audio.play('land', this.pos); if (!this.busy && !this.mount && this.drop > 3) this.anim.play('land'); this.drop = 0; G.fx.puff(this.pos, '#cbb99c', { n: 5, size: .2 }) } this.vy = 0; this.jumps = 0 }
    this.pos.y = ground + this.air; this.speed = hypot(this.vx, this.vz); this.drop = Math.max(this.drop ?? 0, this.air)
    if (wade && this.speed > 1 && (this.splash = (this.splash ?? 0) - dt) < 0) { this.splash = .22; G.audio.play('splash', this.pos, .5); G.fx.spark({ x: this.pos.x, y: WATER + .1, z: this.pos.z }, '#cfe8ea', { n: 5, speed: 2.6, size: .05 }) }
    if (this.firstPerson && !(a && a.t < a.lock)) this.yaw = turn(this.yaw, this.aim.yaw, dt * 22)
    else if (m > .05 && !(a && a.t < a.lock) && !this.guard && !this.held.draw) this.yaw = turn(this.yaw, atan2(want.x, want.z), dt * 13)
    else if (this.guard || this.held.draw) this.yaw = turn(this.yaw, this.aim.yaw, dt * 14)
    const spin = angle(this.yaw - (this.yaw0 ?? this.yaw)) / Math.max(dt, .001); this.yaw0 = this.yaw; this.leanZ = damp(this.leanZ ?? 0, clamp(-spin * .02 * this.speed / 7, -.22, .22), 9, dt); r.root.rotation.set(0, this.yaw, this.leanZ, 'YXZ')
    const big = this.buffs.giant ? 1.55 : this.buffs.tiny ? .42 : 1, [bw, bh] = this.look.build ?? [1, 1]; if (abs(r.root.scale.y - big * bh) > .005) { const k = damp(r.root.scale.y / bh, big, 7, dt); r.root.scale.set(bw * k, bh * k, bw * k) } this.r = .4 * big; this.height = 2.2 * big
    if (this.mount) { const h = this.mount; h.root.position.copy(this.pos); h.root.rotation.set(0, this.yaw, this.leanZ * .6, 'YXZ'); h.animate(dt, { speed: this.speed, up: this.air > .2 ? 1 : 0 }); r.mesh.position.y = r.line.position.y = 1.18 + (this.speed > 3 ? abs(sin(G.time * this.speed * .62)) * .13 : 0); if (this.anim.name !== 'ride') this.anim.play('ride'); this.stepT += dt * this.speed / 9; if (this.stepT > .3 && !this.air) { this.stepT = 0; G.audio.play('hoof', this.pos); G.fx.puff(this.pos, '#cdbb98', { n: 2, size: .3 }) } }
    if (this.speed > 1.5 && !this.air && !this.mount) { this.stepT += dt * (this.speed / 7); if (this.stepT > .3) { this.stepT = 0; if (this === G.player) G.audio.step(c.sturdy, hallAt(this.pos.x, this.pos.z) ? 'wood' : wade ? 'water' : G.paved(this.pos) ? 'stone' : 'grass'); if (this.speed > 6) G.fx.puff({ x: this.pos.x, y: this.pos.y + .05, z: this.pos.z }, '#cdbb98', { n: 1, size: .15, speed: .6 }) } }
    c.tick?.(this, dt)
    // elementen syns på vapnet
    for (const k in EDGES) if (this.buffs[k] && this.rig.bones.wpn && random() < dt * 16) { const w = this.rig.bones.wpn.getWorldPosition(new T.Vector3()); G.fx.puffs.add({ p: w.add(new T.Vector3(range(-.15, .15), range(-.1, .7), range(-.15, .15))), v: new T.Vector3(0, .9, 0), size: range(.06, .15), life: .4, ramp: EDGES[k][2] }) }
    this.anim.update(dt, { speed: this.mount ? 0 : this.speed, idle: this.calm > 5 && !want, air: this.air > .25 && !this.mount, guard: this.guard ?? 0, still: a?.still, eyes: this.firstPerson, stride: c.sturdy ? .82 : 1 })
    if (this.rig.bones.wpn && c.blade) this.trail.update(dt, this.anim.trailing, this.rig.bones.wpn, ...c.blade)
    r.mesh.visible = true; if (r.line) r.line.visible = this.hidden <= 0 && !this.anim.far; r.mat.transparent = this.hidden > 0; r.mat.opacity = this.hidden > 0 ? .35 : 1
  }
  get safe() { return isSafe(this.pos) }
}

/** Alkemistens lilla hjälpare. Drar till sig fiender och tuggar på dem. */
export class Homunculus {
  constructor(owner, rig, x, z, wolf) { Object.assign(this, { owner, rig, wolf, kind: 'minion', st: {}, weight: 1, name: wolf ? 'Grey Wolf' : 'Homunculus', r: .5, height: 1.2, alive: true, minion: true, hidden: 0, buffs: {}, t: 22, wait: 0, squash: 1.4, taunt: 7 }); this.max = this.life = owner.max * .9; this.pos = rig.root.position; this.pos.set(x, height(x, z), z); if (!wolf) rig.root.scale.setScalar(.75); else this.t = 30; G.scene.add(rig.root) }
  get dead() { return !this.alive }
  get active() { return true }
  friendly(f) { return !(f?.rogue) }
  take(n, o) { return this.hurt(n * .5, o) === 'miss' ? false : n }
  apply() {}
  transmute() {}
  hurt(n, { elem } = {}) { if (!this.alive) return 'miss'; void elem; this.life -= n; this.rig.mat.userData.u.flash.value = 1; this.squash = .5; G.audio.voice(this.wolf ? 'wolf' : 'slime', 'hurt', this.pos, .7); if (this.life <= 0) this.end(); return 'hit' }
  end() { if (!this.alive) return; this.alive = false; if (this.wolf) { G.audio.voice('wolf', 'alert', this.pos, .9); G.fx.puff(this.pos, '#cbb99c', { n: 14, size: .5, speed: 2 }) } else { G.audio.voice('slime', 'die', this.pos, .7); G.fx.explode({ x: this.pos.x, y: this.pos.y + .5, z: this.pos.z }, 1.3, ['#dff0b0', '#a9cf5c', '#739a3c']) }; G.scene.remove(this.rig.root); G.fighters.splice(G.fighters.indexOf(this), 1) }
  update(dt, foe) {
    this.t -= dt; this.wait -= dt; if (this.t <= 0) return this.end(); const to = foe?.pos ?? this.owner.pos, d = hypot(to.x - this.pos.x, to.z - this.pos.z), yaw = heading(this.pos, to), stop = foe ? foe.r + .7 : 2.6
    if (d > 45) return this.end()
    if (d > stop) move(this.pos, sin(yaw) * (this.wolf ? 9.5 : 6.4) * dt, cos(yaw) * (this.wolf ? 9.5 : 6.4) * dt, .3)
    else if (foe && this.wait <= 0) { this.wait = .8; this.squash = 1.6; foe.take(Math.round((this.wolf ? 24 : 13) * power(this.owner.clsId) * range(.9, 1.1)), { src: this.owner, taunt: this.wolf ? null : this, stun: this.wolf ? .15 : 0, dir: V(sin(yaw), 0, cos(yaw)) }); G.audio.play('munch', this.pos) }
    this.rig.root.rotation.y = yaw; this.squash = damp(this.squash, 1, 9, dt); this.rig.animate(dt, { speed: d > stop ? (this.wolf ? 8 : 4) : 0, squash: abs(this.squash - 1) > .05 ? this.squash : 1, bite: this.squash > 1.1 ? 1 : 0 }); const u = this.rig.mat.userData.u.flash; u.value = max(0, u.value - dt * 7)
  }
}
