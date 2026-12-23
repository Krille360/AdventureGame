/** Gemensamt för allt som kan skadas, dö och slaktas. */
import * as T from 'three'
import { G } from '../core/game.js'
import { quadruped } from './beasts.js'
import { height, move } from '../world/map.js'
import { V, popup } from '../combat/combat.js'
import { power } from '../core/state.js'
import { max, min, clamp, range, sin, cos, random, heading, TAU } from '../core/math.js'

const WHITE = new T.Color(1, 1, 1), ICE = new T.Color(.62, .92, 1.25), ACID = new T.Color(.92, 1.15, .62), HOT = new T.Color(1.3, .82, .66), RAGE = new T.Color(1.28, .86, .8)
export class Creature {
  constructor(rig, x, z, o) {
    Object.assign(this, { rig, r: .7, name: '?', kind: 'monster', voice: 'orc', active: false, dead: false, yaw: range(0, TAU), air: 0, vy: 0, st: {}, push: V(0, 0, 0), blood: '#8c3a3a', weight: 1, armor: 0, sight: 70, corpseT: 0 }, o)
    this.hp = this.max; this.height = rig.height; this.pos = rig.root.position; this.home = V(x, 0, z); this.pos.set(x, height(x, z), z); G.scene.add(rig.root); this.show(false)
  }
  show(v) { this.active = v; this.rig.root.visible = v }
  apply(k, t) { this.st[k] = max(this.st[k] ?? 0, t) }
  stagger(t) { this.apply('stun', t * (this.boss ? .4 : 1)); this.interrupt?.() }

