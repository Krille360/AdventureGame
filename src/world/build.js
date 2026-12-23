/** Verktygslådan för allt byggt: lokala koordinater, buntad ritning, skyltar, torn, hus och tält. */
import * as T from 'three'
import { G } from '../core/game.js'
import { shapes, sheet } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { height, block } from './map.js'
import { still } from './stream.js'
import { paths } from '../ui/icons.js'
import { rng, sin, cos, PI, TAU, abs, hypot } from '../core/math.js'

export const R = rng(76546), Q = PI / 2
const batches = {}, o = new T.Object3D(), col = new T.Color()
export const mills = [], fires = [], banners = [], doors = [], lamps = [], chimneys = [], cityTrees = [], spots = {}, swings = [], porches = []
export const gold = '#d9a441', ink = '#2f2a3d', wood = '#6b4538', wood2 = '#7d5845', cream = '#efdfc0', red = '#a93a3f', blue = '#35507f', stone = '#d3c8b8', stone2 = '#b9ac9a', glow = '#ffd27a'

// ---------- Lokala koordinater ----------
let M = new T.Matrix4()
export let turnY = 0
/** Allt som ritas i fn hamnar i ett eget koordinatsystem med golvet på marken. */
export function frame(x, z, ry, fn, y = height(x, z)) { const old = M, ot = turnY; M = new T.Matrix4().makeRotationY(ry).setPosition(x, y, z); turnY = ry; fn(); M = old; turnY = ot }
/** Allt i fn ritas förskjutet inom samma ram. */
export function shift(dx, dz, fn) { const old = M; M = M.clone().multiply(new T.Matrix4().makeTranslation(dx, 0, dz)); fn(); M = old }
export const world = (x, z, y = 0) => new T.Vector3(x, y, z).applyMatrix4(M)
/** Lägger en form i en gemensam bunt som ritas i ett svep. lit = lyser när det är mörkt. */
export function part(k, c, x, y, z, w, h, d, rx = 0, ry = 0, rz = 0, lit = false) {
  o.position.set(x, y, z); o.rotation.set(rx, ry, rz); o.scale.set(w, h, d); o.updateMatrix(); const m = M.clone().multiply(o.matrix), e = m.elements
  const key = `${k}|${lit ? 1 : 0}|${Math.floor(e[12] / 100)},${Math.floor(e[14] / 100)}`; (batches[key] ??= []).push([m, c])
}
export const box = (...a) => part('box', ...a)
/** Rund eller vriden sak: en kvadrat som ryms i formen. */
export function post(x, z, r, h = 4) { const p = world(x, z); return block(p.x, p.z, r * .86, r * .86, h) }
export function solid(x, z, a, b, h = 4) { const p = world(x, z), odd = abs(Math.round(turnY / Q)) % 2; return block(p.x, p.z, odd ? b : a, odd ? a : b, h) }
export const shade = (c, k) => col.set(c).offsetHSL(0, 0, k).getStyle()

const cloth = toon({ side: T.DoubleSide }, { wind: .05 })
export function banner(x, y, z, c, scale = 1) {
  part('cyl', wood, x, y + 2 * scale, z, .12, 4 * scale, .12); part('gem', gold, x, y + 4.15 * scale, z, .3, .5, .3)
  const m = new T.Mesh(sheet([[0, 0, 0], [1.2, -.05, 0], [1.15, -1.35, 0], [.6, -1.05, 0], [.04, -1.4, 0]], [[0, 4, 3], [0, 3, 1], [1, 3, 2]]), cloth.clone()); m.material.onBeforeCompile = cloth.onBeforeCompile; m.material.customProgramCacheKey = cloth.customProgramCacheKey
  m.material.color.set(c); m.position.copy(world(x + .05, z, y + 3.95 * scale)); m.rotation.y = turnY; m.scale.setScalar(scale); m.castShadow = true; G.scene.add(still(m, m.position.x, m.position.z, 300)); banners.push(m)
}

