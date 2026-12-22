/** Ljusstad, borgen, byarna och fiendelägren. */
import * as T from 'three'
import { G } from '../core/game.js'
import { shapes, sheet } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { height, block, stops, camps, peaks, road } from './map.js'
import { rng, sin, cos, PI, TAU } from '../core/math.js'

const R = rng(76546), batches = {}, o = new T.Object3D(), col = new T.Color()
export const mills = [], fires = [], banners = []
const gold = '#d9a441', ink = '#2f2a3d', wood = '#6b4538', cream = '#efdfc0', red = '#a93a3f', blue = '#35507f', stone = '#d3c8b8'

/** Lägger en form i en gemensam bunt som ritas i ett svep. */
function part(k, c, x, y, z, w, h, d, rx = 0, ry = 0, rz = 0) {
  o.position.set(x, y, z); o.rotation.set(rx, ry, rz); o.scale.set(w, h, d); o.updateMatrix();
  (batches[k] ??= []).push([o.matrix.clone(), c])
}
const box = (...a) => part('box', ...a)

const cloth = toon({ side: T.DoubleSide }, { wind: .05 })
function banner(x, y, z, c, scale = 1) {
  part('cyl', wood, x, y + 2 * scale, z, .12, 4 * scale, .12); part('gem', gold, x, y + 4.15 * scale, z, .3, .5, .3)
  const g = sheet([[0, 0, 0], [1.2, -.05, 0], [1.15, -1.35, 0], [.6, -1.05, 0], [.04, -1.4, 0]], [[0, 4, 3], [0, 3, 1], [1, 3, 2]])
  const m = new T.Mesh(g, cloth.clone()); m.material.onBeforeCompile = cloth.onBeforeCompile; m.material.customProgramCacheKey = cloth.customProgramCacheKey
  m.material.color.set(c); m.position.set(x + .05, y + 3.95 * scale, z); m.scale.setScalar(scale); m.castShadow = true; G.scene.add(m); banners.push(m)
}
function tower(x, z, w, h, y = height(x, z)) {
  part('cyl', stone, x, y + h / 2, z, w, h, w)
  for (const l of [1, h * .64, h - .2]) part('cyl', '#a3968a', x, y + l, z, w * 1.08, .4, w * 1.08)
  for (let i = 0; i < 8; i++) { const a = i * PI / 4; box('#3b465f', x + sin(a) * w * .49, y + h * .78, z + cos(a) * w * .49, .6, 1.8, .3, 0, a) }
  for (let i = 0; i < 9; i++) { const a = R() * TAU, t = R(); box('#c0b4a3', x + sin(a) * w * .492, y + 1.5 + t * (h - 3), z + cos(a) * w * .492, .9, .42, .12, 0, a) }
  part('cone', blue, x, y + h + w * .81, z, w * 1.32, w * 1.7, w * 1.32); part('cyl', gold, x, y + h + .05, z, w * 1.2, .22, w * 1.2)
  banner(x, y + h + w * 1.6, z, red); block(x, z, w * .48, w * .48, h)
}
function castle() {
  for (const i of [-1, 1]) {
    for (const j of [7, 20]) tower(i * j, -58, j === 7 ? 7 : 5, j === 7 ? 21 : 15, 1)
    tower(i * 10, -72, 8, 27, 1)
    box(stone, i * 11, 6, -59, 18, 11, 3); block(i * 11, -59, 9, 1.5, 12)
    for (let j = 3; j <= 20; j += 2) box('#dccfb9', i * j, 12, -59, 1.3, 1.6, 3)
    for (let k = 0; k < 26; k++) box(R() > .5 ? '#c3b7a5' : '#ddd2c0', i * (3 + R() * 16), 1.5 + R() * 9, -57.46, 1.1, .5, .1)
    tower(7 * i, -34, 4, 8); banner(4 * i, 0, -32, red)
  }
  tower(0, -78, 11, 34, 2); box(cream, 0, 10, -70, 18, 20, 7); block(0, -70, 9, 3.5, 22)
  box('#c5b596', 0, 10, -58.8, 6, 4, 3); box(red, 0, 10, -57, 2, 3, .12); box(gold, 0, 10, -56.9, 1, 1, .16, 0, 0, .785)
}
function house(x, z, w = 7, h = 5, guild = false) {
  const y = height(x, z), roof = guild ? blue : R.pick(['#9c463d', '#3d6c70', '#ab6140']), side = Math.sign(x), front = x - side * w * .5, wall = R.pick([cream, '#e8d3b4', '#e6dccb'])
  box('#9b9088', x, y + .25, z, w + .3, .9, w + .3); box(wall, x, y + h / 2, z, w, h, w); block(x, z, w / 2, w / 2, h + 2)
  for (const yy of [h * .55, h]) box(wood, x, y + yy, z, w + .24, .24, w + .24)
  for (const a of [-1, 1]) for (const b of [-1, 1]) box(wood, x + a * w * .49, y + h / 2, z + b * w * .49, .28, h, .28)
  for (const a of [-1, 1]) {
    box(roof, x, y + h + 1, z + a * w * .27, w + 1.6, .42, w * .68, a * .52)
    // takpannor i ojämna rader
    for (let r = 0; r < 4; r++) for (let k = 0; k < 7; k++) { const t = r / 4 - .4, c = col.set(roof).offsetHSL(0, 0, (R() - .5) * .08).getStyle(); box(c, x + (k - 3) * (w + 1.4) / 7, y + h + 1.24 - t * w * .33, z + a * (w * .27 + t * w * .57), (w + 1.2) / 7 - .06, .14, w * .17, a * .56 + (R() - .5) * .05) }
    for (const off of [-.26, .26]) {
      const xx = x + w * off, zz = z + a * (w * .5 + .1)
      box(wood, xx, y + h * .76, zz, 1.4, 1.5, .15); box('#f0c274', xx, y + h * .76, zz + a * .09, 1.08, 1.2, .1); box(wood, xx, y + h * .76, zz + a * .16, .1, 1.3, .07); box(wood, xx, y + h * .76, zz + a * .16, 1.1, .1, .07)
      box(wood, xx, y + h * .76 - .95, zz + a * .2, 1.5, .3, .4); for (let k = -1; k < 2; k++) part('ball', R.pick(['#d9737c', '#e8b44c', '#7fa356']), xx + k * .42, y + h * .76 - .68, zz + a * .22, .4, .36, .36)
    }
    box(wood, front - side * .13, y + 1.8, z + a * w * .31, .22, 1.55, 1.45); box('#f0c274', front - side * .24, y + 1.8, z + a * w * .31, .08, 1.27, 1.18)
  }
  for (let j = 0; j < 9; j++) box(wall, x, y + h + j * .23, z, w, .3, w - j * w / 9)
  box(wood, front, y + 1.5, z, .43, 3, 2); box('#8a5842', front - side * .25, y + 1.39, z, .14, 2.78, 1.64); part('ball', gold, front - side * .36, y + 1.4, z + .55, .14, .14, .14)
  box('#8e837c', x + 1, y + h + 2, z - 1.6, 1, 3, 1); box('#5b4a48', x + 1, y + h + 3.5, z - 1.6, 1.3, .32, 1.3)
  if (guild) {
    for (const i of [-1, 1]) box(red, front + .3, y + 4.3, z + i * 3, .13, 3.6, 1.4)
    box(wood, front + .24, y + 4.4, z, .3, 1.9, 3.2); for (const i of [-1, 1]) box(gold, front + .44, y + 4.4, z, .15, 2, .19, i * .7)
    banner(front + .72, y, z + 4, red)
  }
}
function mill(x, z) {
  const y = height(x, z)
  part('bell', cream, x, y + 5, z, 6, 10, 6); part('cone', red, x, y + 11.5, z, 6, 4, 6); block(x, z, 3, 3, 12)
  const g = new T.Group(); g.position.set(x, y + 8, z + 3.2); G.scene.add(g); mills.push(g)
  const w = toon({ color: wood }), c = toon({ color: cream })
  for (let i = 0; i < 4; i++) {
    const arm = new T.Group(); arm.rotation.z = PI / 2 * i; g.add(arm)
    const add = (mat, x, y, z, sx, sy, sz) => { const m = new T.Mesh(shapes.box, mat); m.position.set(x, y, z); m.scale.set(sx, sy, sz); m.castShadow = true; arm.add(m) }
    add(w, 0, 3, 0, .2, 6, .22); add(c, .68, 3.7, 0, 1.1, 4.4, .08); for (let k = 0; k < 4; k++) add(w, .6, 2 + k * 1.1, .04, 1.3, .08, .1)
  }
}
function fire(x, z, size = 1) {
  const y = height(x, z)
  for (let i = 0; i < 8; i++) part('ball', '#6e6570', x + sin(i * .785) * size, y + .16, z + cos(i * .785) * size, .6 * size, .5 * size, .6 * size)
  for (let i = 0; i < 4; i++) part('cyl', wood, x, y + .35 * size, z, .2 * size, 1.6 * size, .2 * size, 1.15, i * .8)
  const f = { pos: new T.Vector3(x, y, z), size, village: size <= 1 }; fires.push(f); return f
}
function village(x, z, i) {
  for (const k of [-1, 1]) {
    const xx = x + k * 10, zz = z + k * 6, b = height(xx, zz), roof = [red, blue, '#5e7f4d', '#96603a', '#7a5276'][i]
    block(xx, zz, 3, 3, 6); part('bell', cream, xx, b + 1.6, zz, 7.4, 4, 7.4); part('cone', roof, xx, b + 4.6, zz, 9, 4.4, 9)
    for (let j = 0; j < 8; j++) box(wood, xx + sin(j * PI / 4) * 3.2, b + 1.6, zz + cos(j * PI / 4) * 3.2, .22, 3.8, .22, 0, j * PI / 4)
    box('#8a5842', xx - k * 3.2, b + 1.2, zz, .5, 2.6, 1.5); banner(xx, b + 6, zz, red, .7)
  }
  for (const [a, b] of [[-8, 7], [9, -6]]) { box(wood, x + a, height(x + a, z + b) + .5, z + b, 1.1, 1, 1.1, 0, R()); part('cyl', '#7a5140', x + a + 1.2, height(x + a, z + b) + .5, z + b + .4, .8, 1.1, .8); block(x + a, z + b, .7, .7, 1) }
  fire(x, z, .95)
}
function tent(x, z, ry, c, s = 1) {
  const y = height(x, z), skin = R.pick(['#9a7b58', '#8c6a4c', '#a58a66'])
  o.position.set(x, y, z); o.rotation.set(0, ry, 0); o.scale.setScalar(1); o.updateMatrix(); const M = o.matrix.clone(), v = new T.Vector3()
  const put = (k, c, px, py, pz, w, h, d, rx = 0, rz = 0) => { v.set(px * s, py * s, pz * s).applyMatrix4(M); const q = new T.Quaternion().setFromEuler(new T.Euler(0, ry, 0)).multiply(new T.Quaternion().setFromEuler(new T.Euler(rx, 0, rz))), m = new T.Matrix4().compose(v, q, new T.Vector3(w * s, h * s, d * s)); (batches[k] ??= []).push([m, c]) }
  for (const i of [-1, 1]) { put('box', skin, i * 1.02, 1.25, 0, .12, 3.2, 4, 0, i * .68); put('cyl', wood, i * .06, 1.7, 2, .12, 3.6, .12, 0, i * .68); put('cyl', wood, i * .06, 1.7, -2, .12, 3.6, .12, 0, i * .68); put('box', c, i * .72, 1.75, 0, .14, .5, 4.04, 0, i * .68) }
  put('cyl', wood, 0, 2.52, 0, .14, 4.6, .14, PI / 2); put('box', '#3a2d33', 0, .9, -1.7, 1.6, 1.8, .1); put('cone', cream, 0, 3.0, 2.25, .22, .7, .22)
  block(x, z, 1.7 * s, 1.7 * s, 2.4 * s)
}
function camp(c) {
  const orc = c.kind === 'orc', flag = orc ? '#8c2f35' : '#7f8f3a', n = orc ? 34 : 24
  c.pos = new T.Vector3(c.x, height(c.x, c.z), c.z)
  // ingången pekar mot närmaste väg
  let best = 0, bd = 1e9; for (let i = 0; i < 24; i++) { const a = i / 24 * TAU, d = road(c.x + sin(a) * (c.r + 14), c.z + cos(a) * (c.r + 14)); if (d < bd) { bd = d; best = a } }
  c.gate = best
  for (let i = 0; i < n; i++) {
    const a = best + (i + .5) / n * TAU, off = Math.min(i + .5, n - i - .5); if (off < 2.2) continue
    const x = c.x + sin(a) * c.r, z = c.z + cos(a) * c.r, y = height(x, z)
    for (let k = 0; k < 5; k++) { const b = a + (k - 2) * .037 * 25 / c.r, xx = c.x + sin(b) * c.r, zz = c.z + cos(b) * c.r, h = (orc ? 3.2 : 2.2) + R() * .9; part('cyl', R() > .5 ? '#6f4c3c' : '#7d5845', xx, y + h / 2 - .2, zz, .62, h, .62, 0, 0, (R() - .5) * .09); part('cone', '#a98058', xx, y + h - .2 + .28, zz, .62, .6, .62) }
    block(x, z, 1.35, 1.35, 3)
  }
  for (const s of [-1, 1]) {
    const a = best + s * (orc ? .4 : .5), x = c.x + sin(a) * c.r, z = c.z + cos(a) * c.r, y = height(x, z), h = orc ? 5.4 : 3.8
    for (const i of [-1, 1]) for (const j of [-1, 1]) part('cyl', wood, x + i * .9, y + h / 2, z + j * .9, .24, h, .24)
    box('#7d5845', x, y + h, z, 2.6, .2, 2.6); part('cone', '#9a7b58', x, y + h + 2.2, z, 4, 1.6, 4); for (const i of [-1, 1]) { box('#7d5845', x + i * 1.2, y + h + .5, z, .12, .8, 2.5); box('#7d5845', x, y + h + .5, z + i * 1.2, 2.5, .8, .12) }
    banner(x, y + h + 2, z, flag, .9); block(x, z, 1.2, 1.2, h)
  }
  const rings = orc ? [[c.r - 6, 8]] : [[c.r - 5, 5]]
  for (const [r, k] of rings) for (let i = 0; i < k; i++) { const a = best + (i + .7) / (k + .4) * TAU; tent(c.x + sin(a) * r, c.z + cos(a) * r, a + PI, flag, orc ? 1.1 : .75) }
  if (orc) {
    const a = best + PI, x = c.x + sin(a) * (c.r - 8), z = c.z + cos(a) * (c.r - 8); tent(x, z, a + PI, '#c08a3a', 1.7)
    for (const s of [-1, 1]) banner(x + cos(a) * 4 * s - sin(a) * 3, height(x, z), z - sin(a) * 4 * s - cos(a) * 3, flag, 1.3)
  }
  const big = fire(c.x, c.z, orc ? 1.7 : 1.1); big.camp = c
  if (orc) { const y = c.pos.y; for (const s of [-1, 1]) part('cyl', wood, c.x + s * 2.3, y + 1.1, c.z, .2, 2.4, .2); part('cyl', '#4d4a55', c.x, y + 2.2, c.z, .12, 5, .12, 0, 0, PI / 2); part('orb', '#9b5a43', c.x, y + 2.2, c.z, 2, .85, .85); part('orb', '#874a38', c.x + 1.15, y + 2.3, c.z, .7, .6, .6) }
  for (let i = 0; i < (orc ? 14 : 7); i++) {
    const a = R() * TAU, r = c.r * (.35 + R() * .45), x = c.x + sin(a) * r, z = c.z + cos(a) * r, y = height(x, z), t = R()
    if (t < .4) box('#7d5845', x, y + .4, z, .9, .9, .9, 0, R() * 3)
    else if (t < .7) part('cyl', '#6f4c3c', x, y + .55, z, .8, 1.1, .8)
    else { for (let k = -1; k < 2; k++) part('cyl', wood, x + k * .3, y + .9, z, .07, 1.9, .07, .25); for (let k = -1; k < 2; k++) part('gem', '#8f939c', x + k * .3, y + 1.9, z + .25, .24, .5, .08) }
  }
}

