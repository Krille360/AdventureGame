/** Träd, gräs och blommor. */
import * as T from 'three'
import { G } from '../core/game.js'
import { toon } from '../gfx/toon.js'
import { crown, leafTexture, trunk } from '../gfx/leaves.js'
import { bare, height as floorAt, soil as height, road, block, blocked, peaks, shrines, chests, inCity, street, shore, shape, biome, frontier, WATER, YARD, ARENA, CITY, hallAt, MARKET, PARK } from './map.js'
import { cityTrees } from './town.js'
import { groundColor, seatPaving, paved } from './ground.js'
import { stream, KEY } from './stream.js'
import { rng, sin, cos, PI, TAU, hypot, abs, noise } from '../core/math.js'

const col = new T.Color(), m = new T.Matrix4(), q = new T.Quaternion(), e = new T.Euler(), s = new T.Vector3(), p = new T.Vector3()

const near = (x, z, list, r) => list.some(a => abs(x - a[a.length - 2]) < r && hypot(x - a[a.length - 2], z - a[a.length - 1]) < r)
function free(x, z, gap) {
  if (road(x, z) <= gap || inCity(x, z, 7) || blocked(x, z, 2)) return false
  for (const f of shape(x, z).flats) { const l = hypot(x - f.x, z - f.z); if (f.camp ? l < f.r + 3 : f.stop ? l < 24 : l < f.r + 13) return false }
  return !peaks.some(k => hypot(x - k.x, z - k.z) < k.flat + 5) && !shrines.some(k => abs(x - k[1] - 3) < 5 && abs(z - k[2]) < 5) && !near(x, z, chests, 3)
}

const greens = ['#6f9b46', '#82aa4b', '#5b8a48', '#93b052'], pinks = ['#e7a3ad', '#efb9bf', '#d98a9b'], amber = ['#d0843a', '#c2622f', '#dba545', '#b9512f'], firs = ['#3c6b57', '#4a7a55', '#345f58'], frost = ['#a9c4c4', '#c5d8d8', '#8fb0b4'], silver = ['#7fc4ae', '#a8d8c0', '#5fae9c', '#8fd0c4', '#dccb86'], olive = ['#9a9a3f', '#b0a24a', '#7f8a3a', '#a8883c'], heather = ['#9a78ac', '#b18fbd', '#87905c']
/** Vilka träd som växer var. dense = hur mycket skog, tree = [sort, färger, storlek] med vikt. */
const wood = {
  meadow: { dense: .5, trees: [['broad', greens, 1.12, 8], ['pine', firs, 1.1, 2]], bush: greens },
  mint: { dense: .52, trees: [['broad', pinks, 1.12, 6], ['broad', greens, 1.1, 2]], bush: greens },
  autumn: { dense: .55, trees: [['broad', amber, 1.15, 9], ['pine', firs, 1.1, 1]], bush: amber },
  deep: { dense: .68, trees: [['pine', firs, 1.25, 8], ['broad', greens, 1.2, 2]], bush: greens },
  wheat: { dense: .2, trees: [['broad', amber, 1, 2], ['broad', greens, 1.1, 3]], bush: ['#c9a84f', '#b8963f'] },
  snow: { dense: .5, trees: [['pine', frost, 1.2, 9], ['pine', firs, 1.2, 2]], bush: frost },
  elven: { dense: .62, trees: [['silver', silver, 1.15, 8], ['broad', ['#8fd0bd', '#b9e0c8'], 1, 2]], bush: ['#8fd0bd', '#6fb09c'], glow: true },
  savanna: { dense: .26, trees: [['acacia', olive, 1.1, 9]], bush: olive, stone: '#a8653f' },
  coast: { dense: .24, trees: [['pine', ['#5f7a5c', '#6c8264'], .82, 6], ['broad', ['#8a9a5a'], .75, 1]], bush: heather, stone: '#8f959e' },
}
const SIZE = 96, sown = new Map(), orchard = new Map()
/** Slumpar fram växtligheten i en ruta. Samma ruta blir alltid likadan. */
function* sow(i, j) {
  const k0 = KEY(i, j); if (sown.has(k0)) return sown.get(k0)
  const r = rng((((i + 60) * 7919 + (j + 60) * 104729) % 2147483) + 17), L = { broad: [], pine: [], silver: [], acacia: [], bush: [], rock: [], shroom: [] }, X = () => (i + r()) * SIZE, Z = () => (j + r()) * SIZE
  /** En sten. Allt som når en till knäna går att gå på, resten stoppar en. */
  const stone = (x, z, a, c) => { L.rock.push([x, z, a, c, r()]); if (a > .6) block(x, z, a * 1.0, a * 1.0, a).round = true }
  const plant = (kind, x, z, c, size) => { const e = [x, z, c, size * r.range(.84, 1.32), r() * TAU]; e.block = block(x, z, kind === 'silver' ? .5 : .36, kind === 'silver' ? .5 : .36, 4); e.kind = kind; L[kind].push(e) }
  for (const [x, z, n] of orchard.get(k0) ?? []) plant('broad', x, z, n % 3 ? r.pick(pinks) : r.pick(greens), .78)
  if (shore((i + .5) * SIZE, (j + .5) * SIZE) < -90) { sown.set(k0, L); return L }
  for (let n = 0; n < 76; n++) {
    if (n % 16 === 15) yield
    const x = X(), z = Z(), h = height(x, z); if (h < WATER + .5 || shore(x, z) < 12 || !free(x, z, 5)) continue
    const b = biome(x, z), W = wood[b], thick = noise(x * .013 + 11, z * .013), limit = .84 - W.dense
    if (hypot(x - peaks[3].x, z - peaks[3].z) < 74) { if (n % 3 === 0) stone(x, z, r.range(.8, 3), '#4b4158'); continue }
    // skogar och gläntor i stället för jämnt utspridda träd. Gränserna hålls glesa.
    if (n % 11 && thick < limit + r() * .22 || frontier(x, z) < 9) { if (n % (b === 'coast' ? 2 : 5) === 0) L.bush.push([x, z, r.range(.6, 1.2), r.pick(W.bush), r()]); continue }
    if (n % 13 === 0 || h > 44) { stone(x, z, r.range(1.4, 4.8), h > 47 ? '#c6cfd8' : W.stone ?? '#83808c'); continue }
    if (h > 20) plant('pine', x, z, h > 32 ? '#a9bfc0' : r.pick(firs), 1.12)
    else { let t = r() * W.trees.reduce((a, q) => a + q[3], 0), q = W.trees[0]; for (const o of W.trees) { if ((t -= o[3]) < 0) { q = o; break } } plant(q[0], x, z, r.pick(q[1]), q[2]) }
    if (n % 4 === 0) L.bush.push([x + r.range(-3, 3), z + r.range(-3, 3), r.range(.6, 1.3), r.pick(W.bush), r()])
    if (W.glow && n % 2 === 0) for (let k = 0; k < 3; k++) L.shroom.push([x + r.range(-2.4, 2.4), z + r.range(-2.4, 2.4), r.range(.5, 1.5), r.pick(['#8fe6e0', '#b9a6ff', '#ffd8f0']), r()])
  }
  for (let n = 0; n < 7; n++) { const x = X(), z = Z(); if (shore(x, z) > 6 && free(x, z, 3.5)) stone(x, z, r.range(.35, 1.4), wood[biome(x, z)].stone ?? '#8d8a90') }
  L.bush = L.bush.filter(([x, z]) => free(x, z, 3)); sown.set(k0, L); return L
}

