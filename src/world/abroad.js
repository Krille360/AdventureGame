/** Städerna och byarna utanför riket: alvernas Sylvanor, djurfolkets Thornfang, Lastlight och gränserna. */
import * as T from 'three'
import { G } from '../core/game.js'
import { toon } from '../gfx/toon.js'
import { crown, leafTexture } from '../gfx/leaves.js'
import { lathe } from '../gfx/kit.js'
import { height, road, roads, seats, realms, realmAt, shore, block, newRuins } from './map.js'
import { R, Q, gold, ink, wood, wood2, cream, spots, lamps, frame, world, part, box, post, solid, shade, banner, sign, tower, lamp, barrel, crate, house, fire, turnY } from './build.js'
import { still } from './stream.js'
import { sin, cos, PI, TAU, abs, hypot } from '../core/math.js'

const ivory = '#eceae2', ivory2 = '#cfd3cf', teal = '#2f8f84', teal2 = '#4fae9c', moon = '#a6f0e4', hide = '#a9825a', hide2 = '#8c6a4c', bone = '#e6dcc4', rust = '#b9552f'
const around = (n, r, fn, from = 0) => { for (let i = 0; i < n; i++) { const a = from + i / n * TAU; fn(sin(a) * r, cos(a) * r, a, i) } }
/** Plats med riktning, för folk som ska stå där. */
const stand = (x, z, yaw = 0, up) => Object.assign(world(x, z), { yaw: turnY + yaw, up })

// ---------- Alver ----------
const spire = lathe([[.5, 0], [.36, .12], [.2, .4], [.09, .72], [0, 1]], 14)
let spires = []
/** Svängt, spetsigt tak. Ritas i en egen bunt eftersom formen är egen. */
const steeple = (x, y, z, w, h, c) => { const p = world(x, z, y); spires.push([p, w, h, c]) }
function lantern(x, z, h = 3.2) { part('cyl', ivory2, x, h / 2, z, .14, h, .14); part('ring', gold, x, h + .3, z, .8, .8, 1.6); part('orb', moon, x, h + .3, z, .46, .56, .46, 0, 0, 0, true); lamps.push({ pos: world(x, z, h), street: true }); post(x, z, .2, 3) }
function elfHouse(w, h, c, two) {
  part('cyl', '#b9c0bf', 0, .25, 0, w + .5, .8, w + .5); part('cyl', ivory, 0, h / 2 + .3, 0, w, h, w); part('cyl', ivory2, 0, h + .2, 0, w + .3, .3, w + .3); steeple(0, h + .3, 0, w * 1.42, w * 1.05, c)
  if (two) { part('cyl', ivory, w * .42, h * .8 + .6, -w * .2, w * .5, h * 1.6, w * .5); steeple(w * .42, h * 1.6 + .6, -w * .2, w * .78, w * 1, shade(c, .05)) }
  box(wood2, 0, 1.4, w / 2 - .04, 1.5, 2.7, .3); part('cyl', wood2, 0, 2.7, w / 2 - .04, 1.5, .3, 1.5, Q); part('orb', gold, .4, 1.4, w / 2 + .16, .13, .13, .13)
  for (const a of [-1.15, 1.15, 2.4, -2.4]) { part('cyl', '#f3e6a8', sin(a) * w * .485, h * .62, cos(a) * w * .485, 1.05, .3, 1.05, Q, 0, -a, true); part('ring', gold, sin(a) * w * .5, h * .62, cos(a) * w * .5, 1.2, 1.2, 2, 0, a) }
  for (let i = 0; i < 7; i++) { const a = R() * TAU; part('ball', R.pick(['#6fb09c', '#8fd0bd', '#d8f5ff']), sin(a) * w * .5, .6 + R() * h * .9, cos(a) * w * .5, .7, .55, .7) }
  post(0, 0, w / 2 + .1, h)
}
/** Öppen paviljong med disk. Köpmannen står bakom, kunden framför. */
function pavilion(name, sub, c, fill) {
  part('cyl', '#c5ccca', 0, .08, 0, 9.4, .22, 9.4); around(6, 4, (x, z) => { part('cyl', ivory, x, 1.9, z, .4, 3.8, .4); part('orb', gold, x, 3.8, z, .55, .3, .55); post(x, z, .25, 4) }, PI / 6)
  part('cyl', ivory2, 0, 4, 0, 9.2, .3, 9.2); steeple(0, 4.1, 0, 10.6, 5.2, c); box(ivory, 0, .6, .6, 4.6, 1.1, .8); box(gold, 0, 1.18, .6, 4.9, .1, 1); solid(0, .6, 2.4, .55, 1.2)
  sign(name, sub, 0, 3.3, 4.2, 4.8, 1.05); for (let i = 0; i < 9; i++) fill((i - 4) * .5, 1.24, .6, i); box(wood2, 0, 1.2, -3, 3.4, 2.4, .5); for (let r = 0; r < 3; r++) for (let i = 0; i < 8; i++) fill((i - 3.5) * .4, .55 + r * .8, -2.65, i + r); solid(0, -3, 1.8, .4, 3)
  return stand(0, -.7)
}
const vial = (x, y, z) => { const c = R.pick(['#8fe6e0', '#b9a6ff', '#7fd08a', '#ffd8f0']); part('orb', c, x, y + .14, z, .2, .26, .2, 0, 0, 0, true); part('cyl', gold, x, y + .32, z, .08, .12, .08) }
const scroll = (x, y, z) => part('cyl', R.pick([cream, '#d8e6e0', '#c9b98f']), x, y + .1, z, .14, .36, .14, Q, 0, R() * .3)
const leafBlade = (x, y, z, i) => i % 2 ? part('gem', '#dfeef0', x, y + .3, z, .1, .8, .05, .3) : part('gem', teal2, x, y + .16, z, .2, .3, .2)

