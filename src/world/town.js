/** Lightholm med gille, butiker och borg, samt byar och fiendeläger. */
import * as T from 'three'
import { G } from '../core/game.js'
import { shapes, sheet } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { height, block, stops, camps, peaks, road, street, streets, halls, CITY, PLAZA, YARD, ARENA, STABLE, GAOL } from './map.js'
import { paths } from '../ui/icons.js'
import { rng, sin, cos, PI, TAU, abs, hypot } from '../core/math.js'

const R = rng(76546), batches = {}, o = new T.Object3D(), col = new T.Color(), Q = PI / 2
export const mills = [], fires = [], banners = [], doors = [], lamps = [], chimneys = [], cityTrees = [], spots = {}, swings = []
const gold = '#d9a441', ink = '#2f2a3d', wood = '#6b4538', wood2 = '#7d5845', cream = '#efdfc0', red = '#a93a3f', blue = '#35507f', stone = '#d3c8b8', stone2 = '#b9ac9a', glow = '#ffd27a'

// ---------- Lokala koordinater ----------
let M = new T.Matrix4(), turnY = 0
/** Allt som ritas i fn hamnar i ett eget koordinatsystem med golvet på marken. */
function frame(x, z, ry, fn, y = height(x, z)) { const old = M, ot = turnY; M = new T.Matrix4().makeRotationY(ry).setPosition(x, y, z); turnY = ry; fn(); M = old; turnY = ot }
const world = (x, z, y = 0) => new T.Vector3(x, y, z).applyMatrix4(M)
/** Lägger en form i en gemensam bunt som ritas i ett svep. lit = lyser när det är mörkt. */
function part(k, c, x, y, z, w, h, d, rx = 0, ry = 0, rz = 0, lit = false) {
  o.position.set(x, y, z); o.rotation.set(rx, ry, rz); o.scale.set(w, h, d); o.updateMatrix(); const m = M.clone().multiply(o.matrix), e = m.elements
  const key = `${k}|${lit ? 1 : 0}|${Math.floor(e[12] / 100)},${Math.floor(e[14] / 100)}`; (batches[key] ??= []).push([m, c])
}
const box = (...a) => part('box', ...a)
function solid(x, z, a, b, h = 4) { const p = world(x, z), odd = abs(Math.round(turnY / Q)) % 2; return block(p.x, p.z, odd ? b : a, odd ? a : b, h) }
const shade = (c, k) => col.set(c).offsetHSL(0, 0, k).getStyle()

const cloth = toon({ side: T.DoubleSide }, { wind: .05 })
function banner(x, y, z, c, scale = 1) {
  part('cyl', wood, x, y + 2 * scale, z, .12, 4 * scale, .12); part('gem', gold, x, y + 4.15 * scale, z, .3, .5, .3)
  const m = new T.Mesh(sheet([[0, 0, 0], [1.2, -.05, 0], [1.15, -1.35, 0], [.6, -1.05, 0], [.04, -1.4, 0]], [[0, 4, 3], [0, 3, 1], [1, 3, 2]]), cloth.clone()); m.material.onBeforeCompile = cloth.onBeforeCompile; m.material.customProgramCacheKey = cloth.customProgramCacheKey
  m.material.color.set(c); m.position.copy(world(x + .05, z, y + 3.95 * scale)); m.rotation.y = turnY; m.scale.setScalar(scale); m.castShadow = true; G.scene.add(m); banners.push(m)
}

// ---------- Skyltar ----------
/** Målad träskylt med riktig text. */
function sign(text, sub, x, y, z, w, h, ry = 0) {
  const c = document.createElement('canvas'), W = c.width = 1024, H = c.height = Math.round(1024 * h / w), g = c.getContext('2d'); plank(g, W, H)
  g.textAlign = 'center'; g.textBaseline = 'middle'; let s = H * (sub ? .46 : .6); g.font = `${s}px "RocknRoll One", sans-serif`; while (g.measureText(text).width > W * .88) { s *= .95; g.font = `${s}px "RocknRoll One", sans-serif` }
  g.lineJoin = 'round'; g.lineWidth = s * .16; g.strokeStyle = '#2a1c1c'; g.strokeText(text, W / 2, H * (sub ? .4 : .52)); g.fillStyle = '#f3dfa8'; g.fillText(text, W / 2, H * (sub ? .4 : .52))
  if (sub) { g.font = `800 ${H * .2}px "M PLUS Rounded 1c", sans-serif`; g.lineWidth = H * .045; g.strokeText(sub, W / 2, H * .78); g.fillStyle = '#efe6d2'; g.fillText(sub, W / 2, H * .78) }
  picture(c, x, y, z, w, h, ry); return c
}
function plank(g, W, H) { g.fillStyle = '#7a4f39'; g.fillRect(0, 0, W, H); const r = rng(W + H); for (let i = 0; i < 70; i++) { g.fillStyle = r() > .5 ? '#6a4330' : '#8a5b43'; g.globalAlpha = .5; g.fillRect(r() * W, r() * H, 60 + r() * 300, 2 + r() * 5) } g.globalAlpha = 1; g.strokeStyle = '#3a2520'; g.lineWidth = H * .07; g.strokeRect(0, 0, W, H); g.strokeStyle = '#c99a45'; g.lineWidth = H * .022; g.strokeRect(H * .075, H * .075, W - H * .15, H - H * .15) }
function picture(canvas, x, y, z, w, h, ry = 0, both = false) { const t = new T.CanvasTexture(canvas); t.colorSpace = T.SRGBColorSpace; t.anisotropy = 8; const m = new T.Mesh(new T.PlaneGeometry(w, h), toon({ map: t, side: both ? T.DoubleSide : T.FrontSide })); m.position.copy(world(x, z, y)); m.rotation.y = turnY + ry; m.receiveShadow = true; G.scene.add(m); return { mesh: m, tex: t } }
/** Hängskylt med symbol, läsbar tvärs över gatan. */
function hangSign(icon, x, y, z, c) {
  const k = document.createElement('canvas'); k.width = k.height = 256; const g = k.getContext('2d'); g.fillStyle = c; g.beginPath(); g.arc(128, 128, 122, 0, TAU); g.fill(); g.lineWidth = 12; g.strokeStyle = '#2a1c1c'; g.stroke(); g.lineWidth = 5; g.strokeStyle = '#d9a441'; g.beginPath(); g.arc(128, 128, 108, 0, TAU); g.stroke(); g.translate(44, 44); g.scale(5.25, 5.25); g.lineWidth = 2.4; g.lineCap = g.lineJoin = 'round'; g.strokeStyle = '#f7ecd0'; g.stroke(new Path2D(paths[icon]))
  box(ink, x, y + .85, z + .7, .08, .08, 1.7); const { mesh } = picture(k, x, y, z + .85, 1.35, 1.35, Q, true); mesh.material.alphaTest = .5; mesh.geometry = new T.CircleGeometry(.68, 28); swings.push(mesh)
}