// ---------- Skyltar ----------
/** Målad träskylt med riktig text. */
export function sign(text, sub, x, y, z, w, h, ry = 0) {
  const c = document.createElement('canvas'), W = c.width = 1024, H = c.height = Math.round(1024 * h / w), g = c.getContext('2d'); plank(g, W, H)
  g.textAlign = 'center'; g.textBaseline = 'middle'; let s = H * (sub ? .46 : .6); g.font = `${s}px "RocknRoll One", sans-serif`; while (g.measureText(text).width > W * .88) { s *= .95; g.font = `${s}px "RocknRoll One", sans-serif` }
  g.lineJoin = 'round'; g.lineWidth = s * .16; g.strokeStyle = '#2a1c1c'; g.strokeText(text, W / 2, H * (sub ? .4 : .52)); g.fillStyle = '#f3dfa8'; g.fillText(text, W / 2, H * (sub ? .4 : .52))
  if (sub) { g.font = `800 ${H * .2}px "M PLUS Rounded 1c", sans-serif`; g.lineWidth = H * .045; g.strokeText(sub, W / 2, H * .78); g.fillStyle = '#efe6d2'; g.fillText(sub, W / 2, H * .78) }
  picture(c, x, y, z, w, h, ry); return c
}
export function plank(g, W, H) { g.fillStyle = '#7a4f39'; g.fillRect(0, 0, W, H); const r = rng(W + H); for (let i = 0; i < 70; i++) { g.fillStyle = r() > .5 ? '#6a4330' : '#8a5b43'; g.globalAlpha = .5; g.fillRect(r() * W, r() * H, 60 + r() * 300, 2 + r() * 5) } g.globalAlpha = 1; g.strokeStyle = '#3a2520'; g.lineWidth = H * .07; g.strokeRect(0, 0, W, H); g.strokeStyle = '#c99a45'; g.lineWidth = H * .022; g.strokeRect(H * .075, H * .075, W - H * .15, H - H * .15) }
export function picture(canvas, x, y, z, w, h, ry = 0, both = false) { const t = new T.CanvasTexture(canvas); t.colorSpace = T.SRGBColorSpace; t.anisotropy = 8; const m = new T.Mesh(new T.PlaneGeometry(w, h), toon({ map: t, side: both ? T.DoubleSide : T.FrontSide })); m.position.copy(world(x, z, y)); m.rotation.y = turnY + ry; m.receiveShadow = true; G.scene.add(still(m, m.position.x, m.position.z, 240)); return { mesh: m, tex: t } }
/** Hängskylt med symbol, läsbar tvärs över gatan. */
export function hangSign(icon, x, y, z, c) {
  const k = document.createElement('canvas'); k.width = k.height = 256; const g = k.getContext('2d'); g.fillStyle = c; g.beginPath(); g.arc(128, 128, 122, 0, TAU); g.fill(); g.lineWidth = 12; g.strokeStyle = '#2a1c1c'; g.stroke(); g.lineWidth = 5; g.strokeStyle = '#d9a441'; g.beginPath(); g.arc(128, 128, 108, 0, TAU); g.stroke(); g.translate(44, 44); g.scale(5.25, 5.25); g.lineWidth = 2.4; g.lineCap = g.lineJoin = 'round'; g.strokeStyle = '#f7ecd0'; g.stroke(new Path2D(paths[icon]))
  box(ink, x, y + .85, z + .7, .08, .08, 1.7); const { mesh } = picture(k, x, y, z + .85, 1.35, 1.35, Q, true); mesh.material.alphaTest = .5; mesh.geometry = new T.CircleGeometry(.68, 28); swings.push(mesh)
}


