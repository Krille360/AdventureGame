import * as T from 'three'
import { toon, inkMaterial } from './toon.js'
import { sin, cos, PI, lerp, max, min } from '../core/math.js'
import { LAYER, textiles } from './textiles.js'

// ---------- Grundformer ----------
export const shapes = {
  box: new T.BoxGeometry(),
  ball: new T.IcosahedronGeometry(.5, 0),
  round: new T.IcosahedronGeometry(.5, 1),
  orb: new T.SphereGeometry(.5, 18, 13), bead: new T.SphereGeometry(.5, 11, 8),
  cone: new T.ConeGeometry(.5, 1, 8),
  cyl: new T.CylinderGeometry(.5, .5, 1, 18),
  bell: new T.CylinderGeometry(.33, .5, 1, 10),
  gem: new T.OctahedronGeometry(.5),
  ring: new T.TorusGeometry(.5, .025, 5, 40),
}

/** Avsmalnande lem med rundade ändar, från y=0 ned till y=-h. */
const limbCache = {}
export function limb(top, bottom, h, sides = 13) {
  return limbCache[[top, bottom, h, sides]] ??= (() => {
    const p = [[0, top * .55], [top * .75, top * .3], [top, -h * .12], [lerp(top, bottom, .55), -h * .55], [bottom, -h * .9], [bottom * .7, -h - bottom * .15], [0, -h - bottom * .35]]
    return new T.LatheGeometry(soft(p.reverse(), 11), sides)
  })()
}
/** Mjuk linje genom profilens punkter, så att formerna blir runda i stället för facetterade. */
const soft = (pts, n) => new T.SplineCurve(pts.map(([r, y]) => new T.Vector2(max(r, .0001), y))).getPoints(n).map(q => q.set(max(q.x, .0001), q.y))
export const lathe = (pts, sides = 14) => { const p = pts[0][1] > pts.at(-1)[1] ? [...pts].reverse() : pts; return new T.LatheGeometry(p.length > 3 ? soft(p, p.length * 2) : p.map(([r, y]) => new T.Vector2(max(r, .0001), y)), sides < 10 ? sides + 4 : sides + 6) }

/** Hårtofs eller tagg: böjd, avsmalnande och med diamantprofil. Växer längs +y. */
export function lock(len, width, bend = .3, thick = .5, steps = 6) {
  const pos = [], idx = []
  for (let i = 0; i <= steps; i++) {
    const t = i / steps, w = width * (i ? 1 - t ** 1.7 : .75) * .5, y = len * t, z = bend * len * t * t
    for (let k = 0; k < 6; k++) { const a = k / 6 * PI * 2; pos.push(cos(a) * w, y, z + sin(a) * w * thick) }
    if (i) for (let k = 0; k < 6; k++) { const a = (i - 1) * 6 + k, b = (i - 1) * 6 + (k + 1) % 6; idx.push(a, a + 6, b, b, a + 6, b + 6) }
  }
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setIndex(idx); g.computeVertexNormals()
  return g
}

/** Dubbelsidig plan yta av punkter, för vingar, tyg och tält. */
export function sheet(points, tris) {
  const g = new T.BufferGeometry(), pos = [], idx = []
  points.forEach(p => pos.push(...p)); tris.forEach(t => idx.push(...t))
  g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setIndex(idx); g.computeVertexNormals()
  return g
}

const m4 = new T.Matrix4(), m3 = new T.Matrix3(), q = new T.Quaternion(), e = new T.Euler(), v = new T.Vector3(), q3 = new T.Vector3(), c = new T.Color()

/**
 * Bygger en figur av delar fästa vid ben och bakar ihop allt till ett enda
 * skinn. Trettio orcher blir då sextio ritanrop i stället för tusentals.
 */