// ---------- Byggklossar ----------
function tower(x, z, w, h, roof = blue, flag = true) {
  part('cyl', stone, x, h / 2, z, w, h, w); for (const l of [.5, h * .64, h - .2]) part('cyl', stone2, x, l, z, w * 1.08, .45, w * 1.08)
  for (let i = 0; i < 8; i++) { const a = i * PI / 4; box('#ffcf7a', x + sin(a) * w * .49, h * .78, z + cos(a) * w * .49, .55, 1.6, .3, 0, a, 0, true) }
  for (let i = 0; i < 9; i++) { const a = R() * TAU, t = R(); box('#c0b4a3', x + sin(a) * w * .492, 1.5 + t * (h - 3), z + cos(a) * w * .492, .9, .42, .12, 0, a) }
  if (roof) { part('cone', roof, x, h + w * .81, z, w * 1.36, w * 1.7, w * 1.36); part('cyl', gold, x, h + .05, z, w * 1.2, .22, w * 1.2) } else for (let i = 0; i < 8; i++) { const a = i * PI / 4; box(stone, x + sin(a) * w * .48, h + .5, z + cos(a) * w * .48, w * .24, 1.1, .5, 0, a) }
  if (flag) banner(x, h + (roof ? w * 1.6 : .4), z, red, roof ? 1 : 1.2); solid(x, z, w * .47, w * .47, h)
}
function castle() {
  frame(0, -62, 0, () => {
    for (const i of [-1, 1]) {
      for (const [j, w, h] of [[7, 7, 23], [21, 6, 17], [34, 7, 20]]) tower(i * j, -58, w, h)
      tower(i * 11, -73, 8, 32); tower(i * 26, -84, 8, 24); tower(i * 7, -36, 4.4, 11, red)
      box(stone, i * 11, 6, -59, 18, 12, 3); solid(i * 11, -59, 9, 1.5, 13); box(stone, i * 27.500, 5, -59, 13, 10, 3); solid(i * 27.5, -59, 6.5, 1.5, 11)
      for (let j = 3; j <= 32; j += 2) box('#dccfb9', i * j, j < 20 ? 12.8 : 10.7, -59, 1.2, 1.4, 3.1)
      for (let k = 0; k < 40; k++) box(R() > .5 ? '#c3b7a5' : '#ddd2c0', i * (3 + R() * 29), 1 + R() * 9, -57.46, 1.1, .5, .1)
      for (let k = 0; k < 4; k++) box('#ffcf7a', i * (5 + k * 3.6), 7.6, -57.44, .9, 2.1, .12, 0, 0, 0, true)
      banner(4 * i, 0, -50, red, 1.3); for (let k = 0; k < 3; k++) lamp(i * 4.6, -40 - k * 6)
    }
    tower(0, -80, 13, 42); tower(0, -80, 8, 52, gold, true); box(cream, 0, 11, -71, 19, 22, 8); solid(0, -71, 9.5, 4, 22)
    for (let i = -2; i <= 2; i++) box('#ffcf7a', i * 3.4, 15, -66.9, 1.3, 4, .14, 0, 0, 0, true)
    part('ring', gold, 0, 19.2, -66.86, 3.4, 3.4, 3.4); part('orb', '#9fc4d6', 0, 19.2, -66.9, 3, 3, .2, 0, 0, 0, true)
    box('#c5b596', 0, 10.5, -58.8, 6.4, 5, 3.2); box(ink, 0, 3.6, -57.7, 4.6, 7.2, .3); for (let i = -2; i < 3; i++) box('#5b4a48', i * .9, 3.6, -57.5, .12, 7, .1); box(red, 0, 10.6, -57, 2.4, 3.4, .12); box(gold, 0, 10.6, -56.9, 1.1, 1.1, .16, 0, 0, .785)
    for (const i of [-1, 1]) { box(stone2, i * 5.2, .6, -46, 2, 1.2, 2); part('bell', '#8f869a', i * 5.2, 2.1, -46, 1, 2, .8); part('orb', '#8f869a', i * 5.2, 3.4, -46, .7, .8, .7); box('#8f869a', i * 5.2 - i * .1, 2.6, -45.4, .16, 3, .16); solid(i * 5.2, -46, 1, 1, 3) }
  }, CITY.h)
}
function cityWall() {
  const run = (x1, z1, x2, z2) => {
    const l = hypot(x2 - x1, z2 - z1), alongX = z1 === z2, n = Math.round(l / 2.2), cx = (x1 + x2) / 2, cz = (z1 + z2) / 2
    alongX ? box(stone, cx, 3.6, cz, l, 7.2, 2.4) : box(stone, cx, 3.6, cz, 2.4, 7.2, l); alongX ? box(stone2, cx, .5, cz, l, 1, 2.9) : box(stone2, cx, .5, cz, 2.9, 1, l); solid(cx, cz, alongX ? l / 2 : 1.2, alongX ? 1.2 : l / 2, 8.4)
    for (let i = 0; i < n; i++) { const t = (i + .5) / n, x = x1 + (x2 - x1) * t, z = z1 + (z2 - z1) * t; if (i % 2) for (const s of [-1, 1]) box('#dccfb9', x + (alongX ? 0 : s * .95), 7.8, z + (alongX ? s * .95 : 0), alongX ? 1.2 : .5, 1.2, alongX ? .5 : 1.2); if (R() < .7) for (const s of [-1, 1]) box(R() > .5 ? '#c3b7a5' : '#ddd2c0', x + (alongX ? 0 : s * 1.21), 1.4 + R() * 5, z + (alongX ? s * 1.21 : 0), alongX ? 1.2 : .1, .5, alongX ? .1 : 1.2) }
  }
  const { x0, x1, z0, z1 } = CITY
  run(x0, z1, -8, z1); run(8, z1, x1, z1); for (const x of [x0, x1]) { run(x, 17, x, z1); run(x, z0, x, 3) } run(x0, z0, -9, z0); run(9, z0, x1, z0)
  for (const [x, z] of [[x0, z1], [x1, z1], [x0, z0], [x1, z0], [-54, z1], [54, z1], [-54, z0], [54, z0], [x0, 60], [x1, 60], [x0, -46], [x1, -46]]) tower(x, z, 6.4, 11, R() > .5 ? blue : red)
  const gate = (x, z, ry) => frame(x, z, ry, () => { for (const s of [-1, 1]) { tower(s * 9, 0, 5.6, 12.5, blue); box(red, s * 4.6, 6.2, 1.7, 1.4, 3.4, .1); box(gold, s * 4.6, 6.2, 1.78, .5, .5, .08, 0, 0, .785); lamp(s * 6.2, 3.4); lamp(s * 6.2, -3.4) } box(stone, 0, 9.4, 0, 13, 3.4, 3.2); for (let i = -3; i <= 3; i++) box('#dccfb9', i * 1.9, 11.7, 0, 1, 1.2, 3.3); for (let i = -4; i <= 4; i++) box('#4c4652', i * 1.2, 7.4, 0, .16, 1.4, .16); sign('Lightholm', null, 0, 9.5, 1.68, 7.6, 1.6); sign('Farewell', null, 0, 9.5, -1.68, 6, 1.3, PI) }, CITY.h)
  gate(0, z1, 0); gate(x0, 10, -Q); gate(x1, 10, Q)
}
function lamp(x, z, y = 0) { box(ink, x, y + 1.55, z, .16, 3.1, .16); box(ink, x, y + .22, z, .46, .44, .46); box(ink, x, y + 3.12, z, .62, .1, .62); box(glow, x, y + 3.55, z, .44, .7, .44, 0, 0, 0, true); part('cone', ink, x, y + 4.15, z, .95, .5, .95); lamps.push({ pos: world(x, z, y + 3.4), street: true }); solid(x, z, .18, .18, 3) }
const barrel = (x, z, s = 1) => { part('cyl', '#7a5140', x, .55 * s, z, .8 * s, 1.1 * s, .8 * s); part('cyl', ink, x, .3 * s, z, .84 * s, .07, .84 * s); part('cyl', ink, x, .85 * s, z, .84 * s, .07, .84 * s); solid(x, z, .36 * s, .36 * s, 1) }
const crate = (x, z, s = 1, y = 0) => { box('#8d6748', x, y + .45 * s, z, .9 * s, .9 * s, .9 * s, 0, R() * .4); box(wood, x, y + .45 * s, z, .94 * s, .1, .94 * s); if (!y) solid(x, z, .42 * s, .42 * s, 1) }
const flowers = (x, y, z, w) => { box(wood, x, y, z, w, .3, .4); for (let k = 0; k < w * 3; k++) part('ball', R.pick(['#d9737c', '#e8b44c', '#b7a0d0', '#efe6d2']), x - w / 2 + (k + .5) / 3, y + .28, z + (R() - .5) * .2, .3, .28, .3) }

