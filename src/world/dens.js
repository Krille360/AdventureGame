/**
 * Allt levande i världen är lätta anteckningar tills någon kommer nära.
 * Då får de kropp, och när man lämnat dem en bit bakom sig läggs de tillbaka.
 */
import { G } from '../core/game.js'

export class Dens {
  list = []; queue = []; t = 0
  /** near/far = avstånd för att väckas och läggas undan. per = hur många som får kropp per bild. */
  constructor({ near, far, make, drop, per = 1 }) { Object.assign(this, { near, far, make, drop, per }) }
  add(rec) { this.list.push(rec); return rec }
  /** Närmaste anteckning som duger, även om den inte har någon kropp än. */
  nearest(ok, p) { let b = null, d = Infinity; for (const r of this.list) { if (r.until > G.time || r.gone || r.e?.dead || !ok(r)) continue; const q = r.e?.pos ?? r, l = (q.x - p.x) ** 2 + (q.z - p.z) ** 2; if (l < d) { d = l; b = q } } return b }
  update(dt, all) {
    if ((this.t -= dt) < 0 || all) {
      this.t = .3; this.queue.length = 0
      for (const r of this.list) { const d = G.near(r.e?.pos ?? r); if (r.e) { if (d > (r.far ?? this.far) && this.drop(r) !== false) r.e = null } else if (d < (r.near ?? this.near) && !(r.until > G.time) && !r.gone) this.queue.push([d, r]) }
      this.queue.sort((a, b) => b[0] - a[0])
    }
    for (let i = 0; this.queue.length && (all || i < this.per); i++) { const r = this.queue.pop()[1]; if (!r.e) r.e = this.make(r) }
  }
}
