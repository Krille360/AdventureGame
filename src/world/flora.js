/** Träd, gräs och blommor. */
import * as T from 'three'
import { G } from '../core/game.js'
import { toon } from '../gfx/toon.js'
import { height, road, block, blocked, camps, stops, peaks, shrines, chests, inCity, street, RADIUS, WATER, YARD, ARENA, hallAt } from './map.js'
import { cityTrees } from './town.js'
import { groundColor } from './ground.js'
import { rng, sin, cos, PI, TAU, hypot, abs, noise } from '../core/math.js'

const R = rng(7711)
const col = new T.Color(), m = new T.Matrix4(), q = new T.Quaternion(), e = new T.Euler(), s = new T.Vector3(), p = new T.Vector3()

function leafTexture(kind) {
  const c = document.createElement('canvas'); c.width = c.height = 128
  const g = c.getContext('2d'), r = rng(kind === 'pine' ? 5 : 31)
  for (let i = 0; i < (kind === 'pine' ? 34 : 26); i++) {
    const a = r() * TAU, d = Math.sqrt(r()) * 42, x = 64 + cos(a) * d, y = 64 + sin(a) * d
    g.save(); g.translate(x, y); g.rotate(kind === 'pine' ? PI / 2 + (r() - .5) * .9 : a + (r() - .5))
    const v = 205 + r() * 50; g.fillStyle = `rgb(${v},${v},${v})`
    g.beginPath(); kind === 'pine' ? g.ellipse(0, 0, 19, 3.6, 0, 0, TAU) : g.ellipse(0, 0, 15, 8, 0, 0, TAU); g.fill(); g.restore()
  }
  const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; return t
}

/** Lövkrona av många små kort med klotnormaler, så att ljuset faller mjukt över hela kronan. */
function crown(lobes, cards, size, pine) {
  const pos = [], nor = [], uv = [], color = [], idx = [], r = rng(99), v = new T.Vector3(), n = new T.Vector3(), a = new T.Vector3(), b = new T.Vector3()
  const total = lobes.reduce((k, l) => k + l[3] ** 2, 0)
  for (const [x, y, z, rad] of lobes) {
    for (let i = 0, N = Math.round(cards * rad * rad / total); i < N; i++) {
      const t = (i + .5) / N, ph = Math.acos(1 - 2 * t), th = i * 2.39996
      n.set(sin(ph) * cos(th), cos(ph), sin(ph) * sin(th))
      if (pine) n.y = n.y * .55 - .1
      v.set(x + n.x * rad, y + n.y * rad * (pine ? .7 : .86), z + n.z * rad)
      a.set(r() - .5, r() - .5, r() - .5).cross(n).normalize(); b.crossVectors(n, a)
      const w = size * (.8 + r() * .5), base = pos.length / 3
      const out = v.clone().sub(new T.Vector3(0, lobes[0][1] * .8, 0)).normalize().lerp(n, .55).normalize()
      for (const [i2, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
        pos.push(v.x + a.x * i2 * w + b.x * j * w, v.y + a.y * i2 * w + b.y * j * w, v.z + a.z * i2 * w + b.z * j * w)
        nor.push(out.x, out.y, out.z); uv.push((i2 + 1) / 2, (j + 1) / 2)
        const k = .72 + .3 * Math.max(0, Math.min(1, out.y * .5 + .6)); color.push(k * (.98), k, k * 1.02)
      }
      idx.push(base, base + 1, base + 2, base, base + 2, base + 3)
    }
  }
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3))
  g.setAttribute('uv', new T.Float32BufferAttribute(uv, 2)); g.setAttribute('color', new T.Float32BufferAttribute(color, 3)); g.setIndex(idx)
  return g
}
function trunk(h, r0, pine) {
  const g = new T.CylinderGeometry(r0 * .45, r0, h, 7, 4), P = g.attributes.position
  for (let i = 0; i < P.count; i++) { const y = P.getY(i) / h + .5; P.setX(i, P.getX(i) + (pine ? 0 : sin(y * 3) * .16)); if (y < .1) { P.setX(i, P.getX(i) * 1.5); P.setZ(i, P.getZ(i) * 1.5) } P.setY(i, (y) * h - .3) }
  g.computeVertexNormals(); return g
}