/** Bostadshus. Dörren vetter mot +z. */
function house(w, d, h, roof, wall, seed) {
  const gable = seed % 2 === 0, up = h * .52, jut = seed % 3 === 0 ? .35 : 0
  box('#9b9088', 0, .25, 0, w + .3, .9, d + .3); box(wall, 0, up / 2 + .2, 0, w, up, d); box(wall, 0, up + (h - up) / 2, jut / 2, w + jut, h - up, d + jut); solid(0, 0, w / 2 + jut / 2, d / 2 + jut / 2, h + 2)
  for (const y of [up, h]) box(wood, 0, y, jut / 2, w + jut + .16, .22, d + jut + .16)
  for (const a of [-1, 1]) for (const b of [-1, 1]) box(wood, a * w * .49, up / 2, b * d * .49, .26, up, .26)
  for (const a of [-1, 0, 1]) box(wood, a * w * .49, up + (h - up) / 2, d / 2 + jut + .02, .2, h - up, .12); if (seed % 4 === 1) for (const a of [-1, 1]) box(wood, a * w * .25, up + (h - up) / 2, d / 2 + jut + .02, .14, (h - up) * 1.15, .1, 0, 0, a * .7)
  const win = (x, y, z, ry) => { const s = sin(ry), c = cos(ry), P = (k, dx, dy, dz, ...r) => part('box', k, x + c * dx + s * dz, y + dy, z - s * dx + c * dz, ...r); P(wood, 0, 0, 0, 1.3, 1.35, .14, 0, ry); P('#f0c274', 0, 0, .06, 1.02, 1.08, .1, 0, ry, 0, true); P(wood, 0, 0, .12, .08, 1.1, .06, 0, ry); P(wood, 0, 0, .12, 1.04, .08, .06, 0, ry); if (seed % 3 !== 1) { P(shade(roof, -.05), -.92, 0, .05, .5, 1.25, .08, 0, ry); P(shade(roof, -.05), .92, 0, .05, .5, 1.25, .08, 0, ry) } }
  win(-w * .3, 1.75, d / 2 + .04, 0); win(w * .3, 1.75, d / 2 + .04, 0); win(-w * .27, up + 1.3, d / 2 + jut + .06, 0); win(w * .27, up + 1.3, d / 2 + jut + .06, 0); for (const s of [-1, 1]) win(s * (w / 2 + .04), up + 1.3, 0, s * Q)
  if (seed % 2) flowers(w * .27, up + .45, d / 2 + jut + .3, 1.3)
  box(wood, 0, 1.4, d / 2 + .06, 1.7, 2.8, .2); box(R.pick(['#8a5842', '#5e7a6a', '#7d4a4a', '#5b6a88']), 0, 1.32, d / 2 + .16, 1.3, 2.5, .1); part('ball', gold, .45, 1.3, d / 2 + .26, .12, .12, .12); box(stone2, 0, .12, d / 2 + .7, 1.9, .24, 1)
  // tak
  const span = (gable ? w : d) + jut + 1.1, len = (gable ? d : w) + jut + 1, rise = span * .36, slope = Math.atan2(rise, span / 2), side = hypot(rise, span / 2) + .3
  const O = (k, c, a, y, b, lw, th, ld, r, ...x) => gable ? part(k, c, a, y, b + jut / 2, lw, th, ld, 0, 0, -r, ...x) : part(k, c, b, y, a + jut / 2, ld, th, lw, r, 0, 0, ...x)
  for (const s of [-1, 1]) { O('box', shade(roof, -.03), s * span / 4, h + rise / 2, 0, side, .3, len, s * slope); for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) { const t = (r + .5) / 4; O('box', shade(roof, (R() - .5) * .09), s * span / 2 * t, h + rise * (1 - t) + .24, (k - 1.5) * len / 4, side / 4 + .1, .13, len / 4 - .07, s * (slope + .05)) } }
  O('box', shade(roof, -.09), 0, h + rise + .2, 0, .5, .3, len + .1, 0); for (let j = 0; j < 7; j++) O('box', wall, 0, h + (j + .5) * rise / 7, 0, (span - 1) * (1 - (j + .6) / 7), rise / 7 + .02, len - 1.1, 0)
  if (seed % 5 < 3) { box('#8e837c', w * .28, h + rise * .8, -d * .2, .9, rise + 1.2, .9); box('#5b4a48', w * .28, h + rise * 1.35 + .5, -d * .2, 1.15, .28, 1.15); chimneys.push(world(w * .28, -d * .2, h + rise * 1.35 + 1)) }
  if (seed % 6 === 2) barrel(-w / 2 - .6, d / 2 - .5); if (seed % 7 === 3) crate(w / 2 + .7, d / 2 - .8)
}

/** Byggnad man kan gå in i: golv, väggar, tak och en dörr som öppnar sig. */
function hall(H) {
  const { w, d, h, roof, wall } = H, t = .4, gap = 1.5, fw = (w / 2 - gap) / 2
  box('#7a563f', 0, -.02, 0, w, .12, d); for (let i = 0, n = Math.round(w / .8); i < n; i++) box(i % 2 ? '#8a6349' : '#94694d', -w / 2 + (i + .5) * w / n, .03, 0, w / n - .03, .1, d)
  const walls = [[0, -d / 2, w, t], [-w / 2, 0, t, d], [w / 2, 0, t, d], [-gap - fw, d / 2, fw * 2, t], [gap + fw, d / 2, fw * 2, t]]
  for (const [x, z, a, b] of walls) { box(wall, x, h / 2, z, a, h, b); box('#8b8078', x, .3, z, a + .16, .7, b + .16); box(wood, x, h * .56, z, a + .1, .2, b + .1); box(wood, x, h - .1, z, a + .14, .26, b + .14); solid(x, z, a / 2 + .05, b / 2 + .05, h) }
  box(wall, 0, h - (h - 3.3) / 2, d / 2, gap * 2, h - 3.3, t); box(wood, 0, 3.3, d / 2, gap * 2 + .5, .3, .62); for (const s of [-1, 1]) box(wood, s * (gap + .1), 1.65, d / 2, .3, 3.3, .62)
  for (const a of [-1, 1]) for (const b of [-1, 1]) box(wood, a * w / 2, h / 2, b * d / 2, .5, h, .5)
  for (let i = 1; i < w / 3.4 - .5; i++) { const x = -w / 2 + i * 3.4; if (abs(x) > gap + .6) box(wood, x, h / 2, d / 2 + .02, .2, h, t + .06); box(wood, x, h / 2, -d / 2, .2, h, t + .06) }
  const win = (x, z, side) => { const a = side ? .5 : 1.7, b = side ? 1.7 : .5; box(wood, x, 2.2, z, a + (side ? .02 : .2), 2, b + (side ? .2 : .02)); box('#f3cf86', x, 2.2, z, side ? .56 : 1.44, 1.7, side ? 1.44 : .56, 0, 0, 0, true); box(wood, x, 2.2, z, side ? .6 : .1, 1.7, side ? .1 : .6); box(wood, x, 2.2, z, side ? .6 : 1.44, .1, side ? 1.44 : .6) }
  for (const s of [-1, 1]) { win(s * (gap + fw), d / 2, false); win(s * w / 2, d * .2, true); win(s * w / 2, -d * .22, true) }
  box('#5a3f34', 0, h, 0, w, .18, d); for (let i = 0, n = Math.round(d / 2.6); i < n; i++) box(wood, 0, h - .22, -d / 2 + (i + .5) * d / n, w, .32, .3)
  // tak
  const rise = d * .4, slope = Math.atan2(rise, d / 2 + .8), side = hypot(rise, d / 2 + .8) + .2
  for (const s of [-1, 1]) { box(shade(roof, -.04), 0, h + rise / 2, s * (d / 4 + .4), w + 1.8, .34, side, s * slope); for (let r = 0; r < 6; r++) for (let k = 0; k < 9; k++) { const u = (r + .5) / 6; box(shade(roof, (R() - .5) * .09), (k - 4) * (w + 1.7) / 9, h + rise * (1 - u) + .26, s * (d / 2 + .8) * u, (w + 1.7) / 9 - .07, .15, side / 6 + .12, s * (slope + .05)) } }
  box(shade(roof, -.1), 0, h + rise + .22, 0, w + 1.9, .34, .6); for (let j = 0; j < 9; j++) box(wall, 0, h + (j + .5) * rise / 9, 0, w - .1, rise / 9 + .02, (d + .6) * (1 - (j + .6) / 9))
  box('#8e837c', w * .32, h + rise * .8, -d * .24, 1.3, rise + 1.6, 1.3); box('#5b4a48', w * .32, h + rise * 1.4 + .7, -d * .24, 1.6, .3, 1.6); chimneys.push(world(w * .32, -d * .24, h + rise * 1.4 + 1.4))
  // dörrblad
  for (const s of [-1, 1]) { const g = new T.Group(), m = new T.Mesh(shapes.box, toon({ color: '#8a5842' })), k = new T.Mesh(shapes.box, toon({ color: '#3a2d33' })); m.scale.set(gap - .06, 3.1, .12); m.position.set(-s * gap / 2, 1.6, 0); m.castShadow = true; k.scale.set(gap - .2, .14, .16); k.position.set(-s * gap / 2, 2.4, 0); const k2 = k.clone(); k2.position.y = .8; g.add(m, k, k2); g.position.copy(world(s * gap, d / 2, 0)); g.rotation.y = turnY; G.scene.add(g); doors.push({ g, base: turnY, s, pos: world(0, d / 2) }) }
  // ingången
  box(stone2, 0, .1, d / 2 + 1.1, 4, .2, 1.8); for (const s of [-1, 1]) { lamp(s * 2.8, d / 2 + 1.3); flowers(s * (gap + fw), .95, d / 2 + .5, 2) }
  sign(H.name, H.sub, 0, H.id === 'guild' ? 4.85 : 4.05, d / 2 + .34, H.id === 'guild' ? 10 : 7, H.id === 'guild' ? 1.9 : 1.35); box(wood, 0, H.id === 'guild' ? 4.85 : 4.05, d / 2 + .22, H.id === 'guild' ? 10.3 : 7.3, H.id === 'guild' ? 2.2 : 1.6, .14)
  hangSign({ guild: 'parry', tomes: 'tome', potions: 'flask', weapons: 'sword', armour: 'shield', inn: 'mug' }[H.id], w / 2 - .9, 3.6, d / 2 + .3, { guild: red, tomes: '#5b4a86', potions: '#4d7a5a', weapons: '#7a3f3a', armour: '#5b6577', inn: '#a8643c' }[H.id])
  lamps.push({ pos: world(0, 0, h - 1.4), hall: H }); chandelier(0, h - 1, H.id === 'guild' ? 1.6 : 1)
  interior[H.id](w, d, h, H); const S = spots[H.id]; if (S.keeper) S.keeper.yaw = turnY
}
function chandelier(x, y, s) { part('ring', ink, x, y, 0, 2 * s, 2 * s, 3, Q); box(ink, x, y + .5, 0, .06, 1, .06); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; part('cyl', cream, x + sin(a) * s, y + .14, cos(a) * s, .1, .26, .1); part('gem', '#ffe6a0', x + sin(a) * s, y + .38, cos(a) * s, .12, .26, .12, 0, 0, 0, true) } }
const counter = (x, z, w, c = '#7a5140') => { box(c, x, .55, z, w, 1.1, .9); box('#a97b55', x, 1.14, z, w + .3, .12, 1.15); for (let i = 0; i < w / 1.2; i++) box(wood, x - w / 2 + (i + .5) * 1.2, .55, z + .47, .12, 1.05, .06); solid(x, z, w / 2 + .1, .6, 1.2) }
const shelf = (x, z, w, side, fill) => { const a = side ? .5 : w, b = side ? w : .5; box('#5e4033', x, 1.7, z, a, 3.4, b); const dir = side ? -Math.sign(x) : 1; for (let r = 0; r < 4; r++) { const y = .5 + r * .8; side ? box('#a97b55', x + dir * .3, y, z, .5, .08, w) : box('#a97b55', x, y, z + .3, w, .08, .5); for (let i = 0; i < w / .34; i++) { const u = -w / 2 + (i + .5) * .34; fill(side ? x + dir * .32 : x + u, y + .04, side ? z + u : z + .32, r, i) } } solid(x, z, a / 2 + .2, b / 2 + .2, 3) }
const bottle = (x, y, z) => { if (R() < .15) return; const c = R.pick(['#c8504a', '#5b8fc4', '#7fae58', '#d9a441', '#9a6fb5', '#e08a5a']); part('orb', c, x, y + .15, z, .22, .26, .22, 0, 0, 0, true); part('cyl', c, x, y + .32, z, .08, .16, .08); part('cyl', wood, x, y + .42, z, .09, .06, .09) }
const book = (x, y, z) => box(R.pick(['#7a3f3a', '#35507f', '#4d7a5a', '#8a6a3c', '#5b4a86', '#a8643c']), x, y + .24 + R() * .06, z, .13 + R() * .1, .46, .32, 0, 0, (R() - .5) * .12)
const table = (x, z, r = 1) => { part('cyl', '#94694d', x, .98, z, 2.2 * r, .12, 2.2 * r); part('cyl', wood, x, .5, z, .3, 1, .3); solid(x, z, .8 * r, .8 * r, 1); for (let i = 0; i < 4; i++) { const a = i * Q + .4; part('cyl', '#7d5845', x + sin(a) * 1.55 * r, .3, z + cos(a) * 1.55 * r, .6, .56, .6) } part('cyl', '#c9a05a', x + .3, 1.16, z, .2, .26, .2); part('cyl', '#efe6d2', x - .35, 1.06, z + .2, .5, .05, .5); part('ball', '#9a5a34', x - .35, 1.14, z + .2, .26, .2, .26) }
const rug = (x, z, w, d, c) => { box(c, x, .09, z, w, .03, d); box(gold, x, .095, z, w - .4, .03, d - .4); box(c, x, .1, z, w - .6, .035, d - .6); for (const s of [-1, 1]) box(cream, x, .09, z + s * d / 2, w, .025, .16) }
function hearth(x, z, ry) { const s = Math.sign(x) || 1; box(stone2, x, 1.3, z, 1.2, 2.6, 3.4); box('#8f8478', x, 3.6, z, .9, 2.4, 2.2); box(ink, x - s * .5, .8, z, .5, 1.4, 1.9); box(stone, x - s * .1, 2.7, z, 1.6, .24, 3.8); solid(x, z, .8, 1.8, 4); const p = world(x - s * .72, z, .12); fires.push({ pos: p, size: .62, hearth: true, village: true }); void ry }