export class Kit {
  bones = []; index = {}; pos = []; nor = []; col = []; glow = []; si = []; sw = []; tri = []; part = []; n = 0; band = 0; fab = []; /** Punkter i en skarv mellan två delar som smält ihop: där ritas ingen tuschlinje. */ mute = new Set()
  /** Tyget som nästa delar ritas i: { l: lager, u: upprepningar runt om, v: upprepningar på längden }. */
  fabric = null
  cloak(l, u = 1, v = 1) { this.fabric = l ? { l: LAYER[l], u, v } : null; return this }

  bone(name, parent, x, y, z) {
    const p = parent == null ? null : this.bones[this.index[parent]], w = p ? [p.w[0] + x, p.w[1] + y, p.w[2] + z] : [x, y, z]
    this.index[name] = this.bones.length
    this.bones.push({ name, parent: p ? this.index[parent] : -1, l: [x, y, z], w })
    return this
  }

  /** Fäst en form vid ett ben. s är storlek (tal eller [x,y,z]), glow gör den självlysande. */
  add(bone, geo, color, p = [0, 0, 0], s = 1, r = [0, 0, 0], glow = 0, follow) {
    if (geo === 'orb' && this.fine === false) geo = 'bead' // vanligt folk klarar sig med grövre kulor
    if (typeof geo === 'string') geo = shapes[geo]
    const b = this.index[bone], o = this.bones[b].w
    const scale = typeof s === 'number' ? [s, s, s] : s
    m4.compose(v.set(p[0] + o[0], p[1] + o[1], p[2] + o[2]), q.setFromEuler(e.set(...r)), new T.Vector3(...scale))
    this.#push(geo, color, glow, m4, follow ? (f => () => f)(this.mix(follow)) : () => [b, 0, 1, 0], scale[0] * scale[1] * scale[2] < 0)
    return this
  }

  /** Vikter för en punkt som följer flera ben: { hips: .4, legL: .6 }. */
  mix(f) { const e = Object.entries(f).filter(q => q[1] > .001).sort((a, b) => b[1] - a[1]).slice(0, 4), sum = e.reduce((a, q) => a + q[1], 0), at = i => e[i] ? this.index[e[i][0]] : 0, w = i => e[i] ? e[i][1] / sum : 0; return [at(0), at(1), w(0), w(1), at(2), at(3), w(2), w(3)] }

