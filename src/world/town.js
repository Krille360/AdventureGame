/** Lightholm med gille, butiker och borg, samt byar och fiendeläger. */
import * as T from 'three'
import { G } from '../core/game.js'
import { shapes } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { fountain, buildWaters } from '../gfx/water.js'
import { height, block, seats, stops, camps, HOLLOW, peaks, road, street, streets, halls, CITY, PLAZA, YARD, ARENA, STABLE, GAOL, MARKET, CHAPEL, PARK, chests, enclose, deck, caves, DEPTH } from './map.js'
import { R, Q, gold, ink, wood, wood2, cream, red, blue, stone, stone2, mills, doors, lamps, chimneys, cityTrees, spots, frame, world, part, box, solid, shade, shift, banner, sign, picture, hangSign, tower, lamp, barrel, crate, flowers, house, fire, tent, fence, turnY, finish, chandelier, counter, shelf, bottle, book, table, rug, hearth } from './build.js'
import { still } from './stream.js'
import { buildAbroad, hamlet, raiseSpires } from './abroad.js'
import { royalCastle } from './palace.js'
import { buildGates } from './depths.js'
export { mills, fires, doors, lamps, chimneys, cityTrees, spots, swings } from './build.js'
import { sin, cos, PI, TAU, abs, hypot } from '../core/math.js'

// ---------- Byggklossar ----------
function cityWall() {
  const run = (x1, z1, x2, z2) => {
    const l = hypot(x2 - x1, z2 - z1), alongX = z1 === z2, n = Math.round(l / 2.2), cx = (x1 + x2) / 2, cz = (z1 + z2) / 2
    alongX ? box(stone, cx, 3.6, cz, l, 7.2, 2.4) : box(stone, cx, 3.6, cz, 2.4, 7.2, l); alongX ? box(stone2, cx, .5, cz, l, 1, 2.9) : box(stone2, cx, .5, cz, 2.9, 1, l); solid(cx, cz, alongX ? l / 2 : 1.2, alongX ? 1.2 : l / 2, 8.4)
    for (let i = 0; i < n; i++) { const t = (i + .5) / n, x = x1 + (x2 - x1) * t, z = z1 + (z2 - z1) * t; if (i % 2) for (const s of [-1, 1]) box('#dccfb9', x + (alongX ? 0 : s * .95), 7.8, z + (alongX ? s * .95 : 0), alongX ? 1.2 : .5, 1.2, alongX ? .5 : 1.2); if (R() < .7) for (const s of [-1, 1]) box(R() > .5 ? '#c3b7a5' : '#ddd2c0', x + (alongX ? 0 : s * 1.21), 1.4 + R() * 5, z + (alongX ? s * 1.21 : 0), alongX ? 1.2 : .1, .5, alongX ? .1 : 1.2) }
  }
  const { x0, x1, z0, z1 } = CITY
  run(x0, z1, -8, z1); run(8, z1, x1, z1); for (const x of [x0, x1]) { run(x, 17, x, z1); run(x, z0, x, 3) } run(x0, z0, -64, z0); run(64, z0, x1, z0)
  for (const [x, z] of [[x0, z1], [x1, z1], [x0, z0], [x1, z0], [-52, z1], [52, z1], [-102, z1], [102, z1], [-107, z0], [107, z0], [x0, 60], [x1, 60], [x0, 110], [x1, 110], [x0, -46], [x1, -46], [x0, -100], [x1, -100]]) tower(x, z, 6.4, 11, R() > .5 ? blue : red)
  const gate = (x, z, ry) => frame(x, z, ry, () => { for (const s of [-1, 1]) { tower(s * 9, 0, 5.6, 12.5, blue); box(red, s * 4.6, 6.2, 1.7, 1.4, 3.4, .1); box(gold, s * 4.6, 6.2, 1.78, .5, .5, .08, 0, 0, .785); lamp(s * 6.2, 3.4); lamp(s * 6.2, -3.4) } box(stone, 0, 9.4, 0, 13, 3.4, 3.2); for (let i = -3; i <= 3; i++) box('#dccfb9', i * 1.9, 11.7, 0, 1, 1.2, 3.3); for (let i = -4; i <= 4; i++) box('#4c4652', i * 1.2, 7.4, 0, .16, 1.4, .16); sign('Lightholm', null, 0, 9.5, 1.68, 7.6, 1.6); sign('Farewell', null, 0, 9.5, -1.68, 6, 1.3, PI) }, CITY.h)
  gate(0, z1, 0); gate(x0, 10, -Q); gate(x1, 10, Q)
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
  // övervåning: bara skal, rummet där uppe ligger för sig självt
  if (H.up) { const y = h + H.up / 2; for (const [x, z, a, b] of [[0, -d / 2, w, t], [0, d / 2, w, t], [-w / 2, 0, t, d], [w / 2, 0, t, d]]) { box(shade(wall, .02), x, y, z, a + .3, H.up, b + .3); box(wood, x, h + .1, z, a + .5, .3, b + .5); box(wood, x, h + H.up - .1, z, a + .44, .26, b + .44) } for (const s of [-1, 1]) { for (let i = -2; i <= 2; i++) { box(wood, i * w / 5, y, s * (d / 2 + .18), .2, H.up, .2); if (i < 2) { const x = (i + .5) * w / 5; box(wood, x, y, s * (d / 2 + .16), 1.5, 2, .2); box('#f3cf86', x, y, s * (d / 2 + .2), 1.24, 1.74, .2, 0, 0, 0, true); box(wood, x, y, s * (d / 2 + .26), .08, 1.74, .16) } } for (let i = -2; i <= 2; i++) { box(wood, s * (w / 2 + .18), y, i * d / 5, .2, H.up, .2); if (i < 2) { const z = (i + .5) * d / 5; box(wood, s * (w / 2 + .16), y, z, .2, 2, 1.5); box('#f3cf86', s * (w / 2 + .2), y, z, .2, 1.74, 1.24, 0, 0, 0, true) } } } banner(-w / 2 + 1.6, h - 1.4, d / 2 + .9, red, 1.1); banner(w / 2 - 1.6, h - 1.4, d / 2 + .9, red, 1.1) }
  const inner = h, low = H.up ?? 0; { const h = inner + low, d0 = d; void d0
  // tak
  const rise = (H.up ? d * .3 : d * .4), slope = Math.atan2(rise, d / 2 + .8), side = hypot(rise, d / 2 + .8) + .2
  for (const s of [-1, 1]) { box(shade(roof, -.04), 0, h + rise / 2, s * (d / 4 + .4), w + 1.8, .34, side, s * slope); for (let r = 0; r < 6; r++) for (let k = 0; k < 9; k++) { const u = (r + .5) / 6; box(shade(roof, (R() - .5) * .09), (k - 4) * (w + 1.7) / 9, h + rise * (1 - u) + .26, s * (d / 2 + .8) * u, (w + 1.7) / 9 - .07, .15, side / 6 + .12, s * (slope + .05)) } }
  box(shade(roof, -.1), 0, h + rise + .22, 0, w + 1.9, .34, .6); for (let j = 0; j < 9; j++) box(wall, 0, h + (j + .5) * rise / 9, 0, w - .1, rise / 9 + .02, (d + .6) * (1 - (j + .6) / 9))
  box('#8e837c', w * .32, h + rise * .8, -d * .24, 1.3, rise + 1.6, 1.3); box('#5b4a48', w * .32, h + rise * 1.4 + .7, -d * .24, 1.6, .3, 1.6); chimneys.push(world(w * .32, -d * .24, h + rise * 1.4 + 1.4))
  }
  // dörrblad
  for (const s of [-1, 1]) { const g = new T.Group(), m = new T.Mesh(shapes.box, toon({ color: '#8a5842' })), k = new T.Mesh(shapes.box, toon({ color: '#3a2d33' })); m.scale.set(gap - .06, 3.2, .12); m.position.set(-s * gap / 2, 1.6, 0); m.castShadow = true; k.scale.set(gap - .2, .14, .16); k.position.set(-s * gap / 2, 2.4, 0); const k2 = k.clone(); k2.position.y = .8; g.add(m, k, k2); g.position.copy(world(s * gap, d / 2, 0)); g.rotation.y = turnY; G.scene.add(still(g, g.position.x, g.position.z, 260)); doors.push({ g, base: turnY, s, pos: world(0, d / 2) }) }
  // ingången
  box(stone2, 0, .1, d / 2 + 1.1, 4, .2, 1.8); for (const s of [-1, 1]) { lamp(s * 2.8, d / 2 + 1.3); flowers(s * (gap + fw), .95, d / 2 + .5, 2) }
  sign(H.name, H.sub, 0, H.id === 'guild' ? 4.85 : 4.05, d / 2 + .34, H.id === 'guild' ? 10 : 7, H.id === 'guild' ? 1.9 : 1.35); box(wood, 0, H.id === 'guild' ? 4.85 : 4.05, d / 2 + .22, H.id === 'guild' ? 10.3 : 7.3, H.id === 'guild' ? 2.2 : 1.6, .14)
  hangSign({ lot1: 'quest', lot2: 'quest', lot3: 'quest', guild: 'parry', tomes: 'tome', potions: 'flask', weapons: 'sword', armour: 'shield', inn: 'mug' }[H.id], w / 2 - .9, 3.6, d / 2 + .3, { lot1: '#7a5a3d', lot2: '#5e7f4d', lot3: '#7a5276', guild: red, tomes: '#5b4a86', potions: '#4d7a5a', weapons: '#7a3f3a', armour: '#5b6577', inn: '#a8643c' }[H.id])
  lamps.push({ pos: world(0, 0, h - 1.4), hall: H }); chandelier(0, h - 1, H.id === 'guild' ? 1.6 : 1)
  ;(H.lot ? interior.lot : interior[H.id])(w, d, h, H); const S = spots[H.id]; if (S?.keeper) S.keeper.yaw = turnY
}