const interior = {
  guild(w, d, h) {
    const L = -w / 2, B = -d / 2
    counter(1.5, B + 3.6, 7.500); shelf(1.5, B + .5, 7, false, (x, y, z, r, i) => (r + i) % 5 === 0 ? bottle(x, y, z) : book(x, y, z)); box('#efe6d2', .2, 1.24, B + 3.6, .5, .06, .7, 0, .3); box('#efe6d2', 2.6, 1.24, B + 3.7, .5, .1, .6, 0, -.2); part('orb', '#a6d5e6', 4.3, 1.6, B + 3.6, .6, .6, .6, 0, 0, 0, true); part('cyl', gold, 4.3, 1.28, B + 3.6, .5, .16, .5)
    spots.guild = { keeper: Object.assign(world(1.5, B + 2.3), {}), desk: world(1.5, B + 4.9), mira: Object.assign(world(w / 2 - 3.6, -.6), { yaw: turnY - Q * .7 }), rest: [[-5.6, 2.2, 1.9], [-3.1, 4.4, -2.4], [5.4, 4.9, -2.2]].map(([x, z, y]) => Object.assign(world(x, z), { yaw: turnY + y })), door: world(0, d / 2 + 3.4), inside: world(0, d / 2 - 2.4) }
    hearth(w / 2 - .7, -1.8); table(-4.8, 4.2); table(4.6, 5); table(6.8, 2.2, .8); rug(0, 1.6, 4, 8, red); barrel(L + 1, d / 2 - 1.2); barrel(L + 1.9, d / 2 - 1); crate(L + 1.1, d / 2 - 2.3)
    for (const x of [-6.500, 7.8]) { box(red, x, 4.7, B + .28, 1.5, 2.6, .06); box(gold, x, 4.8, B + .33, .6, .6, .05, 0, 0, .785) } for (const [x, a] of [[-3.8, 0], [-2.700, .2]]) { box('#cfd6da', x, 4.7, B + .4, .12, 2, .05, 0, 0, .7 + a); box('#cfd6da', x, 4.7, B + .42, .12, 2, .05, 0, 0, -.7 - a) }
    // uppdragstavlan
    const bx = L + .42, bz = -3.2; box(wood, bx - .08, 2.35, bz, .2, 3.3, 5.6); for (const s of [-1, 1]) box(wood2, bx, 2.1, bz + s * 2.85, .3, 4.2, .3); box(wood2, bx + .05, 4.15, bz, .5, .3, 6.3); box(shade(blue, 0), bx + .2, 4.4, bz, .9, .14, 6.6, 0, 0, .35)
    const c = document.createElement('canvas'); c.width = 1400; c.height = 820; const b = picture(c, bx + .06, 2.32, bz, 5.3, 3.1, Q); G.questBoard = { canvas: c, tex: b.tex, pos: world(bx + 1.2, bz), mesh: b.mesh }; sign('Quest Board', null, bx + .33, 4.55, bz, 3.4, .72, Q); box(wood, bx + .28, 4.55, bz, .06, .82, 3.5); solid(bx, bz, .3, 3, 4)
  },
  tomes(w, d) {
    const B = -d / 2; counter(0, B + 3.2, 5, '#4f4068'); shelf(-3.4, B + .5, 6, false, book); shelf(3.4, B + .5, 6, false, book); shelf(-w / 2 + .5, -.4, 4.4, true, book); shelf(w / 2 - .5, -.4, 4.4, true, book); rug(0, 1.6, 4.4, 5, '#5b4a86')
    for (const [x, c] of [[-1.600, '#c8504a'], [0, '#5b8fc4'], [1.6, '#9a6fb5']]) { box(c, x, 1.28, B + 3.2, .55, .14, .7, 0, .2 * x); part('gem', '#f7ecd0', x, 1.4, B + 3.2, .16, .08, .16, 0, 0, 0, true) }
    for (const s of [-1, 1]) { part('cyl', wood, s * 3.4, .6, 3.2, .3, 1.2, .3); box('#a97b55', s * 3.4, 1.25, 3.2, 1, .1, .8, .35); box(cream, s * 3.4, 1.33, 3.2, .8, .06, .6, .35); part('orb', '#b9a6e6', s * 5.600, 3.700, 4, .5, .5, .5, 0, 0, 0, true) } for (let i = 0; i < 9; i++) book(-4.6 + R() * .3, .08 + i * .0, 3.800 + i * .16)
    spots.tomes = { keeper: world(0, B + 1.9), desk: world(0, B + 4.4) }
  },
  potions(w, d) {
    const B = -d / 2; counter(0, B + 3, 5.4, '#4a5f45'); shelf(-3.1, B + .5, 5.6, false, bottle); shelf(3.1, B + .5, 5.6, false, bottle); shelf(-w / 2 + .5, .4, 3.8, true, bottle); for (let i = -2; i <= 2; i++) bottle(i * .8, 1.2, B + 3)
    part('orb', ink, w / 2 - 2, .75, 1.6, 1.9, 1.5, 1.9); part('cyl', '#a6d25a', w / 2 - 2, 1.24, 1.6, 1.5, .1, 1.5, 0, 0, 0, true); part('ring', ink, w / 2 - 2, 1.32, 1.6, 1.7, 1.7, 2.4, Q); solid(w / 2 - 2, 1.6, .9, .9, 1.5); spots.cauldron = world(w / 2 - 2, 1.6, 1.3)
    for (let i = 0; i < 7; i++) { const x = -w / 2 + 1.5 + i * 1.6; box('#5f7a3f', x, 4.0, -1.2, .3, .8, .24, .2); box('#8a6fa0', x + .4, 4.1, -1.2, .2, .55, .2, -.2) } rug(0, 1.8, 3.4, 4, '#4d7a5a'); crate(-w / 2 + 1.2, d / 2 - 1.3); crate(-w / 2 + 1.2, d / 2 - 1.3, .7, .9)
    spots.potions = { keeper: world(0, B + 1.8), desk: world(0, B + 4.2) }
  },
  weapons(w, d) {
    const B = -d / 2; counter(-1, B + 3, 5.4, '#6a4a42')
    const blade = (x, y, z, l, r = 0) => { box('#cfd6da', x, y, z, .14, l, .05, 0, 0, r); box(gold, x + sin(r) * l * .5, y - cos(r) * l * .5, z, .42, .08, .1, 0, 0, r); box(ink, x + sin(r) * l * .62, y - cos(r) * l * .62, z, .07, .3, .07, 0, 0, r) }
    box('#5e4033', -1, 2.7, B + .32, 7, 2.6, .14); for (let i = 0; i < 6; i++) blade(-3.9 + i * 1.15, 2.8, B + .46, 1.2 + (i % 3) * .3); for (let i = 0; i < 3; i++) { part('cyl', wood, 4 + i * .7, 1.5, B + .5, .09, 3, .09, .1); i % 2 ? box('#8b93a0', 4 + i * .7, 2.8, B + .4, .6, .45, .4) : part('gem', '#cfd6da', 4 + i * .7, 3.1, B + .4, .24, .8, .1) }
    const ax = w / 2 - 2.2, az = 1; box(ink, ax, .35, az, .7, .7, .7); box('#5b5d68', ax, .85, az, 1.5, .36, .7); part('cone', '#5b5d68', ax + 1, .88, az, .36, .7, .36, 0, 0, -Q); solid(ax, az, .8, .5, 1.1); spots.anvil = Object.assign(world(ax - 1.2, az), { yaw: turnY + Q, hit: world(ax - .1, az, 1.05) }); hearth(w / 2 - .7, -2.4); part('cyl', '#7a5140', w / 2 - 1.2, .5, 3.4, 1, 1, 1); part('cyl', '#5b8fa4', w / 2 - 1.2, 1, 3.4, .84, .06, .84); solid(w / 2 - 1.2, 3.4, .5, .5, 1)
    for (let i = 0; i < 4; i++) { const x = -w / 2 + .5; part('cyl', '#7a4c33', x, 2.4, -1 + i * 1.1, .07, 2.200, .07, .06); part('ring', '#7a4c33', x + .1, 2.4, -1 + i * 1.1 + .1, .8, 2, 1, 0, Q) } barrel(-w / 2 + 1, d / 2 - 1.2); for (let i = 0; i < 4; i++) box('#cfd6da', -w / 2 + .8 + i * .13, 1.3, d / 2 - 1.2, .07, 1.5, .03, .1, i, .1 * i - .15)
    spots.weapons = { keeper: world(-1, B + 1.8), desk: world(-1, B + 4.2) }
  },
  armour(w, d) {
    const B = -d / 2; counter(0, B + 3, 5.4, '#565d6c'); const stand = (x, z, c, ry = 0) => { part('cyl', wood, x, .6, z, .12, 1.2, .12); part('cyl', wood, x, .06, z, .8, .12, .8); part('bell', c, x, 1.45, z, .85, 1, .6, 0, ry); for (const s of [-1, 1]) part('orb', c, x + s * .48 * cos(ry), 1.85, z - s * .48 * sin(ry), .42, .36, .42); part('orb', c, x, 2.35, z, .5, .56, .52); box(ink, x + sin(ry) * .24, 2.36, z + cos(ry) * .24, .34, .07, .08, 0, ry); solid(x, z, .5, .5, 2.4) }
    stand(-w / 2 + 1.5, -.6, '#aab4c0', Q); stand(-w / 2 + 1.5, 1.8, '#7a5a42', Q); stand(w / 2 - 1.5, -.6, '#4b5673', -Q); stand(w / 2 - 1.5, 1.8, '#b08a4a', -Q)
    box('#5e4033', 0, 2.8, B + .32, 9, 2.4, .14); for (let i = 0; i < 5; i++) { const c = R.pick([red, blue, '#4d7a5a', '#aab4c0', '#8a6a3c']); part('cyl', wood, -3.6 + i * 1.8, 2.8, B + .46, 1.4, .1, 1.4, Q); part('cyl', c, -3.6 + i * 1.8, 2.8, B + .5, 1.2, .1, 1.2, Q); part('orb', gold, -3.6 + i * 1.8, 2.8, B + .56, .36, .36, .2) } rug(0, 1.8, 3.4, 4, '#5b6577'); for (let i = 0; i < 5; i++) box(R.pick([red, blue, cream, '#4d7a5a']), 1.4 + (i % 2) * .7, 1.26 + Math.floor(i / 2) * .16, B + 3, .6, .14, .7)
    spots.armour = { keeper: world(0, B + 1.8), desk: world(0, B + 4.2) }
  },
  inn(w, d) {
    const B = -d / 2; counter(-1.500, B + 3, 6, '#8a5a3c'); shelf(-1.5, B + .5, 6.6, false, (x, y, z, r, i) => i % 3 ? bottle(x, y, z) : part('cyl', '#c9a05a', x, y + .15, z, .22, .3, .22)); hearth(w / 2 - .7, -.6); table(-4.6, 2.6); table(0, 3.4, .9); table(4.4, 3); for (let i = 0; i < 3; i++) { part('cyl', '#7a5140', -w / 2 + 1, .8 + (i === 2 ? 1.1 : 0), B + 4 + (i === 2 ? .6 : i * 1.2), 1.1, 1.2, 1.1, 0, 0, Q) } solid(-w / 2 + 1, B + 4.6, .7, 1.2, 2); rug(1, .4, 4, 2.4, '#a8643c')
    spots.inn = { keeper: world(-1.5, B + 1.8), desk: world(-1.5, B + 4.2), bard: Object.assign(world(w / 2 - 2.8, -2.6), { yaw: turnY - .8 }), seats: [[-4.6, 2.6], [0, 3.4], [4.4, 3]].map(([x, z]) => Object.assign(world(x + 1.5, z + .4), { yaw: turnY - Q * 1.1 })) }
  },
}

