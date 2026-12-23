/** Småliv i luften: blad, eldflugor, fjärilar, skorstensrök, fontän och fågelflockar. */
import * as T from 'three'
import { G } from '../core/game.js'
import { toon } from '../gfx/toon.js'
import { height, inCity, hallAt, biome } from './map.js'
import { chimneys, spots } from './town.js'
import { sin, cos, random, range, dist, TAU } from '../core/math.js'

const m = new T.Matrix4(), q = new T.Quaternion(), e = new T.Euler(), p = new T.Vector3(), z = new T.Vector3(), col = new T.Color()
export class Mood {
  constructor() {
    this.leaves = new T.InstancedMesh(new T.CircleGeometry(.075, 5).scale(1, .55, 1), toon({ side: T.DoubleSide }), 90); this.L = Array.from({ length: 90 }, () => ({ x: range(-22, 22), y: range(0, 9), z: range(-22, 22), s: random() * 9 }))
    this.flies = new T.InstancedMesh(new T.OctahedronGeometry(.045), new T.MeshBasicMaterial({ color: '#f3f0a0' }), 60); this.F = Array.from({ length: 60 }, () => ({ x: range(-20, 20), z: range(-20, 20), s: random() * 99 }))
    this.birds = Array.from({ length: 14 }, (_, i) => { const g = new T.Group(), c = new T.MeshBasicMaterial({ color: '#3a3547', side: T.DoubleSide }); for (const s of [-1, 1]) { const w = new T.Group(), b = new T.BufferGeometry(); b.setAttribute('position', new T.Float32BufferAttribute([0, 0, .18, s * .75, .05, -.05, 0, 0, -.22], 3)); w.add(new T.Mesh(b, c)); g.add(w) } G.scene.add(g); return { g, i } })
    this.wings = Array.from({ length: 10 }, (_, i) => { const g = new T.Group(), c = new T.MeshBasicMaterial({ color: ['#e8b44c', '#f2ead6', '#a99bd0', '#dd7f86'][i % 4], side: T.DoubleSide }); for (const s of [-1, 1]) { const w = new T.Group(), a = new T.Mesh(new T.CircleGeometry(.09, 5).translate(s * .08, 0, 0), c); a.rotation.x = -1.57; w.add(a); g.add(w) } G.scene.add(g); return { g, x: range(-12, 12), z: range(-12, 12), s: random() * 9 } })
    for (const x of [this.leaves, this.flies]) { x.frustumCulled = false; G.scene.add(x) } for (let i = 0; i < 90; i++) this.leaves.setColorAt(i, col.set('#fff')); this.k = 0; this.s = 0
  }
  update(dt) {
    const P = G.player.pos, t = G.time, inside = !!hallAt(P.x, P.z), night = G.night ?? 0, b = P.y > 34 ? 'snow' : biome(P.x, P.z), autumn = b === 'autumn' || b === 'wheat', snow = b === 'snow', dry = b === 'savanna', city = inCity(P.x, P.z)
    this.leaves.visible = !inside; if (!inside) { this.L.forEach((o, i) => { o.y -= dt * (snow ? 1.3 : .62); if (o.y < 0) o.y = 9; const x = P.x + ((o.x + t * 1.1 - P.x) % 44 + 66) % 44 - 22, y = P.z + ((o.z + t * .5 - P.z) % 44 + 66) % 44 - 22; m.compose(p.set(x + sin(t + o.s) * .8, height(x, y) + o.y, y), q.setFromEuler(e.set(t * 1.3 + o.s, o.s * 3, t + i)), z.setScalar(snow ? .9 : 1.15)); this.leaves.setMatrixAt(i, m) }); this.leaves.instanceMatrix.needsUpdate = true; const c = snow ? ['#f4f8fa'] : autumn ? ['#d0843a', '#c2622f', '#dba545'] : dry ? ['#d8b56a', '#c9a35a', '#a89048'] : b === 'elven' ? ['#a8d8c0', '#d8f5ff', '#dccb86'] : b === 'coast' ? ['#b18fbd', '#dfe6ea', '#9a78ac'] : b === 'deep' ? ['#7aa05a', '#93b052', '#6b8a4a'] : ['#efb9bf', '#f2ccd0', '#93b052']; if (this.c !== c[0]) { this.c = c[0]; for (let i = 0; i < 90; i++) this.leaves.setColorAt(i, col.set(c[i % c.length])); this.leaves.instanceColor.needsUpdate = true } }
    this.flies.visible = (night > .35 || b === 'elven') && !inside && !snow; if (this.flies.visible) { this.F.forEach((o, i) => { const x = P.x + ((o.x - P.x) % 40 + 60) % 40 - 20 + sin(t * .6 + o.s) * 1.4, y = P.z + ((o.z - P.z) % 40 + 60) % 40 - 20 + cos(t * .5 + o.s) * 1.4, b = Math.max(0, sin(t * 1.7 + o.s * 5)); m.compose(p.set(x, height(x, y) + .7 + sin(t * .9 + o.s) * .5, y), q.identity(), z.setScalar(b * 1.4)); this.flies.setMatrixAt(i, m) }); this.flies.instanceMatrix.needsUpdate = true }
    for (const { g, i } of this.birds) { const a = t * .16 + (i < 8 ? i * .13 : i * .9), r = 34 + (i % 5) * 3; g.visible = !inside && night < .6; g.position.set(P.x + sin(a) * r, P.y + 17 + (i % 4) + sin(t * .4 + i) * 2, P.z + cos(a) * r); g.rotation.y = a + 1.57; const f = sin(t * 7 + i * 2) * .6; g.children[0].rotation.z = -f; g.children[1].rotation.z = f }
    for (const o of this.wings) { o.g.visible = !inside && night < .3 && !snow; if (!o.g.visible) continue; const x = P.x + ((o.x - P.x) % 26 + 39) % 26 - 13 + sin(t * .5 + o.s) * 2, y = P.z + ((o.z - P.z) % 26 + 39) % 26 - 13 + cos(t * .4 + o.s) * 2; o.g.position.set(x, height(x, y) + .8 + sin(t * 2 + o.s) * .35, y); o.g.rotation.y = t * .7 + o.s; const f = sin(t * 17 + o.s) * 1.1; o.g.children[0].rotation.z = f; o.g.children[1].rotation.z = -f }
    if (G.beam?.visible) { G.beam.rotation.y = t * .5; G.beam.material.opacity = .07 + night * .22 }
    if ((this.k -= dt) < 0) { this.k = .32; for (const c of chimneys) if (dist(c, P) < 90 && random() < .55) G.fx.puffs.add({ p: c.clone(), v: new T.Vector3(.5 + sin(t * .2) * .3, 1.1, .25), size: range(.3, .55), life: 3.4, color: '#c9c3c0', grow: 1.6 }) }
    if (city && (this.s -= dt) < 0 && dist(spots.fountain, P) < 55) { this.s = .05; const f = spots.fountain; for (let i = 0; i < 2; i++) { const a = random() * TAU; G.fx.sparks.add({ p: new T.Vector3(f.x + sin(a) * 1.6, f.y + .1, f.z + cos(a) * 1.6), v: new T.Vector3(sin(a) * 1.9, 1.6, cos(a) * 1.9), g: 9, size: .05, life: .7, color: '#dff0f2' }) } }
    if (spots.cauldron && dist(spots.cauldron, P) < 14 && random() < dt * 9) G.fx.puff(spots.cauldron, ['#c9e27a', '#a6d25a'], { size: .14, rise: 1.1, speed: .25, spread: .4, life: 1 })
  }
}
