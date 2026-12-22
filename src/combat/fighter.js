/** En kämpe: spelaren, Sora, följeslagarna. Yrket avgör allt den kan göra. */
import { G } from '../core/game.js'
import { s, level, power } from '../core/state.js'
import { person } from '../actors/humanoid.js'
import { Animator } from '../actors/animator.js'
import { Trail } from '../gfx/fx.js'
import { height, move, isSafe } from '../world/map.js'
import { classes } from './classes.js'
import { V, popup } from './combat.js'
import { clamp, damp, sin, cos, atan2, hypot, max, turn, angle, abs, heading, range } from '../core/math.js'

export class Fighter {
  constructor({ name, cls, look = {}, ai = false, max: base = 100 }) {
    Object.assign(this, { name, look, ai, base, r: .4, height: 2.2, yaw: 0, air: 0, vy: 0, jumps: 0, alive: true, cd: {}, buffs: {}, res: 0, push: V(0, 0, 0), immune: 0, stun: 0, slow: 0, burn: 0, sick: 0, combo: 0, comboT: 0, aim: { yaw: 0, point: V(0, 0, 0), target: null }, speed: 0, held: {}, shield: 0, hidden: 0, calm: 99, stepT: 0, pos: V(0, 0, 0) })
    this.setClass(cls)
  }
  get max() { return Math.round((this.base + (level() - 1) * 14 + (this === G.player ? s.vigor : 0)) * this.cls.hp) }
  get power() { return this.ai ? power() * .55 : power() }
  get busy() { return !!this.action && this.action.t < this.action.lock }

  setClass(id) {
    const old = this.rig, c = this.cls = classes[id]; this.clsId = id
    this.rig = person({ hair: 'messy', hairColor: '#2a2434', ...this.look, ...c.look(this.look) }); this.anim = new Animator(this.rig, c.stance)
    if (old) { G.scene.remove(old.root); this.trail?.remove() }
    this.rig.root.position.copy(this.pos); this.pos = this.rig.root.position; G.scene.add(this.rig.root)
    this.trail = new Trail(c.trail); this.res = c.res.start ?? c.res.max; this.cd = {}; this.guard = 0; this.action = null; this.held = {}; this.buffer = null; this.life = this.life == null ? this.max : clamp(this.life, 1, this.max)
  }
  place(x, z) { this.pos.set(x, height(x, z), z); this.air = this.vy = 0; this.push.set(0, 0, 0); this.immune = 1.5; this.action = null }

  /**
   * Utför en rörelse. at: { tid: funktion }, lock: hur länge man är låst,
   * walk: hur mycket man kan gå under tiden.
   */
  act(clip, { at = {}, lock, walk = .25, speed = 1, face = this.aim.yaw, immune = 0, armor = false, still = false } = {}) {
    speed *= this.buffs.haste ? 1.35 : 1
    const c = this.anim.play(clip, { speed })
    if (face != null) this.yaw = face
    this.action = { t: 0, events: Object.entries(at).map(([t, fn]) => [+t / speed, fn]).sort((a, b) => a[0] - b[0]), lock: (lock ?? c.dur * .8) / speed, dur: c.dur / speed, walk, armor, still }
    if (immune) this.immune = max(this.immune, immune)
  }
  dashTo(yaw, d, t = .16) { this.dash = { x: sin(yaw) * d / t, z: cos(yaw) * d / t, t } }