// ---------- Byggklossar ----------
export function tower(x, z, w, h, roof = blue, flag = true) {
  part('cyl', stone, x, h / 2, z, w, h, w); for (const l of [.5, h * .64, h - .2]) part('cyl', stone2, x, l, z, w * 1.08, .45, w * 1.08)
  for (let i = 0; i < 8; i++) { const a = i * PI / 4; box('#ffcf7a', x + sin(a) * w * .49, h * .78, z + cos(a) * w * .49, .55, 1.6, .3, 0, a, 0, true) }
  for (let i = 0; i < 9; i++) { const a = R() * TAU, t = R(); box('#c0b4a3', x + sin(a) * w * .492, 1.5 + t * (h - 3), z + cos(a) * w * .492, .9, .42, .12, 0, a) }
  if (roof) { part('cone', roof, x, h + w * .81, z, w * 1.36, w * 1.7, w * 1.36); part('cyl', gold, x, h + .05, z, w * 1.2, .22, w * 1.2) } else for (let i = 0; i < 8; i++) { const a = i * PI / 4; box(stone, x + sin(a) * w * .48, h + .5, z + cos(a) * w * .48, w * .24, 1.1, .5, 0, a) }
  if (flag) banner(x, h + (roof ? w * 1.6 : .4), z, red, roof ? 1 : 1.2); solid(x, z, w * .47, w * .47, h)
}
export function lamp(x, z, y = 0) { box(ink, x, y + 1.55, z, .16, 3.1, .16); box(ink, x, y + .22, z, .46, .44, .46); box(ink, x, y + 3.12, z, .62, .1, .62); box(glow, x, y + 3.55, z, .44, .7, .44, 0, 0, 0, true); part('cone', ink, x, y + 4.15, z, .95, .5, .95); lamps.push({ pos: world(x, z, y + 3.4), street: true }); solid(x, z, .18, .18, 3) }
export const barrel = (x, z, s = 1) => { part('cyl', '#7a5140', x, .55 * s, z, .8 * s, 1.1 * s, .8 * s); part('cyl', ink, x, .3 * s, z, .84 * s, .07, .84 * s); part('cyl', ink, x, .85 * s, z, .84 * s, .07, .84 * s); solid(x, z, .36 * s, .36 * s, 1) }
export const crate = (x, z, s = 1, y = 0) => { box('#8d6748', x, y + .45 * s, z, .9 * s, .9 * s, .9 * s, 0, R() * .4); box(wood, x, y + .45 * s, z, .94 * s, .1, .94 * s); if (!y) solid(x, z, .42 * s, .42 * s, 1) }
export const flowers = (x, y, z, w) => { box(wood, x, y, z, w, .3, .4); for (let k = 0; k < w * 3; k++) part('ball', R.pick(['#d9737c', '#e8b44c', '#b7a0d0', '#efe6d2']), x - w / 2 + (k + .5) / 3, y + .28, z + (R() - .5) * .2, .3, .28, .3) }

/** Bostadshus. Dörren vetter mot +z. */
export function house(w, d, h, roof, wall, seed) {
  h = Math.max(h, 6.3) // övervåningen börjar ovanför dörren
  const gable = seed % 2 === 0, up = h * .52, jut = seed % 3 === 0 ? .35 : 0
  box('#9b9088', 0, .25, 0, w + .3, .9, d + .3); box(wall, 0, up / 2 + .2, 0, w, up, d); box(wall, 0, up + (h - up) / 2, jut / 2, w + jut, h - up, d + jut); solid(0, 0, w / 2 + jut / 2, d / 2 + jut / 2, h + 2)
  for (const y of [up, h]) box(wood, 0, y, jut / 2, w + jut + .16, .22, d + jut + .16)
  for (const a of [-1, 1]) for (const b of [-1, 1]) box(wood, a * w * .49, up / 2, b * d * .49, .26, up, .26)
  for (const a of [-1, 0, 1]) box(wood, a * w * .49, up + (h - up) / 2, d / 2 + jut + .02, .2, h - up, .12); if (seed % 4 === 1) for (const a of [-1, 1]) box(wood, a * w * .25, up + (h - up) / 2, d / 2 + jut + .02, .14, (h - up) * 1.15, .1, 0, 0, a * .7)
  const win = (x, y, z, ry) => { const s = sin(ry), c = cos(ry), P = (k, dx, dy, dz, ...r) => part('box', k, x + c * dx + s * dz, y + dy, z - s * dx + c * dz, ...r); P(wood, 0, 0, 0, 1.3, 1.35, .14, 0, ry); P('#f0c274', 0, 0, .06, 1.02, 1.08, .1, 0, ry, 0, true); P(wood, 0, 0, .12, .08, 1.1, .06, 0, ry); P(wood, 0, 0, .12, 1.04, .08, .06, 0, ry); if (seed % 3 !== 1) { P(shade(roof, -.05), -.92, 0, .05, .5, 1.25, .08, 0, ry); P(shade(roof, -.05), .92, 0, .05, .5, 1.25, .08, 0, ry) } }
  win(-w * .3, 1.75, d / 2 + .04, 0); win(w * .3, 1.75, d / 2 + .04, 0); win(-w * .27, up + 1.3, d / 2 + jut + .06, 0); win(w * .27, up + 1.3, d / 2 + jut + .06, 0); for (const s of [-1, 1]) win(s * (w / 2 + .04), up + 1.3, 0, s * Q)
  if (seed % 2) flowers(w * .27, up + .45, d / 2 + jut + .3, 1.3)
  box(wood, 0, 1.6, d / 2 + .06, 1.9, 3.2, .2); box(R.pick(['#8a5842', '#5e7a6a', '#7d4a4a', '#5b6a88']), 0, 1.52, d / 2 + .16, 1.5, 2.9, .1); part('ball', gold, .55, 1.4, d / 2 + .26, .12, .12, .12); box(stone2, 0, .12, d / 2 + .7, 1.9, .24, 1)
  porches.push(world(0, d / 2 + 1.5)); // tak
  const span = (gable ? w : d) + jut + 1.1, len = (gable ? d : w) + jut + 1, rise = span * .36, slope = Math.atan2(rise, span / 2), side = hypot(rise, span / 2) + .3
  const O = (k, c, a, y, b, lw, th, ld, r, ...x) => gable ? part(k, c, a, y, b + jut / 2, lw, th, ld, 0, 0, -r, ...x) : part(k, c, b, y, a + jut / 2, ld, th, lw, r, 0, 0, ...x)
  for (const s of [-1, 1]) { O('box', shade(roof, -.03), s * span / 4, h + rise / 2, 0, side, .3, len, s * slope); for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) { const t = (r + .5) / 4; O('box', shade(roof, (R() - .5) * .09), s * span / 2 * t, h + rise * (1 - t) + .24, (k - 1.5) * len / 4, side / 4 + .1, .13, len / 4 - .07, s * (slope + .05)) } }
  O('box', shade(roof, -.09), 0, h + rise + .2, 0, .5, .3, len + .1, 0); for (let j = 0; j < 7; j++) O('box', wall, 0, h + (j + .5) * rise / 7, 0, (span - 1) * (1 - (j + .6) / 7), rise / 7 + .02, len - 1.1, 0)
  if (seed % 5 < 3) { box('#8e837c', w * .28, h + rise * .8, -d * .2, .9, rise + 1.2, .9); box('#5b4a48', w * .28, h + rise * 1.35 + .5, -d * .2, 1.15, .28, 1.15); chimneys.push(world(w * .28, -d * .2, h + rise * 1.35 + 1)) }
  if (seed % 6 === 2) barrel(-w / 2 - .6, d / 2 - .5); if (seed % 7 === 3) crate(w / 2 + .7, d / 2 - .8)
}

