/**
 * Drakar, från rang S till SSS. De sover på sin topp, lämnar aldrig berget och slåss med
 * huvudet: de förutser vart du springer, väljer om när en attack inte biter,
 * straffar den som läker sig och går inte att skjuta ihjäl utifrån.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { Creature } from './creature.js'
import { dragon } from './beasts.js'
import { height, peaks, isSafe, stops } from '../world/map.js'
import { V, shoot, zone, lob, popup } from '../combat/combat.js'
import { flat } from '../gfx/toon.js'
import { souls, attitude, move_, meetWyrm, observe } from '../systems/wyrms.js'
import { habits } from '../combat/habits.js'
import { sin, cos, PI, TAU, dist, heading, angle, abs, turn, range, random, max, min, clamp, hypot, damp, smooth } from '../core/math.js'

const kinds = [
  { kind: 'frost', name: 'Isryn, the Frostwing', elem: 'ice', rank: 'SS', max: 74000, fury: 1.3, scale: .96, fx: ['#eef7f7', '#bfe3ec', '#86b9cf', '#5c7f9b'] },
  { kind: 'fire', name: 'Rauk, the Emberfang', elem: 'fire', rank: 'SS', max: 82000, fury: 1.4, scale: 1, fx: ['#fff0b0', '#f2a03d', '#d2553a', '#5b3a40'] },
  { kind: 'moon', name: 'Lumi, the Moonwarden', elem: null, rank: 'S', max: 52000, fury: 1.1, scale: .88, fx: ['#fffbe0', '#f3dc8f', '#c9b36a', '#686a88'] },
  { kind: 'ash', name: 'Vesper, the Ash Dragon', elem: 'fire', rank: 'SSS', max: 78000, fury: 1.35, scale: 1, fx: ['#f7dcfb', '#d478e8', '#79457f', '#322a40'] },
  { kind: 'gold', name: 'Aurelion, the First Oath', elem: 'fire', rank: 'SSS', max: 210000, fury: 2.1, scale: 1.32, fx: ['#fffbe0', '#ffe27a', '#e0a03a', '#7a5424'] },
  { kind: 'sea', name: 'Thalassa, the Saltscale', elem: 'ice', rank: 'S', max: 34000, fury: .95, scale: .8, fx: ['#eafff8', '#8ff0e0', '#4fa8b0', '#2f5f6a'] },
  { kind: 'mire', name: 'Brack, the Mudmaw', elem: 'poison', rank: 'S', max: 28000, fury: .85, scale: .74, fx: ['#f0ffd0', '#c6f05a', '#8fa83a', '#4f5a2a'] },
  { kind: 'storm', name: 'Zephyrine, the Stormhorn', elem: null, rank: 'SS', max: 68000, fury: 1.45, scale: .94, fx: ['#ffffff', '#b8d4ff', '#8f9ce0', '#454f86'] },
]
/** Det som är dött förblir dött. Bara Vesper, som ger sig i stället för att dö, kommer hem igen. */
const REST = 20 * 60e3

export class Dragon extends Creature {
  constructor(i) {
    const k = kinds[i], p = peaks[i]
    super(dragon(k.kind), p.x, p.z, { ...k, index: i, name: k.name, boss: true, dragon: true, voice: 'dragon', r: 3.7 * Math.max(.85, k.scale), armor: .4, weight: 30, xp: Math.round(k.max / 9), gold: Math.round(k.max / 3), blood: k.fx[2], yields: [['dragon', 2, 3], ['scale', 3, 5]], corpse: 240 })
    Object.assign(this, { peak: p, roam: p.flat + 12, state: 'sleep', alt: 0, phase: 1, poise: 100, mem: {}, threat: new Map(), wait: 0, last: [], pose: { fold: 1, sleep: 1 }, headAt: V(0, 0, 0), flown: -99, cool: 0 })
    this.rig.root.scale.setScalar(k.scale); this.yaw = i * 1.7; if (s.dead['d' + i] && (i !== 3 || Date.now() - s.dead['d' + i] < REST)) { this.dead = true; this.corpseT = 0 }
  }
  get speedUp() { return 1 + (this.phase - 1) * .14 }
  guarded() { return this.sparring ? .5 : this.state === 'sleep' ? 1 : this.defiant ? .12 : this.st.downed > 0 ? 2.4 : 1 }
  interrupt() {}
  hurtBy(src, n, o) {
    if (src) this.threat.set(src, (this.threat.get(src) ?? 0) + n); if (this.state === 'sleep') this.wake(true); if (this.state === 'parley') this.betrayed(src === G.player)
    if (this.st.downed > 0 || o.dot) return
    this.poise -= (o.heavy ? 3.4 : .8) * (o.blunt ? 1.6 : 1) * (o.stun > 1 ? 1.5 : 1)
    if (n > this.max * .012 && G.time - (this.cry ?? -9) > 2.2) { this.cry = G.time; G.audio.voice('dragon', 'shriek', this.pos); this.shakeT = .7; if (o.dir) this.twistT = .4; this.twistDir = random() < .5 ? 1 : -1 }
    if (this.poise <= 0 && this.alt < 2) { this.poise = 100 + this.phase * 25; this.act = null; this.apply('downed', 5.5); G.audio.voice('dragon', 'hurt', this.pos); G.hud.tell('The dragon is down. Hit it with everything!'); G.shake = .6; G.fx.shock(this.pos, 10) }
  }
  apply(k, t) { if (['stun', 'frozen', 'root', 'hare'].includes(k)) return; super.apply(k, k === 'slow' ? t * .5 : t) }

