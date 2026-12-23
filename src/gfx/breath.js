/** Andedräkt i kylan: alla som andas får små moln framför munnen, tätare när de är andfådda. */
import * as T from 'three'
import { G } from '../core/game.js'
import { biome, hallAt } from '../world/map.js'
import { sin, cos, range, random } from '../core/math.js'

const p = new T.Vector3()
/** Hur kallt det är: 0 milt, 1 vinter. */
export function chill(x, z, y) { if (hallAt(x, z)) return 0; const b = biome(x, z) === 'snow' ? 1 : 0; return Math.max(b, y > 30 ? Math.min(1, (y - 30) / 8) : 0, (G.night ?? 0) > .7 && y > 14 ? .4 : 0) }
let coldT = 0, cold = 0
export function breathe(dt) {
  const P = G.player.pos; if ((coldT -= dt) < 0) { coldT = .6; cold = chill(P.x, P.z, P.y) } G.cold = cold; if (cold < .2) return
  const each = (o, bone, fwd, size, tired) => {
    if (o.dead || o.alive === false || !o.rig?.root.visible || o.indoors) return; o.breathT = (o.breathT ?? random() * 3) - dt * (1 + tired * 1.8); if (o.breathT > 0) return
    if (o.breathT < -.38) { o.breathT = range(1.7, 2.7); return } // en utandning räcker en dryg tredjedels sekund
    if (random() > dt * 34) return; const b = o.rig.bones[bone]; if (!b) return; p.set(0, fwd[0], fwd[1]).applyMatrix4(b.matrixWorld); const y = o.yaw ?? 0, v = .95 + tired * .6
    G.fx.puffs.add({ p: p.clone(), v: new T.Vector3(sin(y) * v + (o.vx ?? 0) * .4, .32, cos(y) * v + (o.vz ?? 0) * .4), drag: 2.2, size: range(.085, .14) * size, life: range(.9, 1.5) * (.6 + cold * .4), color: '#f4f9fb', grow: 2.2 })
  }
  const near = o => (o.pos.x - P.x) ** 2 + (o.pos.z - P.z) ** 2 < 700
  for (const f of G.fighters) if (!f.minion && near(f)) each(f, 'head', [.1, .32], 1, f.sprint || f.speed > 7 ? 1 : f.calm < 4 ? .8 : 0)
  for (const f of G.folk) if (near(f)) each(f, 'head', [.1, .32], 1, f.state === 'flee' ? 1 : 0)
  for (const e of G.enemies) if (e.type !== 'slime' && e.type !== 'golem' && !e.dragon && near(e)) each(e, 'head', e.anim ? [.06, .36] : [0, .4], e.anim ? 1.3 : 1.2, e.state === 'fight' ? 1 : 0)
  for (const a of G.animals) if (!a.dummy && near(a)) each(a, 'head', [0, .35], .9, a.mode === 'flee' ? 1 : 0)
}