const interior = {
  lot(w, d, h, H) { (spots.lots ??= []).push({ id: H.id, city: 'empire', x: H.x, z: H.z, ry: H.ry, a: w / 2 - .6, b: d / 2 - .6, y: CITY.h, hall: H, door: world(0, d / 2 - 1.2), out: world(0, d / 2 + 2.6), rent: 260, deposit: 2500 }) },
  /** Gillet: salen längst fram, bakrummet bakom väggen, trappan upp till gillesmästaren. */
  guild(w, D, h) { const d = 17, off = (D - d) / 2; shift(0, off, () => hallOfGuild(w, d, h)); shift(0, off - d / 2, () => backroom(w, D - d)) },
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

/** Den stora salen, i samma mått som den alltid haft. */
function hallOfGuild(w, d, h) {
  const L = -w / 2, B = -d / 2
  counter(1.5, B + 3.6, 7.500); shelf(1.5, B + .5, 7, false, (x, y, z, r, i) => (r + i) % 5 === 0 ? bottle(x, y, z) : book(x, y, z)); box('#efe6d2', .2, 1.24, B + 3.6, .5, .06, .7, 0, .3); box('#efe6d2', 2.6, 1.24, B + 3.7, .5, .1, .6, 0, -.2); part('orb', '#a6d5e6', 4.3, 1.6, B + 3.6, .6, .6, .6, 0, 0, 0, true); part('cyl', gold, 4.3, 1.28, B + 3.6, .5, .16, .5)
  spots.guild = { keeper: Object.assign(world(1.5, B + 2.3), {}), desk: world(1.5, B + 4.9), mira: Object.assign(world(w / 2 - 3.6, -.6), { yaw: turnY - Q * .7 }), rest: [[-5.6, 2.2, 1.9], [-3.1, 4.4, -2.4], [5.4, 4.9, -2.2]].map(([x, z, y]) => Object.assign(world(x, z), { yaw: turnY + y })), door: world(0, d / 2 + 3.4), inside: world(0, d / 2 - 2.4) }
  hearth(w / 2 - .7, -1.8); table(-4.8, 4.2); table(4.6, 5); table(6.8, 2.2, .8); rug(0, 1.6, 4, 8, red); barrel(L + 1, d / 2 - 1.2); barrel(L + 1.9, d / 2 - 1); crate(L + 1.1, d / 2 - 2.3)
  for (const x of [-6.500, 7.8]) { box(red, x, 4.7, B + .28, 1.5, 2.6, .06); box(gold, x, 4.8, B + .33, .6, .6, .05, 0, 0, .785) } for (const [x, a] of [[-3.8, 0], [-2.700, .2]]) { box('#cfd6da', x, 4.7, B + .4, .12, 2, .05, 0, 0, .7 + a); box('#cfd6da', x, 4.7, B + .42, .12, 2, .05, 0, 0, -.7 - a) }
  // uppdragstavlan
  const bx = L + .42, bz = -3.2; box(wood, bx - .08, 2.35, bz, .2, 3.3, 5.6); for (const s of [-1, 1]) box(wood2, bx, 2.1, bz + s * 2.85, .3, 4.2, .3); box(wood2, bx + .05, 4.15, bz, .5, .3, 6.3); box(shade(blue, 0), bx + .2, 4.4, bz, .9, .14, 6.6, 0, 0, .35)
  const c = document.createElement('canvas'); c.width = 1400; c.height = 820; const b = picture(c, bx + .06, 2.32, bz, 5.3, 3.1, Q); G.questBoard = { canvas: c, tex: b.tex, pos: world(bx + 1.2, bz), mesh: b.mesh }; sign('Quest Board', null, bx + .33, 4.55, bz, 3.4, .72, Q); box(wood, bx + .28, 4.55, bz, .06, .82, 3.5); solid(bx, bz, .3, 3, 4)
  // trappan upp, med rep för
  const sx = w / 2 - 1.5; for (let i = 0; i < 9; i++) { box(i % 2 ? '#8a6349' : '#7d5845', sx, .22 + i * .42, B + 4.6 - i * .48, 2.2, .44, .52); box(wood, sx, (i * .42) / 2, B + 4.6 - i * .48, 2, i * .42 + .01, .5) } for (const s of [-1, 1]) for (let i = 0; i < 5; i++) part('cyl', wood, sx + s * 1.12, .9 + i * .84, B + 4.5 - i * .96, .1, 1.3, .1); for (const s of [-1, 1]) box(wood, sx + s * 1.12, 3.1, B + 2.6, .12, .12, 5.1, .72); box(red, sx, 1, B + 5.05, 1.9, .07, .07); solid(sx, B + 2.5, 1.2, 2.5, 5); sign('Staff Only', null, sx, 4.9, B + .3, 2, .5); spots.guild.stairs = world(sx, B + 6)
}
/** Bakrummet: skåp, kartor, kaminen och Bertils låda. */
function backroom(w, d) {
  const B = -d, wall = '#e2d3b4', gap = [-5.9, 1.1]; for (const [a, b] of [[-w / 2, gap[0] - gap[1]], [gap[0] + gap[1], w / 2]]) { const x = (a + b) / 2, l = b - a; box(wall, x, 3.2, 0, l, 6.4, .3); box('#8b8078', x, .3, 0, l, .7, .42); box(wood, x, 3.4, 0, l, .2, .4); solid(x, 0, l / 2, .22, 6) } box(wall, gap[0], 4.75, 0, 2.2, 3.3, .3); box(wood, gap[0], 3.15, 0, 2.7, .3, .5); for (const s of [-1, 1]) box(wood, gap[0] + s * 1.15, 1.55, 0, .26, 3.1, .5)
  for (let i = 0; i < 7; i++) { const x = -1 + i * 1.3; box(i % 2 ? '#6b7a72' : '#5e6b66', x, 1.4, B + .5, 1.2, 2.8, .7); box(ink, x + .4, 1.5, B + .88, .08, .3, .05); for (let k = 0; k < 3; k++) box(ink, x, 2.3 + k * .12, B + .87, .6, .04, .03) } solid(2.9, B + .5, 4.6, .5, 3)
  for (let i = 0; i < 2; i++) { const x = -w / 2 + 1.5, z = B + 1.8 + i * 3; for (const y of [.5, 2]) { box('#8d6748', x, y, z, 1.6, .16, 2.4); box(cream, x, y + .16, z, 1.4, .18, 2.2); box(i ? blue : red, x, y + .26, z + .3, 1.44, .1, 1.5) } for (const a of [-1, 1]) for (const b of [-1, 1]) box(wood, x + a * .78, 1.3, z + b * 1.2, .12, 2.6, .12); solid(x, z, .85, 1.25, 2.6) }
  hearth(w / 2 - .7, B + 4.4); box('#94694d', 1.6, 1, B + 4.6, 3.6, .14, 2); for (const a of [-1, 1]) for (const b of [-1, 1]) box(wood, 1.6 + a * 1.6, .5, B + 4.6 + b * .8, .16, 1, .16); solid(1.6, B + 4.6, 1.8, 1, 1); box(cream, 1.5, 1.09, B + 4.6, 2.6, .03, 1.4, 0, .06); for (let i = 0; i < 6; i++) box(R.pick([red, blue, '#4d7a5a']), .6 + R() * 2, 1.13, B + 4.1 + R(), .1, .1, .1); part('cyl', '#c9a05a', 3, 1.2, B + 5.1, .2, .26, .2); crate(6.3, -1.2); crate(7.2, -1.4); crate(6.7, -1.3, .8, .9); barrel(-3, B + .9); barrel(5, -.9); part('orb', '#e6dcc4', -1.4, 3.05, B + .5, .34, .36, .4); rug(-3.6, B + 4.6, 3.4, 4.4, '#4d7a5a'); lamps.push({ pos: world(0, -d / 2, 4.6), hall: halls[0] }); chandelier(-1, 5.2, .8)
  Object.assign(spots.guild, { back: world(gap[0], -2), bunk: world(-w / 2 + 3, B + 3.4), hand: Object.assign(world(5.4, -2.4), { yaw: turnY - .6 }) })
}
/** Gillesmästarens kontor, en trappa upp. Ligger för sig självt långt bort, ingen annan väg leder dit. */
function office() {
  const x0 = DEPTH + 60, z0 = 0, w = 15, d = 12, h = 5, H = { id: 'office', name: 'The Guildmaster’s Office', x0: x0 - w / 2, x1: x0 + w / 2, z0: z0 - d / 2, z1: z0 + d / 2, h, y: 4, calm: true }; caves.push(H); deck({ x0: H.x0 - 1, x1: H.x1 + 1, z0: H.z0 - 1, z1: H.z1 + 1, h: 4 })
  frame(x0, z0, 0, () => {
    for (let i = 0; i < 16; i++) box(i % 2 ? '#6e4636' : '#7a503d', -w / 2 + (i + .5) * w / 16, -.03, 0, w / 16 - .02, .1, d); box('#4a3029', 0, h + .1, 0, w + .6, .2, d + .6); for (let i = 0; i < 5; i++) box(wood, 0, h - .16, -d / 2 + (i + .5) * d / 5, w, .34, .3)
    for (const [x, z, a, b] of [[0, -d / 2, w, .4], [0, d / 2, w, .4], [-w / 2, 0, .4, d], [w / 2, 0, .4, d]]) { box('#7c5a45', x, .9, z, a + .06, 1.8, b + .06); box('#3d5a55', x, 3.4, z, a, 3.4, b); box(gold, x, 1.84, z, a + .12, .07, b + .12); box(wood, x, h - .06, z, a + .1, .2, b + .1); solid(x, z, a / 2 + .05, b / 2 + .05, h) }
    // det stora fönstret bakom skrivbordet, och skrivbordet
    box(wood, 0, 2.9, -d / 2 + .22, 6.4, 3.7, .12); for (let i = -2; i <= 2; i++) { box('#ffe3a6', i * 1.22, 2.9, -d / 2 + .27, 1.12, 3.4, .1, 0, 0, 0, true); box(wood, i * 1.22, 2.9, -d / 2 + .33, 1.14, .07, .07) } for (const s of [-1, 1]) { box(red, s * 3.7, 2.8, -d / 2 + .4, .9, 4, .3); box(gold, s * 3.7, 3, -d / 2 + .56, .9, .12, .05) } box(red, 0, 4.7, -d / 2 + .42, 8.4, .5, .34)
    box('#6a4236', 0, .55, -2.4, 4.4, 1.1, 1.5); box('#8a5a44', 0, 1.14, -2.4, 4.8, .12, 1.8); for (const s of [-1, 1]) { box(gold, s * 1.7, .6, -1.63, .9, .7, .04); box(gold, s * 2.24, 1.14, -2.4, .06, .14, 1.82) } solid(0, -2.4, 2.4, .95, 1.2); box(cream, -.6, 1.22, -2.2, .6, .03, .8, 0, .2); box(cream, .3, 1.23, -2.3, .55, .06, .75, 0, -.15); part('cyl', ink, 1.3, 1.3, -2.5, .16, .22, .16); part('orb', '#a6d5e6', -1.7, 1.5, -2.6, .5, .5, .5, 0, 0, 0, true); part('cyl', gold, -1.7, 1.24, -2.6, .4, .12, .4); part('gem', '#d94a5a', 1.9, 1.4, -2.7, .3, .4, .3, 0, 0, 0, true)
    box('#5b2f33', 0, 1.3, -4.3, 1.5, 2.4, .3); box('#5b2f33', 0, .7, -3.9, 1.5, .3, 1); part('orb', gold, 0, 2.6, -4.3, .3, .3, .3)
    // bokhyllor, eldstad, troféer
    shelf(-w / 2 + .6, -1.4, 6, true, book); shelf(-w / 2 + .6, 3.6, 3, true, (x, y, z, r, i) => i % 2 ? bottle(x, y, z) : book(x, y, z)); hearth(w / 2 - .8, .4); const S = [w / 2 - .5, 3.9, .4]; part('orb', '#efe6d2', S[0] - .5, S[1], S[2], 1, .8, .9); part('cone', '#efe6d2', S[0] - 1.1, S[1] - .2, S[2], .6, 1, .5, 0, 0, Q); for (const s of [-1, 1]) { part('cone', '#ddd2bd', S[0] - .2, S[1] + .6, S[2] + s * .5, .25, 1.1, .25, s * .5, 0, -.5); part('orb', '#d9603a', S[0] - .85, S[1] + .1, S[2] + s * .26, .18, .18, .12, 0, 0, 0, true) }
    for (const s of [-1, 1]) { box('#cfd6da', 4.6 + s * .02, 3.5, -d / 2 + .3, .13, 2.4, .05, 0, 0, s * .7); box(gold, 4.6 + s * .8, 2.8, -d / 2 + .3, .5, .1, .1, 0, 0, s * .7) } box(gold, -5, 3.1, -d / 2 + .25, 2, 2.4, .08); box('#35507f', -5, 3.1, -d / 2 + .3, 1.7, 2.1, .06); part('orb', '#f2d2b8', -5, 3.4, -d / 2 + .34, .6, .7, .05); part('orb', '#dfe6ea', -5, 3.6, -d / 2 + .33, .85, .8, .04)
    rug(0, 1.3, 5.6, 6, '#7c2f38'); for (const s of [-1, 1]) { box('#5b2f33', s * 1.7, .5, .9, 1.1, .3, 1.1, 0, s * .3); box('#5b2f33', s * 1.9, 1.1, 1.35, 1.1, 1.2, .24, 0, s * .3); solid(s * 1.8, 1.1, .5, .5, 1.2); part('cyl', '#5f7a4c', s * 6.4, .4, 5, .7, .8, .7); for (let i = 0; i < 7; i++) part('ball', R.pick(['#5e8a4a', '#6f9b46', '#4f7a44']), s * 6.4 + (R() - .5) * .9, 1.1 + R() * 1.4, 5 + (R() - .5) * .7, .7, .6, .7) } chandelier(0, h - 1.1, 1.3); lamps.push({ pos: world(0, .5, h - 1.5), hall: H })
    box(wood, 0, 1.6, d / 2 - .22, 2, 3.2, .16); box('#8a5842', 0, 1.55, d / 2 - .3, 1.7, 3, .1); part('orb', gold, .66, 1.5, d / 2 - .38, .14, .14, .14); spots.office = { desk: Object.assign(world(0, -3.55), { yaw: 0 }), door: world(0, d / 2 - 1.3), front: world(0, -.7), aide: Object.assign(world(2.4, 4), { yaw: PI }) }
  }, 4)
}

// ---------- Torg, marknad, gård, arena, stall ----------
function plaza() {
  const { x, z, r } = PLAZA; frame(x, z, 0, () => {
    part('cyl', stone, 0, .35, 0, 9.4, .7, 9.4); for (let i = 0; i < 28; i++) { const a = i / 28 * TAU; box(i % 2 ? stone : stone2, sin(a) * 4.45, .82, cos(a) * 4.45, 1.02, .28, .5, 0, a) } fountain(world(0, 0), { R: 4.24, level: .8, foam: .5, bowls: [[1.98, 1.84, 2.45, .8], [.8, 3.16, 1.15, 1.84]], jets: [[8, 4.15, .95, 2.75, 2.5], [6, .3, 5.1, 1.35, 5.6, 1.86]] }); part('cyl', stone, 0, 3.05, 0, 1.7, .22, 1.7); part('cyl', stone2, 0, .8, 0, 2, 1.4, 2); part('cyl', stone, 0, 1.6, 0, 4, .3, 4);  part('bell', stone, 0, 2.5, 0, 1, 1.8, 1); part('orb', '#8f869a', 0, 3.6, 0, .8, .7, .8); box('#8f869a', 0, 4.6, 0, .2, 2, .2); box('#8f869a', 0, 4, 0, .9, .16, .2); part('gem', '#8fd0ea', 0, 5.900, 0, .5, .9, .5, 0, 0, 0, true); solid(0, 0, 3.6, 3.6, 1.2); solid(0, 0, 4.5, 2.2, 1.2); solid(0, 0, 2.2, 4.5, 1.2); spots.fountain = world(0, 0, 1.8)
    for (let i = 0; i < 8; i++) { const a = i / 8 * TAU + .39; lamp(sin(a) * (r - 1.3), cos(a) * (r - 1.3)) }
    for (let i = 0; i < 4; i++) { const a = i * Q + Q / 2; box('#8d6748', sin(a) * 7.6, .5, cos(a) * 7.6, 2.4, .12, .7, 0, a); for (const s of [-1, 1]) box(ink, sin(a) * 7.6 + cos(a) * s, .25, cos(a) * 7.6 - sin(a) * s, .12, .5, .6, 0, a); (spots.benches ??= []).push(Object.assign(world(sin(a) * 7.6, cos(a) * 7.6), { yaw: a })) }
  }, CITY.h)
}
function stall(x, z, ry, c, goods) { frame(x, z, ry, () => { box(wood2, 0, .5, 0, 3.2, 1, 1.2); for (const i of [-1, 1]) for (const j of [-1, 1]) part('cyl', wood, i * 1.6, j > 0 ? 1.6 : 1.8, j > 0 ? .85 : -2.2, .12, j > 0 ? 3.2 : 3.6, .12); for (let k = -3; k <= 3; k++) { box(k % 2 ? cream : c, k * .53, 3.52, -.6, .53, .1, 3.7, .13); box(k % 2 ? cream : c, k * .53, 3.12, 1.24, .53, .42, .06) }; for (let k = 0; k < 12; k++) part(goods[0], R.pick(goods.slice(1)), (R() - .5) * 2.4, 1.14, (R() - .5) * .8, .3, .28, .3); solid(0, 0, 1.4, .7, 2) }, CITY.h); (spots.stalls ??= []).push(new T.Vector3(x - sin(ry) * 1.4, CITY.h, z - cos(ry) * 1.4)); spots.stalls.at(-1).yaw = ry }
function grounds() {
  const { a, b } = YARD; frame(YARD.x, YARD.z, 0, () => {
    fence(-a, b, a, b); fence(-a, -b, -4, -b); fence(4, -b, a, -b); fence(-a, -b, -a, b); fence(a, -b, a, b); sign('Training Yard', 'Practice makes perfect', 0, 3.4, -b + .02, 5.6, 1.3, PI); for (const s of [-1, 1]) part('cyl', wood, s * 3, 2, -b, .24, 4, .24); box(wood, 0, 3.4, -b + .08, 5.900, 1.5, .1)
    spots.dummies = [[-10, 6], [-5, 8], [0, 9], [5, 8], [10, 6]].map(([x, z]) => world(x, z)); spots.trainer = Object.assign(world(-9, -8), { yaw: .4 }); for (const x of [-14, 13]) { box('#5e4033', x, 1, 11, 2.4, 2, .3); for (let i = -2; i < 3; i++) box('#cfd6da', x + i * .4, 1.5, 10.8, .1, 1.6, .05, .1) } barrel(-15, -12); crate(-14, -12.500)
  }, CITY.h)
  frame(ARENA.x, ARENA.z, 0, () => { const n = 28; for (let i = 0; i < n; i++) { const t = (i + .5) / n * TAU, x = sin(t) * ARENA.r, z = cos(t) * ARENA.r, gate = i === 13 || i === 14; if (!gate) { box(stone, x, .8, z, 3.5, 1.6, .7, 0, t); box(stone2, x, 1.65, z, 3.6, .2, .9, 0, t); solid(x, z, 1.2, 1.2, 1.6) } if (i % 4 === 1 && !gate) banner(sin(t) * (ARENA.r + .8), 0, cos(t) * (ARENA.r + .8), i % 8 === 1 ? red : blue, 1.2); if (!gate) for (let k = 0; k < 2; k++) box(k ? '#94694d' : '#8a6349', sin(t) * (ARENA.r + 1.8 + k * 1.3), .5 + k * .6, cos(t) * (ARENA.r + 1.8 + k * 1.3), 3.900, 1 + k * 1.2, 1.2, 0, t) } sign('The Arena', 'Champions welcome', 0, 4.1, -ARENA.r - .2, 5.4, 1.4, PI); for (const s of [-1, 1]) part('cyl', wood, s * 2.900, 2.4, -ARENA.r, .3, 4.8, .3); box(wood, 0, 4.1, -ARENA.r - .1, 5.700, 1.6, .1); spots.arena = world(0, -ARENA.r + 2.2); spots.arenaKeeper = Object.assign(world(4.6, -ARENA.r - 1.8), { yaw: PI }); spots.crowd = [3, 7, 9, 19, 21, 25].map(i => { const t = (i + .5) / n * TAU; return Object.assign(world(sin(t) * (ARENA.r + 2.4), cos(t) * (ARENA.r + 2.4)), { yaw: t + PI, up: 1.4 }) }) }, CITY.h)
  frame(STABLE.x, STABLE.z, PI, () => { const { a: w } = STABLE; box(cream, 0, 2, -7, w * 2, 4, .4); solid(0, -7, w, .3, 4); for (const s of [-1, 1]) { box(cream, s * w, 2, -3.500, .4, 4, 7); solid(s * w, -3.5, .3, 3.5, 4) } for (let i = -2; i <= 2; i++) part('cyl', wood, i * w / 2, 2, 0, .3, 4, .3); for (const s of [-1, 1]) box(shade('#a8643c', s * .02), 0, 4.9, -3.5 + s * 2.1, w * 2 + 1.4, .3, 4.900, s * .42); for (let i = -1; i <= 1; i++) { box(wood2, i * w * .5, .8, -3.4, .16, 1.6, 6.6); solid(i * w * .5, -3.4, .15, 3.3, 1.6) } sign('Hoof & Halter', 'Horses', 0, 3.75, .62, 5.4, 1.3); box(wood, 0, 3.75, .52, 5.7, 1.5, .1); for (let i = 0; i < 5; i++) box('#d9b560', -w + 2 + i * .1, .4 + (i % 3) * .7, 2 + (i % 2) * 1.1, 1.3, .7, 1); solid(-w + 2.200, 2.5, .8, 1, 1.5); spots.stalls4 = [-1.5, -.5, .5, 1.5].map(i => Object.assign(world(i * w * .5, -3.6), { yaw: turnY })); spots.stable = Object.assign(world(4, 2.6), { yaw: turnY }) }, CITY.h)
  frame(GAOL.x, GAOL.z, 0, () => { const { a: w, b: d } = GAOL; box(stone, 0, 2.6, -d, w * 2, 5.200, .6); solid(0, -d, w, .4, 5); for (const s of [-1, 1]) { box(stone, s * w, 2.6, 0, .6, 5.2, d * 2); solid(s * w, 0, .4, d, 5) } box(stone2, 0, 5.3, 0, w * 2 + .8, .4, d * 2 + .8); for (let i = -7; i <= 7; i++) if (abs(i) > 1) box(ink, i * .9, 2.5, d, .12, 5, .12); solid(-w / 2 - .8, d, w / 2 - .7, .2, 5); solid(w / 2 + .8, d, w / 2 - .7, .2, 5); sign('City Gaol', null, 0, 5.9, d + .3, 4, 1); box(wood, 0, 5.9, d + .22, 4.2, 1.2, .1); box('#8d6748', -w + 1.6, .5, -d + 2, 2, .2, 1); spots.gaol = world(0, -1) }, CITY.h)
}
function district() {
  const taken = [...halls.map(h => { const s = abs(Math.round(h.ry / Q)) % 2; return [h.x, h.z, (s ? h.d : h.w) / 2 + 2, (s ? h.w : h.d) / 2 + 2] }), [YARD.x, YARD.z, YARD.a + 1.5, YARD.b + 2], [ARENA.x, ARENA.z, ARENA.r + 5, ARENA.r + 5], [STABLE.x, STABLE.z, STABLE.a + 1, STABLE.b + 1], [GAOL.x, GAOL.z, GAOL.a + 1.500, GAOL.b + 2], [MARKET.x, MARKET.z, MARKET.r + 3, MARKET.r + 3], [CHAPEL.x, CHAPEL.z, CHAPEL.a + 3, CHAPEL.b + 4], [PARK.x, PARK.z, PARK.a, PARK.b]]
  const roofs = ['#9c463d', '#8a3f44', '#ab6140', '#3d6c70', '#5b6a88', '#7a5276', '#a87a3c'], walls = [cream, '#e8d3b4', '#e6dccb', '#dcc7b8', '#d8dccb', '#e2cfa8']; let n = 0
  const clear = (x, z, a, b) => !taken.some(([p, q, c, d]) => abs(x - p) < a + c && abs(z - q) < b + d) && abs(x) + a < 145 && z + b < 153 && z - b > -146 && !chests.some(([u, v]) => abs(u - x) < a + 1.5 && abs(v - z) < b + 1.5) && [[-a, -b], [a, -b], [-a, b], [a, b], [0, b], [0, -b], [a, 0], [-a, 0]].every(([u, v]) => street(x + u, z + v) > .5)
  const put = (x, z, ry, w, d) => { const odd = abs(Math.round(ry / Q)) % 2, a = (odd ? d : w) / 2 + .5, b = (odd ? w : d) / 2 + .5; if (!clear(x, z, a, b)) return false; taken.push([x, z, a, b]); n++; frame(x, z, ry, () => house(w, d, 5.6 + R() * 2.2, R.pick(roofs), R.pick(walls), Math.floor(R() * 60)), CITY.h); return true }
  for (const [x1, z1, x2, z2, hw] of streets) { const vert = x1 === x2, l = vert ? abs(z2 - z1) : abs(x2 - x1); for (const side of [-1, 1]) for (let t = 4; t < l - 4; t += 1.5) { const w = 6.4 + R() * 2.6, d = 6.4 + R() * 1.8, off = side * (hw + 1.8 + d / 2); const ok = vert ? put(x1 + off, Math.min(z1, z2) + t, side > 0 ? -Q : Q, w, d) : put(Math.min(x1, x2) + t, z1 + off, side > 0 ? PI : 0, w, d); if (ok) t += w } }
  // gröna hörn, brunnar och gatlyktor i det som blev över
  for (const [x1, z1, x2, z2, hw] of streets) { const vert = x1 === x2, l = vert ? abs(z2 - z1) : abs(x2 - x1); for (let t = 6; t < l; t += 13) for (const s of [-1, 1]) { const x = vert ? x1 + s * (hw + .5) : Math.min(x1, x2) + t, z = vert ? Math.min(z1, z2) + t : z1 + s * (hw + .5); if (abs(x) < 146 && z < 154 && z > -146 && street(x, z) > .2 && !taken.some(([p, q, c, d]) => abs(x - p) < c - .6 && abs(z - q) < d - .6)) frame(x, z, 0, () => lamp(0, 0), CITY.h) } }
  for (let i = 0; i < 2600 && cityTrees.length < 170; i++) { const x = R.range(-145, 145), z = R.range(-145, 152); if (street(x, z) > 2 && !taken.some(([p, q, c, d]) => abs(x - p) < c + 1.2 && abs(z - q) < d + 1.2) && !cityTrees.some(([a, b]) => hypot(a - x, b - z) < 5)) cityTrees.push([x, z]) }
  for (const [x, z] of [[24, 48], [-46, 44], [-118, -70], [118, 84], [120, -66], [-120, 84]]) if (street(x, z) > 1.5 && !taken.some(([p, q, c, d]) => abs(x - p) < c && abs(z - q) < d)) frame(x, z, 0, () => { part('cyl', stone2, 0, .5, 0, 2.2, 1, 2.2); part('cyl', '#3f6f80', 0, .95, 0, 1.7, .1, 1.7); for (const s of [-1, 1]) box(wood, s * .95, 1.5, 0, .16, 2.4, .16); part('cone', '#9c463d', 0, 3.1, 0, 3, 1.1, 3); solid(0, 0, 1.1, 1.1, 1.4) }, CITY.h)
  return n
}
/** Saluhallen i väster, katedralen i öster och parken med dammen. */
function quarters() {
  frame(MARKET.x, MARKET.z, 0, () => { part('cyl', stone, 0, .3, 0, 4.4, .6, 4.4); fountain(world(0, 0), { R: 1.95, level: .64, foam: .4, jets: [[6, .2, 2.8, 1.5, 3.3]] }); for (let i = 0; i < 16; i++) { const a = i / 16 * TAU; box(i % 2 ? stone : stone2, sin(a) * 2.08, .66, cos(a) * 2.08, .84, .24, .34, 0, a) } part('bell', stone2, 0, 1.4, 0, .9, 1.6, .9); part('orb', gold, 0, 2.5, 0, .7, .7, .7); solid(0, 0, 2, 2, 1.2); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + .5; lamp(sin(a) * 10.6, cos(a) * 10.6) } }, CITY.h)
  const kinds = [['ball', '#c04a3f', '#d9a441', '#7fa356'], ['box', red, blue, '#4d7a5a', '#b7a0d0'], ['orb', '#8fa6b5', '#6d8a9c', '#c9a07a'], ['bell', '#a8643c', '#8a6a3c', '#5b6a88'], ['ball', '#e8b44c', '#d9737c', '#b7a0d0']]; for (let i = 0; i < 5; i++) { const a = i / 5 * TAU; stall(MARKET.x + sin(a) * 7.6, MARKET.z + cos(a) * 7.6, a + PI, [red, blue, '#4d7a5a', '#c08a3a', '#7a5276'][i], kinds[i]) }
  frame(CHAPEL.x, CHAPEL.z, 0, () => {
    const { a, b } = CHAPEL, w = '#e6dccb'; box(w, 0, 5, 0, a * 2 - 2, 10, b * 2); solid(0, 0, a, b, 10); for (const s of [-1, 1]) { box(shade('#4a5f86', s * .02), s * (a / 2 - .3), 12.6, 0, 10.6, .4, b * 2 + 1.4, 0, 0, -s * .62); for (let i = -2; i <= 2; i++) { box(stone2, s * a, 3.4, i * 5.4, 1.4, 6.8, 1.1); part('cone', stone2, s * a, 7.4, i * 5.4, 1.4, 1.6, 1.4); if (i < 2) for (let k = 0; k < 3; k++) box(['#c8504a', '#5b8fc4', '#e8b44c'][(i + k + 2) % 3], s * (a - .96), 4 + k * 1.3, i * 5.4 + 2.7, .16, 1.24, 1.3, 0, 0, 0, true) } } for (let j = 0; j < 8; j++) for (const z of [-b + .3, b - .3]) box(w, 0, 10 + (j + .5) * .72, z, (a * 2 - 2) * (1 - (j + .6) / 8), .74, .5)
    box(w, 0, 9, b + 2, 6.4, 18, 5); solid(0, b + 2, 3.4, 2.6, 18); part('cone', '#4a5f86', 0, 23.4, b + 2, 8.4, 11, 8.4); part('gem', gold, 0, 29.6, b + 2, .7, 1.6, .7); part('ring', gold, 0, 13.6, b + 4.56, 3.4, 3.4, 4); for (let i = 0; i < 8; i++) { const t = i / 8 * TAU; box(['#c8504a', '#5b8fc4', '#e8b44c', '#7fae58'][i % 4], sin(t) * 1, 13.6 + cos(t) * 1, b + 4.52, .7, .9, .1, 0, 0, -t, true) } box(wood, 0, 2, b + 4.5, 2.8, 4, .2); part('cyl', wood, 0, 4, b + 4.5, 2.8, .2, 2.8, Q); for (const s of [-1, 1]) { lamp(s * 2.6, b + 5.6); flowers(s * 5.6, .5, b + .8, 2.4) } sign('First Light Cathedral', null, 0, 6.4, b + 4.62, 5.2, .9)
  }, CITY.h)
  frame(PARK.x, PARK.z, 0, () => {
    part('cyl', stone2, 0, .12, 0, 13, .3, 11); fountain(world(0, 0), { R: 6, level: .3, ox: 1, oz: 5 / 6, foam: .1, jets: [[5, 0, .3, 1.5, 2.7]] }); solid(0, 0, 5, 4.4, .6); for (let i = 0; i < 9; i++) part('cyl', '#7fae58', sin(i * 2.1) * 3.6, .36, cos(i * 2.7) * 3, 1, .05, 1); for (let i = 0; i < 4; i++) part('ball', '#efb9bf', sin(i * 2.1) * 3.6, .5, cos(i * 2.7) * 3, .4, .3, .4)
    for (const [x, z] of [[-13, -10], [13, -10], [-13, 10], [13, 10], [0, -12], [0, 12], [-14, 0], [14, 0]]) cityTrees.push([PARK.x + x, PARK.z + z]); for (const s of [-1, 1]) { box('#8d6748', s * 8.6, .5, 0, .7, .12, 2.4); for (const q of [-1, 1]) box(ink, s * 8.6, .25, q, .6, .5, .12); lamp(s * 8, 7); lamp(s * 8, -7); flowers(s * 4, .3, 9, 3); flowers(s * 4, .3, -9, 3); (spots.benches ??= []).push(Object.assign(world(s * 8.6, 0), { yaw: s * Q })) } }, CITY.h)
}
function mill(x, z) {
  const y = height(x, z); frame(x, z, 0, () => { part('bell', cream, 0, 5, 0, 6, 10, 6); part('cone', red, 0, 11.5, 0, 6.4, 4, 6.4); box(wood, 0, 1.3, 2.9, 1.5, 2.6, .5); solid(0, 0, 2.7, 2.7, 12); for (let i = 0; i < 4; i++) crate(3.6 + (i % 2), -1 + i * .7) })
  const g = new T.Group(); g.position.set(x, y + 8, z + 3.2); G.scene.add(still(g, x, z, 560)); mills.push(g); const w = toon({ color: wood }), c = toon({ color: cream })
  for (let i = 0; i < 4; i++) { const arm = new T.Group(); arm.rotation.z = Q * i; g.add(arm); const add = (mat, x, y, z, sx, sy, sz) => { const m = new T.Mesh(shapes.box, mat); m.position.set(x, y, z); m.scale.set(sx, sy, sz); m.castShadow = true; arm.add(m) }; add(w, 0, 3, 0, .2, 6, .22); add(c, .68, 3.7, 0, 1.1, 4.4, .08); for (let k = 0; k < 4; k++) add(w, .6, 2 + k * 1.1, .04, 1.3, .08, .1) }
}
function village(x, z, i, lone) {
  const roofs = lone ? ['#3f5f96', '#5b7fae', '#4a6a8f', '#3f5f96', '#7a8aa0', '#4a6a8f', '#5b7fae', '#3f5f96'] : [red, blue, '#5e7f4d', '#96603a', '#7a5276', '#3d6c70', '#5e7f4d', '#a87a3c']; let k = i * 7
  for (const [dx, dz, ry] of [[-14, -9, Q], [14, -8, -Q], [-13, 9, Q], [14, 10, -Q], [0, -18, 0], [-1, 19, PI]]) { k++; const X = x + dx, Z = z + dz; if (road(X, Z) < 7) continue; frame(X, Z, ry, () => house(6.6 + (k % 3) * .6, 6.4, 5.4 + (k % 4) * .4, roofs[(i + (k % 3 === 0 ? 2 : 0)) % 8], k % 2 ? cream : '#e2cfa8', k), Math.min(height(X, Z), height(X + 2, Z), height(X, Z + 2), height(X - 2, Z))) }
  for (const [a, b] of [[-7, 6], [7, -6]]) if (road(x + a, z + b) > 3) frame(x + a, z + b, 0, () => { crate(0, 0); barrel(1.200, .4); crate(.2, .1, .6, .9) })
  frame(x + 5, z + 5.5, 0, () => { lamp(0, 0) }); frame(x - 5, z - 5.5, 0, () => { lamp(0, 0) }); fire(x, z, .95)
}
function camp(c) {
  const orc = c.kind === 'orc', flag = { orc: '#8c2f35', goblin: '#7f8f3a', bandit: '#c0453f' }[c.kind], n = orc ? 34 : 24; c.pos = new T.Vector3(c.x, height(c.x, c.z), c.z)
  let best = 0, bd = 1e9; for (let i = 0; i < 24; i++) { const a = i / 24 * TAU, d = road(c.x + sin(a) * (c.r + 14), c.z + cos(a) * (c.r + 14)); if (d < bd) { bd = d; best = a } } c.gate = best; enclose({ id: c.id, has: (x, z) => hypot(x - c.x, z - c.z) < c.r, gates: [[c.x + sin(best) * c.r, c.z + cos(best) * c.r, sin(best), cos(best)]] })
  for (let i = 0; i < n; i++) {
    const a = best + (i + .5) / n * TAU, off = Math.min(i + .5, n - i - .5); if (off < 2.2) continue
    for (let k = 0; k < 5; k++) { const b = a + (k - 2) * .037 * 25 / c.r, xx = c.x + sin(b) * c.r, zz = c.z + cos(b) * c.r, h = (orc ? 3.2 : 2.2) + R() * .9; frame(xx, zz, 0, () => { part('cyl', R() > .5 ? '#6f4c3c' : '#7d5845', 0, h / 2 - .2, 0, .62, h, .62, 0, 0, (R() - .5) * .09); part('cone', '#a98058', 0, h + .08, 0, .62, .6, .62) }) }
    block(c.x + sin(a) * c.r, c.z + cos(a) * c.r, 1.35, 1.35, 3)
  }
  for (const s of [-1, 1]) { const a = best + s * (orc ? .4 : .5), h = orc ? 5.4 : 3.8; frame(c.x + sin(a) * c.r, c.z + cos(a) * c.r, 0, () => { for (const i of [-1, 1]) for (const j of [-1, 1]) part('cyl', wood, i * .9, h / 2, j * .9, .24, h, .24); box('#7d5845', 0, h, 0, 2.6, .2, 2.6); part('cone', '#9a7b58', 0, h + 2.2, 0, 4, 1.6, 4); for (const i of [-1, 1]) { box('#7d5845', i * 1.2, h + .5, 0, .12, .8, 2.5); box('#7d5845', 0, h + .5, i * 1.2, 2.5, .8, .12) } banner(0, h + 2, 0, flag, .9); solid(0, 0, 1.2, 1.2, h) }) }
  const [r, k] = orc ? [c.r - 6, 8] : [c.r - 5, 5]; for (let i = 0; i < k; i++) { const a = best + (i + .7) / (k + .4) * TAU; tent(c.x + sin(a) * r, c.z + cos(a) * r, a + PI, flag, orc ? 1.35 : c.kind === 'bandit' ? 1.15 : .8) }
  if (orc) { const a = best + PI, x = c.x + sin(a) * (c.r - 8), z = c.z + cos(a) * (c.r - 8); tent(x, z, a + PI, '#c08a3a', 1.7); for (const s of [-1, 1]) { const X = x + cos(a) * 4 * s - sin(a) * 3, Z = z - sin(a) * 4 * s - cos(a) * 3; frame(X, Z, 0, () => banner(0, 0, 0, flag, 1.3)) } }
  const big = fire(c.x, c.z, orc ? 1.7 : 1.1); big.camp = c
  if (orc) frame(c.x, c.z, 0, () => { for (const s of [-1, 1]) part('cyl', wood, s * 2.3, 1.1, 0, .2, 2.4, .2); part('cyl', '#4d4a55', 0, 2.2, 0, .12, 5, .12, 0, 0, Q); part('orb', '#9b5a43', 0, 2.2, 0, 2, .85, .85); part('orb', '#874a38', 1.15, 2.3, 0, .7, .6, .6) })
  for (let i = 0; i < (orc ? 14 : 8); i++) { const a = R() * TAU, r2 = c.r * (.35 + R() * .45), t = R(); frame(c.x + sin(a) * r2, c.z + cos(a) * r2, 0, () => { if (t < .4) box('#7d5845', 0, .4, 0, .9, .9, .9, 0, R() * 3); else if (t < .7) part('cyl', '#6f4c3c', 0, .55, 0, .8, 1.1, .8); else for (let k = -1; k < 2; k++) { part('cyl', wood, k * .3, .9, 0, .07, 1.9, .07, .25); part('gem', '#8f939c', k * .3, 1.9, .25, .24, .5, .08) } }) }
}
/** De utstöttas läger: lappade tält kring en eld, några disklösa handelsmän och en tavla med lappar ingen annan vill ha. */
function hollow() {
  const { x, z, r } = HOLLOW, seat = (a, d) => ({ x: x + sin(a) * d, z: z + cos(a) * d, yaw: a + PI }), rag = ['#7c2f38', '#4a4377', '#7a5a3d', '#3f6b48', '#5b3a4a', '#c08a3a']; let best = 0, bd = 1e9; for (let i = 0; i < 24; i++) { const a = i / 24 * TAU, d = road(x + sin(a) * 30, z + cos(a) * 30); if (d < bd) { bd = d; best = a } }
  for (let i = 0; i < 7; i++) { const a = best + (i + 1) / 8 * TAU; tent(x + sin(a) * (r - 3), z + cos(a) * (r - 3), a, rag[i % 6], 1.25 + (i % 3) * .15) }
  for (let i = 0; i < 30; i++) { const a = best + (i + .5) / 30 * TAU, off = Math.min(i + .5, 29.5 - i); if (off < 2.4 || i % 7 === 3) continue; const X = x + sin(a) * (r + 1.6), Z = z + cos(a) * (r + 1.6), h = 1.5 + R() * 1.5; frame(X, Z, a, () => { part('cyl', '#5f463a', 0, h / 2 - .1, 0, .3, h, .3, (R() - .5) * .3, 0, (R() - .5) * .3); part('cone', '#a98058', 0, h, 0, .3, .5, .3) }) }
  for (const s of [-1, 1]) { const a = best + s * .24; frame(x + sin(a) * (r + 1.4), z + cos(a) * (r + 1.4), best, () => { part('cyl', '#4a3830', 0, 2, 0, .34, 4, .34); lock2(s); banner(0, 0, 0, s < 0 ? '#7c2f38' : '#4a4377', .8) }) }
  fire(x, z, .95); const H = spots.hollow = { ...HOLLOW, gate: seat(best, r - 4), spawn: { ...seat(best + .4, 5), yaw: best + PI }, posts: {} }
  // tre stånd av drivved och lappat tyg, en kittel och tavlan
  ;[['potions', .22, '#5b3a4a', ['orb', '#c8504a', '#5b8fc4', '#7fae58']], ['weapons', .40, '#7c2f38', ['gem', '#aab4c0', '#8b93a0', '#c99a45']], ['armour', .60, '#4a4377', ['box', '#7a5a3d', '#5b6a88', '#c9a45a']], ['greens', .78, '#3f6b48', ['ball', '#c04a3f', '#d9a441', '#7fa356']]].forEach(([id, t, c, goods]) => { const a = best + t * TAU, p = seat(a, r - 7.4); stall(p.x, p.z, a + PI, c, goods); H.posts[id] = seat(a, r - 6) })
  spots.stalls.length -= 4 // handelsmännen här är inte stadens
  H.posts.lessons = seat(best + 1.0, 6.4); H.posts.broker = seat(best - .98, 7.2); H.board = seat(best - 1.22, 7.6); frame(H.board.x, H.board.z, H.board.yaw, () => { for (const s of [-1, 1]) part('cyl', wood, s * 1.05, 1.1, 0, .16, 2.4, .16); box('#8d6748', 0, 1.45, 0, 2.2, 1.35, .12); for (let i = 0; i < 8; i++) box(R.pick(['#f3ead6', '#e6d3a8', '#efe0c8']), -.82 + (i % 4) * .54, 1.75 - Math.floor(i / 4) * .6, .08, .4, .48, .02, 0, 0, (R() - .5) * .2); box('#5f463a', 0, 2.24, 0, 2.6, .12, .5, .2); solid(0, 0, 1.1, .2, 2) })
  frame(x + 2.6, z - 1.4, 0, () => { for (const s of [-1, 1]) part('cyl', wood, s * .7, .8, 0, .1, 1.7, .1, 0, 0, s * .2); part('orb', '#3a3540', 0, .7, 0, .9, .75, .9); part('cyl', '#7fae58', 0, .98, 0, .62, .04, .62); solid(0, 0, .6, .6, 1) }); for (let i = 0; i < 9; i++) { const a = best + .5 + i * .66, q = seat(a, 3.1); if (i % 2) frame(q.x, q.z, a, () => { part('cyl', '#6f4c3c', 0, .28, 0, .5, 1.7, .5, 0, 0, Q) }); else { const c = seat(a + .2, r - 5.2); frame(c.x, c.z, 0, () => R() < .5 ? crate(0, 0) : barrel(0, 0)) } }
}
/** En krans av horn på grindstolpen. */
const lock2 = s => { for (const q of [-1, 1]) part('cone', '#e6dcc4', q * .34, 4.05, 0, .16, .8, .16, 0, 0, -q * .9); part('gem', '#ff8a4a', 0, 4.2, 0, .3, .5, .3, 0, 0, 0, true); void s }
/** Ruiner längs vägarna, så att den större världen har något att hitta. */
function ruin(x, z, i) { frame(x, z, i * .7, () => { for (let k = 0; k < 7; k++) { const a = k / 7 * TAU, h = 1 + R() * 4.5, X = sin(a) * 6, Z = cos(a) * 6; if (k === 2) continue; part('cyl', '#a59c92', X, h / 2, Z, 1.1, h, 1.1); part('cyl', '#8f867d', X, .2, Z, 1.6, .4, 1.6); if (h > 3.4) box('#a59c92', X, h + .15, Z, 1.6, .35, 1.6); const p = world(X, Z); block(p.x, p.z, .55, .55, h) } for (let k = 0; k < 6; k++) box('#988f86', (R() - .5) * 11, .2, (R() - .5) * 11, 1.4, .5, .8, R() * .3, R() * 3); part('ball', '#6f8a4c', 1, .1, 1, 5, .3, 4) }) }