// ---------- Torg, marknad, gård, arena, stall ----------
function plaza() {
  const { x, z, r } = PLAZA; frame(x, z, 0, () => {
    part('cyl', stone, 0, .35, 0, 9.4, .7, 9.4); part('cyl', '#5fa3b5', 0, .56, 0, 8.5, .32, 8.5, 0, 0, 0, false); part('cyl', stone2, 0, .8, 0, 2, 1.4, 2); part('cyl', stone, 0, 1.6, 0, 4, .3, 4); part('cyl', '#5fa3b5', 0, 1.7, 0, 3.5, .2, 3.5); part('bell', stone, 0, 2.5, 0, 1, 1.8, 1); part('orb', '#8f869a', 0, 3.6, 0, .8, .7, .8); box('#8f869a', 0, 4.6, 0, .2, 2, .2); box('#8f869a', 0, 4, 0, .9, .16, .2); part('gem', '#8fd0ea', 0, 5.900, 0, .5, .9, .5, 0, 0, 0, true); solid(0, 0, 3.6, 3.6, 1.2); solid(0, 0, 4.5, 2.2, 1.2); solid(0, 0, 2.2, 4.5, 1.2); spots.fountain = world(0, 0, 1.8)
    for (let i = 0; i < 8; i++) { const a = i / 8 * TAU + .39; lamp(sin(a) * (r - 1.3), cos(a) * (r - 1.3)) }
    for (let i = 0; i < 4; i++) { const a = i * Q + Q / 2; box('#8d6748', sin(a) * 7.6, .5, cos(a) * 7.6, 2.4, .12, .7, 0, a); for (const s of [-1, 1]) box(ink, sin(a) * 7.6 + cos(a) * s, .25, cos(a) * 7.6 - sin(a) * s, .12, .5, .6, 0, a); (spots.benches ??= []).push(Object.assign(world(sin(a) * 7.6, cos(a) * 7.6), { yaw: a })) }
  }, CITY.h)
}
function stall(x, z, ry, c, goods) { frame(x, z, ry, () => { box(wood2, 0, .5, 0, 2.8, 1, 1.2); for (const i of [-1, 1]) for (const j of [-1, 1]) part('cyl', wood, i * 1.4, 1.25, j * .8, .1, 2.5, .1); for (let k = -3; k <= 3; k++) box(k % 2 ? cream : c, k * .46, 2.62, .1, .46, .1, 2.3, .2); for (let k = 0; k < 12; k++) part(goods[0], R.pick(goods.slice(1)), (R() - .5) * 2.4, 1.14, (R() - .5) * .8, .3, .28, .3); solid(0, 0, 1.4, .7, 2) }, CITY.h); (spots.stalls ??= []).push(new T.Vector3(x - sin(ry) * 1.4, CITY.h, z - cos(ry) * 1.4)); spots.stalls.at(-1).yaw = ry }
function fence(x1, z1, x2, z2) { const l = hypot(x2 - x1, z2 - z1), n = Math.round(l / 2); for (let i = 0; i <= n; i++) { const t = i / n; part('cyl', wood, x1 + (x2 - x1) * t, .65, z1 + (z2 - z1) * t, .18, 1.3, .18) } const a = Math.atan2(z1 - z2, x2 - x1); for (const y of [.5, 1.05]) box(wood2, (x1 + x2) / 2, y, (z1 + z2) / 2, l, .12, .1, 0, a); solid((x1 + x2) / 2, (z1 + z2) / 2, abs(x2 - x1) / 2 + .1, abs(z2 - z1) / 2 + .1, 1.2) }
function grounds() {
  const { a, b } = YARD; frame(YARD.x, YARD.z, 0, () => {
    fence(-a, b, a, b); fence(-a, -b, -4, -b); fence(4, -b, a, -b); fence(-a, -b, -a, b); fence(a, -b, a, b); sign('Training Yard', 'Practice makes perfect', 0, 3.4, -b + .02, 5.6, 1.3, PI); for (const s of [-1, 1]) part('cyl', wood, s * 3, 2, -b, .24, 4, .24); box(wood, 0, 3.4, -b + .08, 5.900, 1.5, .1)
    spots.dummies = [[-10, 6], [-5, 8], [0, 9], [5, 8], [10, 6]].map(([x, z]) => world(x, z)); spots.trainer = Object.assign(world(-9, -8), { yaw: .4 }); for (const x of [-14, 13]) { box('#5e4033', x, 1, 11, 2.4, 2, .3); for (let i = -2; i < 3; i++) box('#cfd6da', x + i * .4, 1.5, 10.8, .1, 1.6, .05, .1) } for (const [x, z] of [[14, -10], [14, -5]]) { part('cyl', '#d9c9a0', x, 1.6, z, 1.8, .5, 1.8, 0, 0, Q); part('cyl', red, x - .27, 1.6, z, 1.1, .03, 1.1, 0, 0, Q); part('cyl', '#f7ecd0', x - .29, 1.6, z, .5, .03, .5, 0, 0, Q); for (const s of [-1, 1]) box(wood, x + .3, .9, z + s * .6, .12, 1.8, .12) } barrel(-15, -12); crate(-14, -12.500)
  }, CITY.h)
  frame(ARENA.x, ARENA.z, 0, () => { const n = 28; for (let i = 0; i < n; i++) { const t = (i + .5) / n * TAU, x = sin(t) * ARENA.r, z = cos(t) * ARENA.r, gate = i === 13 || i === 14; if (!gate) { box(stone, x, .8, z, 3.5, 1.6, .7, 0, t); box(stone2, x, 1.65, z, 3.6, .2, .9, 0, t); solid(x, z, 1.2, 1.2, 1.6) } if (i % 4 === 1 && !gate) banner(sin(t) * (ARENA.r + .8), 0, cos(t) * (ARENA.r + .8), i % 8 === 1 ? red : blue, 1.2); if (!gate) for (let k = 0; k < 2; k++) box(k ? '#94694d' : '#8a6349', sin(t) * (ARENA.r + 1.8 + k * 1.3), .5 + k * .6, cos(t) * (ARENA.r + 1.8 + k * 1.3), 3.900, 1 + k * 1.2, 1.2, 0, t) } sign('The Arena', 'Champions welcome', 0, 4.1, -ARENA.r - .2, 5.4, 1.4, PI); for (const s of [-1, 1]) part('cyl', wood, s * 2.900, 2.4, -ARENA.r, .3, 4.8, .3); box(wood, 0, 4.1, -ARENA.r - .1, 5.700, 1.6, .1); spots.arena = world(0, -ARENA.r + 2.2); spots.arenaKeeper = Object.assign(world(4.6, -ARENA.r - 1.8), { yaw: PI }); spots.crowd = [3, 7, 9, 19, 21, 25].map(i => { const t = (i + .5) / n * TAU; return Object.assign(world(sin(t) * (ARENA.r + 2.4), cos(t) * (ARENA.r + 2.4)), { yaw: t + PI, up: 1.4 }) }) }, CITY.h)
  frame(STABLE.x, STABLE.z, PI, () => { const { a: w } = STABLE; box(cream, 0, 2, -7, w * 2, 4, .4); solid(0, -7, w, .3, 4); for (const s of [-1, 1]) { box(cream, s * w, 2, -3.500, .4, 4, 7); solid(s * w, -3.5, .3, 3.5, 4) } for (let i = -2; i <= 2; i++) part('cyl', wood, i * w / 2, 2, 0, .3, 4, .3); for (const s of [-1, 1]) box(shade('#a8643c', s * .02), 0, 4.9, -3.5 + s * 2.1, w * 2 + 1.4, .3, 4.900, s * .42); for (let i = -1; i <= 1; i++) { box(wood2, i * w * .5, .8, -3.4, .16, 1.6, 6.6); solid(i * w * .5, -3.4, .15, 3.3, 1.6) } sign('Hoof & Halter', 'Horses', 0, 3.1, .62, 5.4, 1.3); box(wood, 0, 3.1, .52, 5.7, 1.5, .1); for (let i = 0; i < 5; i++) box('#d9b560', -w + 2 + i * .1, .4 + (i % 3) * .7, 2 + (i % 2) * 1.1, 1.3, .7, 1); solid(-w + 2.200, 2.5, .8, 1, 1.5); spots.stalls4 = [-1.5, -.5, .5, 1.5].map(i => Object.assign(world(i * w * .5, -3.6), { yaw: turnY })); spots.stable = Object.assign(world(4, 2.6), { yaw: turnY }) }, CITY.h)
  frame(GAOL.x, GAOL.z, 0, () => { const { a: w, b: d } = GAOL; box(stone, 0, 2.6, -d, w * 2, 5.200, .6); solid(0, -d, w, .4, 5); for (const s of [-1, 1]) { box(stone, s * w, 2.6, 0, .6, 5.2, d * 2); solid(s * w, 0, .4, d, 5) } box(stone2, 0, 5.3, 0, w * 2 + .8, .4, d * 2 + .8); for (let i = -7; i <= 7; i++) if (abs(i) > 1) box(ink, i * .9, 2.5, d, .12, 5, .12); solid(-w / 2 - .8, d, w / 2 - .7, .2, 5); solid(w / 2 + .8, d, w / 2 - .7, .2, 5); sign('City Gaol', null, 0, 5.9, d + .3, 4, 1); box(wood, 0, 5.9, d + .22, 4.2, 1.2, .1); box('#8d6748', -w + 1.6, .5, -d + 2, 2, .2, 1); spots.gaol = world(0, -1) }, CITY.h)
}
function district() {
  const taken = [...halls.map(h => { const s = abs(Math.round(h.ry / Q)) % 2; return [h.x, h.z, (s ? h.d : h.w) / 2 + 2, (s ? h.w : h.d) / 2 + 2] }), [YARD.x, YARD.z, YARD.a + 1.5, YARD.b + 2], [ARENA.x, ARENA.z, ARENA.r + 5, ARENA.r + 5], [STABLE.x, STABLE.z, STABLE.a + 1, STABLE.b + 1], [GAOL.x, GAOL.z, GAOL.a + 1.500, GAOL.b + 2]]
  const roofs = ['#9c463d', '#8a3f44', '#ab6140', '#3d6c70', '#5b6a88', '#7a5276', '#a87a3c'], walls = [cream, '#e8d3b4', '#e6dccb', '#dcc7b8', '#d8dccb', '#e2cfa8']; let n = 0
  const clear = (x, z, a, b) => !taken.some(([p, q, c, d]) => abs(x - p) < a + c && abs(z - q) < b + d) && abs(x) + a < 94 && z + b < 100 && z - b > -96 && [[-a, -b], [a, -b], [-a, b], [a, b], [0, b], [0, -b], [a, 0], [-a, 0]].every(([u, v]) => street(x + u, z + v) > .5)
  const put = (x, z, ry, w, d) => { const odd = abs(Math.round(ry / Q)) % 2, a = (odd ? d : w) / 2 + .5, b = (odd ? w : d) / 2 + .5; if (!clear(x, z, a, b)) return false; taken.push([x, z, a, b]); n++; frame(x, z, ry, () => house(w, d, 5.6 + R() * 2.2, R.pick(roofs), R.pick(walls), Math.floor(R() * 60)), CITY.h); return true }
  for (const [x1, z1, x2, z2, hw] of streets) { const vert = x1 === x2, l = vert ? abs(z2 - z1) : abs(x2 - x1); for (const side of [-1, 1]) for (let t = 4; t < l - 4; t += 1.5) { const w = 6.4 + R() * 2.6, d = 6.4 + R() * 1.8, off = side * (hw + 1.8 + d / 2); const ok = vert ? put(x1 + off, Math.min(z1, z2) + t, side > 0 ? -Q : Q, w, d) : put(Math.min(x1, x2) + t, z1 + off, side > 0 ? PI : 0, w, d); if (ok) t += w } }
  // gröna hörn, brunnar och gatlyktor i det som blev över
  for (const [x1, z1, x2, z2, hw] of streets) { const vert = x1 === x2, l = vert ? abs(z2 - z1) : abs(x2 - x1); for (let t = 6; t < l; t += 13) for (const s of [-1, 1]) { const x = vert ? x1 + s * (hw + .5) : Math.min(x1, x2) + t, z = vert ? Math.min(z1, z2) + t : z1 + s * (hw + .5); if (abs(x) < 95 && z < 101 && z > -92 && street(x, z) > .2 && !taken.some(([p, q, c, d]) => abs(x - p) < c - .6 && abs(z - q) < d - .6)) frame(x, z, 0, () => lamp(0, 0), CITY.h) } }
  for (let i = 0; i < 900 && cityTrees.length < 70; i++) { const x = R.range(-92, 92), z = R.range(-94, 98); if (street(x, z) > 2 && !taken.some(([p, q, c, d]) => abs(x - p) < c + 1.2 && abs(z - q) < d + 1.2) && !cityTrees.some(([a, b]) => hypot(a - x, b - z) < 5)) cityTrees.push([x, z]) }
  for (const [x, z] of [[24, 48], [-46, 44], [-70, -30], [70, -20]]) if (street(x, z) > 1.5 && !taken.some(([p, q, c, d]) => abs(x - p) < c && abs(z - q) < d)) frame(x, z, 0, () => { part('cyl', stone2, 0, .5, 0, 2.2, 1, 2.2); part('cyl', '#3f6f80', 0, .95, 0, 1.7, .1, 1.7); for (const s of [-1, 1]) box(wood, s * .95, 1.5, 0, .16, 2.4, .16); part('cone', '#9c463d', 0, 3.1, 0, 3, 1.1, 3); solid(0, 0, 1.1, 1.1, 1.4) }, CITY.h)
  return n
}
function mill(x, z) {
  const y = height(x, z); frame(x, z, 0, () => { part('bell', cream, 0, 5, 0, 6, 10, 6); part('cone', red, 0, 11.5, 0, 6.4, 4, 6.4); box(wood, 0, 1.3, 2.9, 1.5, 2.6, .5); solid(0, 0, 2.7, 2.7, 12); for (let i = 0; i < 4; i++) crate(3.6 + (i % 2), -1 + i * .7) })
  const g = new T.Group(); g.position.set(x, y + 8, z + 3.2); G.scene.add(g); mills.push(g); const w = toon({ color: wood }), c = toon({ color: cream })
  for (let i = 0; i < 4; i++) { const arm = new T.Group(); arm.rotation.z = Q * i; g.add(arm); const add = (mat, x, y, z, sx, sy, sz) => { const m = new T.Mesh(shapes.box, mat); m.position.set(x, y, z); m.scale.set(sx, sy, sz); m.castShadow = true; arm.add(m) }; add(w, 0, 3, 0, .2, 6, .22); add(c, .68, 3.7, 0, 1.1, 4.4, .08); for (let k = 0; k < 4; k++) add(w, .6, 2 + k * 1.1, .04, 1.3, .08, .1) }
}
function fire(x, z, size = 1) {
  const y = height(x, z); frame(x, z, 0, () => { for (let i = 0; i < 8; i++) part('ball', '#6e6570', sin(i * .785) * size, .16, cos(i * .785) * size, .6 * size, .5 * size, .6 * size); for (let i = 0; i < 4; i++) part('cyl', wood, 0, .35 * size, 0, .2 * size, 1.6 * size, .2 * size, 1.15, i * .8) })
  const f = { pos: new T.Vector3(x, y, z), size, village: size <= 1 }; fires.push(f); return f
}
function village(x, z, i) {
  const roofs = [red, blue, '#5e7f4d', '#96603a', '#7a5276', '#3d6c70', '#5e7f4d', '#a87a3c']; let k = i * 7
  for (const [dx, dz, ry] of [[-14, -9, Q], [14, -8, -Q], [-13, 9, Q], [14, 10, -Q], [0, -18, 0], [-1, 19, PI]]) { k++; const X = x + dx, Z = z + dz; if (road(X, Z) < 7) continue; frame(X, Z, ry, () => house(6.6 + (k % 3) * .6, 6.4, 5.4 + (k % 4) * .4, roofs[(i + (k % 3 === 0 ? 2 : 0)) % 8], k % 2 ? cream : '#e2cfa8', k), Math.min(height(X, Z), height(X + 2, Z), height(X, Z + 2), height(X - 2, Z))) }
  for (const [a, b] of [[-7, 6], [7, -6]]) if (road(x + a, z + b) > 3) frame(x + a, z + b, 0, () => { crate(0, 0); barrel(1.200, .4); crate(.2, .1, .6, .9) })
  frame(x + 5, z + 5.5, 0, () => { lamp(0, 0) }); frame(x - 5, z - 5.5, 0, () => { lamp(0, 0) }); fire(x, z, .95)
}
function tent(x, z, ry, c, s = 1) {
  const skin = R.pick(['#9a7b58', '#8c6a4c', '#a58a66']); frame(x, z, ry, () => {
    for (const i of [-1, 1]) { box(skin, i * 1.02 * s, 1.25 * s, 0, .12 * s, 3.2 * s, 4 * s, 0, 0, i * .68); for (const j of [-2, 2]) part('cyl', wood, i * .06 * s, 1.7 * s, j * s, .12 * s, 3.6 * s, .12 * s, 0, 0, i * .68); box(c, i * .72 * s, 1.75 * s, 0, .14 * s, .5 * s, 4.04 * s, 0, 0, i * .68) }
    part('cyl', wood, 0, 2.52 * s, 0, .14 * s, 4.6 * s, .14 * s, Q); box('#3a2d33', 0, .9 * s, -1.7 * s, 1.6 * s, 1.8 * s, .1); part('cone', cream, 0, 3 * s, 2.25 * s, .22 * s, .7 * s, .22 * s)
  }); block(x, z, 1.7 * s, 1.7 * s, 2.4 * s)
}
function camp(c) {
  const orc = c.kind === 'orc', flag = { orc: '#8c2f35', goblin: '#7f8f3a', bandit: '#c0453f' }[c.kind], n = orc ? 34 : 24; c.pos = new T.Vector3(c.x, height(c.x, c.z), c.z)
  let best = 0, bd = 1e9; for (let i = 0; i < 24; i++) { const a = i / 24 * TAU, d = road(c.x + sin(a) * (c.r + 14), c.z + cos(a) * (c.r + 14)); if (d < bd) { bd = d; best = a } } c.gate = best
  for (let i = 0; i < n; i++) {
    const a = best + (i + .5) / n * TAU, off = Math.min(i + .5, n - i - .5); if (off < 2.2) continue
    for (let k = 0; k < 5; k++) { const b = a + (k - 2) * .037 * 25 / c.r, xx = c.x + sin(b) * c.r, zz = c.z + cos(b) * c.r, h = (orc ? 3.2 : 2.2) + R() * .9; frame(xx, zz, 0, () => { part('cyl', R() > .5 ? '#6f4c3c' : '#7d5845', 0, h / 2 - .2, 0, .62, h, .62, 0, 0, (R() - .5) * .09); part('cone', '#a98058', 0, h + .08, 0, .62, .6, .62) }) }
    block(c.x + sin(a) * c.r, c.z + cos(a) * c.r, 1.35, 1.35, 3)
  }
  for (const s of [-1, 1]) { const a = best + s * (orc ? .4 : .5), h = orc ? 5.4 : 3.8; frame(c.x + sin(a) * c.r, c.z + cos(a) * c.r, 0, () => { for (const i of [-1, 1]) for (const j of [-1, 1]) part('cyl', wood, i * .9, h / 2, j * .9, .24, h, .24); box('#7d5845', 0, h, 0, 2.6, .2, 2.6); part('cone', '#9a7b58', 0, h + 2.2, 0, 4, 1.6, 4); for (const i of [-1, 1]) { box('#7d5845', i * 1.2, h + .5, 0, .12, .8, 2.5); box('#7d5845', 0, h + .5, i * 1.2, 2.5, .8, .12) } banner(0, h + 2, 0, flag, .9); solid(0, 0, 1.2, 1.2, h) }) }
  const [r, k] = orc ? [c.r - 6, 8] : [c.r - 5, 5]; for (let i = 0; i < k; i++) { const a = best + (i + .7) / (k + .4) * TAU; tent(c.x + sin(a) * r, c.z + cos(a) * r, a + PI, flag, orc ? 1.1 : c.kind === 'bandit' ? .95 : .75) }
  if (orc) { const a = best + PI, x = c.x + sin(a) * (c.r - 8), z = c.z + cos(a) * (c.r - 8); tent(x, z, a + PI, '#c08a3a', 1.7); for (const s of [-1, 1]) { const X = x + cos(a) * 4 * s - sin(a) * 3, Z = z - sin(a) * 4 * s - cos(a) * 3; frame(X, Z, 0, () => banner(0, 0, 0, flag, 1.3)) } }
  const big = fire(c.x, c.z, orc ? 1.7 : 1.1); big.camp = c
  if (orc) frame(c.x, c.z, 0, () => { for (const s of [-1, 1]) part('cyl', wood, s * 2.3, 1.1, 0, .2, 2.4, .2); part('cyl', '#4d4a55', 0, 2.2, 0, .12, 5, .12, 0, 0, Q); part('orb', '#9b5a43', 0, 2.2, 0, 2, .85, .85); part('orb', '#874a38', 1.15, 2.3, 0, .7, .6, .6) })
  for (let i = 0; i < (orc ? 14 : 8); i++) { const a = R() * TAU, r2 = c.r * (.35 + R() * .45), t = R(); frame(c.x + sin(a) * r2, c.z + cos(a) * r2, 0, () => { if (t < .4) box('#7d5845', 0, .4, 0, .9, .9, .9, 0, R() * 3); else if (t < .7) part('cyl', '#6f4c3c', 0, .55, 0, .8, 1.1, .8); else for (let k = -1; k < 2; k++) { part('cyl', wood, k * .3, .9, 0, .07, 1.9, .07, .25); part('gem', '#8f939c', k * .3, 1.9, .25, .24, .5, .08) } }) }
}
/** Ruiner längs vägarna, så att den större världen har något att hitta. */
function ruin(x, z, i) { frame(x, z, i * .7, () => { for (let k = 0; k < 7; k++) { const a = k / 7 * TAU, h = 1 + R() * 4.5, X = sin(a) * 6, Z = cos(a) * 6; if (k === 2) continue; part('cyl', '#a59c92', X, h / 2, Z, 1.1, h, 1.1); part('cyl', '#8f867d', X, .2, Z, 1.6, .4, 1.6); if (h > 3.4) box('#a59c92', X, h + .15, Z, 1.6, .35, 1.6); const p = world(X, Z); block(p.x, p.z, .55, .55, h) } for (let k = 0; k < 6; k++) box('#988f86', (R() - .5) * 11, .2, (R() - .5) * 11, 1.4, .5, .8, R() * .3, R() * 3); part('ball', '#6f8a4c', 1, .1, 1, 5, .3, 4) }) }