const lists = { broad: [], pine: [] }
export function tree(x, z, color, size = 1) { lists.broad.push([x, z, color, size * R.range(.85, 1.3)]); block(x, z, .36, .36, 4) }
export function pine(x, z, color, size = 1) { lists.pine.push([x, z, color, size * R.range(.8, 1.35)]); block(x, z, .34, .34, 4) }

const near = (x, z, list, r) => list.some(a => hypot(x - a[a.length - 2], z - a[a.length - 1]) < r)
function free(x, z, gap) {
  return road(x, z) > gap && !blocked(x, z, 2) && !camps.some(c => hypot(x - c.x, z - c.z) < c.r + 5) && !stops.some(([a, b]) => hypot(x - a, z - b) < 24) && !inCity(x, z, 7)
    && !peaks.some(k => hypot(x - k.x, z - k.z) < k.flat + 5) && !shrines.some(k => hypot(x - k[1] - 3, z - k[2]) < 5) && !near(x, z, chests, 3)
}

export function buildFlora() {
  const greens = ['#6f9b46', '#82aa4b', '#5b8a48', '#93b052'], pinks = ['#e7a3ad', '#efb9bf', '#d98a9b'], autumn = ['#d0843a', '#c2622f', '#dba545', '#b9512f'], rocks = [], bushes = []
  cityTrees.forEach(([x, z], i) => tree(x, z, i % 3 ? R.pick(pinks) : R.pick(greens), .78))
  const wild = RADIUS - 14
  for (let n = 0; n < 7200; n++) {
    const x = R.range(-wild, wild), z = R.range(-wild, wild), r = hypot(x, z), h = height(x, z); if (r > wild || h < WATER + .5 || !free(x, z, 5)) continue
    // skogar och gläntor i stället för jämnt utspridda träd
    const thick = noise(x * .013 + 11, z * .013); if (n % 11 && thick < .34 + R() * .22) { if (thick < .3 && n % 6 === 0) bushes.push([x, z, R.range(.6, 1.2), R.pick(greens)]); continue }
    if (n % 13 === 0 || h > 44) { rocks.push([x, z, R.range(1.4, 4.8), h > 47 ? '#c6cfd8' : '#83808c']); block(x, z, 1.5, 1.5, 2.4) }
    else if (hypot(x - peaks[3].x, z - peaks[3].z) < 74) { if (n % 3 === 0) rocks.push([x, z, R.range(.8, 3), '#4b4158']) }
    else if (x > 100 && z > 120 && r > 210) tree(x, z, R.pick(autumn), 1.15)
    else if (h > 20 || x < -90 && r > 190 || thick > .66) pine(x, z, h > 32 ? '#a9bfc0' : R.pick(['#3c6b57', '#4a7a55', '#345f58']), 1.12)
    else tree(x, z, R.pick(x > 80 && z < -50 || R() < .05 ? pinks : greens), 1.12)
    if (n % 4 === 0) bushes.push([x + R.range(-3, 3), z + R.range(-3, 3), R.range(.6, 1.3), x > 100 && z > 120 ? R.pick(autumn) : R.pick(greens)])
  }
  for (let n = 0; n < 700; n++) { const x = R.range(-wild, wild), z = R.range(-wild, wild); if (hypot(x, z) < wild && free(x, z, 3.5)) rocks.push([x, z, R.range(.35, 1.4), '#8d8a90']) }

  const far = []
  const instance = (geo, mat, items, set, shadow = true) => {
    // delas i rutor så att det som är bakom kameran inte ritas
    const cells = new Map()
    items.forEach(it => { const k = Math.floor(it[0] / 95) + ',' + Math.floor(it[1] / 95); cells.has(k) ? cells.get(k).push(it) : cells.set(k, [it]) })
    for (const list of cells.values()) {
      const mesh = new T.InstancedMesh(geo, mat, list.length)
      list.forEach((it, i) => { set(it); mesh.setMatrixAt(i, m); mesh.setColorAt(i, col) })
      mesh.castShadow = !!shadow; mesh.receiveShadow = true; mesh.computeBoundingSphere(); G.scene.add(mesh); far.push([mesh, mesh.boundingSphere.center, shadow === 'small' ? 95 : 330])
    }
  }
  const at = (x, z, sx, sy = sx, ry = R() * TAU, dy = 0, rx = 0) => m.compose(p.set(x, height(x, z) + dy, z), q.setFromEuler(e.set(rx, ry, 0)), s.set(sx, sy, sx))
  const bark = toon({}, {}), leaf = kind => toon({ map: leafTexture(kind), alphaTest: .5, side: T.DoubleSide, vertexColors: true }, { wind: .018 })
  const broad = crown([[0, 4.5, 0, 1.75], [1.25, 3.8, .3, 1.25], [-1.1, 3.9, -.5, 1.3], [.2, 3.7, -1.25, 1.15], [-.3, 3.6, 1.2, 1.15]], 96, .74)
  const fir = crown([[0, 1.9, 0, 1.75], [0, 3.1, 0, 1.4], [0, 4.3, 0, 1.02], [0, 5.35, 0, .62], [0, 6.1, 0, .26]], 118, .62, true)
  for (const [k, crownGeo, trunkGeo, wood] of [['broad', broad, trunk(3.9, .33), '#6d4a3f'], ['pine', fir, trunk(5.6, .3, true), '#5b4138']]) {
    const ry = lists[k].map(() => R() * TAU), items = lists[k].map((a, i) => [...a, ry[i]])
    instance(trunkGeo, bark, items, ([x, z, , sc, r]) => { at(x, z, sc, sc, r); col.set(wood) })
    instance(crownGeo, leaf(k), items, ([x, z, c, sc, r]) => { at(x, z, sc, sc, r); col.set(c).offsetHSL((R() - .5) * .03, 0, (R() - .5) * .05) })
  }
  const rock = new T.IcosahedronGeometry(1, 1), P = rock.attributes.position
  for (let i = 0; i < P.count; i++) { const x = P.getX(i), y = P.getY(i), z = P.getZ(i), k = 1 + .22 * sin(x * 5 + z * 3) * cos(y * 4); P.setXYZ(i, x * k, y * k * .72, z * k) }
  rock.computeVertexNormals()
  const bush = crown([[0, .55, 0, .8], [.6, .4, .2, .55], [-.5, .45, -.3, .6]], 34, .42); instance(bush, leaf('broad'), bushes.filter(([x, z]) => free(x, z, 3)), ([x, z, sc, c]) => { at(x, z, sc, sc); col.set(c).offsetHSL(0, 0, (R() - .5) * .06) }, 'small')
  instance(rock, bark, rocks, ([x, z, sc, c]) => { at(x, z, sc, sc, R() * TAU, sc * .12, (R() - .5) * .5); col.set(c) })
  const grass = buildGrass(); let t = 0
  return points => { grass(points); if (++t % 12 === 1) for (const [m, c, d] of far) m.visible = points.some(p => hypot(c.x - p.x, c.z - p.z) < d) }
}