/** Växter inom räckhåll. kinds = t.ex. ['broad', 'pine']. */
export const TREES = ['broad', 'pine', 'silver', 'acacia']
export function growing(p, r, kinds) { let best = null, d = r; const i0 = Math.floor(p.x / SIZE), j0 = Math.floor(p.z / SIZE); for (let i = i0 - 1; i <= i0 + 1; i++) for (let j = j0 - 1; j <= j0 + 1; j++) { const L = sown.get(KEY(i, j)); if (L) for (const k of kinds) for (let n = 0; n < L[k].length; n++) { const e = L[k][n]; if (e.gone) continue; const l = hypot(e[0] - p.x, e[1] - p.z) - (k === 'rock' ? e[2] * .8 : 0); if (l < d) { d = l; best = { e, kind: k, n, key: KEY(i, j), x: e[0], z: e[1], d: l } } } } return best }
const parts = {}
/** Trädet försvinner ur skogen. Formen lämnas tillbaka så att den kan falla på riktigt. */
export function fell(t) { t.e.gone = true; if (t.e.block) t.e.block.open = true; for (const [q] of live.get(t.key) ?? []) if (q.userData.kind === t.kind) { q.setMatrixAt(t.n, m.makeScale(0, 0, 0)); q.instanceMatrix.needsUpdate = true } return { parts: parts[t.kind], size: t.e[3], turn: t.e[4], color: t.e[2] } }
/** Och växer upp igen efter några dagar. */
export function regrow(t) { t.e.gone = false; if (t.e.block) t.e.block.open = false; for (const [q] of live.get(t.key) ?? []) if (q.userData.kind === t.kind) { m.compose(p.set(t.x, height(t.x, t.z), t.z), q2.setFromEuler(e.set(0, t.e[4], 0)), s.set(t.e[3], t.e[3], t.e[3])); q.setMatrixAt(t.n, m); q.instanceMatrix.needsUpdate = true } }
const live = new Map(), q2 = new T.Quaternion()