function sylvanor(c) {
  const S = spots.abroad.elf = { keep: {}, guards: [], idle: [] }
  frame(c.x, c.z, 0, () => {
    // Världsträdet
    part('bell', '#d2ccd0', 0, 11, 0, 9, 24, 9); part('bell', '#c4bdc3', 0, 2.2, 0, 13, 4.6, 13); around(9, 7, (x, z, a) => { part('cone', '#c9c2c8', x, .9, z, 2.4, 7.5, 2.4, Q * .82 * cos(a), 0, -Q * .82 * sin(a)) }); post(0, 0, 6.4, 24)
    around(6, 6, (x, z, a, i) => part('cyl', '#cbc4ca', x * .9, 22 + (i % 2) * 2, z * .9, 1.3, 13, 1.3, .85 * cos(a), 0, -.85 * sin(a)))
    around(10, 9.5, (x, z, a, i) => { const y = 9 + (i % 3) * 2.6; box(ink, x, y + 2.2, z, .05, 4.4, .05); part('orb', i % 2 ? moon : '#ffe6a0', x, y, z, .7, .9, .7, 0, 0, 0, true) }); for (let i = 0; i < 8; i++) part('orb', moon, sin(i) * 4.3, 2 + i * 1.6, cos(i) * 4.3, .3, .3, .3, 0, 0, 0, true)
    const leaves = new T.Mesh(crown([[0, 34, 0, 9.5], [10, 29, 3, 7.5], [-9, 30, -4, 8], [2, 28, -11, 7.5], [-3, 28, 11, 7.5], [8, 26, -8, 5.5], [-9, 25, 8, 5.5]], 1150, 1.9), toon({ map: leafTexture('broad'), alphaTest: .5, side: T.DoubleSide, vertexColors: true, color: '#8fdcc6' }, { wind: .006 })); leaves.position.copy(world(0, 0, 0)); leaves.castShadow = leaves.receiveShadow = true; G.scene.add(still(leaves, c.x, c.z, 760))
    // butiker runt torget
    const shops = [['tomes', 'Starlit Scrolls', 'Magic Tomes', '#5b4a9a', scroll], ['weapons', 'Silverleaf Arms', 'Weapons', teal, leafBlade], ['potions', 'Dewdrop Remedies', 'Potions', '#4d8a5a', vial], ['armour', 'The Woven Moon', 'Armour', '#7a5a8a', scroll]]
    shops.forEach(([id, n, sub, col, fill], i) => { const a = Q / 2 + i * Q; frame(c.x + sin(a) * 26, c.z + cos(a) * 26, a + PI, () => { S.keep[id] = pavilion(n, sub, col, fill) }) })
    // hus längs ringen
    around(20, 1, (x, z, a, i) => { const inner = i % 2, r = inner ? 34.5 : 48, off = min4(a); if (off * r < 6.5) return; frame(c.x + x * r, c.z + z * r, inner ? a : a + PI, () => elfHouse(5.4 + (i % 3) * .7, 4 + (i % 4) * .5, [teal, teal2, '#3f7f9a', '#6a5a9a'][i % 4], i % 3 === 0)) }, .16)
    // palatset i norr
    frame(c.x, c.z - 57, 0, () => {
      for (const [x, z, w, h, col] of [[0, -3, 9, 22, teal], [-8, 0, 5, 15, teal2], [8, 0, 5, 15, teal2], [-13, 3, 3.6, 10, '#3f7f9a'], [13, 3, 3.6, 10, '#3f7f9a']]) { part('cyl', ivory, x, h / 2, z, w, h, w); for (const l of [.4, h * .5, h - .2]) part('cyl', gold, x, l, z, w * 1.06, .22, w * 1.06); steeple(x, h, z, w * 1.5, w * 1.7, col); around(8, w * .49, (u, v, a) => box('#f3e6a8', x + u, h * .74, z + v, .5, 2, .24, 0, a, 0, true)); post(x, z, w / 2, h) }
      box(ivory2, 0, .2, 5, 9, .4, 5); part('cyl', wood2, 0, 3.4, 1.4, 3.2, .4, 3.2, Q); box(wood2, 0, 1.8, 1.4, 3.2, 3.4, .4); part('ring', gold, 0, 3.4, 1.7, 3.6, 3.6, 3); for (const s of [-1, 1]) { banner(s * 5.5, 0, 6, teal, 1.3); lantern(s * 3.4, 7.6, 3.6) } S.ruler = stand(0, 6.4)
    })
    around(4, 1, (x, z, a) => { for (const s of [-1, 1]) for (const r of [22, 33, 53]) lantern(x * r + cos(a) * s * 4, z * r - sin(a) * s * 4)
      if (z > -.5) { frame(c.x + x * c.r, c.z + z * c.r, a, () => { for (const s of [-1, 1]) { part('cyl', ivory, s * 4.4, 4, 0, 1.3, 8, 1.3); steeple(s * 4.4, 8, 0, 2.2, 3.4, teal); post(s * 4.4, 0, .7, 8); banner(s * 6, 0, .6, teal, 1.2) } part('ring', gold, 0, 7, 0, 8.8, 8.8, 9); part('gem', moon, 0, 11.6, 0, 1, 1.8, 1, 0, 0, 0, true); if (z > .5) sign('Sylvanor', 'Realm of the Elves', 0, 8.8, .2, 5.4, 1.4); for (const s of [-1, 1]) S.guards.push(stand(s * 3, 1.6)) }) } })
    // speglande dammar
    for (const s of [-1, 1]) frame(c.x + s * 17.5 * .7, c.z + 21, 0, () => { part('cyl', ivory2, 0, .25, 0, 5.6, .5, 5.6); part('cyl', '#7fd0d8', 0, .42, 0, 4.8, .2, 4.8); part('gem', moon, 0, 1.6, 0, .6, 1.3, .6, 0, 0, 0, true); post(0, 0, 2.6, .8) })
    S.master = stand(-6.5, 15, -.3); S.idle = [stand(9, 16, 2.4), stand(-13, 12, 1.2), stand(15.5, -9, -1), stand(3.5, 24, .5)]
  })
}
const min4 = a => { const k = ((a % Q) + Q) % Q; return Math.min(k, Q - k) }