  press(key) {
    if (!this.alive || this.stun > 0) return
    const k = this.cls.skills[key]; if (!k) return
    this.held[key] = 0
    if (key !== 'shift' && this.busy && !k.instant) { this.buffer = { key, t: .28 }; return }
    if (this.cd[key] > 0) { if (this === G.player && key !== 'lmb') { G.audio.play('deny'); popup(this.pos, 'Not ready', 'dim') } return }
    if (k.cost && this.res < k.cost) { if (this === G.player) { G.audio.play('deny'); popup(this.pos, 'Need ' + this.cls.res.name, 'dim') } return }
    if (k.use(this) === false) return
    if (k.cost) this.res -= k.cost
    if (k.cd) this.cd[key] = k.cd
    this.calm = 0
  }
  release(key) { const h = this.held[key]; if (h == null) return; delete this.held[key]; if (this.buffer?.key === key && this.cls.skills[key]?.release) this.buffer = null; this.cls.skills[key]?.release?.(this, h) }
  gain(n) { this.res = clamp(this.res + n, 0, this.cls.res.max) }
  onDealt(a, n, o) { this.cls.dealt?.(this, a, n, o) }
  heal(n, quiet) { if (!this.alive) return; const m = Math.round(Math.min(n, this.max - this.life)); this.life += m; if (m > 0 && !quiet) popup(this.pos, '+' + m, 'heal') }
  jump() { if (!this.alive || this.stun > 0 || this.guard) return; if (this.jumps < 2) { this.vy = (this.jumps ? 8.6 : 9.4) * (this.buffs.bounce ? 1.3 : 1); this.jumps++; G.audio.play('jump', this.pos); if (this.jumps === 2) G.fx.puff(this.pos, '#f1ead8', { n: 6, size: .22, speed: 2 }) } }

  /** Returnerar 'parry', 'block', 'miss' eller 'hit'. */
  hurt(n, { src, kb = 4, elem, unblockable = false, dir, stun = 0, from } = {}) {
    if (!this.alive || this.immune > 0 || G.god) return 'miss'
    const o = from ?? src?.pos, front = o ? abs(angle(heading(this.pos, o) - this.yaw)) < 1.35 : true, c = this.cls; dir ??= o ? V(this.pos.x - o.x, 0, this.pos.z - o.z).normalize() : V(0, 0, 0)
    const at = V(this.pos.x, this.pos.y + 1.3, this.pos.z); this.calm = 0
    if (this.parry > 0 && front && !unblockable) { c.parried?.(this, src, at); return 'parry' }
    if (this.guard > .5 && front) {
      const taken = unblockable ? .45 : .06; G.audio.play('clang', this.pos); G.fx.spark(at.addScaledVector(dir, -.6), '#ffe6a8', { n: 14, speed: 8 }); this.push.addScaledVector(dir, kb * .4); G.shake = max(G.shake, .12); c.blocked?.(this, n, src); n *= taken; kb = 0; stun = 0; if (n < 2) { popup(this.pos, 'Blocked', 'dim'); return 'block' }
    }
    n *= 1 - (c.armor ?? 0); if (this.buffs.oath) n *= .5; if (this.buffs.hide) n *= .8; if (this.buffs.bryn) n *= .75
    if (this.shield > 0) { const a = Math.min(this.shield, n); this.shield -= a; n -= a; G.fx.spark(at, '#bfe3ff', { n: 10 }); G.audio.play('glass', this.pos, .6); if (n < 1) { popup(this.pos, 'Absorbed', 'dim'); return 'block' } }
    n = Math.max(1, Math.round(n)); this.life -= n; this.immune = .32; popup(this.pos, '-' + n, this === G.player ? 'pain' : 'dim'); c.hit?.(this, n)
    if (elem === 'fire') this.burn = 3; if (elem === 'ice') this.slow = 2.5; if (elem === 'poison') this.sick = 4
    G.fx.hit(at, '#ff9b7d', { dir }); G.audio.play('hurt', this.pos, this === G.player ? 1 : .5); this.rig.mat.userData.u.flash.value = 1; this.anim.express(3, .4)
    if (this === G.player) { G.shake = max(G.shake, clamp(n / this.max * 1.6, .16, .7)); G.hud.pain(clamp(n / this.max * 3, .35, 1)); G.input?.rumble?.() }
    const sturdy = this.action?.armor || this.buffs.oath || c.sturdy && n < this.max * .22
    if (!sturdy) { this.push.addScaledVector(dir, kb); if (n > this.max * .08 || stun) { this.action = null; this.anim.play('hurt'); this.stun = max(this.stun, stun || .16) } }
    if (this.life <= 0) this.down()
    return 'hit'
  }
  down() {
    this.life = 0; this.alive = false; this.action = null; this.guard = 0; this.anim.play('die'); this.downT = this === G.player ? 3.4 : 9; this.burn = this.sick = 0
    if (this === G.player) { G.audio.play('death'); G.hud.fallen() } else G.hud?.tell(this.name + ' is down! They will recover in a moment.')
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
      if (this.downT <= 0) { this.alive = true; this.anim.stop(); this.immune = 2; if (this === G.player) G.respawn(); else { this.life = this.max * .5; this.pos.copy(G.player.pos) } }
      return
    }
    for (const [k, col, n] of [['burn', '#f0924a', .022], ['sick', '#9fb24a', .012]]) if (this[k] > 0) { this[k] -= dt; this.dot = (this.dot ?? 0) + dt; if (this.dot > .5) { this.dot = 0; const d = Math.max(1, Math.round(this.max * n)); this.life = Math.max(1, this.life - d); popup(this.pos, '-' + d, 'dim'); G.fx.puff({ x: this.pos.x, y: this.pos.y + 1.2, z: this.pos.z }, col, { n: 3, size: .16, rise: 2 }) } }
    this.gain((c.res.regen ?? 0) * dt * (this.calm > 5 ? c.res.rest ?? 1 : 1))
    if (this.calm > 7) this.heal(this.max * .012 * dt * 4, true); if (this.buffs.fed) { this.life = Math.min(this.max, this.life + this.max * .02 * dt) }
    if (this.buffer && (this.buffer.t -= dt) > 0 && !this.busy) { const b = this.buffer; this.buffer = null; this.press(b.key); if (this !== G.player) delete this.held[b.key] }

