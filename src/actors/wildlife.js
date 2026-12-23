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
  constructor(name, x, z) { const d = kinds[name]; super(quadruped(name), x, z, { ...d, name, species: name, kind: 'animal', corpse: 70 }); this.t = range(0, 4); this.mode = 'graze'; this.nerve = range(.65, 1.4); this.tame = random(); this.zig = random() * 6 }
  hurtBy(src) { this.scare = src; this.trust = 0; if (this.brave) { this.mode = 'charge'; this.foe = src } else this.bolt(src, 7); for (const a of G.animals) if (a !== this && !a.dead && !a.dummy && dist(a.pos, this.pos) < 16) { if (a.brave && this.brave) { a.mode = 'charge'; a.foe = src } else if (!a.brave) a.bolt?.(src, 5) } }
  bolt(from, t) { if (this.mode !== 'flee') { this.away = heading(from?.pos ?? G.player.pos, this.pos) + range(-.3, .3); if (random() < .5) G.audio.voice(this.voice, 'alert', this.pos) } this.mode = 'flee'; this.t = t; this.scare = from }
  /** Det närmaste att vara rädd för: människor, vargar och för harar även rävar. Ljud och rörelse räknas mer än avstånd. */
  danger() {
    let best = null, k = 0; const feel = (o, reach) => { const d = dist(o.pos, this.pos), v = reach * this.nerve / Math.max(d, .5); if (v > k) { k = v; best = o } }
    for (const f of G.fighters) if (f.alive && !(f.hidden > 0)) feel(f, this.shy * (f.speed > 6.5 || f.mount ? 1.15 : f.speed > 1 ? .62 : .3) * (1 - .6 * (this.trust ?? 0)))
    for (const e of G.enemies) if (e.type === 'wolf' && !e.dead && e.active) feel(e, this.shy * (e.quarry === this ? 1.5 : .8)); if (this.name === 'Hare') for (const a of G.animals) if (a.name === 'Fox' && !a.dead && a.active) feel(a, a.prey === this && a.stalk ? 2.4 : 5)
    return [best, k]
  }
  update(dt) {
    const far = G.near(this.pos)
    if (this.dead) { if (this.corpseT > 0) { if (this.corpseTick(dt)) { this.physics(dt); this.rig.animate(dt, { dead: true }) } } else if (this.deadT > 140 && far > 50 || (this.deadT += dt, false)) { this.dead = this.carved = false; this.hp = this.max; this.mode = 'graze'; this.pos.set(this.home.x, height(this.home.x, this.home.z), this.home.z); this.show(false) } return }
    if (far > 68) { this.show(false); return } if (!this.active) this.show(true)
    const k = this.status(dt); if (this.dead) return; this.t -= dt; let v = 0, y = this.yaw, graze = 0, crouch = 0, bite = 0; const top = kinds[this.name].speed, herd = this.herd?.filter(a => !a.dead && a !== this && dist(a.pos, this.pos) < 40) ?? []
    if ((this.sense = (this.sense ?? 0) - dt) < 0) { this.sense = .2; if (!this.herd && this.name === 'Deer') { this.herd = G.animals.filter(a => a.name === 'Deer' && dist(a.home, this.home) < 9) }
      if (this.shy) { const [o, d] = this.danger(); if (d > 1) { this.bolt(o, range(2.4, 4)); for (const a of herd) if (a.mode !== 'flee') { a.bolt(o, 3); a.away = this.away } } else if (d > .55 && this.mode !== 'flee') { if (this.mode !== 'alert') { this.mode = 'alert'; this.t = range(1.5, 3); this.scare = o; if (this.name === 'Deer') for (const a of herd) if (a.mode === 'graze' && random() < .7) { a.mode = 'alert'; a.t = 2; a.scare = o } } } }
      // vildsvinet varnar först: fnyser och skrapar. Den som backar slipper resten
      if (this.brave && this.mode !== 'charge') { const f = G.fighters.find(f => f.alive && !(f.hidden > 0) && dist(f.pos, this.pos) < 5.5 * this.nerve); if (f) { if (this.mode !== 'warn') { this.mode = 'warn'; this.foe = f; this.t = 2.1; G.audio.voice('boar', 'alert', this.pos) } } else if (this.mode === 'warn') this.mode = 'graze' }
      // räven smyger på harar
      if (this.name === 'Fox' && this.mode === 'graze' && !(this.fed > G.time) && random() < .06) { const h = G.animals.find(a => a.name === 'Hare' && !a.dead && a.active && dist(a.pos, this.pos) < 20); if (h) { this.prey = h; this.mode = 'hunt'; this.t = 14 } }
      // den nyfikne kommer närmare om man står alldeles stilla
      const p = G.player; this.still = p.speed < .2 && !p.busy ? (this.still ?? 0) + .2 : 0; if (this.tame > .62 && this.shy && this.still > 5 && far < 22 && far > 4 && this.mode !== 'flee' && this.mode !== 'hunt') { this.mode = 'curious'; this.t = 6 } }
    if (k) {
      if (this.mode === 'flee') { const s = this.scare, o = s?.pos && !s.dead && dist(s.pos, this.pos) < 26 ? s.pos : null; v = top; if (o) this.away += angle(heading(o, this.pos) - this.away) * Math.min(1, dt * 2.2); y = this.away + (this.name === 'Hare' ? Math.sign(sin(G.time * 4.2 + this.zig)) * .75 : sin(G.time * 1.3 + this.zig) * .18); const c = herd.filter(a => a.mode === 'flee'); if (c.length) { let sx = 0, cz = 0; for (const a of c) { sx += sin(a.yaw); cz += cos(a.yaw) } y += angle(Math.atan2(sx, cz) - y) * .45 } y = feel(this.pos, y); if (this.t < 0) { this.mode = 'alert'; this.t = 2.5 } }
      else if (this.mode === 'alert') { if (this.scare?.pos) y = heading(this.pos, this.scare.pos); if (this.t < 0) { this.mode = 'walk'; this.goal = this.home; this.t = 6 } }
      else if (this.mode === 'curious') { const d = dist(G.player.pos, this.pos); y = heading(this.pos, G.player.pos); if (d > 3.2) v = Math.sin(G.time * .8 + this.zig) > -.2 ? 1.1 : 0; else { graze = 1; this.trust = Math.min(1, (this.trust ?? 0) + dt * .05) } if (this.t < 0 || !this.still) this.mode = 'graze' }
      else if (this.mode === 'warn') { y = heading(this.pos, this.foe.pos); crouch = .5 + .5 * sin(G.time * 9); bite = .3; if (this.t < 0) this.mode = 'charge' }
      else if (this.mode === 'hunt') { const h = this.prey; if (!h || h.dead || this.t < 0 || dist(h.pos, this.pos) > 26) { this.mode = 'graze'; this.stalk = false } else { const d = dist(h.pos, this.pos); y = steer(this, h.pos, dt); this.stalk = d > 5 && h.mode !== 'flee'; if (this.stalk) { v = 1.7; crouch = .7 } else { v = top * 1.08; if (d < 1) { h.take(40, { src: this }); bite = 1; G.audio.play('munch', this.pos); this.fed = G.time + 120; this.mode = 'graze'; this.stalk = false } } } }
      else if (this.mode === 'charge') { const f = this.foe?.alive ? this.foe : G.player, d = dist(f.pos, this.pos); y = heading(this.pos, f.pos); this.cd = (this.cd ?? 0) - dt; if (this.rush > 0) { this.rush -= dt; v = 11; y = this.yaw + angle(y - this.yaw) * dt * 1.6; bite = .6; if (!this.done && d < 1.7) { this.done = true; f.hurt(this.dmg, { src: this, kb: 9 }); this.rush = .1 } } else if (this.cd <= 0 && d < 8) { crouch = 1; if ((this.wind = (this.wind ?? 0) + dt) > .6 && abs(angle(y - this.yaw)) < .3) { this.wind = 0; this.cd = 2; this.rush = .7; this.done = false; G.audio.voice('boar', 'attack', this.pos) } } else v = d > 4 ? 5 : 0; if (d > 24 || !f.alive || dist(this.pos, this.home) > 45) { this.mode = 'walk'; this.goal = this.home } if (this.hp < this.max * .25 && this.nerve > 1) { this.mode = 'flee'; this.away = heading(f.pos, this.pos); this.t = 6 } }
      else {
        // på natten lägger de sig, en i flocken håller vakt
        if ((G.night ?? 0) > .6 && !(herd.length && this.herd[0] === this)) crouch = 1
        else { if (this.t < 0) { this.t = range(3, 8); const lead = this.herd?.[0]; if (random() < .55) { this.mode = 'graze'; this.goal = null } else { this.mode = 'walk'; const a = random() * TAU, c = lead && lead !== this && !lead.dead ? lead.pos : this.home, r = lead && lead !== this ? range(2, 5) : 11; this.goal = { x: c.x + sin(a) * r, z: c.z + cos(a) * r } } } if (this.goal && dist(this.goal, this.pos) > 1) { v = dist(this.goal, this.pos) > 14 ? 3 : 1.5; y = steer(this, this.goal, dt) } else graze = sin(this.t * .7 + this.home.x) > -.4 ? 1 : 0 }
      }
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