  take(n, o = {}) {
    if (this.dead) return false
    const { src, dir, kb = 0, stun = 0, elem, freeze, root, lift, dot, crit, heavy, taunt } = o
    if (this.st.hare > 0) n *= 2.5
    if (this.st.frozen > 0 && elem === 'fire') { n *= 2; this.st.frozen = 0; popup(this.pos, 'SHATTER!', 'gold'); G.audio.play('glass', this.pos); G.fx.chunk(V(this.pos.x, this.pos.y + 1, this.pos.z), '#cfeaf0', { n: 14 }) }
    if (this.weak > 0) n *= 1.25
    n = Math.max(1, Math.round(n * (1 - this.armor) * (this.guarded?.(o) ?? 1))); this.hp -= n; this.lastHit = G.time; if (src === G.player) this.byPlayer = (this.byPlayer ?? 0) + n
    const at = o.at ?? V(this.pos.x + range(-.2, .2), this.pos.y + min(this.height * .55, 3.4), this.pos.z + range(-.2, .2)); if (!o.at && dir) at.addScaledVector(dir, -min(this.r, 2.4) * .7)
    popup({ x: at.x, y: at.y + .4, z: at.z }, n, crit ? 'crit' : dot ? 'dot' : heavy ? 'big' : '')
    if (elem === 'fire') this.apply('burn', 3); if (elem === 'acid') this.apply('acid', 3); if (elem === 'ice') this.apply('slow', 3); if (elem === 'shock') this.apply('shock', .5)
    if (!dot) {
      this.rig.mat.userData.u.flash.value = 1; G.fx.hit(at, elem === 'ice' ? '#cfeaf0' : elem === 'fire' ? '#ffb066' : elem === 'shock' ? '#a8c8ff' : crit ? '#ffd76a' : '#fff2d0', { heavy: heavy || crit, dir, blood: this.blood })
      G.audio.play(this.voice === 'golem' ? 'stone' : this.voice === 'slime' ? 'squish' : heavy ? 'hitHeavy' : 'hit', this.pos); if (random() < .55 || heavy) G.audio.voice(this.voice, 'hurt', this.pos, this.size ?? 1)
      if (dir) this.push.addScaledVector(dir, kb / this.weight * 2.2); if (lift && !this.boss) this.vy = max(this.vy, lift)
      const poise = this.boss ? 0 : stun / this.weight ** .7; if (poise > .05) { this.apply('stun', poise); if (poise > .22) this.interrupt?.() }
      if (freeze) { if (this.boss) this.apply('slow', freeze * 1.5); else { this.apply('frozen', freeze / this.weight ** .4); this.interrupt?.() } } if (root) this.apply('root', this.boss ? root * .3 : root)
    }
    if (taunt) { this.tauntBy = taunt; this.tauntT = 3 }
    this.hurtBy?.(src, n, o)
    if (this.hp <= 0) this.die(src, o)
    return n
  }
  transmute(f) {
    if (this.dead) return; if (this.boss) { this.weak = 10; this.take(120 * power(), { src: f, heavy: true }); popup(this.pos, 'WEAKENED', 'gold'); return }
    if (this.hp > this.max * .6) { this.take(55 * power(), { src: f, stun: 2, heavy: true }); return }
    this.apply('hare', 6); this.interrupt?.(); this.hare ??= quadruped('Hare'); this.hare.root.position.copy(this.pos); G.scene.add(this.hare.root); G.fx.puff(V(this.pos.x, this.pos.y + .8, this.pos.z), ['#e6c3ea', '#fff'], { n: 18, size: .5, speed: 3 }); G.audio.voice('hare', 'alert', this.pos)
  }
  /** Räknar ned tillstånd. Returnerar fartfaktor, 0 när den inte kan agera. */
  status(dt) {
    const S = this.st, u = this.rig.mat.userData.u; for (const k in S) if (S[k] > 0) S[k] -= dt
    this.weak = (this.weak ?? 0) - dt; this.marked = (this.marked ?? 0) - dt; this.tauntT = (this.tauntT ?? 0) - dt; if (this.tauntT <= 0 || this.tauntBy && !this.tauntBy.alive) this.tauntBy = null
    u.flash.value = max(0, u.flash.value - dt * 8); u.tint.value.lerp(S.frozen > 0 ? ICE : S.acid > 0 ? ACID : S.burn > 0 ? HOT : S.slow > 0 ? ICE : S.rage > 0 ? RAGE : WHITE, clamp(dt * 10))
    for (const [k, c, e] of [['burn', ['#fff0b0', '#f2a03d', '#d2553a'], .05], ['acid', ['#cfe48a', '#9fc84f'], .05]]) if (S[k] > 0) { this.dotT = (this.dotT ?? 0) + dt; if (random() < dt * 9) G.fx.puff(V(this.pos.x, this.pos.y + this.height * .5, this.pos.z), c, { size: .22 + this.r * .1, spread: this.r * .6, rise: 2 }); if (this.dotT > .6) { this.dotT = 0; this.take(min(this.max * e * .3, 7 * power()), { dot: true, src: G.player }); if (this.dead) return 0 } }
    if (S.stun > 0 && !this.boss && random() < dt * 4) G.fx.icon(V(this.pos.x, this.pos.y + this.height + .2, this.pos.z), 'star', '#f6dd8a', { size: .35, spread: .35, life: .5, rise: .4, turn: 4 })
    if (S.hare > 0) { this.rig.root.visible = false; const h = this.hare, y = heading(G.player.pos, this.pos) + sin(G.time * 2) * .9; move(this.pos, sin(y) * 3 * dt, cos(y) * 3 * dt, .3); h.root.position.copy(this.pos); h.root.rotation.y = y; h.animate(dt, { speed: 4 }); return 0 }
    if (this.hare?.root.parent) { G.scene.remove(this.hare.root); this.rig.root.visible = true; G.fx.puff(V(this.pos.x, this.pos.y + 1, this.pos.z), '#e6c3ea', { n: 14, size: .5 }) }
    if (S.frozen > 0 || S.stun > 0) return 0
    return (S.root > 0 ? 0.001 : 1) * (S.slow > 0 ? .5 : 1) * (S.rage > 0 ? 1.3 : 1)
  }
  /** Knuffar, kast i luften och fall. */
  physics(dt, vx = 0, vz = 0) {
    move(this.pos, (vx + this.push.x) * dt, (vz + this.push.z) * dt, min(this.r * .7, 1.2)); this.push.multiplyScalar(Math.exp(-6 * dt))
    if (this.vy || this.air > 0) { this.vy -= 24 * dt; this.air = max(0, this.air + this.vy * dt); if (!this.air) this.vy = 0 }
    this.pos.y += this.air
  }
  die(src, o = {}) {
    this.dead = true; this.hp = 0; this.air = 0; this.deadT = 0; this.corpseT = this.corpse ?? 55; this.st = {}; this.tauntBy = null; if (this.hare) G.scene.remove(this.hare.root); this.rig.root.visible = true
    G.audio.voice(this.voice, 'die', this.pos, this.size ?? 1); G.shake = max(G.shake, this.boss ? .5 : .08); this.onDie?.(src, o); G.onKill?.(this, src, o)
  }
  /** Liket ligger kvar tills det slaktas eller tynar bort. */
  corpseTick(dt) {
    this.deadT += dt; this.corpseT -= dt; const u = this.rig.mat.userData.u; u.flash.value = max(0, u.flash.value - dt * 8); u.tint.value.lerp(WHITE, .1)
    if (this.corpseT < 1.2) this.rig.root.position.y -= dt * .9
    if (this.corpseT <= 0) { if (this.rig.root.visible) G.fx.puff(this.pos, '#d8cfbf', { n: 6, size: .3 }); this.rig.root.visible = false; return false }
    return true
  }
  get lootable() { return this.dead && this.corpseT > 1.5 && !this.carved && this.yields?.length && this.deadT > .6 }
}
