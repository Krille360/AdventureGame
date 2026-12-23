/** Det folk har i händerna när de arbetar: penna och bok, stop, luta, slev, trasa, matbit. */
import * as T from 'three'
import { toon } from '../gfx/toon.js'

const mats = {}, M = c => mats[c] ??= toon({ color: c }), part = (g, geo, c, p = [0, 0, 0], s = [1, 1, 1], r = [0, 0, 0]) => { const m = new T.Mesh(geo, M(c)); m.position.set(...p); m.scale.set(...s); m.rotation.set(...r); g.add(m); return g }
const box = new T.BoxGeometry(), cyl = new T.CylinderGeometry(.5, .5, 1, 12), orb = new T.SphereGeometry(.5, 12, 9), cone = new T.ConeGeometry(.5, 1, 8)
const make = {
  quill: g => part(part(g, cyl, '#efe6d2', [0, -.13, .06], [.012, .2, .012], [.5, 0, 0]), cone, '#e9eef2', [0, .02, 0], [.05, .3, .012], [.5, 0, 0]),
  book: g => { part(g, box, '#7c2f38', [-.02, -.13, .05], [.05, .3, .24]); for (const s of [-1, 1]) part(g, box, '#f3ead6', [-.055, -.13 + s * .072, .05], [.03, .13, .21], [0, 0, s * .16]); return g },
  mug: g => { part(g, cyl, '#a8794a', [0, -.12, .06], [.12, .15, .12]); part(g, cyl, '#5b4a3d', [0, -.09, .06], [.128, .02, .128]); part(g, orb, '#f3ead6', [0, -.045, .06], [.115, .05, .115]); return part(g, new T.TorusGeometry(.045, .012, 6, 14), '#a8794a', [0, -.12, -.01], [1, 1, 1], [0, Math.PI / 2, 0]) },
  ladle: g => part(part(g, cyl, '#8a6a4c', [0, -.13, .2], [.028, .5, .028], [Math.PI / 2 - .3, 0, 0]), orb, '#8a6a4c', [0, -.2, .44], [.12, .07, .12]),
  rag: g => part(part(g, orb, '#e6dcc8', [0, -.15, .02], [.15, .05, .16]), orb, '#d8cbb2', [.03, -.17, .05], [.1, .04, .1]),
  meat: g => part(part(g, orb, '#a8643c', [0, -.09, .13], [.13, .12, .18]), cyl, '#efe6d2', [0, -.11, .0], [.03, .18, .03], [Math.PI / 2, 0, 0]),
  lute: g => { g.rotation.set(.1, .15, -.95); part(g, orb, '#a8643c', [0, 0, 0], [.34, .42, .16]); part(g, orb, '#d9a867', [0, 0, .03], [.31, .39, .13]); part(g, cyl, '#2a2434', [0, .02, .098], [.09, .01, .09], [Math.PI / 2, 0, 0]); part(g, box, '#6b4538', [0, .4, .03], [.05, .5, .035]); part(g, box, '#4d3430', [0, .67, 0], [.08, .12, .035], [-.5, 0, 0]); for (const x of [-.012, .012]) part(g, box, '#efe6d2', [x, .25, .1], [.004, .72, .004], [.05, 0, 0]); return g },
}
/** Rörelse → [föremål, ben, plats]. */
const held = { write: [['quill', 'handR'], ['book', 'handL']], toast: [['mug', 'handR']], stir: [['ladle', 'handR']], wipe: [['rag', 'handR']], eat: [['meat', 'handL']], lute: [['lute', 'chest', [.06, -.02, .3]]] }
export function props(rig, name) {
  const want = held[name]; if (rig.held === name || !want && !rig.held) return
  for (const g of rig.items ?? []) g.visible = false; rig.held = want ? name : null; if (!want) return
  if (rig.bones.wpn && want.some(w => w[1] === 'handR')) return // handen är upptagen
  rig.items ??= []; for (const [id, bone, at = [0, 0, 0]] of want) { let g = rig.items.find(q => q.name === id); if (!g) { g = new T.Group(); const inner = new T.Group(); make[id](inner); g.add(inner); g.name = id; g.position.set(...at); g.traverse(m => { m.castShadow = true }); rig.bones[bone].add(g); rig.items.push(g) } g.visible = true }
}