// ---------- Djurfolk ----------
function totem(x, z, s = 1) { const c = [rust, bone, hide2, '#5f7a4c', gold]; for (let i = 0; i < 4; i++) { part('cyl', c[(i + 1) % 5], x, (.9 + i * 1.5) * s, z, 1.2 * s, 1.5 * s, 1.2 * s); box(c[i], x, (1 + i * 1.5) * s, z + .55 * s, .9 * s, .5 * s, .4 * s); for (const k of [-1, 1]) { part('orb', ink, x + k * .28 * s, (1.35 + i * 1.5) * s, z + .55 * s, .2 * s, .2 * s, .16 * s); if (i % 2) part('cone', bone, x + k * .8 * s, (1.5 + i * 1.5) * s, z, .35 * s, 1.1 * s, .35 * s, 0, 0, -k * 1.1) } } for (const k of [-1, 1]) part('cone', bone, x + k * .4 * s, 6.9 * s, z, .3 * s, 1.4 * s, .3 * s, 0, 0, -k * .4); post(x, z, .7 * s, 6) }
function hut(w, c, seed) {
  part('cyl', '#b98f62', 0, 1.25, 0, w, 2.5, w); part('cyl', wood, 0, 2.3, 0, w + .2, .2, w + .2); around(9, w * .5, (x, z) => part('cyl', wood, x, 1.3, z, .22, 2.7, .22))
  part('cone', c, 0, 3.9, 0, w * 1.55, 3.4, w * 1.55); part('cone', shade(c, .06), 0, 4.9, 0, w * 1.05, 3, w * 1.05); part('cone', shade(c, -.05), 0, 6, 0, w * .5, 1.8, w * .5); for (const s of [-1, 1]) part('cyl', wood, s * .25, 7, 0, .12, 2, .12, 0, 0, s * .4)
  box('#3a2d33', 0, 1.1, w / 2 - .1, 1.5, 2.2, .3); box(R.pick([rust, '#5f7a4c', '#8a5a7a']), -.45, 1.2, w / 2 + .1, .55, 2, .06); for (const s of [-1, 1]) part('cone', bone, s * .95, 2.3, w / 2 + .1, .24, .9, .24, 0, 0, s * .5)
  if (seed % 3 === 0) { for (const s of [-1, 1]) part('cyl', wood, w * .5 + 1.2, 1, s, .1, 2, .1); box(hide, w * .5 + 1.2, 1.2, 0, .06, 1.4, 1.7) } if (seed % 3 === 1) { part('cyl', '#b06a42', -w * .5 - .5, .45, w * .3, .8, .9, .8); part('cyl', '#9a5a38', -w * .5 - 1.1, .3, w * .05, .6, .6, .6) }
  post(0, 0, w / 2 + .1, 4)
}
function awning(name, sub, c, fill) {
  for (const i of [-1, 1]) for (const j of [-1, 1]) { part('cyl', wood, i * 3.2, 1.7 + (j < 0 ? .3 : 0), j * 2, .22, 3.4 + (j < 0 ? .6 : 0), .22); post(i * 3.2, j * 2, .2, 3) } for (let k = -4; k <= 4; k++) box(k % 2 ? hide : c, k * .78, 3.55, 0, .78, .1, 5, .13)
  box(wood2, 0, .5, .7, 5, 1, .9); box(hide2, 0, 1.03, .7, 5.3, .1, 1.1); solid(0, .7, 2.6, .55, 1.1); for (let i = 0; i < 9; i++) fill((i - 4) * .54, 1.08, .7, i); box(wood, 0, 1.6, -2.1, 5.6, 2.4, .16); for (let i = 0; i < 8; i++) fill((i - 3.5) * .6, 1.4 + (i % 2) * .5, -1.95, i); sign(name, sub, 0, 3.15, 2.2, 4.6, 1); solid(0, -2.1, 2.8, .3, 3); barrel(3.9, 1); crate(-3.9, .4); return stand(0, -.7)
}
const fang = (x, y, z, i) => i % 2 ? part('cone', bone, x, y + .3, z, .16, .7, .16, .2) : part('box', '#aab4c0', x, y + .25, z, .12, .8, .05, .2), gourd = (x, y, z) => { part('orb', R.pick([rust, '#c9a05a', '#7f8a3a']), x, y + .16, z, .3, .34, .3); part('cyl', wood, x, y + .38, z, .07, .16, .07) }, pelt = (x, y, z, i) => box([hide, rust, '#5b4a42', '#d8c49a'][i % 4], x, y + .1, z, .48, .16 + (i % 3) * .1, .7)
function thornfang(c) {
  const S = spots.abroad.beast = { keep: {}, guards: [], idle: [] }
  frame(c.x, c.z, 0, () => {
    const f = fire(c.x, c.z, 1.7); f.village = true; around(6, 6.4, (x, z, a, i) => { part('cyl', '#7a4c33', x, .5, z, 1.3, 1, 1.3); part('cyl', bone, x, 1.02, z, 1.2, .08, 1.2); if (i % 2) S.idle.push(stand(x * 1.35, z * 1.35, a + PI)) }); for (const s of [-1, 1]) for (const t of [-1, 1]) totem(s * 10.5, t * 10.5, 1.15)
    const shops = [['weapons', 'Claw & Edge', 'Weapons', rust, fang], ['armour', 'Thick Hides', 'Armour', '#5f7a4c', pelt], ['potions', 'Old Roots', 'Potions', '#8a5a7a', gourd], ['tomes', 'Spirit Stones', 'Magic Tomes', '#3f6f7a', gourd]]
    shops.forEach(([id, n, sub, col, fill], i) => { const a = Q / 2 + i * Q; frame(c.x + sin(a) * 24, c.z + cos(a) * 24, a + PI, () => { S.keep[id] = awning(n, sub, col, fill) }) })
    around(18, 1, (x, z, a, i) => { const r = i % 2 ? 30.5 : 43.5; if (min4(a) * r < 6.4) return; frame(c.x + x * r, c.z + z * r, i % 2 ? a : a + PI, () => hut(5.4 + (i % 3) * .8, ['#c9a35a', '#b98f4a', '#d8b56a'][i % 3], i)) }, .18)
    // hövdingens långhus
    frame(c.x, c.z - 45, 0, () => { for (const s of [-1, 1]) { for (let k = 0; k < 7; k++) box(shade(k % 2 ? '#a97a48' : '#b98a55', 0), s * 3.9, 4.2, -6 + k * 2, .4, 10.4, 1.94, 0, 0, s * .66); for (const z of [-7, 7]) part('cyl', wood, s * 3.6, 4.6, z, .5, 12.5, .5, 0, 0, s * .66); part('cone', bone, s * 3.4, 3, 8.2, .9, 6, .9, .2, 0, -s * .3) } box('#8a5f3c', 0, 3.4, -6.8, 7.5, 6.8, .4); box('#3a2d33', 0, 2.2, 6.6, 4, 4.4, .3); part('orb', bone, 0, 6.6, 7.4, 2, 1.7, 1.6); for (const s of [-1, 1]) { part('orb', ink, s * .45, 6.7, 8.1, .5, .5, .3); part('cone', bone, s * 1.7, 7.8, 7.2, .7, 3, .7, 0, 0, -s * .9); banner(s * 7.5, 0, 7, rust, 1.5); fire(c.x + s * 5.4, c.z - 45 + 10.5, .6) } solid(0, -1, 5.2, 7, 8); S.ruler = stand(0, 9.5) })
    // slagsmålsringen
    frame(c.x + 34, c.z - 12, 0, () => { around(14, 6, (x, z, a) => { part('cyl', wood, x, .7, z, .3, 1.4, .3); box(hide2, x, 1.1, z, 2.7, .14, .14, 0, a) }); S.idle.push(stand(-1.6, 0, Q), stand(1.6, 0, -Q)) })
    // pålverk och portar av betar
    const n = 124; around(n, c.r, (x, z, a, i) => { if (min4(a) * c.r < 6.5) return; const h = 4.2 + R() * 1.1; part('cyl', i % 2 ? '#7d5845' : '#6f4c3c', x, h / 2 - .2, z, .95, h, .95, 0, 0, (R() - .5) * .08); part('cone', '#a98058', x, h + .2, z, .95, 1, .95); if (i % 2) for (const k of [-1, 1]) part('cyl', '#6f4c3c', x + cos(a) * k * 1.1, h / 2 - .3, z - sin(a) * k * 1.1, .85, h - .2, .85); post(x, z, 2, h) })
    around(4, 1, (x, z, a) => { frame(c.x + x * c.r, c.z + z * c.r, a, () => { for (const s of [-1, 1]) { part('cone', bone, s * 4.6, 4.4, 0, 1.5, 9.4, 1.5, 0, 0, s * .2); part('cone', bone, s * 3, 8.2, 0, .9, 5, .9, 0, 0, s * 1.05); post(s * 5, 0, .9, 8); totem(s * 7.4, 0, .85) } if (z > .5) { box(wood, 0, 6.6, 0, 6.6, 1.7, .2); sign('Thornfang', 'Clans of the Beastfolk', 0, 6.6, .16, 6.2, 1.5) } if (z > -.5) for (const s of [-1, 1]) S.guards.push(stand(s * 3, 1.6)) }) })
    S.master = stand(-8, 13.5, -.4); S.idle.push(stand(16, 9, -2), stand(-17, -6, 1.3))
  })
}