    // rörelse
    const a = this.action; let walk = 1, m = want ? Math.min(1, hypot(want.x, want.z)) : 0
    if (a) { a.t += dt; while (a.events.length && a.t >= a.events[0][0]) { a.events.shift()[1](this); if (this.action !== a) break } if (this.action === a) { if (a.t < a.lock) walk = a.walk; if (a.t >= a.dur) this.action = null } }
    if (this.stun > 0) walk = 0; if (this.guard) walk *= c.guardWalk ?? .4; if (this.held.draw) walk *= .5
    const top = 7.6 * c.speed * (this.slow > 0 ? .5 : 1) * (this.sick > 0 ? .75 : 1) * (this.buffs.swift ? 1.15 : 1) * (this === G.player && s.boots ? 1.12 : 1) * walk, vx = m ? want.x * top : 0, vz = m ? want.z * top : 0
    this.vx = damp(this.vx ?? 0, vx, 13, dt); this.vz = damp(this.vz ?? 0, vz, 13, dt)
    let mx = this.vx + this.push.x, mz = this.vz + this.push.z; this.push.multiplyScalar(Math.exp(-7 * dt))
    if (this.dash) { mx = this.dash.x; mz = this.dash.z; if ((this.dash.t -= dt) <= 0) { this.dash = null; this.vx *= .4 } }
    const y0 = this.pos.y - this.air; move(this.pos, mx * dt, mz * dt, this.r * .9); const ground = this.pos.y
    if (this.air > 0) this.air = max(0, this.air + (y0 - ground) * .6) // håll höjden när marken lutar
    this.vy -= 25 * dt; const was = this.air; this.air = max(0, this.air + this.vy * dt); if (!this.air) { if (was > .4) { G.audio.play('land', this.pos); G.fx.puff(this.pos, '#cbb99c', { n: 5, size: .2 }) } this.vy = 0; this.jumps = 0 }
    this.pos.y = ground + this.air; this.speed = hypot(this.vx, this.vz)
    if (m > .05 && !(a && a.t < a.lock) && !this.guard && !this.held.draw) this.yaw = turn(this.yaw, atan2(want.x, want.z), dt * 13)
    else if (this.guard || this.held.draw) this.yaw = turn(this.yaw, this.aim.yaw, dt * 14)
    r.root.rotation.y = this.yaw
    if (this.speed > 1.5 && !this.air) { this.stepT += dt * (this.speed / 7); if (this.stepT > .3) { this.stepT = 0; if (this === G.player) G.audio.play(c.sturdy ? 'stomp' : 'step', null, c.sturdy ? .22 : .7); if (this.speed > 6) G.fx.puff({ x: this.pos.x, y: this.pos.y + .05, z: this.pos.z }, '#cdbb98', { n: 1, size: .15, speed: .6 }) } }
    c.tick?.(this, dt)
    this.anim.update(dt, { speed: this.speed, air: this.air > .25, guard: this.guard ?? 0, still: a?.still, stride: c.sturdy ? .82 : 1 })
    if (this.rig.bones.wpn && c.blade) this.trail.update(dt, this.anim.trailing, this.rig.bones.wpn, ...c.blade)
    r.mesh.visible = true; if (r.line) r.line.visible = this.hidden <= 0; r.mat.transparent = this.hidden > 0; r.mat.opacity = this.hidden > 0 ? .35 : 1
  }
  get safe() { return isSafe(this.pos) }
}