  /** Tyg: ett rutnät av punkter mätta från ett ben, där varje punkt kan följa flera ben. point(i, j) ger [x, y, z, vikter]. */
  cloth(bone, rows, cols, point, color, loop = false, tune) {
    const o = this.bones[this.index[bone]].w, pos = [], idx = [], bind = [], F = this.fabric, uv = F ? [] : null; const drop = [], nrm = [], right = (a, b, c) => { const N = nrm[a] ?? nrm[b] ?? nrm[c]; if (!N) return true; const q = i => pos[i] - pos[a * 3 + i % 3], A = [0, 1, 2].map(i => q(b * 3 + i)), B = [0, 1, 2].map(i => q(c * 3 + i)); return (A[1] * B[2] - A[2] * B[1]) * N[0] + (A[2] * B[0] - A[0] * B[2]) * N[1] + (A[0] * B[1] - A[1] * B[0]) * N[2] > 0 }; let tint = null, fix = null
    // med mönster får sömmen en egen kolumn, annars dras hela rutan ihop i skarven
    if (F && loop) { const C = cols, P = point; cols = C + 1; loop = false; point = (i, j) => P(i, j % C); var seam = C }
    for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) { const P0 = point(i, j), [x, y, z, f, w, t] = P0; if (P0.mute) this.mute.add(this.n + i * cols + j); drop[i * cols + j] = P0.drop; nrm[i * cols + j] = P0.nrm; if (P0.cov) (this.cov ??= new Map()).set(this.n + i * cols + j, P0.cov); if (P0.nrm) (fix ??= []).push([i * cols + j, P0.nrm]); if (t) (tint ??= []).push(t[0], t[1]); pos.push(o[0] + x, o[1] + y, o[2] + z); bind.push(this.mix(f)); if (uv) uv.push(seam && j === seam ? 1 : w?.[0] ?? j / (seam ?? cols - 1), w?.[1] ?? i / (rows - 1)); if (i && (j || loop)) { const a = (i - 1) * cols + (j || cols) - 1, b = (i - 1) * cols + j, c = a + cols, d = b + cols; if (!(drop[a] || drop[b] || drop[c] || drop[d])) idx.push(a, c, b, b, c, d) } }
    if (fix) for (let i = idx.length - 3; i >= 0; i -= 3) if (!right(idx[i], idx[i + 1], idx[i + 2])) idx.splice(i, 3) // rutor som vikts åt fel håll när ytan flyttades
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setIndex(idx); g.computeVertexNormals(); if (fix) for (const [n, q] of fix) g.attributes.normal.setXYZ(n, ...q); tune?.(g); if (uv) g.setAttribute('uv', new T.Float32BufferAttribute(uv, 2)); if (seam) { const N = g.attributes.normal; for (let i = 0; i < rows; i++) { const a = i * cols, b = a + seam; v.fromBufferAttribute(N, a); q3.fromBufferAttribute(N, b); v.add(q3).normalize(); N.setXYZ(a, v.x, v.y, v.z); N.setXYZ(b, v.x, v.y, v.z) } } this.#push(g, color, 0, m4.identity(), i => bind[i], false, tint); return this
  }

  /** En färdig sammanhängande form, mätt från ett ben, där varje punkt kan följa flera ben. */
  shape(bone, geo, color, bind, tint) {
    const o = this.bones[this.index[bone]].w, P = geo.attributes.position, B = [], C = tint && []; for (let i = 0; i < P.count; i++) { const p = [P.getX(i), P.getY(i), P.getZ(i)]; B.push(this.mix(bind(...p))); if (tint) C.push(...tint(...p)) }
    this.#push(geo, color, 0, m4.makeTranslation(...o), i => B[i], false, C || null); return this
  }

  /** Mjuk slang som följer en kedja av ben, för halsar, svansar och kroppar. */
  tube(names, radii, color, { sides = 10, flat = 1, squash = 1, shift = 0 } = {}) {
    const pts = names.map(n => this.bones[this.index[n]].w), rings = [], pos = [], idx = [], bind = []
    for (let i = 0; i < pts.length; i++) {
      rings.push([pts[i], radii[i], i, i, 0])
      if (i < pts.length - 1) rings.push([pts[i].map((a, k) => (a + pts[i + 1][k]) / 2), (radii[i] + radii[i + 1]) / 2, i, i + 1, .5])
    }
    const up = new T.Vector3(0, 1, 0), d = new T.Vector3(), x = new T.Vector3(), y = new T.Vector3()
    rings.forEach(([p, r, a, b, w], i) => {
      const A = rings[max(0, i - 1)][0], B = rings[Math.min(rings.length - 1, i + 1)][0]
      d.set(B[0] - A[0], B[1] - A[1], B[2] - A[2]).normalize(); x.crossVectors(up, d).normalize(); y.crossVectors(d, x)
      for (let k = 0; k < sides; k++) {
        const t = k / sides * PI * 2, cx = cos(t) * r * flat, sy = (sin(t) * squash + shift) * r
        pos.push(p[0] + x.x * cx + y.x * sy, p[1] + x.y * cx + y.y * sy, p[2] + x.z * cx + y.z * sy)
        bind.push([this.index[names[a]], this.index[names[b]], 1 - w, w])
      }
      if (i) for (let k = 0; k < sides; k++) { const a = (i - 1) * sides + k, b = (i - 1) * sides + (k + 1) % sides; idx.push(a, b, a + sides, b, b + sides, a + sides) }
    })
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setIndex(idx); g.computeVertexNormals()
    this.#push(g, color, 0, m4.identity(), i => bind[i])
    return this
  }

  /** Hud spänd mellan flera ben, som en vinge. points: [ben, [x,y,z] relativt benet]. */
  web(points, tris, color) {
    const P = points.map(([b, p]) => { const w = this.bones[this.index[b]].w; return [w[0] + p[0], w[1] + p[1], w[2] + p[2]] })
    this.#push(sheet(P, tris), color, 0, m4.identity(), i => [this.index[points[i][0]], 0, 1, 0])
    return this
  }

  #push(geo, color, glow, mat, bind, flip = false, tint = null) { // tint = [skugga, rodnad] per punkt, för hud
    const P = geo.attributes.position, N = geo.attributes.normal, base = this.n, id = this.part.length ? this.part[this.part.length - 1] + 1 : 0
    m3.getNormalMatrix(mat); const F = this.fabric, UV = F && geo.attributes.uv
    // tonen varierar lite över varje del, uppifrån och ned
    geo.computeBoundingBox(); const lo = geo.boundingBox.min.y, hi = geo.boundingBox.max.y
    for (let i = 0; i < P.count; i++) {
      const t = (P.getY(i) - lo) / (hi - lo || 1)
      v.fromBufferAttribute(P, i).applyMatrix4(mat); this.pos.push(v.x, v.y, v.z)
      v.fromBufferAttribute(N, i).applyMatrix3(m3).normalize(); this.nor.push(v.x, v.y, v.z)
      c.set(color).multiplyScalar(glow ? 1 : this.band ? (.8 + .24 * t) * (1 + this.band * (Math.exp(-(((t - .64) / .1) ** 2)) + .35 * Math.exp(-(((t - .4) / .06) ** 2)))) : tint ? 1 : .93 + .1 * t); if (tint) { const d = min(1, tint[i * 2]), b = min(1, tint[i * 2 + 1]); c.r *= (1 - .30 * d) * (1 + .02 * b); c.g *= (1 - .62 * d) * (1 - .22 * b); c.b *= (1 - .60 * d) * (1 - .20 * b) } this.col.push(c.r, c.g, c.b)
      this.glow.push(glow); this.part.push(id); UV ? this.fab.push(UV.getX(i) * F.u, UV.getY(i) * F.v, F.l) : this.fab.push(0, 0, 0)
      const [a, b, x, y, e = 0, h = 0, z = 0, w = 0] = bind(i); this.si.push(a, b, e, h); this.sw.push(x, y, z, w)
    }
    const I = geo.index, count = I ? I.count : P.count
    for (let i = 0; i < count; i += 3) {
      const a = base + (I ? I.getX(i) : i), b = base + (I ? I.getX(i + 1) : i + 1), d = base + (I ? I.getX(i + 2) : i + 2)
      flip ? this.tri.push(a, d, b) : this.tri.push(a, b, d)
    }
    this.n += P.count
  }

  /** Bakar geometrin. Resultatet delas av alla figurer av samma sort. */
  bake(radius = 2) {
    const g = new T.BufferGeometry(), f = (n, a, s) => g.setAttribute(n, new T.Float32BufferAttribute(a, s))
    // packade tal: hälften så mycket minne per figur, utan att det syns
    const pack = (n, a, s) => { const q = new Int16Array(a.length); for (let i = 0; i < q.length; i++) q[i] = Math.round(a[i] * 32767); g.setAttribute(n, new T.BufferAttribute(q, s, true)) }, half = (n, a, s) => g.setAttribute(n, new T.Float16BufferAttribute(a, s))
    f('position', this.pos, 3); pack('normal', this.nor, 3); half('color', this.col, 3); half('glow', this.glow, 1); f('fab', this.fab, 3)
    g.setAttribute('skinIndex', new (this.bones.length < 256 ? T.Uint8BufferAttribute : T.Uint16BufferAttribute)(this.si, 4)); g.setAttribute('skinWeight', new T.BufferAttribute(Uint16Array.from(this.sw, v => Math.round(v * 65535)), 4, true))
    g.setIndex(this.tri)
    // hopvägda normaler så att tuschlinjen inte spricker i hörnen
    const sum = new Map(), key = i => this.part[i] + '|' + [0, 1, 2].map(k => Math.round(this.pos[i * 3 + k] * 500)).join()
    for (let i = 0; i < this.n; i++) { const k = key(i), s = sum.get(k) ?? [0, 0, 0]; for (let j = 0; j < 3; j++) s[j] += this.nor[i * 3 + j]; sum.set(k, s) }
    const ink = []
    for (let i = 0; i < this.n; i++) { if (this.mute.has(i)) { ink.push(0, 0, 0); continue } const s = sum.get(key(i)), l = Math.hypot(...s) || 1; ink.push(s[0] / l, s[1] / l, s[2] / l) }
    pack('inkNormal', ink, 3)
    const model = { geometry: g, bones: this.bones, radius }
    this.fab = this.pos = this.nor = this.col = this.si = this.sw = this.tri = null
    return model
  }
}