  /** Den som anfaller mitt i ett samtal har gjort sig en fiende. */
  betrayed(mine) { if (mine) { move_(this.index, -45); if (this.index === 4) breakPact() } this.sparring = false; this.state = 'fight'; this.wait = .5; G.audio.voice('dragon', 'alert', this.pos); G.shake = .6; G.hud.shout(this.name, souls[this.index].angry) }
  /** Vakna i lugn och ro: draken sätter sig upp och väntar på vad du har att säga. */
  greet() { this.state = 'parley'; this.t = 0; this.bored = 0; meetWyrm(this.index); const k = souls[this.index]; G.audio.voice('dragon', 'yawn', this.pos); G.hud.shout(this.name, attitude(this.index) === 'friend' ? k.warm[0] : k.calm[Math.floor(random() * k.calm.length)]) }
  /** Vänskapligt prov: draken nöjer sig med en femtedel av sin kraft, och dödar inte. */
  spar() { this.sparring = true; this.sparHp = this.hp; this.state = 'fight'; this.wait = 1.4; G.audio.voice('dragon', 'alert', this.pos); G.hud.shout(this.name, '“Show me. I will hold back. Mostly.”') }
  endSpar(won) { this.sparring = false; this.act = null; this.alt = 0; this.hp = this.sparHp ?? this.max; this.st = {}; this.phase = 1; this.state = 'parley'; this.t = 0; this.bored = 0; const p = G.player; p.life = max(p.life, Math.round(p.max * .4)); p.burn = p.sick = p.slow = 0; if (won) { move_(this.index, 10); G.earn(1800); G.hud.tell('You held your own against a dragon. +1800 XP'); G.audio.play('quest') } G.hud.shout(this.name, won ? '“ENOUGH! Hah. You are not as small as you look.”' : '“Down you go. Again tomorrow, if your bones agree.”') }
  wake(hit) { if (this.state !== 'sleep' || this.dead) return; if (!hit && attitude(this.index) !== 'hostile') return this.greet(); if (hit) move_(this.index, -35); this.state = 'wake'; this.t = 0; G.hud.shout(this.name, souls[this.index].woken); if (this.index === 4 && hit) breakPact() }

  /** Den som gör mest skada, är nära eller försöker läka sig. */
  target() {
    if (this.tauntBy?.alive && random() < .85) return this.tauntBy
    let best = null, k = -1e9; for (const f of G.fighters) { if (!f.alive || f.hidden > 0) continue; const d = dist(f.pos, this.pos), v = (this.threat.get(f) ?? 0) / this.max * 60 - d * .5 + (f.life < f.max * .35 ? 6 : 0) + (f.anim?.name === 'eat' ? 14 : 0) + (f === this.focus ? 3 : 0); if (v > k) { k = v; best = f } }
    return (this.focus = best)
  }
  /** Var målet är om t sekunder, inom reviret. */
  predict(f, t) { const p = V(f.pos.x + (f.vx ?? 0) * t, 0, f.pos.z + (f.vz ?? 0) * t), dx = p.x - this.peak.x, dz = p.z - this.peak.z, l = hypot(dx, dz), m = this.roam + 6; if (l > m) { p.x = this.peak.x + dx * m / l; p.z = this.peak.z + dz * m / l } p.y = height(p.x, p.z); return p }
  inReach(p) { return hypot(p.x - this.peak.x, p.z - this.peak.z) < this.roam + 9 && (this.raid || !isSafe(p)) }

  update(dt) {
    const far = G.near(this.pos)
    if (this.dead) { this.deadTick(dt, far); return }
    if (far > (this.raid ? 420 : 190)) { if (this.active) { this.show(false); this.reset() } return } if (!this.active) this.show(true)
    this.status(dt); if (this.dead) return; for (const [k, v] of this.threat) this.threat.set(k, v * Math.exp(-dt * .05)); this.wait -= dt; this.cool -= dt
    const P = this.pose = { fold: 1, rate: 7 }; this.t = (this.t ?? 0) + dt; let speed = 0; this.gust = false
    const f = this.target(), near = f && this.inReach(f.pos)
    this.defiant = this.state !== 'sleep' && this.state !== 'parley' && !G.fighters.some(q => q.alive && this.inReach(q.pos))
    if (this.state === 'sleep') { P.sleep = 1; if ((this.snore = (this.snore ?? 0) - dt) < 0) { this.snore = 3.6; G.audio.voice('dragon', 'snore', this.pos) } if (far > 34 && random() < dt * .03) this.nap = { t: 0, k: random() < .5 ? 'yawn' : 'scratch' }; if (this.nap) { const n = this.nap; n.t += dt; P.sleep = n.t < 4 ? .25 : 1; if (n.t > .8 && n.t < 3.6) P[n.k] = 1; if (n.k === 'yawn' && n.t > 1 && !n.s) { n.s = true; G.audio.voice('dragon', 'yawn', this.pos) } if (n.t > 5) this.nap = null } if (random() < dt * .5) { this.mouth(); G.fx.puff(this.headAt, this.fx[1], { n: 2, size: .3, rise: 1.2, speed: .4, life: 1.2 }) } if (far < 24 && G.player.alive && !(G.player.hidden > 0)) this.wake() }
    else if (this.state === 'wake') { P.rear = this.t > .8 ? .75 : 0; P.jaw = this.t > .9 ? 1 : 0; P.fold = this.t > .7 ? 0 : 1; P.rate = 4; P.throat = this.t > .5 ? 1 : 0; P.stretch = this.t > 1.4 ? .6 : 0; if (!this.growled) { this.growled = true; G.audio.voice('dragon', 'growl', this.pos) } if (!this.roared && this.t > .9) { this.roared = true; G.audio.voice('dragon', 'alert', this.pos); G.shake = .9; G.fx.speedLines(1); G.fx.shock(this.pos, 26, this.fx[1], .9); for (const h of G.fighters) if (dist(h.pos, this.pos) < 24) { h.push?.addScaledVector(V(h.pos.x - this.pos.x, 0, h.pos.z - this.pos.z).normalize(), 12); h.slow = 1.2 } } if (this.t > 2.9) { this.state = 'fight'; this.wait = .3; this.roared = this.growled = false } }
    else if (this.state === 'parley') { // sitter upp, följer dig med blicken och väntar
      const p = G.player, d = dist(p.pos, this.pos); this.physics(dt); this.alt = 0; P.fold = 1; P.rear = .16 + sin(G.time * .7) * .03; P.look = this.look(p); P.rate = 3; P.jaw = this.talkT > G.time ? .25 + .25 * sin(G.time * 11) : 0; this.yaw = turn(this.yaw, heading(this.pos, p.pos), dt * .7); this.bored += dt
      if (attitude(this.index) === 'hostile') this.betrayed(false); else if (d > 48 || this.bored > 150) { this.state = 'sleep'; this.act = null; if (d < 60) G.hud.shout(this.name, '“If that was all, I shall go back to not moving.”') }
      if (random() < dt * .35) { this.mouth(); G.fx.puff(this.headAt, this.fx[1], { n: 1, size: .22, rise: .9, speed: .3, life: 1 }) } }
    else if (this.state === 'retreat') { // ingen kvar på berget: hem, slicka såren, somna om
      const y = heading(this.pos, this.peak), d = dist(this.pos, this.peak); this.alt = max(0, this.alt - dt * 7); this.hp = min(this.max, this.hp + this.max * .035 * dt); if (d > 2) { this.yaw = turn(this.yaw, y, dt * 2); speed = 5; this.physics(dt, sin(this.yaw) * 5, cos(this.yaw) * 5) } else { this.physics(dt); if (this.t > 9 && this.hp > this.max * .97) { this.state = 'sleep'; this.reset() } } if (near && attitude(this.index) === 'hostile') { this.state = 'fight'; this.wait = .4 } }
    else if (this.st.downed > 0) { P.dead = .85; P.fold = .55; P.rate = 5; this.alt = max(0, this.alt - dt * 16); this.physics(dt) }
    else if (this.act) speed = this.perform(dt, P)
    else if (!near) { if (f && this.cool <= 0 && dist(f.pos, this.pos) < 70 && G.time - (this.lastHit ?? -9) < 2) { this.start('barrage', f); this.cool = 5 } else { this.lone = (this.lone ?? 0) + dt; if (this.lone > 3.5) { this.state = 'retreat'; this.t = 0; this.lone = 0 } this.physics(dt); P.look = f ? this.look(f) : [0, 0] } }
    else { this.lone = 0; speed = this.think(dt, f, P) }
    if (this.sparring) { const p = G.player; if (this.hp < (this.sparHp ?? this.max) - this.max * .05) this.endSpar(true); else if (!p.alive || p.life < p.max * .22 || dist(p.pos, this.pos) > 60) { if (!p.alive) p.mercy = true; this.endSpar(false) } }
    if (this.state === 'fight' && !this.sparring && (this.remarkT = (this.remarkT ?? range(16, 28)) - dt) < 0) { this.remarkT = range(26, 44); G.hud.shout(this.name, observe()) }
    if (!this.sparring && this.phase < 3 && this.hp < this.max * (this.phase === 1 ? .68 : .34) && this.state === 'fight' && !(this.st.downed > 0)) { this.phase++; this.start('ascend', f ?? G.player); G.hud.shout(this.name, this.phase === 2 ? '“Enough playing.”' : '“THEN BURN WITH MY MOUNTAIN!”') }
    this.pos.y = height(this.pos.x, this.pos.z) + this.alt; this.rig.root.rotation.y = this.yaw; this.height = 7; this.moving = damp(this.moving ?? 0, speed, 5, dt); if (this.alt > 1.5) { P.fly = 1; P.fold = P.dive ? .3 : 0; P.flap ??= 1 }
    if ((this.twistT = (this.twistT ?? 0) - dt) > 0) P.twist = .16 * this.twistDir; if (this.st.downed > 0) P.shake = this.st.downed < 1 ? 1 : 0
    this.rig.animate(dt, { ...P, speed: this.moving })
    if (speed > 2 && this.alt < 1) { this.stepT = (this.stepT ?? 0) + dt * speed; if (this.stepT > 4) { this.stepT = 0; G.audio.play('stomp', this.pos, 1.6); if (far < 26) G.shake = max(G.shake, .14) } }
    if (this.alt > 1.5) { this.flapT = (this.flapT ?? 0) - dt; if (this.flapT < 0) { this.flapT = .85; G.audio.play('flap', this.pos, 1.4) } }
  }
  look(f) { const y = angle(heading(this.pos, f.pos) - this.yaw), d = dist(this.pos, f.pos); return [y, clamp((this.alt + 5) / max(d, 4) * .6, 0, .9)] }
  mouth() { const b = this.rig.bones.jaw; b.updateWorldMatrix(true, false); return this.headAt.set(0, .1, 1.1).applyMatrix4(b.matrixWorld) }

