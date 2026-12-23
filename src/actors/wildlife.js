/** Vilda djur. De betar, flyr när de blir jagade och kan slaktas. */
import { G } from '../core/game.js'
import { Creature } from './creature.js'
import { quadruped } from './beasts.js'
import { height, camps, peaks, blocked, sanctuary, shore, realmAt } from '../world/map.js'
import { Dens } from '../world/dens.js'
import { discard } from '../gfx/kit.js'
import { steer, feel } from './nav.js'
import { sin, cos, TAU, dist, heading, turn, range, random, hypot, rng, abs, angle } from '../core/math.js'

const kinds = {
  Deer: { max: 85, r: .7, voice: 'deer', speed: 8.2, shy: 12, yields: [['game', 2, 3], ['hide', 1, 1]], xp: 14 },
  Fox: { max: 45, r: .45, voice: 'fox', speed: 7.8, shy: 8, yields: [['small', 1, 1], ['hide', 1, 1]], xp: 9 },
  Hare: { max: 22, r: .35, voice: 'hare', speed: 8.4, shy: 6, yields: [['small', 1, 1]], xp: 5 },
  Boar: { max: 190, r: .75, voice: 'boar', speed: 6.6, shy: 0, brave: true, yields: [['game', 3, 4], ['hide', 1, 2]], xp: 26, weight: 1.6, dmg: 20 },
}
class Animal extends Creature {
  constructor(name, x, z) { const d = kinds[name]; super(quadruped(name), x, z, { ...d, name, species: name, kind: 'animal', corpse: 70 }); this.t = range(0, 4); this.mode = 'graze' }
  hurtBy(src) { this.scare = src; if (this.brave) { this.mode = 'charge'; this.foe = src } else { this.mode = 'flee'; this.t = 6 } for (const a of G.animals) if (a !== this && !a.dead && !a.brave && dist(a.pos, this.pos) < 14) { a.mode = 'flee'; a.t = 4 } }
  update(dt) {
    const P = G.player.pos, far = G.near(this.pos)
    if (this.dead) { if (this.corpseT > 0) { if (this.corpseTick(dt)) { this.physics(dt); this.rig.animate(dt, { dead: true }) } } else if (this.deadT > 140 && far > 50 || (this.deadT += dt, false)) { this.dead = this.carved = false; this.hp = this.max; this.mode = 'graze'; this.pos.set(this.home.x, height(this.home.x, this.home.z), this.home.z); this.show(false) } return }
    if (far > 68) { this.show(false); return } if (!this.active) this.show(true)
    const k = this.status(dt); if (this.dead) return; this.t -= dt; let v = 0, y = this.yaw, graze = 0, crouch = 0, bite = 0
    // den som går i stället för att springa kommer närmare
    const loud = G.player.speed > 6.5 || G.player.mount ? 1 : .5; if (this.shy && far < this.shy * loud && this.mode !== 'flee' && !(G.player.hidden > 0)) { this.mode = 'flee'; this.t = 2.5; if (random() < .5) G.audio.voice(this.voice, 'alert', this.pos) }
    if (k) {
      if (this.mode === 'flee') { v = kinds[this.name].speed; const lead = G.animals.find(a => a !== this && a.name === this.name && a.mode === 'flee' && !a.dead && dist(a.pos, this.pos) < 9), from = this.scare?.pos && !this.scare.dead && dist(this.scare.pos, this.pos) < 20 ? this.scare.pos : P; y = heading(from, this.pos) + sin(G.time * 1.7 + this.home.x) * .5; if (lead) y += angle(lead.yaw - y) * .35; y = feel(this.pos, y); if (this.t < 0) { this.mode = 'walk'; this.goal = null } }
      else if (this.mode === 'charge') { const f = this.foe?.alive ? this.foe : G.player, d = dist(f.pos, this.pos); y = heading(this.pos, f.pos); this.cd = (this.cd ?? 0) - dt; if (this.rush > 0) { this.rush -= dt; v = 11; y = this.yaw; bite = .6; if (!this.done && d < 1.6) { this.done = true; f.hurt(this.dmg, { src: this, kb: 9 }); this.rush = .1 } } else if (this.cd <= 0 && d < 7) { crouch = 1; v = 0; if ((this.wind = (this.wind ?? 0) + dt) > .6 && abs(angle(y - this.yaw)) < .3) { this.wind = 0; this.cd = 2; this.rush = .7; this.done = false; G.audio.voice('boar', 'attack', this.pos) } } else v = d > 4 ? 5 : 0; if (d > 28 || !f.alive || dist(this.pos, this.home) > 45) this.mode = 'graze' }
      else { if (this.t < 0) { this.t = range(3, 8); if (random() < .5) { this.mode = 'graze'; this.goal = null } else { this.mode = 'walk'; const a = random() * TAU; this.goal = { x: this.home.x + sin(a) * 9, z: this.home.z + cos(a) * 9 } } } if (this.goal && dist(this.goal, this.pos) > 1) { v = 1.5; y = steer(this, this.goal, dt) } else graze = sin(this.t * .7 + this.home.x) > -.4 ? 1 : 0 }
    }
    this.yaw = turn(this.yaw, y, dt * 7); this.physics(dt, sin(this.yaw) * v * k, cos(this.yaw) * v * k); this.rig.root.rotation.y = this.yaw; this.rig.animate(dt, { speed: v * k, graze, crouch, bite, hurt: this.st.stun > 0 ? 1 : 0 })
  }
}
export const herds = new Dens({ near: 95, far: 130, make(r) { if (blocked(r.x, r.z, 1)) { r.gone = true; return null } const a = new Animal(r.name, r.x, r.z); G.animals.push(a); return a }, drop(r) { if (r.e.dead) r.until = G.time + 140; discard(r.e.rig); const i = G.animals.indexOf(r.e); if (i >= 0) G.animals.splice(i, 1) } })
export function stockWildlife() {
  const R = rng(909), put = (name, x, z) => herds.add({ name, x, z })
  for (const [n, x, z] of [['Fox', 20, 122], ['Hare', -14, 120], ['Deer', 44, 126], ['Deer', -48, 126], ['Boar', 58, 134], ['Hare', 28, 134], ['Deer', -120, 60]]) put(n, x, z)
  for (let j = 0; j < 2100; j++) { const a = R() * TAU, d = j < 230 ? 120 + Math.sqrt(R()) * 415 : Math.sqrt(R.range(530 ** 2, 1780 ** 2)), x = sin(a) * d, z = cos(a) * d, h = height(x, z); if (shore(x, z) < 15 || h < -1.8 || h > 40 || camps.some(c => hypot(c.x - x, c.z - z) < c.r + 8) || peaks.some(p => hypot(p.x - x, p.z - z) < p.flat + 16) || sanctuary(x, z).d < 0) continue; const n = R.pick(realmAt(x, z) === 'beast' ? ['Boar', 'Boar', 'Hare', 'Deer'] : ['Deer', 'Deer', 'Fox', 'Hare', 'Hare', 'Boar']); put(n, x, z); if (n === 'Deer') { put('Deer', x + 3, z + 2); if (R() < .5) put('Deer', x - 2, z + 4) } }
}
export const updateWildlife = dt => { herds.update(dt); for (const a of G.animals) a.update(dt) }
