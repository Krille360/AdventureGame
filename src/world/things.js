/** Kistor, vägstenar och kvarnar. */
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { Kit, spawn } from '../gfx/kit.js'
import { chests, shrines, height } from './map.js'
import { mills } from './town.js'
import { dist, sin, PI } from '../core/math.js'

export const boxes = [], stones = []
export function buildThings() {
  const k = new Kit(); k.bone('base', null, 0, 0, 0).bone('lid', 'base', 0, .62, -.42); k.add('base', 'box', '#7a4c38', [0, .32, 0], [1.4, .62, .88]); for (const x of [-.5, .5]) k.add('base', 'box', '#c99a45', [x, .32, 0], [.13, .66, .92]).add('lid', 'cyl', '#c99a45', [x, .02, .42], [.95, .14, .95], [0, 0, PI / 2]); k.add('lid', 'cyl', '#8a5842', [0, .02, .42], [.88, 1.4, .88], [0, 0, PI / 2]).add('base', 'box', '#e3c35a', [0, .55, .46], [.22, .26, .07]).add('base', 'orb', '#f0d27a', [0, .56, 0], [1.2, .3, .7]); const chest = k.bake(1.5)
  chests.forEach(([x, z], i) => { const r = spawn(chest); r.root.position.set(x, height(x, z), z); r.root.rotation.y = i * 1.3; G.scene.add(r.root); boxes.push({ rig: r, pos: r.root.position, i, open: s.loot.includes(i) ? 1 : 0 }) })
  const w = new Kit(); w.bone('base', null, 0, 0, 0).bone('gem', 'base', 0, 2.5, 0); w.add('base', 'cyl', '#7b7386', [0, .18, 0], [2.3, .36, 2.3]).add('base', 'cyl', '#8f869a', [0, .42, 0], [1.6, .2, 1.6]); for (const x of [-1, 1]) w.add('base', 'box', '#7b7386', [x * .62, 1.5, 0], [.34, 2.4, .5], [0, 0, x * .1]).add('base', 'box', '#8fd0ea', [x * .63, 1.5, .26], [.07, 1.2, .03], [0, 0, x * .1], 1); w.add('base', 'box', '#8f869a', [0, 3.55, 0], [1.5, .3, .62], [0, 0, .05]).add('gem', 'gem', '#8fd0ea', [0, 0, 0], [.5, .95, .5], [0, 0, 0], 1); const way = w.bake(3)
  shrines.forEach(([name, x, z], i) => { const r = spawn(way); r.root.position.set(x + 3, height(x + 3, z), z); r.root.rotation.y = i && i !== 5 ? -PI / 2 : 0; G.scene.add(r.root); stones.push({ rig: r, pos: r.root.position, name, i }) })
}
export function openChest(b) { if (b.open) return; b.open = .01; s.loot.push(b.i); s.gold += 45; G.earn(40); G.audio.play('coin', b.pos); G.fx.spark({ x: b.pos.x, y: b.pos.y + .8, z: b.pos.z }, '#f0d27a', { n: 22, speed: 6 }); G.hud.loot({ name: 'gold' }, 45); if (b.i % 4 === 1) { s.pots++; G.hud.loot({ name: 'Elixir' }, 1) } G.hud.tell(`Chest ${s.loot.length} of ${chests.length}`); save() }
export function updateThings(dt) {
  const P = G.player.pos; for (const m of mills) m.rotation.z += dt * .5
  for (const b of boxes) { const d = dist(b.pos, P); b.rig.root.visible = d < 90; if (d < 90 && b.open) { b.open = Math.min(1, b.open + dt * 3); b.rig.bones.lid.rotation.x = -b.open * 1.9 } }
  for (const w of stones) { const d = dist(w.pos, P); w.rig.root.visible = d < 110; if (d > 110) continue; const f = s.found.includes(w.i); w.rig.bones.gem.position.y = 2 + sin(G.time * 1.6 + w.i) * .12 * (f ? 1 : 0) - (f ? 0 : .5); w.rig.bones.gem.rotation.y += dt * (f ? 1.2 : 0); w.rig.mat.userData.u.tint.value.setScalar(f ? 1 : .62); if (d < 5 && !f) { s.found.push(w.i); G.audio.play('quest'); G.fx.pillar(w.pos, 1.2, 8, '#8fd0ea', .9); G.hud.tell(`Waystone discovered: ${w.name}`); save() } }
}