  /** Väger alla attacker mot läget just nu. */
  think(dt, f, P) {
    const d = dist(this.pos, f.pos) - 1, y = heading(this.pos, f.pos), off = angle(y - this.yaw), side = abs(off); P.look = this.look(f)
    if (this.wait <= 0) {
      const crowd = G.fighters.filter(q => q.alive && dist(q.pos, this.pos) < 9 && !q.minion).length, heal = f.anim?.name === 'eat', guard = f.guard > .5, ice = this.elem === 'ice'
      const W = {
        bite: d < 8.5 && side < .7 ? 3 : 0, claws: d < 8 && side < 1.1 ? 3 : 0, tail: d < 13 && side > 1.7 ? 6 : crowd > 2 ? 2 : d < 8 ? .7 : 0,
        gust: d < 9 ? (crowd > 1 ? 2.6 : .8) + (guard ? 1 : 0) : 0, stomp: d < 9 ? 1.7 : 0, breath: d > 5 && d < 26 && side < .9 ? 3 + (guard ? 1.5 : 0) + habits().guard * 2 : 0,
        slam: d < 11 && side < 1.2 ? 2.4 : 0, grab: d < 7.5 && side < .5 && !guard ? 1.6 : 0, taunt: d > 12 && this.hp < this.max * .97 ? .55 : 0,
        pounce: d > 10 && d < 32 && side < 1 ? 2.8 + (heal ? 9 : 0) : 0, barrage: d > 13 ? 2.2 + (heal ? 7 : 0) + habits().far * 1.5 : 0, storm: this.phase > 1 ? 1.3 : 0,
        ascend: this.phase > 1 && G.time - this.flown > 42 && d > 14 ? 1.6 : 0,
      }
      if (ice) W.storm *= 1.5
      let sum = 0; for (const k in W) { W[k] *= this.mem[k] ?? 1; if (this.last[0] === k) W[k] *= .35; if (this.last[0] === k && this.last[1] === k) W[k] = 0; sum += W[k] }
      let r = random() * sum; for (const k in W) if ((r -= W[k]) < 0 && W[k]) { this.start(k, f); return 0 }
    }
    // cirkla mot flanken i stället för att gå rakt på
    P.stalk = d > 7 && d < 24 ? 1 : 0; if ((this.mutter = (this.mutter ?? 3) - dt) < 0) { this.mutter = range(3, 6); G.audio.voice('dragon', random() < .5 ? 'growl' : 'chuff', this.pos); this.shakeT = random() < .4 ? .9 : 0 } if ((this.shakeT = (this.shakeT ?? 0) - dt) > 0) P.shake = 1
    this.yaw = turn(this.yaw, y, dt * 1.7 * this.speedUp); const v = d > 9 ? 5.6 * this.speedUp : d < 4 ? -2.6 : 0, st = d < 16 ? (this.index % 2 ? 1 : -1) * 1.6 : 0; this.walk(dt, sin(this.yaw) * v + cos(this.yaw) * st, cos(this.yaw) * v - sin(this.yaw) * st); return abs(v) + abs(st) * .5
  }
  walk(dt, vx, vz) { const dx = this.pos.x + vx * dt - this.peak.x, dz = this.pos.z + vz * dt - this.peak.z; if (hypot(dx, dz) > this.roam) { vx *= .1; vz *= .1; this.pos.x -= dx * dt * .3; this.pos.z -= dz * dt * .3 } this.physics(dt, vx, vz) }