export function fire(x, z, size = 1) {
  const y = height(x, z); frame(x, z, 0, () => { for (let i = 0; i < 8; i++) part('ball', '#6e6570', sin(i * .785) * size, .16, cos(i * .785) * size, .6 * size, .5 * size, .6 * size); for (let i = 0; i < 4; i++) part('cyl', wood, 0, .35 * size, 0, .2 * size, 1.6 * size, .2 * size, 1.15, i * .8) })
  const f = { pos: new T.Vector3(x, y, z), size, village: size <= 1 }; fires.push(f); return f
}
export function tent(x, z, ry, c, s = 1) {
  const skin = R.pick(['#9a7b58', '#8c6a4c', '#a58a66']); frame(x, z, ry, () => {
    for (const i of [-1, 1]) { box(skin, i * 1.02 * s, 1.25 * s, 0, .12 * s, 3.2 * s, 4 * s, 0, 0, i * .68); for (const j of [-2, 2]) part('cyl', wood, i * .06 * s, 1.7 * s, j * s, .12 * s, 3.6 * s, .12 * s, 0, 0, i * .68); box(c, i * .72 * s, 1.75 * s, 0, .14 * s, .5 * s, 4.04 * s, 0, 0, i * .68) }
    part('cyl', wood, 0, 2.52 * s, 0, .14 * s, 4.6 * s, .14 * s, Q); box('#3a2d33', 0, .9 * s, -1.7 * s, 1.6 * s, 1.8 * s, .1); part('cone', cream, 0, 3 * s, 2.25 * s, .22 * s, .7 * s, .22 * s)
  }); block(x, z, 1.7 * s, 1.7 * s, 2.4 * s)
}
export function fence(x1, z1, x2, z2) { const l = hypot(x2 - x1, z2 - z1), n = Math.round(l / 2); for (let i = 0; i <= n; i++) { const t = i / n; part('cyl', wood, x1 + (x2 - x1) * t, .65, z1 + (z2 - z1) * t, .18, 1.3, .18) } const a = Math.atan2(z1 - z2, x2 - x1); for (const y of [.5, 1.05]) box(wood2, (x1 + x2) / 2, y, (z1 + z2) / 2, l, .12, .1, 0, a); solid((x1 + x2) / 2, (z1 + z2) / 2, abs(x2 - x1) / 2 + .1, abs(z2 - z1) / 2 + .1, 1.2) }