export function buildTowns() {
  royalCastle(); cityWall(); plaza(); for (const h of halls) frame(h.x, h.z, h.ry, () => hall(h), CITY.h)
  office(); grounds(); const fruit = ['ball', '#c04a3f', '#d9a441', '#7fa356'], fish = ['orb', '#8fa6b5', '#6d8a9c', '#c9a07a'], cloths = ['box', red, blue, '#4d7a5a', '#b7a0d0'], pots = ['bell', '#a8643c', '#8a6a3c', '#5b6a88']
  stall(-12.500, 3, Q, red, fruit); stall(-11.500, 17, Q * 1, '#c08a3a', pots); stall(12.5, 3, -Q, blue, fish); stall(12.5, 15, -Q, '#4d7a5a', cloths); stall(8, 25.500, PI, '#7a5276', fruit); const n = district(); quarters()
  mill(196, 132); mill(-196, 58); mill(-78, 204); stops.forEach((p, i) => p.realm === 'elf' || p.realm === 'beast' ? hamlet(p[0], p[1], p.realm) : village(p[0], p[1], i, p.realm === 'human')); camps.forEach(camp); hollow(); buildAbroad(ruin)
  for (let i = 0, k = 0; i < 400 && k < 16; i++) { const a = R() * TAU, r = R.range(240, 540), x = sin(a) * r, z = cos(a) * r, d = road(x, z), h = height(x, z); if (d > 12 && d < 40 && h > -1 && h < 20 && !camps.some(c => hypot(c.x - x, c.z - z) < c.r + 16) && !stops.some(([p, q]) => hypot(p - x, q - z) < 36) && hypot(HOLLOW.x - x, HOLLOW.z - z) > 50) { ruin(x, z, i); k++ } }
  // ruiner runt Ash Mountains krön, kristaller på de andra topparna
  peaks.forEach((p, n) => {
    if (n === 4) for (const q of [-1, 1]) frame(p.x + q * 9, p.z - 13, 0, () => { box('#efe3c8', 0, 2.4, 0, 1.7, 4.8, 1.7); box(gold, 0, 5, 0, 2.2, .5, 2.2); part('gem', gold, 0, 6.2, 0, .9, 1.7, .9, 0, 0, 0, true); banner(1.5, 0, 0, q < 0 ? red : blue, 1.5); solid(0, 0, 1, 1, 5) })
    for (let i = 0; i < 13; i++) { const a = i * TAU / 13 + n, x = p.x + sin(a) * (p.flat + 1.5), z = p.z + cos(a) * (p.flat + 1.5); if (road(x, z) < 4) continue; if (n !== 3) block(x, z, 1.9, 1.9, 6).round = true
      frame(x, z, 0, () => { if (n === 3) { const h = R() * 6 + 3; part('cyl', '#6e6277', 0, h / 2, 0, 1.9, h, 1.9); if (h > 5) box('#574c63', 0, h, 0, 2.7, .7, 2.7); solid(0, 0, .95, .95, h) } else for (let k = 0; k < 3; k++) part('gem', (['#5fa3bd', '#c4593b', '#c9b36a', '#6e6277', '#ffd76a', '#58b8b0', '#8fa83a', '#8f9ce0'][n]), (R() - .5) * 2.4, 1, (R() - .5) * 2.4, 1.2 + R(), 3 + R() * 6, 1.2 + R(), (R() - .5) * .7, R() * 3, (R() - .5) * .7, true) }) }
    frame(p.x, p.z, 0, () => { for (let i = 0; i < 34; i++) { const a = R() * TAU, r = 6.500 + R() * 2.4; part('cyl', R() > .4 ? '#ddd2bd' : '#6b5650', sin(a) * r, .2, cos(a) * r, .32, 2.4 + R() * 1.8, .32, Q + (R() - .5) * .4, a + Q + (R() - .5)) } for (let i = 0; i < 26; i++) part('ball', i % 4 ? gold : '#8fd0ea', (R() - .5) * 7, .1, (R() - .5) * 7, .5, .22, .5) })
  })
  frame(210, -130, 0, () => { for (let i = 0; i < 11; i++) { const a = i * .571; block(210 + sin(a) * 10, -130 + cos(a) * 10, .9, .9, 4).round = true; part('gem', '#6fb7bd', sin(a) * 10, 1, cos(a) * 10, 1.3, 4 + (i % 3) * 1.4, 1.3, .2, a, 0, true) } })
for (let i = 0; i < 190; i++) { const a = R() * TAU, r = 2060 + R() * 260, h = 70 + R() * 140, w = 80 + R() * 130; frame(r * sin(a), r * cos(a), 0, () => part('cone', R.pick(['#6f8ba3', '#7b97a6', '#8597ad']), 0, h * .5 - 8, 0, w, h, w), 0) }

  spots.wells = [{ x: PLAZA.x, z: PLAZA.z, r: 4.6 }, { x: MARKET.x, z: MARKET.z, r: 2.2 }, { x: PARK.x, z: PARK.z, r: 5.4 }, ...[[24, 48], [-46, 44], [-118, -70], [118, 84], [120, -66], [-120, 84]].map(([x, z]) => ({ x, z, r: 1.1 })), ...seats.map(c => c.id === 'beast' ? { x: c.x + 5.5, z: c.z + 14, r: 1 } : { x: c.x, z: c.z, r: 2.8 }), ...stops.map(p => ({ x: p[0] + 7.5, z: p[1] + 1.5, r: 1 })), { x: HOLLOW.x - 3.4, z: HOLLOW.z + 6.6, r: 1 }]
  for (const w of spots.wells.slice(9)) if (w.r < 1.05) frame(w.x, w.z, 0, () => { part('cyl', stone2, 0, .45, 0, 1.9, .9, 1.9); fountain(world(0, 0), { R: .75, level: .915, foam: 0 }); for (const s of [-1, 1]) box(wood, s * .86, 1.35, 0, .14, 2.1, .14); part('cone', '#9c5a3d', 0, 2.75, 0, 2.6, .9, 2.6); solid(0, 0, .9, .9, 1.4) })
  buildGates(); raiseSpires(); finish(); buildWaters()
  return n
}
