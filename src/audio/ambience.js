/** Världens egna ljud: vind, fåglar, vatten, sorl på torget och knaster från elden. */
import { G } from '../core/game.js'
import { fires } from '../world/town.js'
import { height, WATER, inCity, hallAt, below, PLAZA, shore } from '../world/map.js'
import { random, range, dist, clamp, sin, cos, TAU, max } from '../core/math.js'

export class Ambience {
  constructor(audio) { this.A = audio; this.t = 2; this.w = 0; this.c = 0 }
  #loop(f, q, type) { const c = this.A.ctx, s = c.createBufferSource(), b = c.createBiquadFilter(), g = c.createGain(); s.buffer = this.A.noiseBuf; s.loop = true; b.type = type; b.frequency.value = f; b.Q.value = q; g.gain.value = 0; s.connect(b); b.connect(g); g.connect(this.A.out); s.start(0, random()); return { g, b } }
  #set(n, v) { n.g.gain.setTargetAtTime(v, this.A.ctx.currentTime, .6) }
  update(dt) {
    const A = this.A; if (!A.ctx) return; if (!this.wind) { this.wind = this.#loop(420, .6, 'bandpass'); this.leaf = this.#loop(3200, .7, 'bandpass'); this.water = this.#loop(900, .5, 'bandpass'); this.talk = this.#loop(520, 1.6, 'bandpass'); this.rain = this.#loop(2600, .4, 'bandpass'); this.roof = this.#loop(620, .5, 'lowpass'); this.talk2 = this.#loop(1150, 2.4, 'bandpass') }
    const P = G.player.pos, inside = hallAt(P.x, P.z), city = inCity(P.x, P.z), high = clamp((P.y - 10) / 45), gust = .6 + .4 * sin(G.time * .31) * sin(G.time * .13 + 2)
    if ((this.w -= dt) < 0) { // hur nära är vatten?
      this.w = .7; let near = 99; for (let i = 0; i < 12; i++) for (const r of [4, 10, 18]) { const x = P.x + sin(i / 12 * TAU) * r, z = P.z + cos(i / 12 * TAU) * r; if (r < near && height(x, z) < WATER) near = r } if (shore(P.x, P.z) < 45) near = Math.min(near, 12); near = Math.min(near, city ? dist(P, PLAZA) - 2 : 99)
      const crowd = G.folk.filter(f => f.active && !f.dead && dist(f.pos, P) < 24).length; { const W = G.weather, r = W.snow ? 0 : W.rain, dry = below(P); this.#set(this.rain, dry ? 0 : r * (inside ? .012 : .075)); this.#set(this.roof, dry ? 0 : r * (inside || G.player.rig.parasol ? .11 : .03)) } this.#set(this.wind, (inside ? .004 : city ? .012 : .022 + high * .09) * gust * (.5 + G.weather.wind * .42)); this.wind.b.frequency.setTargetAtTime(340 + 260 * gust + high * 260, A.ctx.currentTime, 1.2); this.#set(this.leaf, inside || city ? .002 : .006 * gust * (1 - high)); this.#set(this.water, inside ? 0 : near < 30 ? .055 / (1 + (near / 7) ** 2) : 0); const m = Math.min(1, crowd / 14) * (inside ? .5 : 1); this.#set(this.talk, m * .03); this.#set(this.talk2, m * .014)
    }
    if ((this.c -= dt) < 0) { this.c = range(.15, .5); if (this.talk) { this.talk.b.frequency.setTargetAtTime(range(380, 700), A.ctx.currentTime, .08); this.talk2.b.frequency.setTargetAtTime(range(900, 1500), A.ctx.currentTime, .08) } const f = fires.find(f => dist(f.pos, P) < 12); if (f && random() < .8) A.play('crackle', f.pos, .7) }
    if ((this.t -= dt) > 0 || inside || G.weather.rain > .4) return; const night = (G.night ?? 0) > .5, a = random() * TAU, r = range(8, 26), p = { x: P.x + sin(a) * r, z: P.z + cos(a) * r }; this.t = night ? range(5, 14) : range(1.2, city ? 7 : 5)
    if (high > .7) return; if (shore(P.x, P.z) < 110 && random() < .6) A.play('gull', p, .7); else A.play(night ? 'owl' : 'bird', p, max(.5, random()))
  }
}