/** Skapar en levande kopia av en bakad modell. */
export function spawn(model, { ink = true, material } = {}) {
  const root = new T.Group(), bones = model.bones.map(b => { const o = new T.Bone(); o.name = b.name; o.position.set(...b.l); return o }), byName = {}
  model.bones.forEach((b, i) => { byName[b.name] = bones[i]; if (b.parent >= 0) bones[b.parent].add(bones[i]) })
  const inv = model.bones.map(b => new T.Matrix4().makeTranslation(-b.w[0], -b.w[1], -b.w[2]))
  const skeleton = new T.Skeleton(bones, inv)
  const mat = material ?? toon({ vertexColors: true, side: T.DoubleSide }, { glow: true, flash: true, fabric: textiles() })
  const mesh = new T.SkinnedMesh(model.geometry, mat)
  mesh.add(...model.bones.map((b, i) => b.parent < 0 ? bones[i] : null).filter(Boolean))
  mesh.bind(skeleton, new T.Matrix4()); mesh.castShadow = mesh.receiveShadow = true
  mesh.boundingSphere = new T.Sphere(new T.Vector3(0, model.radius * .5, 0), model.radius * 1.7)
  root.add(mesh)
  let line
  if (ink) { line = new T.SkinnedMesh(model.geometry, inkMaterial); line.bind(skeleton, new T.Matrix4()); line.boundingSphere = mesh.boundingSphere; root.add(line) }
  return { root, mesh, line, mat, bones: byName, rest: Object.fromEntries(model.bones.map(b => [b.name, b.l])), skeleton }
}

/** Släpper det som hör till en enda figur. Den bakade modellen delas och ligger kvar. */
/** Gemensamma saker som bara behövs så länge någon använder dem. De som blivit över kastas, äldst först. */
export class Pool {
  map = new Map()
  constructor(spare, drop) { this.spare = spare; this.drop = drop }
  /** Hämtar eller skapar, och räknar upp användarna. Svaret är [saken, släpp]. */
  take(key, make) { let e = this.map.get(key); if (e) this.map.delete(key); else e = { v: make(), n: 0 }; this.map.set(key, e); e.n++; let done = false; this.tidy(); return [e.v, () => { if (done) return; done = true; e.n--; this.tidy() }] }
  tidy() { let idle = 0; for (const e of this.map.values()) if (!e.n) idle++; if (idle > this.spare) for (const [k, e] of this.map) { if (e.n) continue; this.map.delete(k); this.drop(e.v); if (--idle <= this.spare) break } }
}
export function discard(rig) { for (const f of rig.drops ?? []) f(); rig.root.removeFromParent(); rig.root.traverse(o => { o.skeleton?.dispose(); if (o.isMesh && o.material !== inkMaterial) { o.material.map?.dispose(); o.material.dispose() } }) }
