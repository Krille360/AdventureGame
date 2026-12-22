/** Övningsdockor. Tål allt, lär ut grunderna. */
import { G } from '../core/game.js'
import { Creature } from './creature.js'
import { Kit, limb, lathe, spawn } from '../gfx/kit.js'
import { spots } from '../world/town.js'
import { PI, sin } from '../core/math.js'

let model
const build = () => model ??= (() => { const k = new Kit(), straw = '#d3b878', sack = '#b99a6b'; k.bone('base', null, 0, 0, 0).bone('body', 'base', 0, .3, 0); k.add('base', 'cyl', '#6b4538', [0, .1, 0], [.9, .2, .9]).add('body', 'cyl', '#6b4538', [0, .7, 0], [.13, 1.7, .13]).add('body', 'cyl', '#6b4538', [0, 1.05, 0], [.1, 1.3, .1], [0, 0, PI / 2]); k.add('body', lathe([[0, .3], [.27, .4], [.33, .8], [.25, 1.2], [.1, 1.3]], 11), sack, [0, 0, 0]).add('body', 'orb', sack, [0, 1.5, 0], [.44, .5, .44]).add('body', 'cyl', '#7a5140', [0, .85, 0], [.7, .08, .7]).add('body', 'cyl', '#c0453f', [0, .95, .3], [.34, .03, .34], [PI / 2, 0, 0]).add('body', 'cyl', '#efe6d2', [0, .95, .315], [.18, .03, .18], [PI / 2, 0, 0]); for (const s of [-1, 1]) k.add('body', limb(.1, .13, .4), straw, [s * .55, 1.05, 0], 1, [0, 0, s * 1.2]).add('body', 'box', '#2a2434', [s * .08, 1.54, .21], [.07, .02, .02], [0, 0, .7]).add('body', 'box', '#2a2434', [s * .08, 1.54, .21], [.07, .02, .02], [0, 0, -.7]); return k.bake(1.6) })()
class Dummy extends Creature {
  constructor(p) { super(spawn(build()), p.x, p.z, { name: 'Training Dummy', kind: 'dummy', max: 1e9, r: .45, voice: 'none', blood: '#d3b878', weight: 60, yaw: PI, dummy: true }); this.height = 2; this.rig.root.rotation.y = PI; this.sway = 0; this.v = 0 }
  hurtBy(src, n, o) { this.hp = this.max; this.v += (o.heavy ? 9 : 4.5); G.audio.play('thunk', this.pos, .7); void src; void n }
  apply() {}
  transmute() { this.v += 9 }
  update() {}
}
export class Dummies {
  constructor() { this.L = spots.dummies.map(p => { const d = new Dummy(p); G.animals.push(d); return d }) }
  update(dt) { for (const d of this.L) { d.show(G.near(d.pos) < 75); if (!d.active) continue; const u = d.rig.mat.userData.u.flash; u.value = Math.max(0, u.value - dt * 8); d.v += (-d.sway * 130 - d.v * 5) * dt; d.sway += d.v * dt; d.rig.bones.body.rotation.set(d.sway * .16, sin(G.time * 9) * d.sway * .06, d.sway * .05); d.push.set(0, 0, 0) } }
}