  start(name, f) { this.act = { name, f, t: 0, n: 0, hits: 0, feint: random() < (this.dodged ?? 0) * .3 + habits().dodge * .3 ? .45 : 0 }; this.last = [name, ...this.last].slice(0, 3); if (name === 'ascend') { this.flown = G.time; this.act.passes = this.phase > 2 ? 3 : 2 } }
  /** Avslutar en attack och lär av utfallet. */
  finish(pause = .5) { const a = this.act; if (!a) return; const m = this.mem[a.name] ?? 1; this.mem[a.name] = clamp(a.hits ? m * 1.25 : m * .82, .35, 2.4); if (!a.hits) this.dodged = min(2, (this.dodged ?? 0) + .34); else this.dodged = max(0, (this.dodged ?? 0) - .5); this.act = null; this.wait = pause / this.speedUp * range(.7, 1.2); const c = { bite: 'claws', gust: 'breath', pounce: 'tail', claws: 'bite' }[a.name]; if (c && a.hits && a.f?.alive && random() < .3 + this.phase * .12 && dist(a.f.pos, this.pos) < 24) this.start(c, a.f) }
  hitAll(test, dmg, o = {}) { let n = 0; if (this.raid) for (const f of [...G.folk]) if (!f.dead && f.active && test(Object.assign(f, { air: 0 }))) { f.take(dmg * 1.6, { src: this, kb: 6 }); this.raid.hits++ } for (const f of [...G.fighters]) if (f.alive && test(f)) { const r = f.hurt(dmg * (this.sparring ? .45 : this.fury) * range(.92, 1.08), { src: this, elem: this.elem, kb: 10, stun: .4, ...o }); if (r === 'hit') { n++; if (this.act) this.act.hits++ } } return n }
  at(d, a = 0) { const p = V(this.pos.x + sin(this.yaw + a) * d, 0, this.pos.z + cos(this.yaw + a) * d); p.y = height(p.x, p.z); return p }
  once(k, t) { const a = this.act; if (a.t >= t && !a[k]) { a[k] = true; return true } return false }