export function buildFlora() {
  cityTrees.forEach(([x, z], n) => { const k = KEY(Math.floor(x / SIZE), Math.floor(z / SIZE)); orchard.has(k) ? orchard.get(k).push([x, z, n]) : orchard.set(k, [[x, z, n]]) })
  const bark = toon({}, {}), leaf = kind => toon({ map: leafTexture(kind), alphaTest: .5, side: T.DoubleSide, vertexColors: true }, { wind: .018 })
  const broadLeaf = leaf('broad'), pineLeaf = leaf('pine')
  const at = (x, z, sx, ry, dy = 0, rx = 0) => m.compose(p.set(x, height(x, z) + dy, z), q.setFromEuler(e.set(rx, ry, 0)), s.set(sx, sx, sx))
  const rock = new T.IcosahedronGeometry(1, 1), P = rock.attributes.position
  for (let i = 0; i < P.count; i++) { const x = P.getX(i), y = P.getY(i), z = P.getZ(i), k = 1 + .22 * sin(x * 5 + z * 3) * cos(y * 4); P.setXYZ(i, x * k, y * k * .72, z * k) }
  rock.computeVertexNormals()
  const umbrella = crown([[0, 4.9, 0, 1.9], [1.7, 4.6, .4, 1.3], [-1.6, 4.7, -.5, 1.4], [.3, 4.6, -1.6, 1.2], [-.4, 4.7, 1.6, 1.2]], 84, .72); { const Q = umbrella.attributes.position; for (let i = 0; i < Q.count; i++) Q.setY(i, 4.8 + (Q.getY(i) - 4.8) * .42) }
  const stem = new T.CylinderGeometry(.05, .08, .42, 6).translate(0, .2, 0), cap = new T.SphereGeometry(.24, 9, 5, 0, TAU, 0, PI / 2).scale(1, .75, 1).translate(0, .38, 0)
  const kinds = {
    broad: [[trunk(3.9, .33), bark, '#6d4a3f'], [crown([[0, 4.5, 0, 1.75], [1.25, 3.8, .3, 1.25], [-1.1, 3.9, -.5, 1.3], [.2, 3.7, -1.25, 1.15], [-.3, 3.6, 1.2, 1.15]], 96, .74), broadLeaf]],
    pine: [[trunk(5.6, .3, true), bark, '#5b4138'], [crown([[0, 1.9, 0, 1.75], [0, 3.1, 0, 1.4], [0, 4.3, 0, 1.02], [0, 5.35, 0, .62], [0, 6.1, 0, .26]], 118, .62, true), pineLeaf]],
    // alvernas silverträd: höga, ljusa stammar och kronan i våningar
    silver: [[trunk(9, .42), bark, '#d8d3d6'], [crown([[0, 9.1, 0, 1.7], [1.7, 7.6, .5, 1.45], [-1.6, 7.9, -.6, 1.5], [.4, 6.9, -1.8, 1.35], [-.5, 6.6, 1.7, 1.3], [1, 5.4, 1, .8]], 128, .82), broadLeaf]],
    acacia: [[trunk(4.8, .3), bark, '#7a5540'], [umbrella, broadLeaf]],
    bush: [[crown([[0, .55, 0, .8], [.6, .4, .2, .55], [-.5, .45, -.3, .6]], 34, .42), broadLeaf]], rock: [[rock, bark]],
    shroom: [[stem, bark, '#e6e2ea'], [cap, toon({}, { lit: true })]],
  }
  Object.assign(parts, kinds); const small = { bush: 175, shroom: 95 }
  stream({ size: SIZE, near: 385, far: 480,
    *build(i, j) {
      const L = yield* sow(i, j), out = []
      for (const kind in kinds) { const list = L[kind]; if (!list.length) continue
        for (const [geo, mat, solid] of kinds[kind]) {
          const mesh = new T.InstancedMesh(geo, mat, list.length)
          list.forEach(([x, z, a, b, c], n) => { if (kind === 'rock') { at(x, z, a, c * TAU, a * .12, (c - .5) * .5); col.set(b) } else if (kind === 'bush' || kind === 'shroom') { at(x, z, a, c * TAU); solid ? col.set(solid) : col.set(b).offsetHSL(0, 0, (c - .5) * .06) } else { at(x, z, b, c); solid ? col.set(solid) : col.set(a).offsetHSL((c / TAU - .5) * .03, 0, (c * 7 % 1 - .5) * .05) } if (list[n].gone) m.makeScale(0, 0, 0); mesh.setMatrixAt(n, m); mesh.setColorAt(n, col) }); mesh.userData.kind = kind
          mesh.castShadow = kind !== 'shroom'; mesh.receiveShadow = true; mesh.computeBoundingSphere(); G.scene.add(mesh); out.push([mesh, small[kind] ?? 400])
        }
        yield
      }
      live.set(KEY(i, j), out); out.key = KEY(i, j); return out
    },
    drop(L) { live.delete(L.key); for (const [q] of L) { G.scene.remove(q); q.dispose() } },
    show(L, d) { for (const [q, r] of L) q.visible = d < r },
  })
  return buildGrass()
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
  const CELL = 24, REACH = 66, ring = [[0, 0], [.6, 0], [-.6, 0], [0, .6], [0, -.6]]
  /** Ligger det sten, brädor eller golv under tuvan? Hela tuvan prövas, så att stråna inte lutar in över kanten. */
  const floored = (x, z, flats) => { const laid = inCity(x, z, 6) || flats.some(f => f.seat); return ring.some(([a, b]) => { const X = x + a, Z = z + b, h = height(X, Z); if (floorAt(X, Z) > h + .02 || hallAt(X, Z)) return true; if (!laid) return false; groundColor(X, Z, h); return paved || flats.some(f => f.seat && seatPaving(f.seat, X, Z)) }) }
  stream({ size: CELL, near: REACH + 10, far: 150,
    *build(i, j) {
      const r = rng(((i + 90) * 4111 + (j + 90) * 97) % 2147483 + 11), items = [], fl = [], g = new T.Group()
      for (let k = 0; k < 640; k++) {
        if (k % 80 === 79) yield
        const x = (i + r()) * CELL, z = (j + r()) * CELL; if (road(x, z) < 3.4 || shore(x, z) < 12) continue
        if (inCity(x, z, 3)) { if (r() < .45 || z < CITY.z0 && abs(x) < 64 || hallAt(x, z) || street(x, z) < .9 || hypot(x - MARKET.x, z - MARKET.z) < MARKET.r + .5 || hypot(x - PARK.x, (z - PARK.z) * 1.15) < 7 || hypot(x - ARENA.x, z - ARENA.z) < ARENA.r + 3 || abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b) continue }
        const h = height(x, z); if (h > 34 || h < WATER + .55 || hypot(x - peaks[3].x, z - peaks[3].z) < 66) continue
        if (shape(x, z).flats.some(f => { const l = hypot(x - f.x, z - f.z); return bare.some(b => abs(b.x - x) < b.r && abs(b.z - z) < b.r) || f.camp ? l < (f.camp ? f.camp.r : 99) : f.stop ? l < 10 : seatPaving(f.seat, x, z) || l < f.seat.r && hallAt(x, z) || l < f.seat.r && r() < .5 })) continue
        const t = r(), b = biome(x, z); if (b === 'snow' && t > .3 || blocked(x, z, .15) || floored(x, z, shape(x, z).flats)) continue
        const sc = (.75 + r() * .8) * (b === 'wheat' ? 1.55 : b === 'savanna' ? 1.4 : 1); items.push([x, h - .04, z, sc, t]); if (t < (b === 'elven' ? .09 : .035)) fl.push([x, h, z, sc, r(), b])
      }
      if (items.length) {
        const im = new T.InstancedMesh(grassGeo, mat, items.length)
        for (let n = 0; n < items.length; n++) { const [x, y, z, sc, t] = items[n]; m.compose(p.set(x, y, z), q.setFromEuler(e.set(0, t * TAU * 7, 0)), s.set(sc, sc, sc)); im.setMatrixAt(n, m); im.setColorAt(n, col.copy(groundColor(x, z, y)).multiplyScalar(1.0 + t * .12)); if (n % 90 === 89) yield }
        im.receiveShadow = true; im.computeBoundingSphere(); g.add(im)
      }
      if (fl.length) {
        const fm = new T.InstancedMesh(flower, petal, fl.length * 3)
        fl.forEach(([x, y, z, sc, t, b], n) => { for (let k = 0; k < 3; k++) { m.compose(p.set(x + sin(k * 2.4) * .3, y, z + cos(k * 2.4) * .3), q.setFromEuler(e.set(0, k, 0)), s.set(sc * 1.2, sc * (1 + k * .14), sc * 1.2)); fm.setMatrixAt(n * 3 + k, m); fm.setColorAt(n * 3 + k, col.set((b === 'elven' ? ['#d8f5ff', '#b9a6ff', '#8fe6e0', '#fff'] : b === 'coast' ? ['#b18fbd', '#9a78ac', '#efe6f4', '#e8b44c'] : ['#f5ecd6', '#e8b44c', '#dd7f86', '#a99bd0'])[Math.floor(t * 4)])) } })
        fm.computeBoundingSphere(); g.add(fm)
      }
      G.scene.add(g); return g
    },
    drop(g) { G.scene.remove(g); g.children.forEach(o => o.dispose()) },
    show(g, d) { g.visible = d < REACH + 12 && G.quality.grass },
  })
}
