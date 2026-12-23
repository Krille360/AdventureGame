/** Kroppar tar plats: ingen går igenom någon annan, och folk väjer för varandra. */
import { G } from '../core/game.js'
import { move } from '../world/map.js'
import { hypot, sin, cos, abs, max, min, angle } from '../core/math.js'

let L = []
const body = (o, r, give, extra) => { L.push({ o, p: extra ?? o.pos, r, give, y: o.pos.y, h: o.height ?? 2 }) }
/** give: hur mycket kroppen flyttas när någon trycker på, 0 är en vägg. */
export function crowdBodies() {
  L = []
  for (const f of G.fighters) if (f.alive) body(f, (f.mount ? .75 : .4) * (f.buffs?.giant ? 1.5 : 1), f === G.player || f === G.buddy ? .5 : .7)
  for (const f of G.folk) if (f.active && !f.dead && !f.indoors && !f.away) body(f, .4, f.keeper || f.sit || f.named || f.always || f.role === 'guard' && !f.foe && !f.walk ? 0 : .06)
  for (const e of G.enemies) if (e.active && !e.dead && !e.fly && !(e.alt > 2.5)) { if (e.dragon) { body(e, 2.9, 0); body(e, 1.8, 0, { x: e.pos.x + sin(e.yaw) * 3.1, z: e.pos.z + cos(e.yaw) * 3.1 }) } else body(e, e.r * .85, min(.6, .55 / (e.weight ?? 1))) }
  for (const a of G.animals) if (a.active && !a.dead) body(a, a.dummy ? a.r : a.r * .75, a.dummy || a.still ? 0 : .7)
  for (const h of G.horses ?? []) if (h.rig.root.visible) L.push({ o: h, p: h.rig.root.position, r: .7, give: 0, y: h.rig.root.position.y, h: 2 })
}
export function solid() {
  crowdBodies(); const n = L.length
  for (let i = 0; i < n; i++) {
    const a = L[i], A = a.o; if (A.kind !== 'fighter' && A.kind !== 'folk' && A.kind !== 'animal' || A.dummy) continue
    // Flash Step och liknande går igenom fiender med flit. En vanlig kullerbytta gör det inte
    const ghost = A.dash && A.anim?.name !== 'roll', held = A.air > 2.2
    for (let j = 0; j < n; j++) {
      const b = L[j], B = b.o; if (A === B || j < i && B.kind === A.kind || held || ghost && B.kind === 'monster') continue
      let dx = a.p.x - b.p.x, dz = a.p.z - b.p.z; const R = a.r + b.r; if (abs(dx) > R + 1 || abs(dz) > R + 1) continue
      if (a.y > b.y + b.h * .85 || b.y > a.y + a.h * .85) continue
      let d = hypot(dx, dz)
      if (A.kind === 'fighter' && A.was) { // snabba steg får inte hoppa över någon
        const wx = A.was.x - b.p.x, wz = A.was.z - b.p.z, sx = dx - wx, sz = dz - wz, l = sx * sx + sz * sz
        if (l > .04) { const t = max(0, min(1, -(wx * sx + wz * sz) / l)), cx = wx + sx * t, cz = wz + sz * t, c = hypot(cx, cz), w = hypot(wx, wz); if (t < 1 && c < R * .7 && w > R * .8) { a.p.x = b.p.x + wx / w * R; a.p.z = b.p.z + wz / w * R; dx = wx / w * R; dz = wz / w * R; d = R; A.vx = A.vz = 0; if (A.dash) A.dash.t = 0 } }
      }
      if (d >= R) continue; if (d < .001) { dx = sin(i * 2.4); dz = cos(i * 2.4); d = 1 }
      const over = R - d, sum = a.give + b.give || 1, ka = b.give === 0 ? 1 : a.give === 0 ? 0 : a.give / sum, x = dx / d * over, z = dz / d * over, ya = a.p.y, air = A.air ?? 0
      if (ka > 0) { move(a.p, x * ka, z * ka, a.r * .8); if (air) a.p.y = ya }
      if (ka < 1 && b.give && b.p === B.pos) { const y = b.p.y; move(b.p, -x * (1 - ka), -z * (1 - ka), b.r * .8); if (B.air) b.p.y = y }
    }
  }
  for (const f of G.fighters) (f.was ??= { x: 0, z: 0 }, f.was.x = f.pos.x, f.was.z = f.pos.z)
}
/** Kliver åt sidan för den som står i vägen. to = målet, som man inte ska väja för. */
export function yieldTo(o, yaw, to) {
  const p = o.pos; let push = 0
  for (const b of L) {
    if (b.o === o) continue; const dx = b.p.x - p.x, dz = b.p.z - p.z; if (abs(dx) > 2.4 || abs(dz) > 2.4) continue; const d = hypot(dx, dz), R = b.r + (o.r ?? .4); if (d > R + 1.3 || d < .01) continue
    if (to && hypot(b.p.x - to.x, b.p.z - to.z) < b.r + .8) continue
    const off = angle(Math.atan2(dx, dz) - yaw); if (abs(off) > 1.1) continue; push -= (off < 0 ? -1 : off > .02 ? 1 : (o.lane ??= Math.random() < .5 ? 1 : -1)) * (1 - abs(off) / 1.3) * min(1, (R + 1.3 - d) / .9) * 1.25
  }
  return yaw + max(-1.35, min(1.35, push))
}