  perform(dt, P) {
    const a = this.act, f = a.f?.alive ? a.f : this.target() ?? G.player, q = this.speedUp; a.t += dt * q; const t = a.t, y = heading(this.pos, f.pos); P.look = this.look(f); const face = (r = 1.8) => { this.yaw = turn(this.yaw, y, dt * r * q) }
    switch (a.name) {
      case 'bite': { const h = .72 + a.feint; if (t < h - .16) { face(2.4); P.rear = .22; P.jaw = .5; P.crouch = .3 } else if (t < h + .3) { P.lunge = 1; P.jaw = t < h ? 1 : 0; P.rate = 17 } if (this.once('v', .05)) G.audio.voice('dragon', 'hiss', this.pos); if (this.once('w', 0)) this.warnT = G.fx.warn('cone', this.pos, 10.5, h / q, { yaw: this.yaw, spread: .5, alpha: .55 }); if (this.once('h', h)) { G.audio.voice('dragon', 'attack', this.pos); G.audio.play('hitHeavy', this.pos, .8); this.hitAll(o => dist(o.pos, this.pos) < 10.5 + o.r && abs(angle(heading(this.pos, o.pos) - this.yaw)) < .55, 88, { elem: null }); G.shake = max(G.shake, .25) } if (t < h) this.walk(dt, sin(this.yaw) * 3, cos(this.yaw) * 3); else this.physics(dt); if (t > h + .55) this.finish(.35); return 1 }
      case 'claws': { const n = this.phase > 1 ? 3 : 2, L = .82, i = Math.floor(t / L), u = t / L - i, sd = i % 2 ? -1 : 1; if (i >= n) { this.finish(.4); return 0 } if (u < .55) { face(2.6); P.claw = sd * (.5 + u); P.rear = .3 } else { P.claw = 0; P.lunge = .3; P.rate = 18 } if (this.once('c' + i, i * L + L * .62)) { const p = this.at(5.5, sd * .35); G.audio.play('swingHeavy', this.pos, 1.6); G.fx.shock(p, 4.5); G.shake = max(G.shake, .25); G.fx.crescent(V(p.x, p.y, p.z), this.yaw, { r: 4.6, flip: -sd, h: 1.8, color: this.fx[1], arc: 2.3 }); this.hitAll(o => dist(o.pos, p) < 4.4 + o.r && o.pos.y - p.y < 3, 62, { elem: null }) } this.walk(dt, sin(this.yaw) * 2.6, cos(this.yaw) * 2.6); return 2 }
      case 'slam': { // båda vingklorna i marken, två gånger
        const L = 1.05, i = Math.floor(t / L), u = t / L - i; P.fold = .15; P.rate = 13; if (i >= 2) { this.finish(.5); return 0 } if (u < .55) { face(2); P.wingslam = u * 1.8; P.rear = .4; if (this.once('w' + i, i * L)) { G.fx.warn('fill', this.at(5.5), 8, L * .62 / q, { alpha: .55 }); G.audio.voice('dragon', 'hiss', this.pos) } } else { P.wingslam = -1; P.crouch = .5; P.rate = 22 } if (this.once('h' + i, i * L + L * .62)) { const p = this.at(5.5); G.audio.play('boom', p, 1.2); G.shake = max(G.shake, .5); G.fx.shock(p, 8.5, '#e5d8bd'); G.fx.chunk(p, '#6f6570', { n: 14, size: .3, speed: 8 }); this.hitAll(o => dist(o.pos, p) < 8 && o.air < 1.1, 68, { elem: null, kb: 9, stun: .4 }) } this.physics(dt); return 0 }
      case 'grab': { // nyper tag i målet, skakar det och kastar iväg det
        const h = .8; if (t < h) { face(2.8); P.jaw = .8; P.crouch = .5; P.shake = t < .4 ? .6 : 0; if (this.once('g', 0)) { G.audio.voice('dragon', 'growl', this.pos); G.fx.warn('cone', this.pos, 9.5, h / q, { yaw: this.yaw, spread: .32, alpha: .6 }) } this.walk(dt, sin(this.yaw) * 4, cos(this.yaw) * 4); return 1 }
        if (this.once('h', h)) { G.audio.voice('dragon', 'attack', this.pos); const v = G.fighters.find(o => o.alive && !o.minion && dist(o.pos, this.pos) < 10 && abs(angle(heading(this.pos, o.pos) - this.yaw)) < .36 && o.air < 2.5); if (v && v.hurt(60 * this.fury, { src: this, elem: null, kb: 0, stun: 1.5, unblockable: true }) === 'hit') { a.held = v; a.hits++ } }
        const v = a.held; P.lunge = t < h + .3 ? 1 : 0; P.jaw = .25; P.rate = 14; if (!v || !v.alive) { this.physics(dt); if (t > h + .6) this.finish(.5); return 0 }
        P.rear = t > h + .3 ? .55 : 0; P.shake = t < h + 1.35 ? 1.4 : 0; if (t < h + 1.4) { const m = this.mouth(); v.pos.x = m.x; v.pos.z = m.z; v.air = max(0, m.y - height(m.x, m.z) - 1); v.pos.y = height(m.x, m.z) + v.air; v.vy = 0; v.stun = .3; v.immune = 0; if (this.once('s' + Math.floor(t * 4), t)) { G.audio.play('munch', v.pos, 1.4); G.shake = max(G.shake, .2) } } else if (this.once('x', h + 1.4)) { a.held = null; G.audio.voice('dragon', 'shriek', this.pos); const y = this.yaw + range(-.5, .5); v.vy = 9; v.push.set(sin(y) * 24, 0, cos(y) * 24); v.immune = 0; v.hurt(46, { src: this, elem: null, kb: 0, stun: .6, unblockable: true }) } this.physics(dt); if (t > h + 2) this.finish(.7); return 0 }
      case 'taunt': { // vrål och vingar i skyn: får krafter, men lämnar en öppning
        P.rear = t > .5 && t < 2 ? .7 : 0; P.stretch = t > .4 && t < 2.1 ? 1 : 0; P.fold = P.stretch ? 0 : 1; P.jaw = t > .7 && t < 1.9 ? 1 : 0; P.throat = t > .3 ? 1 : 0; if (this.once('r', .7)) { G.audio.voice('dragon', 'alert', this.pos); G.shake = .5; G.fx.shock(this.pos, 18, this.fx[1], .7); this.poise = min(100 + this.phase * 25, this.poise + 18) } this.physics(dt); if (t > 2.4) this.finish(.2); return 0 }
      case 'tail': { const h = .85 + a.feint, w = angle(y - this.yaw) > 0 ? 1 : -1; a.w ??= w; P.tail = t < h ? -a.w * 1.1 : t < h + .55 ? a.w * 1.9 : 0; if (this.once('w', 0)) G.fx.warn('fill', this.pos, 13.5, h / q, { alpha: .55 }); if (t > h - .1 && t < h + .3) this.yaw += a.w * dt * 7 * q; P.crouch = .35; if (this.once('h', h)) { G.audio.play('swingHeavy', this.pos, 2); G.shake = .4; G.fx.shock(this.pos, 13.5, '#e5d8bd', .35); this.hitAll(o => dist(o.pos, this.pos) < 13.5 && o.air < 1, 72, { elem: null, kb: 17, stun: .6 }) } this.physics(dt); if (t > h + .8) this.finish(.5); return 0 }
      case 'gust': { P.fold = 0; P.rear = .55; P.flap = 2.2; P.rate = 10; face(1); if (t > .5 && t < 2) { if (random() < dt * 40) { const p = this.at(range(3, 14), range(-.7, .7)); G.fx.puffs.add({ p: V(p.x, p.y + range(.3, 2), p.z), v: V(sin(this.yaw) * 22, 1, cos(this.yaw) * 22), size: range(.2, .5), life: .4, color: '#e5dcc6' }) } for (const o of G.fighters) { const d = dist(o.pos, this.pos); if (d < 17 && abs(angle(heading(this.pos, o.pos) - this.yaw)) < 1.1 && !(o.guard > .5) && !(o.buffs?.oath)) o.push?.addScaledVector(V(o.pos.x - this.pos.x, 0, o.pos.z - this.pos.z).normalize(), dt * 95) } } for (const [k, z] of [['a', .5], ['b', 1.1], ['c', 1.7]]) if (this.once(k, z)) { G.audio.play('flap', this.pos, 2.2); this.hitAll(o => dist(o.pos, this.pos) < 11 && abs(angle(heading(this.pos, o.pos) - this.yaw)) < 1, 16, { kb: 5, stun: 0, elem: null }) } this.physics(dt); if (t > 2.2) this.finish(.1); return 0 }
      case 'stomp': { const h = 1 + a.feint * 1.4; P.rear = t < h - .12 ? .95 : 0; P.rate = t < h - .12 ? 5 : 20; P.jaw = .4; if (t < h - .3) face(1); if (this.once('w', 0)) G.fx.warn('fill', this.pos, 12.5, h / q, { alpha: .6 }); if (this.once('h', h)) { G.audio.play('boom', this.pos, 1.6); G.shake = .8; G.fx.shock(this.pos, 13, this.fx[1], .5); G.fx.chunk(this.at(3), '#6f6570', { n: 18, size: .35, speed: 9 }); this.hitAll(o => dist(o.pos, this.pos) < 12.5 && o.air < .9, 92, { kb: 13, stun: .7 }); if (this.phase > 1) this.ring(h) } this.physics(dt); if (t > h + .7) this.finish(.6); return 0 }
      case 'breath': return this.breath(dt, P, f, face)
      case 'pounce': { const h = .75; if (t < h) { face(3); P.crouch = 1; if (this.once('v', .05)) G.audio.voice('dragon', 'attack', this.pos); a.from = this.pos.clone(); a.to = this.predict(f, 1.15); const l = dist(a.to, this.pos); if (l > 3) { a.to.x -= (a.to.x - this.pos.x) / l * 2; a.to.z -= (a.to.z - this.pos.z) / l * 2 } a.to.y = height(a.to.x, a.to.z) } else { if (this.once('w', h)) { G.fx.warn('fill', a.to, 9, .85 / q); G.audio.play('flap', this.pos, 2) } const u = clamp((t - h) / .85); this.pos.x = a.from.x + (a.to.x - a.from.x) * u; this.pos.z = a.from.z + (a.to.z - a.from.z) * u; this.alt = sin(u * PI) * 9; P.fold = .2; P.dive = u > .5 ? .6 : 0; if (u >= 1 && this.once('h', h + .85)) { this.alt = 0; G.audio.play('boom', this.pos, 1.7); G.shake = .9; G.fx.shock(this.pos, 10); G.fx.chunk(this.pos, '#6f6570', { n: 20, size: .35, speed: 9 }); this.hitAll(o => dist(o.pos, this.pos) < 9 && o.air < 1.6, 112, { kb: 15, stun: .8, elem: null }) } if (u >= 1) P.crouch = .6 } if (t > h + 1.5) this.finish(.5); return 0 }
      case 'barrage': { face(2.4); const n = 3 + this.phase, L = .42; P.rear = .25; P.jaw = t % L > .2 ? 1 : .2; P.throat = .8; P.rate = 12; if (this.once('v', 0)) G.audio.voice('dragon', 'shriek', this.pos); const i = Math.floor((t - .5) / L); if (t > .5 && i < n && this.once('b' + i, .5 + i * L)) this.fireball(f, i); this.physics(dt); if (t > .6 + n * L) this.finish(.6); return 0 }
      case 'storm': return this.storm(dt, P, f, face)
      case 'ascend': return this.flight(dt, P, f)
    }
    return 0
  }
  /** Utåtgående stötvåg i fas två, hoppa över den. */
  ring() { const c = this.pos.clone(), src = this, hit = new Set(); zone({ pos: c, life: 1.3, every: .1, fn(z) { const r = 11 + z.t * 13; for (let i = 0; i < 20; i++) { const a = random() * TAU, x = c.x + sin(a) * r, y = c.z + cos(a) * r; G.fx.puff(V(x, height(x, y) + .4, y), src.fx, { size: .6, rise: 2.4, speed: .5, life: .4 }) } for (const f of G.fighters) if (!hit.has(f) && f.alive && abs(dist(f.pos, c) - r) < 1.5 && !(f.air > .7)) { hit.add(f); f.hurt(48 * src.fury, { src, elem: src.elem, kb: 8 }) } } }) }