// ---------- Lastlight, vid världens ände ----------
function lastlight(c) {
  const S = spots.abroad.human = { keep: {}, guards: [], idle: [] }, roof = '#3f5f96', grey = '#b9bdc2', grey2 = '#9aa0a8'
  frame(c.x, c.z, 0, () => {
    // brunnen
    part('cyl', grey2, 0, .5, 0, 3.2, 1, 3.2); part('cyl', '#3f6f80', 0, .95, 0, 2.5, .12, 2.5); for (const s of [-1, 1]) box(wood, s * 1.4, 1.7, 0, .2, 2.8, .2); part('cone', roof, 0, 3.6, 0, 4.2, 1.4, 4.2); post(0, 0, 1.6, 2)
    const n = 60; around(n, c.r, (x, z, a, i) => { if (min4(a) * c.r < 5.5) return; box(i % 2 ? grey : '#c5c9cd', x, 1.7, z, 5.2, 3.6, 1.5, 0, a); if (i % 2) box(grey2, x, 3.8, z, 1.6, .9, 1.7, 0, a); post(x, z, 2, 3.6) }); for (let i = 0; i < 4; i++) { const a = Q / 2 + i * Q; frame(c.x + sin(a) * c.r, c.z + cos(a) * c.r, 0, () => tower(0, 0, 5, 8.5, roof)) }
    around(4, 1, (x, z, a) => frame(c.x + x * c.r, c.z + z * c.r, a, () => { for (const s of [-1, 1]) { box(grey, s * 4.4, 3, 0, 2.2, 6, 2.6); box(grey2, s * 4.4, 6.2, 0, 2.5, .5, 2.9); post(s * 4.4, 0, 1.2, 6); lamp(s * 3.6, 2.6); if (z > -.5) S.guards.push(stand(s * 2.6, 1.4)) } box(grey2, 0, 6.2, 0, 7, .9, 1.4); if (z > .5 || x < -.5) sign('Lastlight', 'Edge of the World', 0, 7.2, .8, 5, 1.3) }))
    const walls = ['#dcdfe0', '#cfd6da', '#e2dccb'], roofs = [roof, '#5b7fae', '#4a6a8f']; around(14, 1, (x, z, a, i) => { const r = i % 2 ? 22.5 : 35; if (min4(a) * r < 7) return; const k = Math.round(a / Q) * Q; void k; frame(c.x + x * r, c.z + z * r, a + PI, () => { house(6.4, 6, 5 + (i % 3) * .5, roofs[i % 3], walls[i % 3], i + 4); post(0, 0, 3.8, 6) }) }, .2)
    // borgtornet
    frame(c.x, c.z - 36, 0, () => { box(grey, 0, 7, 0, 11, 14, 9); box(grey2, 0, 13.8, 0, 11.8, .7, 9.8); for (let i = -3; i <= 3; i++) for (const s of [-1, 1]) box(grey, i * 1.7, 14.8, s * 4.6, .9, 1.4, .6); for (const s of [-1, 1]) { tower(s * 6.5, 3.4, 3.6, 16, roof); banner(s * 3.4, 0, 6.4, roof, 1.2) } box(wood, 0, 2, 4.5, 3, 4, .3); box('#ffcf7a', 0, 8.6, 4.55, 1.6, 3, .1, 0, 0, 0, true); solid(0, 0, 5.8, 4.8, 14); S.ruler = stand(0, 7.4) })
    const shed = (x, z, ry, name, sub, col) => { let p; frame(c.x + x, c.z + z, ry, () => { for (const i of [-1, 1]) for (const j of [-1, 1]) { part('cyl', wood, i * 2.6, 1.5, j * 1.7, .2, 3, .2); post(i * 2.6, j * 1.7, .2, 3) } for (const s of [-1, 1]) box(shade(col, s * .03), 0, 3.4, s * 1.1, 6.2, .2, 2.7, s * .45); box(wood2, 0, .5, .6, 4.4, 1, .9); solid(0, .6, 2.3, .55, 1.1); sign(name, sub, 0, 2.75, 1.9, 4.2, .95); for (let i = 0; i < 6; i++) gourd((i - 2.5) * .66, 1, .6); p = stand(0, -.8) }); return p }
    S.keep.potions = shed(-11, 12, PI * .75, 'Salt & Tonic', 'Potions', '#4a8a7a'); S.keep.weapons = shed(11, 12, -PI * .75, 'The Last Anvil', 'Weapons', '#7a5a4a'); S.keep.armour = shed(12, -10, -PI * .25, 'Oilskin & Mail', 'Armour', '#5b6577'); S.keep.tomes = shed(-12, -10, PI * .25, 'Driftwood Books', 'Magic Tomes', '#5b4a86')
    around(8, 14, (x, z) => lamp(x, z), .39); S.idle = [stand(5, 5, .8), stand(-6, 3, 2), stand(3, -7, 0), stand(-4, 8, 3)]
  })
  // fyren längst ut, och båtarna i viken
  let a = 1.35, r = 1500; while (shore(c.x + sin(a) * (r - 1500), c.z + cos(a) * (r - 1500)) > 16 && r < 1900) r += 4; const lx = c.x + sin(a) * (r - 1500), lz = c.z + cos(a) * (r - 1500); spots.lighthouse = { x: lx, z: lz }
  frame(lx, lz, 0, () => { for (let i = 0; i < 5; i++) part('bell', i % 2 ? '#a93a3f' : '#eeeae0', 0, 2.5 + i * 4.6, 0, 8 - i * 1.05, 5, 8 - i * 1.05); part('cyl', ink, 0, 24, 0, 5.4, .5, 5.4); part('cyl', '#ffe9a8', 0, 26, 0, 2.6, 3.4, 2.6, 0, 0, 0, true); part('cone', roof, 0, 29, 0, 5, 3, 5); part('ring', ink, 0, 25, 0, 5.3, 5.3, 3, Q); post(0, 0, 4, 24); lamps.push({ pos: world(0, 0, 3), street: true }); frame(lx - 9, lz + 7, .6, () => { house(6, 5.4, 4.6, roof, '#dcdfe0', 6); post(0, 0, 3.2, 5) }) }, Math.max(.6, height(lx, lz)))
  const beam = new T.Mesh(new T.ConeGeometry(9, 90, 12, 1, true).rotateX(-Q).translate(0, 0, 45), new T.MeshBasicMaterial({ color: '#ffe9a8', transparent: true, opacity: .16, side: T.DoubleSide, depthWrite: false })); beam.position.set(lx, Math.max(.6, height(lx, lz)) + 26, lz); beam.userData.beam = true; G.scene.add(still(beam, lx, lz, 700)); G.beam = beam
  for (let i = 0; i < 5; i++) { const b = a + .12 + i * .09; let q = 40; while (shore(c.x + sin(b) * q, c.z + cos(b) * q) > -4 && q < 400) q += 3; const x = c.x + sin(b) * q, z = c.z + cos(b) * q; frame(x, z, R() * 6, () => { box('#7a5140', 0, .1, 0, 1.6, .7, 4.4); part('cone', '#7a5140', 0, .1, 2.8, 1.6, 1.5, .7, Q); box('#5e4033', 0, .45, 0, 1.8, .1, 4.5); part('cyl', wood, 0, 2.4, .3, .14, 4.6, .14); part('cone', cream, .1, 2.8, -.5, 2.4, 3.4, .1) }, -2.4) }
}