export function buildTowns() {
  castle(); house(-11, 21, 10, 7, true)
  for (const z of [0, -11, -23]) house(-11, z)
  for (const z of [26, 14, 1, -13]) house(11, z, 7, 5 + R() * 2)
  for (const x of [-5, 5]) for (const z of [31, 13, -1, -25]) { box(ink, x, 1.55, z, .16, 3.1, .16); box(ink, x, 3.14, z, .8, .12, .16); box('#ffd27a', x, 3.6, z, .5, .75, .5); part('cone', ink, x, 4.2, z, 1, .55, 1); box(ink, x, .25, z, .5, .5, .5) }
  // torgstånd
  for (const [x, z, c] of [[-4.8, 4.5, '#a93a3f'], [5, -7.5, '#c08a3a']]) { const y = height(x, z); box(wood, x, y + .5, z, 1.4, 1, 2.6); for (const i of [-1, 1]) for (const j of [-1, 1]) part('cyl', wood, x + i * .7, y + 1.2, z + j * 1.3, .1, 2.4, .1); for (let k = -2; k < 3; k++) box(k % 2 ? cream : c, x, y + 2.5, z + k * .58, 2, .1, .58, 0, 0, x < 0 ? -.18 : .18); for (let k = 0; k < 7; k++) part('ball', R.pick(['#c04a3f', '#d9a441', '#7fa356']), x + (R() - .5), y + 1.15, z + (R() - .5) * 2.2, .3, .3, .3); block(x, z, .8, 1.4, 2) }
  mill(34, 28); mill(-42, -15); mill(-78, 72)
  stops.forEach(([x, z], i) => village(x, z, i)); camps.forEach(camp)
  // ruiner runt Askbergets krön, kristaller på de andra topparna
  peaks.forEach((p, n) => {
    for (let i = 0; i < 11; i++) {
      const a = i * TAU / 11 + n, x = p.x + sin(a) * (p.flat + 1.5), z = p.z + cos(a) * (p.flat + 1.5), y = height(x, z)
      if (n === 3) { if (road(x, z) < 4) continue; const h = R() * 6 + 3; part('cyl', '#6e6277', x, y + h / 2, z, 1.9, h, 1.9); if (h > 5) box('#574c63', x, y + h, z, 2.7, .7, 2.7); block(x, z, .95, .95, h) }
      else for (let k = 0; k < 3; k++) part('gem', ['#5fa3bd', '#c4593b', '#c9b36a'][n], x + (R() - .5) * 2.4, y + 1, z + (R() - .5) * 2.4, 1.2 + R(), 3 + R() * 5, 1.2 + R(), (R() - .5) * .7, R() * 3, (R() - .5) * .7)
    }
    // boet: ben, ägg och smält guld
    for (let i = 0; i < 26; i++) { const a = R() * TAU, r = 5 + R() * 2.2, x = p.x + sin(a) * r, z = p.z + cos(a) * r; part('cyl', R() > .4 ? '#ddd2bd' : '#6b5650', x, height(x, z) + .2, z, .3, 2.2 + R() * 1.6, .3, PI / 2 + (R() - .5) * .4, a + PI / 2 + (R() - .5)) }
  })
  for (let i = 0; i < 9; i++) { const a = i * .698, x = 58 + sin(a) * 9, z = -52 + cos(a) * 9; part('gem', '#6fb7bd', x, height(x, z) + 1, z, 1.3, 4, 1.3, .2, a) }
  // bergskedjan bortom havet
  for (let i = 0; i < 90; i++) { const a = R() * TAU, r = 400 + R() * 130, x = r * sin(a), z = r * cos(a), h = 50 + R() * 90, w = 50 + R() * 80; part('cone', R.pick(['#6f8ba3', '#7b97a6', '#8597ad']), x, h * .5 - 8, z, w, h, w) }

  const cel = toon()
  for (const [k, list] of Object.entries(batches)) {
    const mesh = new T.InstancedMesh(shapes[k], cel, list.length)
    list.forEach(([m, c], i) => { mesh.setMatrixAt(i, m); mesh.setColorAt(i, col.set(c)) })
    mesh.castShadow = mesh.receiveShadow = true; mesh.frustumCulled = false; G.scene.add(mesh)
  }
}