  breath(dt, P, f, face) {
    const a = this.act, t = a.t, w = 1.0, L = 2.5; a.aim ??= this.yaw; P.rate = 9
    if (t < w) { face(2.4); a.aim = heading(this.pos, this.predict(f, .5)); P.rear = .3; P.jaw = .25; P.throat = clamp(t * 1.4); if (this.once('s', .1)) { G.audio.voice('dragon', 'inhale', this.pos); G.audio.play('cast', this.pos, 1.6); G.fx.warn('cone', this.pos, 24, w, { yaw: a.aim, spread: .32, alpha: .5 }) } if (random() < dt * 30) { const m = this.mouth(), d = V(range(-1, 1), range(-1, 1), range(-1, 1)).normalize(); G.fx.puffs.add({ p: m.clone().addScaledVector(d, 2.4), v: d.multiplyScalar(-5), size: .3, life: .42, color: this.fx[1] }) } this.physics(dt); return 0 }
    // följer målet, men inte snabbare än att man hinner springa undan
    a.aim = turn(a.aim, heading(this.pos, this.predict(f, .25)), dt * (.55 + this.phase * .13)); this.yaw = turn(this.yaw, a.aim, dt * 2.5); P.look = [angle(a.aim - this.yaw), .5]; P.jaw = 1; P.lunge = .35; P.throat = 1
    const m = this.mouth(), to = V(this.pos.x + sin(a.aim) * 21, 0, this.pos.z + cos(a.aim) * 21); to.y = height(to.x, to.z) + .8; const dir = to.sub(m).normalize()
    for (let i = 0; i < 4; i++) G.fx.puffs.add({ p: m.clone(), v: dir.clone().multiplyScalar(range(24, 32)).add(V(range(-3, 3), range(-2, 2), range(-3, 3))), drag: .6, size: range(.7, 1.3), life: range(.5, .85), ramp: this.fx, grow: 1.1 })
    a.tick = (a.tick ?? 0) - dt; if (a.tick < 0) { a.tick = .2; G.audio.play(this.elem === 'ice' ? 'ice' : 'fire', this.pos, 1.5); G.audio.play('breath', this.pos, 1.3); this.hitAll(o => { const d = dist(o.pos, this.pos); return d < 25 && abs(angle(heading(this.pos, o.pos) - a.aim)) < .3 + 1 / (d + 1) }, 25, { kb: 3, stun: 0, unblockable: true }) } G.shake = max(G.shake, .1); this.physics(dt); if (t > w + L) this.finish(.7); return 0
  }
  fireball(f, i) {
    const m = this.mouth().clone(), t = clamp(dist(m, f.pos) / 26, .4, 1.5), p = i % 2 ? this.predict(f, t) : V(f.pos.x, f.pos.y, f.pos.z), src = this, ball = new T.Mesh(new T.IcosahedronGeometry(.6, 1), flat(this.fx[0])); G.audio.play('fire', this.pos, 1.8); G.fx.warn('fill', p, 3.6, t, { alpha: .6 })
    const g = 10; shoot({ team: 'e', pos: m, vel: lob(m, V(p.x, p.y, p.z), t, g), g, r: .6, life: 3, mesh: ball, fly: q => { for (let k = 0; k < 2; k++) G.fx.puffs.add({ p: q.pos.clone(), v: V(range(-1, 1), range(-1, 1), range(-1, 1)), size: range(.4, .8), life: .35, color: src.fx[1 + Math.floor(random() * 3)] }) }, onHit() {}, end(q) { G.audio.play('boom', q.pos); G.fx.explode(q.pos, 3, src.fx); G.shake = max(G.shake, .2); for (const h of [...G.fighters]) if (h.alive && dist(h.pos, q.pos) < 3.8 && h.pos.y - q.pos.y < 3) if (h.hurt(54 * src.fury, { src, from: q.pos.clone(), elem: src.elem, kb: 8 }) === 'hit' && src.act) src.act.hits++ } })
  }
  /** Himlen faller. En tredjedel av nedslagen siktar dit du är på väg. */
  storm(dt, P, f, face) {
    const a = this.act, t = a.t; face(1); P.rear = .8; P.fold = 0; P.jaw = 1; P.throat = 1; P.rate = 5; if (this.once('r', .5)) { G.audio.voice('dragon', 'alert', this.pos); G.shake = .5; G.hud.dim(3.5) }
    a.tick = (a.tick ?? .8) - dt; if (t > .9 && t < 3.6 && a.tick < 0) { a.tick = .19 / this.speedUp; a.n++; let p; if (a.n % 3 === 0) p = this.predict(f, 1); else { const u = random() * TAU, r = Math.sqrt(random()) * this.roam; p = V(this.peak.x + sin(u) * r, 0, this.peak.z + cos(u) * r); p.y = height(p.x, p.z) } const src = this; G.fx.warn('fill', p, 3, 1, { alpha: .65 }); const m = new T.Mesh(new T.OctahedronGeometry(.8), flat(this.fx[0])); m.scale.set(.7, 2.2, .7); G.fx.mesh(m, 1, k => m.position.set(p.x, p.y + 32 * (1 - k * k), p.z)); zone({ pos: p, life: 1, every: 9, end() { G.audio.play(src.elem === 'ice' ? 'ice' : 'boom', p, .9); G.fx.explode(V(p.x, p.y + .4, p.z), 2.3, src.fx); if (src.elem === 'ice') G.fx.ice(p, 2.2, 9); for (const h of [...G.fighters]) if (h.alive && dist(h.pos, p) < 3.2 && h.pos.y - p.y < 3) h.hurt(56 * src.fury, { src, from: p, elem: src.elem, kb: 7 }) } }) }
    this.physics(dt); if (t > 4.4) this.finish(.8); return 0
  }
  /** Kort luftanfall ovanför den egna toppen: överflygning med eld, sedan störtdykning. */
  flight(dt, P, f) {
    const a = this.act, t = a.t, C = this.peak; P.flap = 1.1
    if (t < 1.4) { P.rear = t < .7 ? .6 : 0; P.crouch = t < .5 ? .8 : 0; if (this.once('u', .5)) { G.audio.play('flap', this.pos, 2.5); G.fx.shock(this.pos, 12, '#e5dcc6'); this.hitAll(o => dist(o.pos, this.pos) < 9, 20, { kb: 14, elem: null }) } if (t > .5) this.alt = damp(this.alt, 13, 3, dt); a.ang = Math.atan2(this.pos.x - C.x, this.pos.z - C.z); a.p = 0; this.physics(dt); return 0 }
    if (a.p < a.passes) { // sväva ut till kanten, stryk sedan rakt över målet
      a.s ??= 0; a.s += dt * this.speedUp
      if (a.s < 1.7) { a.ang += dt * .8; const tx = C.x + sin(a.ang) * 25, tz = C.z + cos(a.ang) * 25; this.pos.x = damp(this.pos.x, tx, 2, dt); this.pos.z = damp(this.pos.z, tz, 2, dt); this.yaw = turn(this.yaw, heading(this.pos, f.pos), dt * 3); this.alt = damp(this.alt, 11, 3, dt); a.line = null }
      else { if (!a.line) { const g = this.predict(f, .9), y = heading(this.pos, g), l = dist(this.pos, g) + 17; a.line = { x: this.pos.x, z: this.pos.z, y, l }; a.done = new Set(); G.fx.warn('line', this.pos, 1, .75, { yaw: y, length: l, width: 7, alpha: .6 }); G.audio.voice('dragon', 'attack', this.pos) } this.yaw = turn(this.yaw, a.line.y, dt * 6); const u = clamp((a.s - 2.45) / 1.15), e = smooth(u); this.pos.x = a.line.x + sin(a.line.y) * a.line.l * e; this.pos.z = a.line.z + cos(a.line.y) * a.line.l * e; this.alt = 11 - sin(u * PI) * 5.5; P.jaw = u > 0 ? 1 : .2; P.flap = u > 0 ? .3 : 1; P.look = [0, .8]
        if (u > .05 && u < 1) { const m = this.mouth().clone(), g = this.at(5); for (let i = 0; i < 4; i++) G.fx.puffs.add({ p: m.clone(), v: g.clone().sub(m).normalize().multiplyScalar(range(16, 24)).add(V(range(-3, 3), 0, range(-3, 3))), size: range(.8, 1.5), life: .6, ramp: this.fx, grow: 1 }); a.tick = (a.tick ?? 0) - dt; if (a.tick < 0) { a.tick = .12; G.audio.play('fire', this.pos, 1.4); this.hitAll(o => !a.done.has(o) && dist(o.pos, g) < 4.4 && (a.done.add(o), true), 74, { unblockable: true }); this.burning(g) } }
        if (u >= 1) { a.p++; a.s = 0; a.ang = Math.atan2(this.pos.x - C.x, this.pos.z - C.z) } }
      return 0
    }
    // störtdykning
    a.d = (a.d ?? 0) + dt * this.speedUp; if (a.d < 1) { this.alt = damp(this.alt, 17, 3, dt); this.yaw = turn(this.yaw, heading(this.pos, f.pos), dt * 4); a.from = this.pos.clone(); a.to = this.predict(f, .7); if (this.once('dw', 0)) a.h0 = 17 }
    else { if (!a.dive) { a.dive = true; a.h0 = this.alt; G.fx.warn('fill', a.to, 11, .8); G.audio.voice('dragon', 'attack', this.pos) } const u = clamp((a.d - 1) / .8); this.pos.x = a.from.x + (a.to.x - a.from.x) * u; this.pos.z = a.from.z + (a.to.z - a.from.z) * u; this.alt = a.h0 * (1 - u * u); P.dive = 1; P.flap = 0; if (u >= 1) { this.alt = 0; G.audio.play('boom', this.pos, 2); G.shake = 1; G.fx.shock(this.pos, 13, this.fx[1], .6); G.fx.explode(V(this.pos.x, this.pos.y + 1, this.pos.z), 6, this.fx); this.hitAll(o => dist(o.pos, this.pos) < 11 && o.air < 2, 130, { kb: 17, stun: 1 }); if (this.phase > 1) this.ring(); this.finish(1.3) } }
    return 0
  }
  burning(p) { const src = this; zone({ pos: p.clone(), life: 3, every: .4, fx: G.fx.ground('pool', p, 2.8, this.fx[2], { life: 3 }), each(z, dt) { if (random() < dt * 12) G.fx.puff(V(p.x + range(-2, 2), p.y + .3, p.z + range(-2, 2)), src.fx, { size: .45, rise: 2.5, speed: .3 }) }, fn() { for (const h of [...G.fighters]) if (h.alive && dist(h.pos, p) < 2.7 && h.pos.y - p.y < 1) h.hurt(13, { src, from: p, elem: src.elem, kb: 0, stun: 0, unblockable: true }) } }) }