// ---------- Byar utomlands ----------
export function hamlet(x, z, realm) {
  const elf = realm === 'elf'; let i = Math.round(abs(x) + abs(z)) % 7
  around(7, 16, (dx, dz, a) => { i++; const X = x + dx, Z = z + dz; if (road(X, Z) < 6) return; frame(X, Z, a + PI, () => elf ? elfHouse(5 + (i % 3) * .6, 3.8 + (i % 3) * .5, [teal, teal2, '#3f7f9a', '#6a5a9a'][i % 4], i % 4 === 0) : hut(5 + (i % 3) * .7, ['#c9a35a', '#b98f4a', '#d8b56a'][i % 3], i)) }, .4)
  fire(x, z, .95); for (const s of [-1, 1]) frame(x + s * 6, z + s * 5, 0, () => elf ? lantern(0, 0) : totem(0, 0, .7))
}

// ---------- Gränserna ----------
/** Hörnen där två länder möts, som korta streck. Används av både världen och kartan. */
export const borders = (() => { let L; return () => {
  if (L) return L; L = []; const C = 11, n = Math.ceil(1500 / C), m = Math.ceil(3700 / C), id = new Array((n + 1) * (m + 1)); for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) id[j * (n + 1) + i] = realmAt(560 + i * C, j * C - 1850)
  for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) {
    const a = id[j * (n + 1) + i], b = id[j * (n + 1) + i + 1], c = id[(j + 1) * (n + 1) + i], d = id[(j + 1) * (n + 1) + i + 1]; if (a === b && a === c && a === d) continue
    const x = 560 + i * C, z = j * C - 1850; if (shore(x, z) < -6) continue; const P = []; if (a !== b) P.push([x + C / 2, z, a, b]); if (c !== d) P.push([x + C / 2, z + C, c, d]); if (a !== c) P.push([x, z + C / 2, a, c]); if (b !== d) P.push([x + C, z + C / 2, b, d])
    if (P.length >= 2) L.push([P[0], P[1]]); if (P.length > 2) L.push([P[1], P[2]])
  } return L } })()