export function buildTowns() {
  castle(); cityWall(); plaza(); for (const h of halls) frame(h.x, h.z, h.ry, () => hall(h), CITY.h)
  grounds(); const fruit = ['ball', '#c04a3f', '#d9a441', '#7fa356'], fish = ['orb', '#8fa6b5', '#6d8a9c', '#c9a07a'], cloths = ['box', red, blue, '#4d7a5a', '#b7a0d0'], pots = ['bell', '#a8643c', '#8a6a3c', '#5b6a88']
  stall(-12.500, 3, Q, red, fruit); stall(-11.500, 17, Q * 1, '#c08a3a', pots); stall(12.5, 3, -Q, blue, fish); stall(12.5, 15, -Q, '#4d7a5a', cloths); stall(8, 25.500, PI, '#7a5276', fruit); const n = district()
  mill(150, 118); mill(-150, 40); mill(-70, 168); stops.forEach(([x, z], i) => village(x, z, i)); camps.forEach(camp)
  for (let i = 0, k = 0; i < 400 && k < 16; i++) { const a = R() * TAU, r = R.range(170, 520), x = sin(a) * r, z = cos(a) * r, d = road(x, z), h = height(x, z); if (d > 12 && d < 40 && h > -1 && h < 20 && !camps.some(c => hypot(c.x - x, c.z - z) < c.r + 16) && !stops.some(([p, q]) => hypot(p - x, q - z) < 36)) { ruin(x, z, i); k++ } }
  // ruiner runt Ash Mountains krön, kristaller på de andra topparna
  peaks.forEach((p, n) => {
    for (let i = 0; i < 13; i++) { const a = i * TAU / 13 + n, x = p.x + sin(a) * (p.flat + 1.5), z = p.z + cos(a) * (p.flat + 1.5); if (road(x, z) < 4) continue
      frame(x, z, 0, () => { if (n === 3) { const h = R() * 6 + 3; part('cyl', '#6e6277', 0, h / 2, 0, 1.9, h, 1.9); if (h > 5) box('#574c63', 0, h, 0, 2.7, .7, 2.7); solid(0, 0, .95, .95, h) } else for (let k = 0; k < 3; k++) part('gem', ['#5fa3bd', '#c4593b', '#c9b36a'][n], (R() - .5) * 2.4, 1, (R() - .5) * 2.4, 1.2 + R(), 3 + R() * 6, 1.2 + R(), (R() - .5) * .7, R() * 3, (R() - .5) * .7, true) }) }
    frame(p.x, p.z, 0, () => { for (let i = 0; i < 34; i++) { const a = R() * TAU, r = 6.500 + R() * 2.4; part('cyl', R() > .4 ? '#ddd2bd' : '#6b5650', sin(a) * r, .2, cos(a) * r, .32, 2.4 + R() * 1.8, .32, Q + (R() - .5) * .4, a + Q + (R() - .5)) } for (let i = 0; i < 26; i++) part('ball', i % 4 ? gold : '#8fd0ea', (R() - .5) * 7, .1, (R() - .5) * 7, .5, .22, .5) })
  })
  frame(122, -104, 0, () => { for (let i = 0; i < 11; i++) { const a = i * .571; part('gem', '#6fb7bd', sin(a) * 10, 1, cos(a) * 10, 1.3, 4 + (i % 3) * 1.4, 1.3, .2, a, 0, true) } })
  for (let i = 0; i < 90; i++) { const a = R() * TAU, r = 760 + R() * 200, h = 70 + R() * 120, w = 80 + R() * 120; M = new T.Matrix4(); part('cone', R.pick(['#6f8ba3', '#7b97a6', '#8597ad']), r * sin(a), h * .5 - 8, r * cos(a), w, h, w) }

  const mats = [toon(), toon({}, { lit: true })]
  for (const [key, list] of Object.entries(batches)) {
    const [k, lit] = key.split('|'), mesh = new T.InstancedMesh(shapes[k], mats[+lit], list.length); list.forEach(([m, c], i) => { mesh.setMatrixAt(i, m); mesh.setColorAt(i, col.set(c)) }); mesh.castShadow = !+lit; mesh.receiveShadow = true; mesh.computeBoundingSphere(); G.scene.add(mesh)
  }
  return n
}