// ---------- Inredning ----------
export function chandelier(x, y, s) { part('ring', ink, x, y, 0, 2 * s, 2 * s, 3, Q); box(ink, x, y + .5, 0, .06, 1, .06); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; part('cyl', cream, x + sin(a) * s, y + .14, cos(a) * s, .1, .26, .1); part('gem', '#ffe6a0', x + sin(a) * s, y + .38, cos(a) * s, .12, .26, .12, 0, 0, 0, true) } }
export const counter = (x, z, w, c = '#7a5140') => { box(c, x, .55, z, w, 1.1, .9); box('#a97b55', x, 1.14, z, w + .3, .12, 1.15); for (let i = 0; i < w / 1.2; i++) box(wood, x - w / 2 + (i + .5) * 1.2, .55, z + .47, .12, 1.05, .06); solid(x, z, w / 2 + .1, .6, 1.2) }
export const shelf = (x, z, w, side, fill) => { const a = side ? .5 : w, b = side ? w : .5; box('#5e4033', x, 1.7, z, a, 3.4, b); const dir = side ? -Math.sign(x) : 1; for (let r = 0; r < 4; r++) { const y = .5 + r * .8; side ? box('#a97b55', x + dir * .3, y, z, .5, .08, w) : box('#a97b55', x, y, z + .3, w, .08, .5); for (let i = 0; i < w / .34; i++) { const u = -w / 2 + (i + .5) * .34; fill(side ? x + dir * .32 : x + u, y + .04, side ? z + u : z + .32, r, i) } } solid(x, z, a / 2 + .2, b / 2 + .2, 3) }
export const bottle = (x, y, z) => { if (R() < .15) return; const c = R.pick(['#c8504a', '#5b8fc4', '#7fae58', '#d9a441', '#9a6fb5', '#e08a5a']); part('orb', c, x, y + .15, z, .22, .26, .22, 0, 0, 0, true); part('cyl', c, x, y + .32, z, .08, .16, .08); part('cyl', wood, x, y + .42, z, .09, .06, .09) }
export const book = (x, y, z) => box(R.pick(['#7a3f3a', '#35507f', '#4d7a5a', '#8a6a3c', '#5b4a86', '#a8643c']), x, y + .24 + R() * .06, z, .13 + R() * .1, .46, .32, 0, 0, (R() - .5) * .12)
export const table = (x, z, r = 1) => { part('cyl', '#94694d', x, .98, z, 2.2 * r, .12, 2.2 * r); part('cyl', wood, x, .5, z, .3, 1, .3); solid(x, z, .8 * r, .8 * r, 1); for (let i = 0; i < 4; i++) { const a = i * Q + .4; part('cyl', '#7d5845', x + sin(a) * 1.55 * r, .3, z + cos(a) * 1.55 * r, .6, .56, .6) } part('cyl', '#c9a05a', x + .3, 1.16, z, .2, .26, .2); part('cyl', '#efe6d2', x - .35, 1.06, z + .2, .5, .05, .5); part('ball', '#9a5a34', x - .35, 1.14, z + .2, .26, .2, .26) }
export const rug = (x, z, w, d, c) => { box(c, x, .09, z, w, .03, d); box(gold, x, .095, z, w - .4, .03, d - .4); box(c, x, .1, z, w - .6, .035, d - .6); for (const s of [-1, 1]) box(cream, x, .09, z + s * d / 2, w, .025, .16) }
export function hearth(x, z, ry) { const s = Math.sign(x) || 1; box(stone2, x, 1.3, z, 1.2, 2.6, 3.4); box('#8f8478', x, 3.6, z, .9, 2.4, 2.2); box(ink, x - s * .5, .8, z, .5, 1.4, 1.9); box(stone, x - s * .1, 2.7, z, 1.6, .24, 3.8); solid(x, z, .8, 1.8, 4); const p = world(x - s * .72, z, .12); fires.push({ pos: p, size: .62, hearth: true, village: true }); void ry }

/** Ritar ihop alla buntar till så få anrop som möjligt. */
export function finish() {
  const mats = [toon(), toon({}, { lit: true })]
  for (const [key, list] of Object.entries(batches)) {
    const [k, lit] = key.split('|'), mesh = new T.InstancedMesh(shapes[k], mats[+lit], list.length); list.forEach(([m, c], i) => { mesh.setMatrixAt(i, m); mesh.setColorAt(i, col.set(c)) }); mesh.castShadow = !+lit; mesh.receiveShadow = true; mesh.computeBoundingSphere(); const S = mesh.boundingSphere; G.scene.add(still(mesh, S.center.x, S.center.z, S.radius > 160 ? 1e9 : 640))
  }
}