  onDie() {
    this.act = null; s.dead['d' + this.index] = Date.now(); s.slain[this.index] = (s.slain[this.index] ?? 0) + 1; G.shake = 1; G.slowmo = .5; G.audio.voice('dragon', 'die', this.pos); if (this.index === 3) { this.yields = null; this.leaving = 0; s.win = true; popup(this.pos, 'VESPER YIELDS', 'gold') } save()
  }
  deadTick(dt, far) {
    if (this.leaving != null) { // Vesper ger sig: hon bugar och flyger sin väg
      this.leaving += dt; const l = this.leaving; this.show(far < 190); if (l > 3.5) { this.alt += dt * (4 + (l - 3.5) * 5); this.yaw = turn(this.yaw, 0, dt); this.pos.x += sin(this.yaw) * dt * 9; this.pos.z += cos(this.yaw) * dt * 9 } else this.alt = max(0, this.alt - dt * 12); this.pos.y = height(this.pos.x, this.pos.z) + this.alt; this.rig.root.rotation.y = this.yaw; this.rig.animate(dt, l < 3.5 ? { crouch: 1, lunge: .4, fold: 1 } : { fly: 1, fold: 0, flap: 1.1 }); if (l > 14) { this.leaving = null; this.show(false) } return }
    if (this.corpseT > 0) { this.show(far < 190 && this.corpseTick(dt)); this.alt = max(0, this.alt - dt * 14); this.pos.y = height(this.pos.x, this.pos.z) + this.alt - (this.corpseT < 3 ? (3 - this.corpseT) * 1.4 : 0); const k = this.deadT; if (k < 1.3) this.rig.animate(dt, { rear: .9, fold: 0, jaw: 1, shake: 1, flap: .8, rate: 5 }); else if (k < 2.4) this.rig.animate(dt, { crouch: .7, fold: .3, jaw: .5, twist: .3, speed: 1, rate: 4 }); else { if (!this.fell) { this.fell = true; G.audio.play('boom', this.pos, 1.6); G.shake = .8; G.fx.shock(this.pos, 14, '#e5dcc6', .7); G.fx.puff(this.pos, '#d8cfbf', { n: 30, size: 1, speed: 8 }) } this.rig.animate(dt, { dead: 1, fold: .7, rate: 5 }) } }
    else if (this.index === 3 && far > 120 && Date.now() - (s.dead['d' + this.index] ?? 0) > REST) { this.dead = this.carved = this.fell = false; this.hp = this.max; if (this.index === 3) this.yields = null; this.reset() }
  }
  reset() { this.sparring = false; this.state = 'sleep'; this.act = null; this.hp = this.max; this.phase = 1; this.poise = 100; this.alt = 0; this.threat.clear(); this.mem = {}; this.lone = 0; this.st = {}; this.pos.set(this.peak.x, height(this.peak.x, this.peak.z), this.peak.z) }
}
export const awaken = () => peaks.map((_, i) => { const d = new Dragon(i); G.enemies.push(d); return d })