/** Alkemistens lilla hjälpare. Drar till sig fiender och tuggar på dem. */
export class Homunculus {
  constructor(owner, rig, x, z) { Object.assign(this, { owner, rig, name: 'Homunculus', r: .5, height: 1.2, alive: true, minion: true, hidden: 0, buffs: {}, t: 22, wait: 0, squash: 1.4, taunt: 7 }); this.max = this.life = owner.max * .9; this.pos = rig.root.position; this.pos.set(x, height(x, z), z); rig.root.scale.setScalar(.75); G.scene.add(rig.root) }
  hurt(n, { elem } = {}) { if (!this.alive) return 'miss'; void elem; this.life -= n; this.rig.mat.userData.u.flash.value = 1; this.squash = .5; G.audio.voice('slime', 'hurt', this.pos, .7); if (this.life <= 0) this.end(); return 'hit' }
  end() { if (!this.alive) return; this.alive = false; G.audio.voice('slime', 'die', this.pos, .7); G.fx.explode({ x: this.pos.x, y: this.pos.y + .5, z: this.pos.z }, 1.3, ['#dff0b0', '#a9cf5c', '#739a3c']); G.scene.remove(this.rig.root); G.fighters.splice(G.fighters.indexOf(this), 1) }
  update(dt, foe) {
    this.t -= dt; this.wait -= dt; if (this.t <= 0) return this.end(); const to = foe?.pos ?? this.owner.pos, d = hypot(to.x - this.pos.x, to.z - this.pos.z), yaw = heading(this.pos, to), stop = foe ? foe.r + .7 : 2.6
    if (d > 26) this.pos.copy(this.owner.pos)
    if (d > stop) move(this.pos, sin(yaw) * 6.4 * dt, cos(yaw) * 6.4 * dt, .3)
    else if (foe && this.wait <= 0) { this.wait = .8; this.squash = 1.6; foe.take(Math.round(13 * power() * range(.9, 1.1)), { src: this.owner, taunt: this, dir: V(sin(yaw), 0, cos(yaw)) }); G.audio.play('munch', this.pos) }
    this.rig.root.rotation.y = yaw; this.squash = damp(this.squash, 1, 9, dt); this.rig.animate(dt, { speed: d > stop ? 4 : 0, squash: abs(this.squash - 1) > .05 ? this.squash : 1 }); const u = this.rig.mat.userData.u.flash; u.value = max(0, u.value - dt * 7)
  }
}