function buildGrass() {
  const blade = (n, w, h) => {
    const pos = [], nor = [], color = [], idx = [], r = rng(3)
    for (let i = 0; i < n; i++) {
      const a = r() * TAU, d = r() * .42, x = cos(a) * d, z = sin(a) * d, f = r() * PI, k = h * (.6 + r() * .6), lean = (r() - .5) * .35, b = pos.length / 3
      pos.push(x - cos(f) * w, 0, z - sin(f) * w, x + cos(f) * w, 0, z + sin(f) * w, x + lean * .4 + cos(f) * w * .55, k * .55, z + lean * .4 + sin(f) * w * .55, x + lean * .4 - cos(f) * w * .55, k * .55, z + lean * .4 - sin(f) * w * .55, x + lean, k, z + lean)
      for (let j = 0; j < 5; j++) { nor.push(0, 1, 0); const c = [.92, .92, 1.08, 1.08, 1.24][j]; color.push(c, c, c * .96) }
      idx.push(b, b + 1, b + 2, b, b + 2, b + 3, b + 3, b + 2, b + 4)
    }
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3)); g.setAttribute('color', new T.Float32BufferAttribute(color, 3)); g.setIndex(idx); return g
  }
  const flower = new T.CircleGeometry(.055, 6).rotateX(-PI / 2 + .7).translate(0, .4, 0)
  const grassGeo = blade(9, .035, .5), mat = toon({ vertexColors: true, side: T.DoubleSide }, { wind: .16, grass: true }), petal = toon({ side: T.DoubleSide }, { wind: .16, grass: true })
  const SIZE = 24, chunks = new Map(), REACH = 62
  const make = (i, j) => {
    const r = rng(((i + 50) * 4111 + (j + 50) * 97) % 2147483 + 11), items = [], fl = []
    for (let k = 0; k < 640; k++) {
      const x = (i + r()) * SIZE, z = (j + r()) * SIZE, rr = hypot(x, z)
      if (rr > RADIUS - 12 || road(x, z) < 3.4) continue
      if (inCity(x, z, 3)) { if (r() < .45 || z < -92 || hallAt(x, z) || street(x, z) < .9 || hypot(x - ARENA.x, z - ARENA.z) < ARENA.r + 3 || abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b) continue }
      const h = height(x, z); if (h > 34 || h < WATER + .55 || camps.some(c => hypot(x - c.x, z - c.z) < c.r) || stops.some(([a, b]) => hypot(x - a, z - b) < 10) || hypot(x - peaks[3].x, z - peaks[3].z) < 66) continue
      const t = r(), sc = .75 + r() * .8
      if (blocked(x, z, -.1)) continue
      items.push([x, h - .04, z, sc, t]); if (t < .035) fl.push([x, h, z, sc, r()])
    }
    const g = new T.Group()
    if (items.length) {
      const im = new T.InstancedMesh(grassGeo, mat, items.length)
      items.forEach(([x, y, z, sc, t], n) => { m.compose(p.set(x, y, z), q.setFromEuler(e.set(0, t * TAU * 7, 0)), s.set(sc, sc, sc)); im.setMatrixAt(n, m); im.setColorAt(n, col.copy(groundColor(x, z, y)).multiplyScalar(1.0 + t * .12)) })
      im.receiveShadow = true; im.computeBoundingSphere(); g.add(im)
    }
    if (fl.length) {
      const fm = new T.InstancedMesh(flower, petal, fl.length * 3)
      fl.forEach(([x, y, z, sc, t], n) => { for (let k = 0; k < 3; k++) { m.compose(p.set(x + sin(k * 2.4) * .3, y, z + cos(k * 2.4) * .3), q.setFromEuler(e.set(0, k, 0)), s.set(sc * 1.2, sc * (1 + k * .14), sc * 1.2)); fm.setMatrixAt(n * 3 + k, m); fm.setColorAt(n * 3 + k, col.set(['#f5ecd6', '#e8b44c', '#dd7f86', '#a99bd0'][Math.floor(t * 4)])) } })
      fm.computeBoundingSphere(); g.add(fm)
    }
    return g
  }
  // Gräset växer fram kring spelaren, högst två rutor per bild
  const around = P => {
    const ci = Math.floor(P.x / SIZE), cj = Math.floor(P.z / SIZE), n = Math.ceil(REACH / SIZE)
    let budget = G.time < .2 ? 99 : 1
    for (let i = ci - n; i <= ci + n; i++) for (let j = cj - n; j <= cj + n; j++) {
      const d = hypot((i + .5) * SIZE - P.x, (j + .5) * SIZE - P.z); if (d > REACH + 12) continue
      const k = i + ',' + j; let c = chunks.get(k)
      if (!c) { if (budget-- <= 0) continue; c = { g: make(i, j), i, j }; chunks.set(k, c); G.scene.add(c.g) }
    }
  }
  return points => {
    points.forEach(around)
    for (const [k, c] of chunks) {
      const d = Math.min(...points.map(P => hypot((c.i + .5) * SIZE - P.x, (c.j + .5) * SIZE - P.z)))
      c.g.visible = d < REACH + 12 && G.quality.grass
      if (d > 170) { G.scene.remove(c.g); c.g.children.forEach(o => o.dispose()); chunks.delete(k) }
    }
  }
}