// ---------- Pakten ----------
/**
 * Aurelion svor en ed till den förste kungen: så länge ingen av hans folk drar
 * blankt mot henne vakar hon över Lightholm. Bryts den kommer hon ned.
 */
function breakPact() { if (s.pact === false) return; s.pact = false; s.raid = 0; save(); G.audio.play('horn', null, 1.4); G.hud.system('The pact is broken', ['Four hundred years ago the first king and <b>Aurelion</b> swore to leave each other in peace.', 'She will not wait on her mountain any more. No village is safe until she is dead, or until the crown pays for what you did.']) }
export function mendPact() { s.pact = true; s.raid = null; const d = G.enemies.find(e => e.dragon && e.index === 4); if (d) { if (d.raid) goHome(d); d.reset() } move_(4, 70); save(); G.hud.system('The pact is renewed', ['A white flag flies from the castle. Far above, something golden turns back towards the mountain.']) }
const goHome = d => { d.peak = peaks[4]; d.roam = d.peak.flat + 12; d.raid = null; d.reset(); d.show(false) }
let clock = 200
G.wrath = (dt, now) => wrath(dt, now)
/** Räderna: hon väljer en by, stannar en knapp minut och ger sig av när hon fått nog. */
export function wrath(dt, now) {
  if (now) clock = 0
  if (s.pact !== false) return; const d = G.enemies.find(e => e.dragon && e.index === 4); if (!d || d.dead) return
  if (d.raid) { d.raid.t -= dt
    // elden regnar över byn, inte bara över den som slåss
    if ((d.raid.next = (d.raid.next ?? 3) - dt) < 0) { d.raid.next = range(4, 8); const near = G.folk.filter(f => !f.dead && f.active && dist(f.pos, d.peak) < 46), v = near.length && random() < .75 ? near[Math.floor(random() * near.length)].pos : { x: d.peak.x + range(-26, 26), z: d.peak.z + range(-26, 26) }, q = V(v.x, height(v.x, v.z), v.z); G.fx.warn('fill', q, 4.2, 1.1); G.fx.explode(V(q.x, q.y + .6, q.z), 3.4, d.fx); G.audio.play('boom', q, .9); d.burning(q); for (const f of near) if (dist(f.pos, q) < 4.2) { f.take(170, { src: d, kb: 7 }); d.raid.hits++ } }
     if (d.raid.t < 0 || d.hp < d.raid.hp - d.max * .07) { const hurt = d.raid.t > 0; G.hud.shout(d.name, hurt ? '“You have teeth. Good. I will remember where you live.”' : '“Tell your king what you saw.”'); G.audio.voice('dragon', 'alert', d.pos); const left = d.hp; goHome(d); d.hp = Math.max(left, d.max * .35) } return }
  if ((clock -= dt) > 0 || d.state !== 'sleep' || !G.player.alive || G.player.pos.x > 2600) return; clock = range(330, 560); const nigh = stops.map(p => ({ x: p[0], z: p[1], name: p.name, d: dist({ x: p[0], z: p[1] }, G.player.pos) })).sort((a, b) => a.d - b.d), v = nigh[now ? 0 : Math.floor(random() ** 2 * Math.min(9, nigh.length))]
  if (v.d < 330) { d.peak = { x: v.x, z: v.z, flat: 24, slope: 0, h: 0 }; d.roam = 34; d.pos.set(v.x + 24, height(v.x, v.z), v.z); d.raid = { t: 55, hits: 0, hp: d.hp }; d.state = 'fight'; d.alt = 26; d.phase = Math.max(d.phase, 2); d.show(true); d.start('ascend', G.player); G.hud.shout(d.name, `“${v.name} will do.”`); G.hud.tell(`Aurelion is attacking ${v.name}!`); G.audio.play('horn', null, 1.3); G.shake = .5; G.waypoint = { x: v.x, z: v.z, name: v.name, t: G.time + 90 } }
  else { const dead = G.mourn?.(v, 2 + Math.floor(random() * 3)) ?? 0; G.hud.shout('A rider, out of breath', `“${v.name} is burning! ${dead ? `${dead} are dead. ` : ''}The golden one came down at noon!”`); G.audio.play('horn', null, .7) }
}