function frontiers() {
  let last = []
  for (const [[x, z, a, b]] of borders()) { if (shore(x, z) < 8 || road(x, z) < 9 || height(x, z) < -2.2 || last.some(([u, v]) => hypot(u - x, v - z) < 21)) continue; last.push([x, z]); frame(x, z, R() * .3, () => { box('#b7aea4', 0, .3, 0, 1.3, .6, 1.3); part('bell', '#c9c0b4', 0, 1.7, 0, 1, 3, 1); part('cone', '#c9c0b4', 0, 3.6, 0, .8, .9, .8); part('cyl', realms[a].color, -.02, 2.5, 0, .92, .36, .92); part('cyl', realms[b].color, 0, 2.05, 0, .97, .36, .97) }); block(x, z, .5, .5, 3) }
  // portar där vägarna korsar en gräns
  const gates = spots.gates = []
  for (const [x1, z1, x2, z2] of roads) { const l = hypot(x2 - x1, z2 - z1), n = Math.ceil(l / 4); let was = realmAt(x1, z1); for (let i = 1; i <= n; i++) { const t = i / n, x = x1 + (x2 - x1) * t, z = z1 + (z2 - z1) * t, now = realmAt(x, z); if (now === was) continue; const from = was; was = now; if (gates.some(g => hypot(g.x - x, g.z - z) < 90)) continue
    const yaw = Math.atan2(x2 - x1, z2 - z1), g = { x, z, yaw, from, to: now, posts: [] }; gates.push(g)
    frame(x, z, yaw, () => { for (const s of [-1, 1]) { box('#b7aea4', s * 5, 2.6, 0, 1.6, 5.2, 1.6); box('#9b9088', s * 5, .4, 0, 2.1, .8, 2.1); part('cone', realms[now].color, s * 5, 6.2, 0, 2.6, 2, 2.6); post(s * 5, 0, .9, 5); banner(s * 6.6, 0, 1, realms[now].color, 1.2); banner(s * 6.6, 0, -1.2, realms[from].color, 1.2); lamp(s * 3.6, 0); g.posts.push(stand(s * 3.3, -1.6, PI), stand(s * 3.3, 1.6, 0)) } box('#8b6a52', 0, 5.4, 0, 9.4, .5, .6); const N = r => realms[r]; sign(N(now).name.replace('The ', ''), N(now).sub ?? 'You are entering', 0, 4.35, -.36, 6.6, 1.5, PI); sign(N(from).name.replace('The ', ''), N(from).sub ?? 'You are entering', 0, 4.35, .36, 6.6, 1.5) })
  } }
}

export function buildAbroad(ruin) {
  spots.abroad = {}; const [e, b, h] = ['elf', 'beast', 'human'].map(id => seats.find(c => c.id === id)); sylvanor(e); thornfang(b); lastlight(h); frontiers(); newRuins.forEach(([x, z], i) => ruin(x, z, i))
}
/** Alvernas spiror läggs i buntar när allt annat är byggt. */
export function raiseSpires() { const m = new T.Matrix4(), q = new T.Quaternion(), c = new T.Color(), by = new Map(); for (const s of spires) { const k = Math.floor(s[0].x / 130) + ',' + Math.floor(s[0].z / 130); by.has(k) ? by.get(k).push(s) : by.set(k, [s]) } const mat = toon(); for (const L of by.values()) { const mesh = new T.InstancedMesh(spire, mat, L.length); L.forEach(([p, w, h, col], i) => { mesh.setMatrixAt(i, m.compose(p, q, new T.Vector3(w, h, w))); mesh.setColorAt(i, c.set(col)) }); mesh.castShadow = mesh.receiveShadow = true; mesh.computeBoundingSphere(); const S = mesh.boundingSphere; G.scene.add(still(mesh, S.center.x, S.center.z, 640)) } spires = [] }

