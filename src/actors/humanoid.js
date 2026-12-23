/**
 * Människor, alver, djurfolk, orcher och gobliner. Kroppen kommer från body.js,
 * ansiktet från face.js och håret från hair.js. Här sys kläderna.
 *
 * Alla är vuxna. sex f/m, bust 0–1.6, muscle 0–1, hips 0–1, butt 0–1.5. show 0–3 är hur mycket
 * hud kläderna visar, från höghalsat till vågat.
 */
import * as T from 'three'
import { Kit, Pool, limb, lock, lathe, sheet, spawn } from '../gfx/kit.js'
import { openHand, fist } from './hands.js'
import { LOOK } from '../core/gear.js'
import { body, outline } from './tangle.js'
import { figure, Tailor, ease } from './body.js'
import { headGeo, headAndNeck, attachFace, HEAD, PLAIN, ear, earring } from './face.js'
import { hairdo, beard, attachHair } from './hair.js'
import { weave, hang } from './drape.js'
import { sin, cos, abs, PI, TAU, min, max } from '../core/math.js'
export { MOOD } from './face.js'

const INK = '#2a2434', GOLD = '#c99a45', STEEL = '#aab4c0', LEATHER = '#6d4634', SKIN = '#f2c7a0', HY = HEAD.up
const shade = (hex, k) => '#' + new T.Color(hex).multiplyScalar(k).getHexString(), mix = (a, b, t) => '#' + new T.Color(a).lerp(new T.Color(b), t).getHexString()
const wrap = a => Math.atan2(sin(a), cos(a)), side = a => abs(wrap(a))

// ---------- Skelett ----------
export function skeleton(k, o) {
  const { leg, torso, shoulder, arm, hipW } = o
  k.bone('hips', null, 0, leg, 0).bone('chest', 'hips', 0, torso * .45, 0).bone('head', 'chest', 0, torso * .62, o.cape ? .02 : .006)
  for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
    k.bone('arm' + n, 'chest', s * shoulder, torso * (o.up ?? .42), 0).bone('fore' + n, 'arm' + n, 0, -arm * .5, 0).bone('hand' + n, 'fore' + n, 0, -arm * .47, 0)
    k.bone('sl' + n, 'hips', s * hipW, -.02, 0).bone('leg' + n, 'hips', s * hipW, -.02, 0).bone('shin' + n, 'leg' + n, 0, -leg * .48, 0)
  }
  if (o.cape) k.bone('cape', 'chest', 0, torso * .46, -.15).bone('cape2', 'cape', 0, -.5, -.02)
}
/** Lager av axelplåtar på ett eget ben, så att de glider med armen i stället för att skära in i halsen. */
const plate = (c, trim, k, s, big, n0 = 3) => {
  const n = s < 0 ? 'R' : 'L', A = k.bones[k.index['arm' + n]].l; if (!k.index['pad' + n]) k.bone('pad' + n, 'chest', ...A)
  k.cloak('metal', 3, 1); for (let i = 0; i < n0; i++) k.add('pad' + n, lathe([[0, .075], [.07, .062], [.1, .012], [.106, -.03]], 12), i % 2 ? trim : c, [s * (.014 + i * .012), .022 - i * .058, 0], [big * (1.02 - i * .07), big, big * 1.06], [0, 0, s * .3]); k.cloak(null)
}
/** Ryggens yta på höjd y (från höften) vid sidledes läge x: kroppen, eller kjolen där den når längre ut. */
const backAt = (F, W, x, y) => { let r = 0; const N = W.net, R = N && y < N.y0 ? max(0, min(N.R - 1.001, (N.y0 - y) / N.step)) : 0; for (let it = 0, A = PI; it < 3; it++) { r = y > -.12 ? F.rad(max(y, -.03), A, .05) : W.girth(A, y); if (N && y < N.y0) { const c = Math.round(A / TAU * N.C) % N.C, i = Math.floor(R), p = N.grid[c][i], q = N.grid[c][i + 1], f = R - i; r = max(r, (Math.hypot(p[0], p[2]) * (1 - f) + Math.hypot(q[0], q[2]) * f)) } A = PI - Math.asin(max(-.95, min(.95, x / r))) } return Math.sqrt(max(0, r * r - x * x)) }
/** Mantel: kragen sitter på axlarna, resten är ett nät av tyg som hänger utanpå kropp och kjol. */
function mantle(k, F, W, color, trim, { width = .2, back = .15, len = .98, half } = {}) {
  const C0 = F.chestY, top = F.neckY - C0 - .06, S = F.S.shoulder, y0 = top - .13, fine = W.q > 1.2, C = fine ? 5 : 4, R = half ? 4 : fine ? 7 : 5, rows = fine ? 20 : 12, cols = fine ? 19 : 11
  // mantelns läge bakom ryggen: rakt ned från axlarna, längre ut där rumpan eller kjolen kräver det
  const out = [], X = s => s * width, N = 40; for (let i = 0; i <= N; i++) { const y = y0 - len * i / N + C0; let z = back; for (const s of [0, .6, 1]) z = max(z, backAt(F, W, X(s) * .8, y) + .036 + .02 * s); out.push(max(z, i ? out[i - 1] - .004 : 0)) } for (let it = 0; it < 14; it++) for (let i = 1; i < N; i++) out[i] = max(out[i], (out[i - 1] + out[i + 1]) / 2)
  const depth = t => { const u = max(0, min(1, t)) * N, i = min(N - 1, Math.floor(u)); return out[i] + (out[i + 1] - out[i]) * (u - i) }, wid = (s, t) => s * width * (1 + t * .55)
  const net = Object.assign(weave(k, 'cp', 'chest', Array.from({ length: C }, (_, c) => Array.from({ length: R }, (_, r) => { const s = 1 - c / (C - 1) * 2, t = r / (R - 1); return [wid(s, t), y0 - len * t, -depth(t) - .022 * cos(s * 1.45)] })), { stops: 'c', gap: .026, bend: .2, stiff: [30, 7, 4, 2.6, 1.8, 1.3, 1], drag: 1.9, flap: .9, lift: -.75, over: ['sk'], half: width, flip: true })); (k.nets ??= []).push(net)
  const spot = (i, j, z = 0) => {
    const s = 1 - j / (cols - 1) * 2, arch = -.026 * cos(s * 1.45); if (i === 0) return [s * .095, top, -.052 + .04 * abs(s) + z, { chest: 1 }]; if (i === 1) return [s * (S + .012), top - .045, -.07 + .055 * s * s + z, { chest: 1 }]; if (i === 2) return [s * (S + .02), top - .1, -back * .9 + .05 * s * s + z, { chest: 1 }]
    const t = (i - 3) / (rows - 4), fold = .013 * cos(j / (cols - 1) * PI * 9) * ease(0, .5, t) + .006 * cos(j / (cols - 1) * PI * 21) * t; return [wid(s, t), y0 - len * t - (i === rows - 1 && half && j % 2 ? .05 : 0), -depth(t) + arch - fold + z, net.bind(j / (cols - 1) * (C - 1), t * (R - 1))]
  }
  k.cloak('hem', 2, 1); k.cloth('chest', rows, cols, (i, j) => spot(i, j), color); k.cloak(null); k.cloth('chest', 2, cols, (i, j) => { const p = spot(rows - 1, j, -.005); return i ? p : [p[0], p[1] + .04, p[2], p[3]] }, trim); k.cloth('chest', 2, cols, (i, j) => { const p = spot(0, j, .004); return [p[0] * (i ? 1.12 : 1), p[1] + (i ? -.012 : .008), p[2] - .004, p[3]] }, trim)
  for (const s of [-1, 1]) k.add('chest', 'gem', trim, [s * .085, top - .012, .055], [.04, .04, .022]); k.wide = width; W.cape = { y0: y0 + C0, len, depth, back }
}
/** Halsduk: två mjuka varv som vilar på axlarna, två ändar som ligger längs kroppen fram och en lång som kommer ur varvet i nacken. */
function muffler(k, F, W, color, trim, heavy) {
  const C = F.chestY, y0 = F.neckY - C, fine = W.q > 1.2, lay = (W.thick ?? .012) + (heavy ? .022 : .013), sh = heavy ? .02 : 0
  // varven följer halsens och axlarnas yta: ytan mäts åt varje håll, och tygrullen läggs utanpå
  const roll = (yC, R, dip, over, seed) => { const cols = fine ? 56 : 32, rows = fine ? 16 : 11; k.cloak('knit', 1, 3).cloth('chest', cols, rows, (i, j) => {
    const a = i / (cols - 1) * TAU + PI, q = -j / (rows - 1) * TAU, yy = yC - dip * max(0, cos(a)) + .010 * sin(a * 2 + seed) - .006 * abs(sin(a)), surf = F.rad(yy + C, a, .05) + (W.thick ?? .012) * .8 + sh, fold = 1 + .07 * sin(q * 5 + a * 3 + seed) + .05 * sin(a * 7 + seed * 2), rr = R * fold, out = surf + over + rr * .62 + rr * cos(q); return [sin(a) * out, yy + rr * 1.12 * sin(q), cos(a) * out, { chest: .8, head: .2 }]
  }, color).cloak(null) }
  roll(y0 - .066, .037, .03, -.004, 0); roll(y0 - .026, .032, .036, -.008, 2.1)
  /** Går nedåt längs ytan ett steg i taget, så att tyget får rätt längd även över en byst. */
  const run = (from, len, surf, slope) => { const P = [from]; let p = from, l = 0; const H = .004; while (l < len) { const yy = p[1] - H, zz = max(surf(yy, l), p[2] - H * slope), rise = zz - p[2], q = rise > H * 3 ? [p[0], p[1] - H, p[2] + rise] : [p[0], yy, zz]; l += Math.hypot(q[1] - p[1], q[2] - p[2]); P.push(q); p = q; if (P.length > 600) break } return t => { const u = max(0, min(1, t)) * (P.length - 1), i = min(P.length - 2, Math.floor(u)), f = u - i; return P[i].map((v, n) => v + (P[i + 1][n] - v) * f) } }
  const strip = (name, at, len, R, wide, side, off, o) => {
    const net = weave(k, name, 'chest', [Array.from({ length: R }, (_, r) => at(r / (R - 1)))], { flap: .5, drag: 2, lift: -.5, half: .055, ...o }); (k.nets ??= []).push(net); const rows = fine ? 34 : 15, cols = fine ? 11 : 7
    for (const [a, e, c] of [[0, .95, color], [.95, 1, trim]]) { const n = c === color ? rows : 4; k.cloak(c === color ? 'knit' : null, .6, 1).cloth('chest', n, cols, (i, j) => { const t = a + (e - a) * i / (n - 1), s = (j / (cols - 1) * 2 - 1) * side, p = at(t), w = wide * (.62 + .38 * ease(0, .25, t) + .28 * t); return [p[0] + s * w, p[1], off(p, s * w, t) + side * (.004 * cos(s * 6 + t * 3) * ease(0, .2, t) - .004 * s * s), net.bind(0, t * (R - 1))] }, c).cloak(null) }
    for (let i = 0; i < 10; i++) { const p = at(1), s = (i / 9 * 2 - 1) * side, w = wide * 1.24; k.add('chest', lock(.034, .0046, .1, .7, 3), trim, [p[0] + s * w, p[1] + .003, off(p, s * w, 1)], 1, [PI, 0, 0], 0, net.bind(0, R - 1)) } // fransar
  }
  const front = x => yy => { return F.front(x, max(yy + C, .02), lay) }
  for (const [name, x, len, o] of [['sfa', .062, .52, .001], ['sfb', .014, .4, .008]]) { const surf = front(x), y1 = y0 - .066, at = run([x, y1, surf(y1) + .004], len, yy => surf(yy) + o, .05); strip(name, at, len, 13, .036, 1, (p, dx) => max(p[2] - .022, min(p[2] + .1, front(x + dx)(p[1]) + o)), { stops: 'f', hug: lay + o, stiff: [40, 30, 26, 24, 22, 20, 18, 15, 12, 10, 8, 7, 6] }) }
  const K = W.cape, rear = yy => { const h = yy + C; let q = backAt(F, W, .03, h) + lay + .004; if (K) q = max(q, h > K.y0 ? K.back * .72 + .03 + .28 * K.back * ease(K.y0 + .1, K.y0, h) : K.depth((K.y0 - h) / K.len) + .045); return q }
  const y2 = y0 - .045, back = run([.03, y2, -rear(y2) - .006].map((v, i) => i === 2 ? -v : v), .62, yy => rear(yy), .06), tail = t => { const p = back(t); return [p[0], p[1], -abs(p[2])] }
  strip('sb', tail, .62, 6, .044, -1, (p, dx) => -max(abs(p[2]) - .02, backAt(F, W, .03 + dx, p[1] + C) + lay + .004 + (K ? abs(p[2]) - backAt(F, W, .03, p[1] + C) - lay : 0)), { stops: 'c', hug: lay, stiff: [30, 9, 6, 4, 3, 2.4], over: ['sk', 'cp'], gap: .03 })
}
/** Hur mycket armarna måste hållas ut för att händerna ska gå fria från höfter och kjol. */
const clear = (F, net) => { const y = F.armY - F.S.arm * .8, skirt = net?.name === 'sk' ? net.grid[Math.round(net.C / 4)] : null, x = max(F.reach(PI / 2, y), F.reach(PI / 2, .02), skirt ? Math.abs((skirt[2] ?? skirt[1])[0]) : 0) + .05; return max(0, min(.24, Math.asin(max(0, min(.4, (x - F.S.shoulder) / (F.S.arm * .8)))) - .1)) }
/** Kroppsvolymerna som vapen, tyg och hår ska gå fria från. w = vapen, c = mantel, s = sköld, h = hår, k = kjol. */
function solids(rig, o, F, heavy, coat) {
  const { S, B, G } = F, up = F.armY - F.chestY, sk = coat > .5 ? .03 : coat ? .012 : .004, hv = heavy ? .022 : 0, hat = o.outfit === 'mage' && o.hat !== false, C = F.chestY, L = S.leg, th = d => F.legAt(d)
  body(rig, [
    ['chest', [0, .02, 0], [0, up - .1, 0], (F.f ? .1 : .118) + hv, [1.45, 1, .95], 'wcsh'], ['chest', [-S.shoulder + .02, up - .012, 0], [S.shoulder - .02, up - .012, 0], (F.f ? .05 : .064) + hv, [1, 1, 1], 'wcsh'], ...F.f ? [['chest', [-B.x, B.y - C, B.z], [B.x, B.y - C, B.z], B.r * .98 + hv * .5, [1, 1, 1], 'wsh']] : [], ...o.scarf ? [['chest', [0, up + .08, .01], [0, up + .1, .01], .1, [1, 1, 1], 'w'], ['chest', [0, up + .06, .008], [0, up + .1, .008], heavy ? .122 : .1, [1, 1, 1], 'h']] : [],
    ['hips', [0, 0, 0], [0, .14, 0], .115 + sk + hv, [F.f ? 1.4 : 1.25, 1, 1.02], 'wcsh'], ['hips', [-G.x, G.y, G.z], [G.x, G.y, G.z], G.r * G.deep, [1, 1, 1], 'ck'], ['head', [0, HY, 0], [0, HY - .02, .01], .145, [.92, 1.1, 1.02], o.helm ? 'wcs' : 'wcsh'], ...hat ? [['head', [0, HY + .12, -.01], [0, HY + .12, -.01], .29, [1, .2, 1], 'w'], ['head', [0, HY + .16, -.02], [0, HY + .42, -.09], .09, [1, 1, 1], 'w']] : [], ...o.helm ? [['head', [0, HY + .24, .04], [0, HY + .2, -.2], .07, [.8, 1, 1], 'w']] : [],
    ...['R', 'L'].flatMap(n => [['leg' + n, [0, -.02, 0], [0, -L * .42, 0], .088 + sk + hv, [1, 1, 1], 'wcs'], ['leg' + n, [0, -.03, 0], [0, -.17, 0], th(.1) + .007, [1, 1, 1], 'k'], ['leg' + n, [0, -.2, .003], [0, -.32, .004], th(.24) + .007, [1, 1, 1], 'k'], ['leg' + n, [0, -.36, .004], [0, -L * .48, .004], th(.38) + .008, [1, 1, 1], 'k'], ['shin' + n, [0, -.02, 0], [0, -L * .4, 0], .058 + hv + (coat > .6 ? .03 : 0), [1, 1, 1], 'wcs'], ['shin' + n, [0, -.02, -.004], [0, -L * .42, -.004], .064 + hv, [1, 1, 1], 'k'], ['arm' + n, [0, -.02, 0], [0, -S.arm * .46, 0], (F.f ? .046 : .062) + hv, [1, 1, 1], n === 'R' ? 'wcsh' : 'wch'], ['fore' + n, [0, 0, 0], [0, -S.arm * .42, 0], (F.f ? .04 : .05) + hv, [1, 1, 1], n === 'R' ? 'wcsh' : 'wch'], ['pad' + n, [0, 0, 0], [0, 0, 0], heavy ? .15 : .11, [1, 1, 1], 'wh']]),
    ...o.shield === 'tower' ? [['shield', [.05, .2, 0], [.05, -.85, 0], .3, [.35, 1, 1], 'w']] : [],
  ])
  rig.rim = o.shield === 'tower' ? [...[.27, -.12, -.52].flatMap(y => [-.33, 0, .33].map(z => [z ? -.02 : .06, y, z, .02])), [0, -1.05, 0, .02]] : o.shield && o.shield !== 'none' ? [.3, 0, -.4].flatMap(y => [-.2, .2].map(z => [-.02, y, z, .02])) : null
  rig.grip = outline[o.weapon]
  /** Håller halsduk och hår utanpå den verkliga kroppsytan, byst och kläder inräknade. */
  rig.hug = (p, gap) => { const c = rig.bones.chest.matrixWorld, q = hv3.copy(p).applyMatrix4(rig.chestInv ??= new T.Matrix4()), h = q.y + C; void c; if (h < .1 || h > F.armY + .03) return false; const l = Math.hypot(q.x, q.z), r = F.rad(h, Math.atan2(q.x, q.z), .05) + gap; if (l >= r || l < .005) return false; q.x *= r / l; q.z *= r / l; p.copy(q.applyMatrix4(rig.bones.chest.matrixWorld)); return true }
}
const hv3 = new T.Vector3()

/** Vapen byggs längs +y från handens grepp. */
export const weapons = {
  sword(k, b, L, t) {
    k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', INK, [0, 0, 0], [.05, .3, .05]).add('wpn', 'gem', GOLD, [0, -.18, 0], .09).add('wpn', 'box', GOLD, [0, .16, 0], [.34, .05, .08]).add('wpn', 'gem', L.gem, [0, .17, .03], .11, [0, 0, 0], t > 2 ? 1 : 0); if (t > 3) k.add('wpn', 'box', L.gem, [0, .62, .012], [.025, .8, .03], [0, 0, 0], 1); if (t > 2) for (const s of [-1, 1]) k.add('wpn', lock(.2, .08, .4), L.trim, [s * .15, .16, 0], 1, [0, 0, -s * 1.1])
    k.add('wpn', sheet([[-.05, .18, 0], [0, .18, .018], [.05, .18, 0], [0, .18, -.018], [-.055, 1.02, 0], [0, 1.0, .016], [.055, 1.02, 0], [0, 1.0, -.016], [0, 1.26, 0]], [[0, 1, 4], [1, 5, 4], [1, 2, 5], [2, 6, 5], [2, 3, 6], [3, 7, 6], [3, 0, 7], [0, 4, 7], [4, 5, 8], [5, 6, 8], [6, 7, 8], [7, 4, 8]]), L.metal, [0, 0, 0], [1 + t * .07, 1 + t * .03, 1 + t * .05])
  },
  hammer(k, b, L, t) {
    k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', LEATHER, [0, .35, 0], [.065, 1.35, .065]).add('wpn', 'gem', GOLD, [0, -.36, 0], .13)
    k.add('wpn', 'box', t ? L.metal : '#6f7785', [0, 1.08, 0], [.34 + t * .015, .36 + t * .015, .62 + t * .03]).add('wpn', 'box', GOLD, [0, 1.08, .24], [.37, .39, .07]).add('wpn', 'box', GOLD, [0, 1.08, -.24], [.37, .39, .07]).add('wpn', 'gem', L.gem, [.18, 1.08, 0], .18, [0, 0, 0], t > 2 ? 1 : 0).add('wpn', 'gem', L.gem, [-.18, 1.08, 0], .18, [0, 0, 0], t > 2 ? 1 : 0).add('wpn', 'cone', '#8b93a0', [0, 1.36, 0], [.16, .26, .16])
  },
  staff(k, b, L, t) {
    k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', '#5d4034', [0, .15, 0], [.05, 1.9, .05]); for (let i = 0; i < 3; i++) k.add('wpn', lock(.34, .08, -.5), '#5d4034', [sin(i * 2.1) * .04, 1.05, cos(i * 2.1) * .04], 1, [cos(i * 2.1) * .5, 0, -sin(i * 2.1) * .5])
    k.add('wpn', 'gem', t ? L.gem : '#8fd0ea', [0, 1.3, 0], [.2 + t * .012, .32 + t * .02, .2 + t * .012], [0, 0, 0], 1); if (t > 2) k.add('wpn', new T.TorusGeometry(.24, .02, 5, 20), L.trim, [0, 1.3, 0], 1); if (t > 4) k.add('wpn', new T.TorusGeometry(.24, .02, 5, 20), L.trim, [0, 1.3, 0], 1, [0, PI / 2, 0]); k.add('wpn', 'cyl', GOLD, [0, 1.02, 0], [.09, .08, .09])
  },
  bow(k, b, L, t) {
    k.bone('wpn', b, 0, -.05, 0).bone('string', 'wpn', 0, 0, -.22)
    const pts = []; for (let i = 0; i <= 10; i++) { const t = i / 5 - 1; pts.push(new T.Vector3(0, t * .72, -t * t * .34 + (Math.abs(t) > .8 ? (Math.abs(t) - .8) * .5 : 0))) }
    k.add('wpn', new T.TubeGeometry(new T.CatmullRomCurve3(pts), 14, .024 + t * .002, 6), t > 3 ? L.metal : '#7a4c33').add('wpn', 'cyl', INK, [0, 0, 0], [.056, .2, .056]).add('wpn', 'gem', t ? L.gem : GOLD, [0, .5, -.06], [.06, .15, .06], [0, 0, 0], t > 2 ? 1 : 0).add('wpn', 'gem', t ? L.gem : GOLD, [0, -.5, -.06], [.06, .15, .06], [0, 0, 0], t > 2 ? 1 : 0); if (t > 2) for (const s of [-1, 1]) k.add('wpn', lock(.24, .07, .5), L.trim, [0, s * .66, -.26], 1, [s > 0 ? -.4 : PI + .4, 0, 0])
  },
  flask(k, b) {
    k.bone('wpn', b, 0, -.1, .04).add('wpn', lathe([[0, -.09], [.09, -.06], [.1, .02], [.04, .1], [.035, .18]], 10), '#9fd36a', [0, .125, 0], 1, [0, 0, 0], .6).add('wpn', 'cyl', LEATHER, [0, .315, 0], [.06, .05, .06])
  },
  axe(k, b) {
    k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', LEATHER, [0, .38, 0], [.075, 1.3, .075]); const blade = s => sheet([[0, .72, .03], [0, 1.0, .03], [0, 1.14, s * .4], [0, .86, s * .48], [0, .56, s * .38]], [[0, 1, 2], [0, 2, 3], [0, 3, 4]])
    k.add('wpn', blade(1), '#8e939c').add('wpn', 'box', '#5c5f69', [0, .87, .05], [.11, .3, .16]).add('wpn', 'cone', '#8e939c', [0, .87, -.16], [.1, .26, .1], [-PI / 2, 0, 0])
  },
  spear(k, b) { k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', LEATHER, [0, .35, 0], [.055, 2.3, .055]).add('wpn', 'gem', '#8e939c', [0, 1.62, 0], [.15, .5, .05]).add('wpn', 'ball', '#8c2f35', [0, 1.35, 0], .14) },
  dagger(k, b) { k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', LEATHER, [0, 0, 0], [.05, .22, .05]).add('wpn', 'gem', '#9aa1a8', [0, .36, 0], [.12, .55, .04]) },
  greataxe(k, b) {
    k.bone('wpn', b, 0, -.04, .02).add('wpn', 'cyl', '#4d3430', [0, .55, 0], [.085, 2.1, .085]).add('wpn', 'gem', GOLD, [0, -.55, 0], .18)
    const blade = s => sheet([[0, 1.05, .03 * s], [0, 1.42, .03 * s], [0, 1.72, s * .55], [0, 1.25, s * .7], [0, .82, s * .52]], [[0, 1, 2], [0, 2, 3], [0, 3, 4]])
    k.add('wpn', blade(1), '#9da3ab').add('wpn', blade(-1), '#9da3ab').add('wpn', 'box', '#4b4e59', [0, 1.24, 0], [.15, .5, .24]).add('wpn', 'gem', '#c4433c', [.08, 1.24, 0], .2).add('wpn', 'cone', '#9da3ab', [0, 1.72, 0], [.12, .4, .12])
  },
}
weapons.lance = weapons.spear

/** Öron, nos, tassar och svans. full = hela ansiktet är pälsklätt, annars bara öron och svans. */
function beastly(k, o, F) {
  const { beast, fur = '#8a6a4c', full } = o, pale = o.pale ?? '#eadfc8', T4 = [0, 1, 2, 3], top = HY + HEAD.y * .72
  for (const s of [-1, 1]) {
    if (beast === 'hare') k.add('head', lock(.38, .1, -.22, .45, 8), fur, [s * .062, top, -.01], 1, [-.1, 0, -s * .14]).add('head', lock(.31, .055, -.22, .4, 8), '#e8b0a8', [s * .062, top + .02, .014], 1, [-.1, 0, -s * .14])
    else if (beast === 'bear' || beast === 'lion') k.add('head', 'orb', fur, [s * .098, top - .01, -.01], [.09, .09, .055]).add('head', 'orb', pale, [s * .098, top - .012, .012], [.052, .052, .03])
    else { const h = beast === 'fox' ? .19 : .155; k.add('head', lock(h, .12, -.12, .5, 6), fur, [s * .082, top - .03, -.004], 1, [-.1, 0, -s * .26]).add('head', lock(h * .72, .066, -.12, .4, 6), beast === 'fox' ? pale : '#e0a8a0', [s * .083, top - .016, .024], 1, [-.1, 0, -s * .26]); if (beast === 'fox') k.add('head', lock(h * .4, .058, -.1, .5, 5), '#3a2d33', [s * .115, top + h * .56, -.012], 1, [-.1, 0, -s * .26]) }
  }
  if (full) { const L = beast === 'hare' ? .07 : beast === 'cat' ? .08 : .115; k.add('head', 'orb', pale, [0, HY - .072, .112], [.115, .085, L]).add('head', 'orb', '#2a2434', [0, HY - .046, .108 + L * .47], [.042, .028, .032]); for (const s of [-1, 1]) k.add('head', lock(.11, .07, .2), pale, [s * .11, HY - .06, .02], 1, [PI - .5, 0, s * .9]) }
  if (beast === 'lion' && !F.f) for (let i = 0; i < 17; i++) { const a = i / 17 * TAU; k.add('head', lock(.2, .1, -.2), o.mane ?? '#9a4f2a', [sin(a) * .105, HY + cos(a) * .125, -.01], 1, [-.35, 0, -a]) }
  const y = .04, z = -F.rad(.05, PI) + .01; k.bone('tail0', 'hips', 0, y, z); if (beast === 'bear' || beast === 'hare') { k.add('tail0', 'orb', beast === 'hare' ? '#f3ece0' : fur, [0, 0, -.03], beast === 'hare' ? .13 : .1); return }
  for (const i of T4.slice(1)) k.bone('tail' + i, 'tail' + (i - 1), 0, 0, -.17)
  const R = beast === 'fox' ? [.03, .07, .085, .055, .004] : beast === 'wolf' ? [.032, .058, .066, .042, .004] : [.028, .026, .024, .022, .012]; k.bone('tail4', 'tail3', 0, 0, -.17); k.tube(['tail0', 'tail1', 'tail2'], R.slice(0, 3), fur, { sides: 9 }); k.tube(['tail2', 'tail3', 'tail4'], R.slice(2), beast === 'fox' ? pale : beast === 'lion' ? o.mane ?? '#9a4f2a' : o.stripe ?? fur, { sides: 9 }); if (beast === 'lion') k.add('tail4', 'orb', o.mane ?? '#9a4f2a', [0, 0, -.02], [.08, .08, .12])
}

/** Demoners svans, vingar och glödande stenar i huden. */
function hellish(k, o, F, skin, trim) {
  const hide = o.wing ?? '#3a1f2f', glow = o.mark ?? '#ff4a5a', z = -F.rad(.04, PI) + .012; k.bone('tail0', 'hips', 0, .05, z); for (let i = 1; i < 5; i++) k.bone('tail' + i, 'tail' + (i - 1), 0, i === 1 ? -.04 : 0, -.2)
  k.tube(['tail0', 'tail1', 'tail2', 'tail3', 'tail4'], [.03, .024, .019, .014, .01], mix(skin, hide, .55), { sides: 9 }); for (const s of [-1, 1]) k.add('tail4', lock(.15, .09, -.1, .3, 6), hide, [0, 0, .01], 1, [-PI / 2, 0, s * .42])
  if (o.wings) for (const s of [-1, 1]) { const Y = F.S.torso * .3, W0 = [s * .05, Y, -.12], q = o.wings, tips = [[.30, .34, -.24], [.62, .16, -.36], [.60, -.18, -.36], [.42, -.42, -.32], [.18, -.44, -.24]].map(([x, y, d]) => [s * x * q, Y + y * q, d]), P = [W0, tips[0]]; for (let i = 1; i < tips.length; i++) { const a = tips[i - 1], b = tips[i]; if (i > 1) P.push([(a[0] + b[0]) * .44 + W0[0] * .12, (a[1] + b[1]) * .44 + W0[1] * .12, (a[2] + b[2]) / 2 + .03]); P.push(b) } const T3 = []; for (let i = 1; i < P.length - 1; i++) T3.push([0, i, i + 1]); k.cloak('leather', 1, 1).add('chest', sheet(P, T3), hide).cloak(null); const bone = (a, b, r) => { const d = new T.Vector3(...b).sub(new T.Vector3(...a)), l = d.length(), e = new T.Euler().setFromQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 1, 0), d.normalize())); k.add('chest', lock(l * 1.03, r, 0, 1, 5), shade(hide, .62), a, 1, [e.x, e.y, e.z]) }; bone(W0, tips[0], .05); for (const t of tips.slice(1)) bone(tips[0], t, .03); k.add('chest', 'cone', trim, [tips[0][0], tips[0][1] + .04, tips[0][2]], [.03, .1, .03]) }
  k.add('hips', 'gem', glow, [0, F.f ? .636 : .7, F.rad(F.f ? .636 : .7, 0) + .004], [.022, .036, .012], [0, 0, 0], 1)
}

/** Alla plagg som finns. Något okänt blir blus och kjol, aldrig ingenting. */
const TOPS = ['blouse', 'vest', 'corset', 'shoulder', 'crop', 'bikini', 'halter', 'plate', 'jacket', 'coat', 'shirt'], BOTTOMS = ['mini', 'plaid', 'skater', 'leather', 'layers', 'long', 'shorts', 'cheeky', 'sarong', 'brief', 'battle', 'trousers']
/** Vad varje yrke har på sig, i fyra steg av hur mycket hud det visar. */
function clothe(k, W, F, o, c) {
  const { skin, coat, trim, under, dark, hide, metal, at, show, outfit } = c, f = F.f, B = F.B, C = f ? .672 : .742, bT = B.y + B.r * (f ? .66 : .5), ub = B.y - B.r * (f ? 1.06 : .9), waist = F.waistY, knee = F.knee, lL = F.lL, aL = F.aL, crease = mix(skin, '#8a3f3f', .34)
  // halsringningar, som höjd åt varje håll
  const crew = () => C, vee = (d, w = .62) => a => { const s = side(a); return s < w ? C - d * (1 - (s / w) ** 1.25) : C }, sweet = a => { const s = side(a); return s < 1.15 ? bT - .042 * Math.exp(-((s / .2) ** 2)) + .012 * Math.exp(-(((s - .62) / .3) ** 2)) : bT - (bT - .5) * ease(1.15, 2.2, s) }
  const crop = a => ub - .018 + .012 * cos(a * 2)
  // ---- hud, med de linjer en tecknare drar ----
  W.wrap(skin, -.17, F.neckY - .02, { out: 0 })
  /** Naveln: en liten avlång grop med mjuk skugga runt om och ljus i underkanten. */
  const navel = y0 => { k.cloak(null); const dip = [[0, 1.0], [.0022, 1], [.0042, .9], [.0065, .45], [.0095, .16], [.0135, 0]]; k.cloth('hips', dip.length, 16, (i, j) => { const a = j / 16 * TAU, [r, s] = dip[i], x = Math.cos(a) * r * .8, y = y0 + Math.sin(a) * r * 1.45, p = F.torso(y, x / F.rad(y, 0), .0007 - (i < 3 ? .0003 : 0)); p.push(F.spineAt(p[1], p[0], p[2])); p[5] = [s * (Math.sin(a) < -.3 && i > 1 ? .45 : 1), .5 * s]; p.mute = true; return p }, i_(skin), true); k.cloth('hips', 2, 14, (i, j) => { const a = j / 14 * TAU, r = i ? .0034 : .0001, y = y0 + .0008 + Math.sin(a) * r * 1.6, p = F.torso(y, Math.cos(a) * r * .72 / F.rad(y, 0), .001); p.push(F.spineAt(p[1], p[0], p[2])); p.mute = true; return p }, mix(skin, '#7a3436', .55), true) }, i_ = c => c
  const bareTop = outfit !== 'knight' || show > 1; if (bareTop) { if (f) { if (F.bust > .2) W.strap(crease, [[B.y - B.r * .1, 0], [B.y + B.r * .72, 0]], .0034, { out: .0012, steps: 8 }); for (const s of [-1, 1]) W.strap(crease, [[C - .021, s * .42], [C - .03, s * 1.0]], .003, { out: .001, steps: 7 }); navel(.137) }
    else { for (const s of [-1, 1]) { W.strap(crease, [[ub + .012, s * .12], [ub - .012, s * .55], [ub + .03, s * 1.05]], .0055, { out: .0014, steps: 9 }); W.strap(crease, [[C - .03, s * .3], [C - .036, s * 1.0]], .005, { out: .0012, steps: 5 }); if (F.m > .35) { for (const y of [.2, .275, .35]) W.strap(crease, [[y, s * .06], [y + .006, s * .5]], .0038, { out: .001, steps: 4 }); W.strap(crease, [[.06, s * .55], [.13, s * .95]], .0045, { out: .001, steps: 5 }) } } W.strap(crease, [[ub - .01, 0], [bT, 0]], .0045, { out: .0012, steps: 5 }); if (F.m > .35) W.strap(crease, [[.15, 0], [.42, 0]], .0035, { out: .001, steps: 7 }); navel(.126) } }
  W.both('arm', skin, -.05, aL, { cap: true, rows: 17, cols: 13 }).both('leg', skin, -.05, lL + .02, { rows: 20, cols: 15 })
  if (o.beast) { W.both('arm', o.fur ?? '#8a6a4c', F.half + .06, aL - .01, { out: .006, rows: 6 }) }

  // ---- byggdelar ----
  const belt = (y = waist, col = LEATHER, h = .034, out = .026) => { W.wrap(col, y - h / 2, y + h / 2, { out, rows: 3, f: ['leather', 3, 1] }); const z = F.rad(y, 0) + out; k.add('hips', 'box', trim, [0, y, z + .004], [.05, h * 1.35, .014]).add('hips', 'box', col, [0, y, z + .008], [.026, h * .7, .014]) }
  const pants = (col, d, out = .009) => { W.gusset(col, .004); W.wrap(col, -.118, waist + .012, { out, snug: .05, f: null }); W.both('leg', col, -.05, d, { out, snug: .05, rows: 16, cols: 14, f: null }) }
  const shorts = (col, d = .07) => { W.gusset(col, .003); W.wrap(col, -.118, waist - .004, { out: .004, snug: .05, f: null }); W.both('leg', col, -.05, d, { out: .004, snug: .05, rows: 5, cols: 14, f: null }) }
  const highs = (col, d = .22, edge = trim) => { W.both('leg', col, d, lL - .01, { out: .0045, rows: 15, cols: 14 }); W.cuff('leg', edge, d, .02, { out: .008 }) }
  const boots = (col, d, { cuff = shade(col, 1.3), heel = f ? .034 : .014, toe } = {}) => { W.both('leg', col, d, lL + .012, { out: .0115, rows: 13, cols: 14, f: 'boot' }); W.both('leg', cuff, d - .012, d + .04, { out: .017, flare: .004, rows: 3, f: ['leather', 2, 1] }); for (const n of 'RL') W.shoe(n, toe ?? col, { heel }) }
  const sleeves = (col, d0, d1, o2 = {}) => W.both('arm', col, d0, d1, { out: .009, rows: 13, cap: d0 < 0, ...o2 })
  const gloves = (col, d) => { W.both('arm', col, d, aL + .004, { out: .0055, rows: 8, f: 'leather' }); W.cuff('arm', trim, d, .016, { out: .009 }) }
  const bracer = (col = LEATHER) => { W.both('arm', col, F.half + .075, aL - .03, { out: .013, rows: 5, f: 'boot' }); for (const d of [F.half + .08, aL - .036]) W.cuff('arm', trim, d, .012, { out: .0165 }) }
  const lace = (y0, y1) => { for (let i = 0; i < 4; i++) { const y = y0 + (y1 - y0) * i / 4, h = (y1 - y0) / 4; W.strap(trim, [[y, -.13], [y + h, .13]], .006, { out: .018, steps: 5 }).strap(trim, [[y, .13], [y + h, -.13]], .006, { out: .018, steps: 5 }) } }
  let hem = .08
  /** Överdelen. kind 0 höghalsad, 1 urringad, 2 axelbandslös, 3 kort och bar mage. */
  const upper = (kind, col = coat, { out = .01, lo = hem, edge = trim, straps = true } = {}) => {
    if (f) { const hi = [crew, vee(.055 + B.r * 1.35), sweet, sweet][kind], L = kind === 3 ? crop : lo; W.wrap(col, L, hi, { out, snug: kind > 1 ? .02 : .045 }); W.trim(edge, hi, .013, { out: out + .003, snug: kind > 1 ? .02 : .045 }); if (kind === 3) { W.trim(edge, a => crop(a) + .006, .013, { out: out + .003 }) } if (kind > 1 && straps) for (const s of [-1, 1]) W.strap(edge, [[bT - .004, s * .6], [C - .03, s * .56], [C + .03, s * .8], [C + .042, s * 1.7], [C + .042, s * PI]], .014, { out: .005, steps: 18 }) }
    else if (kind === 0) { W.wrap(col, lo, crew, { out, snug: .04 }) } else if (kind === 1) { const hi = vee(.2, .5); W.wrap(col, lo, hi, { out, snug: .04 }); W.trim(edge, hi, .014, { out: out + .003 }) } else if (kind === 2) { const A = [.42, TAU - .42]; W.wrap(col, lo, crew, { out: out + .004, snug: .04, arc: A }); for (const s of [-1, 1]) W.strap(edge, [[lo, s * .43], [C, s * .43]], .018, { out: out + .009, steps: 14 }) }
    else { for (const s of [-1, 1]) W.strap(hide, [[waist, s * .62], [.5, s * .72], [C - .004, s * .95], [C - .01, s * 2.1], [.5, s * 2.5], [waist, s * 2.6]], .032, { out: .008, steps: 22 }); const z = F.rad(.44, 0) + .012; W.strap(hide, [[.44, -.75], [.44, 0], [.44, .75]], .028, { out: .009 }); k.add('hips', 'cyl', trim, [0, .44, z], [.05, .014, .05], [PI / 2, 0, 0]) }
  }
  const collar = (col, h = .04, out = .013) => W.wrap(col, C - .012, C + h, { out, rows: 4 })
  const choker = col => { W.trim(col, F.neckY + .03, .016, { out: .003 }); k.add('hips', 'gem', trim, [0, F.neckY + .022, F.rad(F.neckY + .03, 0) + .006], [.018, .026, .012]) }
  const lapels = col => { for (const s of [-1, 1]) W.strap(col, [[.36, s * .14], [.5, s * .42], [C - .01, s * .85]], .034, { out: .017, snug: .045, steps: 12 }) }
  const bare = f ? show > 1 : show > 2

  // ---- yrkenas kläder ----
  if (outfit === 'swordsman') {
    if (f) { upper(show, coat); if (show === 0) { collar(shade(coat, .8)); sleeves(coat, -.05, aL - .02); pants(c.trousers, lL - .3); W.skirt(coat, .5, { arc: [.5, TAU - .5], trim }) } else { if (show === 1) { sleeves(coat, -.05, .17, { puff: .016 }); W.cuff('arm', trim, .17, .016, { out: .014 }) } else sleeves(coat, F.half - .1, aL - .02, { flare: .02 }); if (show === 1) lapels(shade(coat, 1.35)); shorts(dark); highs(dark, show === 3 ? .27 : .19); W.skirt(coat, [0, .3, .25, .23][show], { arc: show === 3 ? [.75, TAU - .3] : [.34, TAU - .34], top: show === 3 ? .1 : waist, trim, pleat: .01, flare: .3 }); if (show > 1) choker(dark); if (show === 2) lace(.24, .4); if (show === 3) for (const s of [-1, 1]) W.strap(trim, [[.09, s * .5], [.115, s * 1.2], [.1, s * 1.9]], .01, { out: .006 }) } }
    else { upper(show, coat); if (show === 0) { collar(shade(coat, .8)); W.strap(shade(coat, .75), [[.08, 0], [C, 0]], .02, { out: .013, snug: .04 }) } if (show < 3) sleeves(coat, -.05, show > 1 ? .2 : aL - .02); if (show > 1) W.cuff('arm', trim, show > 2 ? -9 : .2, .016, { out: .013 }); pants(c.trousers, lL - .3); W.skirt(coat, show > 2 ? .3 : .44, { arc: [.55, TAU - .55], trim }) }
    bracer(hide); boots(hide, show && f ? knee + .1 : lL - .32); belt(show === 3 && f ? .1 : waist); if (at) plate(at > 1 ? metal : '#7f8a9c', trim, k, -1, .86 + at * .02); if (at > 3) plate(metal, trim, k, 1, .86 + at * .02); k.add('hips', 'box', hide, [F.rad(.1, PI / 2) + .02, .06, .02], [.035, .085, .08], [0, 0, .1])
  }
  if (outfit === 'knight') {
    const P = at < 1 ? '#8f8078' : at > 3 ? metal : STEEL, P2 = shade(P, .84), hiF = show > 1 ? sweet : show ? vee(.09, .5) : crew
    if (!f && show === 3) upper(3); else { W.wrap(shade(coat, .8), -.02, f ? hiF : crew, { out: .007, snug: .03 }); W.wrap(P, show === 3 ? crop : waist + .035, f ? hiF : show ? vee(.12, .5) : crew, { out: .02, snug: f ? .024 : .05, f: 'metal' }); W.trim(trim, f ? hiF : show ? vee(.12, .5) : crew, .016, { out: .024, snug: f ? .024 : .05 }); if (show === 3) W.trim(trim, crop, .014, { out: .024 }); for (const s of [-1, 1]) W.strap(P2, [[ub - .01, s * .1], [ub - .03, s * .8], [ub + .02, s * 1.5]], .022, { out: .025, steps: 10 }); k.add('hips', 'gem', c.gem, [0, bT + (f ? .0 : .01), F.rad(bT, 0, .03) + .026], [.036, .056, .02], [0, 0, 0], at > 2 ? 1 : 0) }
    if (!show) { W.wrap(P2, C - .02, C + .05, { out: .024, rows: 4, f: 'metal' }); W.trim(trim, C + .05, .012, { out: .027 }) } plate(P, trim, k, -1, 1.26 + at * .025); if (f || show < 3) plate(P, trim, k, 1, 1.26 + at * .025)
    if (show < 2) sleeves(shade(coat, .8), -.05, F.half + .1, { out: .008 }); W.both('arm', P, F.half + .03, aL - .02, { out: .017, flare: .004, rows: 7, f: 'metal' }); W.cuff('arm', trim, F.half + .035, .018, { out: .023 }); W.cuff('arm', trim, aL - .026, .014, { out: .024 })
    if (show < 1 || !f) pants(dark, lL - .2); else { shorts(dark); highs(dark, .24, trim) }
    for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + .52; if (f && show > 1 && cos(a) > .4) continue; W.skirt(i % 2 ? P : P2, show > 1 ? .17 : .23, { arc: [a - .5, a + .5], out: i % 2 ? .026 : .02, flare: .3, top: waist - .01, trim, f: ['metal', 1, 1] }) }
    W.skirt(coat, .56, { arc: [-.34, .34], out: .046, flare: .2, top: waist, trim }); W.skirt(coat, .6, { arc: [PI - .5, PI + .5], out: .03, flare: .12, top: waist, trim })
    W.both('leg', P, knee + .03, lL, { out: .02, rows: 11, f: 'metal' }); for (const n of 'RL') { W.shoe(n, P2, { heel: f ? .03 : .016, wide: 1.12 }); k.add('shin' + n, 'gem', trim, [0, .0, F.leg(knee, 0)[2] + .022], [.085, .12, .045]).add('shin' + n, lathe([[.03, .05], [.066, .02], [.07, -.03], [.05, -.06]], 12), P, [0, 0, .008], [1, 1, 1.05]) } W.cuff('leg', trim, knee + .06, .016, { out: .026 }); belt(waist, LEATHER, .036, .028)
  }
  if (outfit === 'hunter') {
    if (f) { upper(show, show === 0 ? coat : under); if (show < 3) { W.wrap(coat, a => ub - .11 + .03 * cos(a * 2), show > 1 ? a => sweet(a) - .05 : a => (side(a) < .5 ? B.y - B.r * .3 : side(a) < 1 ? B.y + (C - B.y) * ease(.5, 1, side(a)) : C), { out: .017, snug: .05 }); lace(ub - .1, ub + .05) } if (show < 2) sleeves(under, -.05, show ? .24 : aL - .03, { out: .009, puff: show ? .012 : .004 }); if (show) { shorts(shade(hide, .8), .1); highs(shade(c.trousers, .9), .24, hide) } else pants(c.trousers, lL - .3) }
    else { upper(show, coat); if (show < 2) sleeves(under, -.05, show ? .26 : aL - .03); pants(c.trousers, lL - .3); if (show === 2) W.strap(hide, [[.5, -.9], [.3, 0], [.12, .9]], .034, { out: .02 }) }
    W.skirt(show > 1 && f ? hide : coat, f ? .2 : .3, { arc: f ? [.5, TAU - .5] : [.62, TAU - .62], pleat: .012, hem: .035, flare: .24 }); bracer(hide); boots(hide, f && show ? knee + .02 : lL - .33); belt(); W.strap(hide, [[C - .02, .95], [.45, .1], [waist + .01, -.95]], .024, { out: .024, snug: .05, steps: 14 }); W.strap(hide, [[C - .02, .95], [C - .02, 2.1], [.4, 2.9], [waist + .01, PI + 1.2]], .024, { out: .014, steps: 14 })
    if (show < 3) k.add('hips', lathe([[.055, 0], [.12, .006], [.128, .03], [.09, .062], [.05, .07]], 14), coat, [0, C - .055, -.004], [f ? .95 : 1.12, 1, .82]); if (at > 2) plate(metal, trim, k, 1, .86 + at * .02)
    const q = [-.02, .05, -F.rad(.05, PI) - .06]; k.add('hips', 'cyl', hide, q, [.09, .36, .09], [0, 0, 1]).add('hips', 'cyl', trim, [q[0] - .13, q[1] + .085, q[2]], [.098, .024, .098], [0, 0, 1]); for (let i = 0; i < 5; i++) k.add('hips', 'gem', ['#c5533f', '#e3d3b0'][i % 2], [q[0] - .18 + cos(i * 2) * .012, q[1] + .118 + sin(i * 2) * .02, q[2] + cos(i * 2.6) * .018], [.03, .11, .03], [0, 0, 1])
  }
  if (outfit === 'mage') {
    const L = lL - .1; upper(f ? show : min(show, 2), coat); if (show === 0) { collar(trim, .03) } if (f && show === 1) W.trim(trim, .3, .012, { out: .013, snug: .045 }); if (f && show > 1) { lace(.2, .4); choker(trim) } if (!f) W.strap(trim, [[.08, 0], [show ? .5 : C, 0]], .03, { out: .015, snug: .045, steps: 12 })
    if (show < 2 || !f) { sleeves(coat, -.05, aL - .03, { flare: .075, rows: 15 }); W.both('arm', trim, aL - .05, aL - .02, { out: .068, flare: .018, rows: 2 }) } else { sleeves(coat, .17, aL - .02, { out: .01, flare: .085, rows: 12 }); W.cuff('arm', trim, .175, .018, { out: .015 }); W.both('arm', trim, aL - .045, aL - .015, { out: .078, flare: .02, rows: 2 }) }
    if (f && show) { shorts(dark, .03); highs(dark, .23); W.skirt(coat, L, { arc: show === 1 ? [.5, TAU + .1] : [.52, TAU - .52], trim, flare: .2, top: show === 3 ? .11 : waist }); if (show > 1) W.skirt(coat, show === 2 ? .3 : .2, { arc: [-.54, .54], trim, flare: .24, top: show === 3 ? .11 : waist, out: .014 }) } else { pants(c.trousers, lL - .3); W.skirt(coat, L, { arc: [.3, TAU - .3], trim, flare: .16 }); W.skirt(trim, L - .03, { arc: [-.34, .34], out: .008, flare: .16 }) }
    boots(hide, f && show ? lL - .16 : lL - .3); belt(show === 3 && f ? .11 : waist, trim, .028); k.add('hips', 'gem', c.gem, [0, f && show > 1 ? bT + .012 : C - .1, F.rad(f && show > 1 ? bT : C - .1, 0, .04) + .018], [.036, .054, .02], [0, 0, 0], 1); if (at > 2) plate(metal, trim, k, 1, .8 + at * .02, 2)
  }
  if (outfit === 'alchemist') {
    if (f) { upper([0, 1, 2, 3][show], under); if (show < 2) sleeves(under, -.05, show ? .3 : aL - .03, { puff: .014 }); W.wrap(hide, a => .1 + .02 * cos(a), a => ub + .022 - .02 * cos(a * 2), { out: .017 }); if (show !== 3) lace(.13, ub); if (show) { shorts(dark); highs(dark, .22, hide) } else pants(c.trousers, lL - .3) } else { upper(show, under); if (show < 3) sleeves(under, -.05, show ? .3 : aL - .03); pants(c.trousers, lL - .3); W.wrap(hide, .08, show > 1 ? .3 : C - .1, { arc: show > 1 ? undefined : [-.8, .8], out: .017, snug: .05 }) }
    W.skirt(coat, f && show ? .62 : .72, { arc: [f && show ? .95 : .6, TAU - (f && show ? .95 : .6)], trim, flare: .2 }); if (show < 2) { for (const s of [-1, 1]) W.wrap(coat, waist - .01, a => C - (side(a) < .55 ? .08 : 0), { arc: s > 0 ? [.52, PI] : [-PI, -.52], out: .02, snug: .05 }); W.both('arm', coat, -.05, show ? .2 : .3, { out: .016, cap: true, rows: 8 }) } gloves(shade(hide, .8), aL - .14); boots(hide, f && show ? knee + .06 : lL - .3); belt(waist - .03)
    for (let i = -2; i <= 2; i++) { const a = i * .3, y = .1, r = F.rad(y, a) + .036; k.add('hips', lathe([[0, -.035], [.022, -.027], [.024, .008], [.009, .03], [.009, .05]], 8), ['#9fd36a', '#e07a45', '#86c5df', '#c98bd1', '#e3c35a'][i + 2], [sin(a) * r, y, cos(a) * r], 1, [0, 0, 0], .5).add('hips', 'cyl', LEATHER, [sin(a) * r, y + .052, cos(a) * r], [.016, .014, .016]) } k.add('hips', 'round', hide, [F.rad(.06, 1.57) + .05, .02, -.02], [.09, .13, .15]).add('hips', 'box', '#82573f', [F.rad(.06, 1.57) + .08, .06, -.02], [.05, .06, .16])
  }
  if (outfit === 'smith') {
    if (f) { upper([0, 1, 3, 3][show], under, { straps: true }); if (show < 2) sleeves(under, -.05, .15, { puff: .01 }); if (show > 1) { shorts(c.trousers, .16) } else pants(c.trousers, lL - .3) } else { if (show < 2) { upper(show, under); sleeves(under, -.05, .16) } pants(c.trousers, lL - .3) }
    const bib = a => (f ? bT + (show ? -.012 : .02) : .56) - .03 * side(a), A = [-.92, .92]; W.wrap(coat, .1, bib, { arc: A, out: .021, snug: .06 }); W.trim(trim, bib, .014, { arc: A, out: .025, snug: .06 }); W.skirt(coat, f && show > 1 ? .4 : .56, { arc: [-.95, .95], out: .02, flare: .12, trim }); for (const s of [-1, 1]) W.strap(hide, [[bib(.75), s * .72], [C, s * .9], [C, s * 2], [.5, s * 3.4 * .9], [waist, s * PI * 1.1]], .022, { out: .012, steps: 18 }); gloves(hide, F.half + .06); boots(hide, lL - .3); belt(waist, hide, .04, .026)
    const x = F.rad(.06, -1.5) + .03; k.add('hips', 'cyl', '#7a5140', [-x, .02, .03], [.018, .2, .018], [.2, 0, .1]).add('hips', 'box', metal, [-x, .12, .05], [.035, .04, .085], [.2, 0, .1]).add('hips', 'round', hide, [x, .04, .01], [.07, .1, .11]); if (at > 1) plate(metal, trim, k, -1, .9 + at * .02)
  }
  if (outfit === 'guild') {
    if (f) { upper(show > 1 ? 1 : show, under, { edge: under }); sleeves(under, -.05, show > 1 ? .2 : aL - .035, { puff: .014 }); W.cuff('arm', under, show > 1 ? .2 : aL - .04, .026, { out: .014 }); W.wrap(coat, .07, a => (side(a) < 1 ? B.y - B.r * .45 + .02 * cos(a * 5) : ub + .05 + (C - ub - .05) * ease(1, 1.4, side(a)) * .8), { out: .017, snug: .04 }); for (let i = 0; i < 3; i++) for (const s of [-1, 1]) k.add('hips', 'orb', trim, [s * .024, .13 + i * .07, F.rad(.13 + i * .07, .2) + .019], [.014, .014, .008]); if (show < 1) { W.skirt(coat, .84, { trim, flare: .16, pleat: .008 }); boots(hide, lL - .2) } else { highs(dark, show > 1 ? .24 : knee - .1, dark); W.skirt(coat, show > 1 ? .32 : .46, { trim, flare: .14, pleat: .006 }); boots(hide, lL - .18) } W.skirt(coat, .1, { flare: .3, top: .14 }) }
    else { upper(min(show, 1), under); sleeves(under, -.05, aL - .035); W.wrap(coat, .05, a => side(a) < .5 ? .5 : C - .005, { out: .016, snug: .05 }); W.strap(shade(coat, .75), [[.05, 0], [.5, 0]], .014, { out: .02, snug: .05 }); for (let i = 0; i < 4; i++) k.add('hips', 'orb', trim, [.016, .14 + i * .085, F.rad(.14 + i * .085, 0, .05) + .021], [.014, .014, .008]); pants(c.trousers, lL - .1); W.skirt(coat, .3, { arc: [.55, TAU - .55], trim }); boots(hide, lL - .2) }
    collar(under, .028); for (const s of [-1, 1]) k.add('hips', lock(.075, .05, .1, .4, 4), '#b8434a', [0, C + .004, F.rad(C, 0) + .02], 1, [.2, 0, s * 1.9]).add('hips', lock(.12, .036, .1, .4, 4), '#b8434a', [0, C, F.rad(C - .02, 0) + .02], 1, [PI - .16, 0, s * .2])
  }
  if (outfit === 'regalia') {
    // festdräkt för äventyrare: öppen rock, stenar i guldbeslag, lösa ärmar, korslagda bälten och tofsar
    const pale = o.main ?? mix(coat, '#ffffff', .82), G = c.gem, deep = shade(coat, .62), L = lL - .16, top = f && show > 2 ? .1 : waist, gem = (y, a, s = 1, out = .02) => { const r = F.rad(y, a) + out, p = [sin(a) * r, y, cos(a) * r]; k.add('hips', 'gem', trim, p, [.052 * s, .066 * s, .018], [0, a, 0]).add('hips', 'gem', G, [p[0] + sin(a) * .006, y, p[2] + cos(a) * .006], [.032 * s, .044 * s, .022], [0, a, 0], .5) }
    const band = (kind, d, w = .02, col = trim, out = .012) => { W.cuff(kind, shade(col, .72), d, w * 1.7, { out: out - .002 }); W.cuff(kind, col, d, w, { out }) }
    if (f) {
      upper(show, pale, { edge: trim, straps: false }); if (show) { W.wrap(deep, a => ub - .03 + .014 * cos(a * 2), a => ub + .012 - .02 * cos(a), { out: .016 }); W.trim(trim, a => ub + .012 - .02 * cos(a), .009, { out: .02 }); gem(ub - .008, 0, .9, .024) } if (show === 1) for (const s of [-1, 1]) W.strap(trim, [[.12, s * .5], [ub, s * .62]], .008, { out: .013, snug: .045 })
      if (show > 1) for (const s of [-1, 1]) W.strap(deep, [[bT - .01, s * .7], [C - .02, s * .62], [C + .044, s * .9]], .012, { out: .006, steps: 10 })
      if (show < 3) W.strap(trim, [[.34, -.55], [.22, 0], [.34, .55]], .007, { out: .014, snug: .045, steps: 12 })
      show ? shorts(show > 1 ? pale : dark, show > 1 ? .015 : .06) : pants(dark, lL - .3); if (show === 1) highs(dark, .22)
    } else { if (show < 3) upper(show, pale); if (show > 1) for (const s of [-1, 1]) W.strap(deep, [[waist, s * 1.1], [.42, s * .3], [C - .02, s * .75], [C + .02, s * 1.5]], .02, { out: .01, steps: 16 }); if (show > 1) gem(.42, 0, 1, .016); pants(c.trousers, lL - .3) }
    // krage: ett litet axelskynke med sten, i kontrast mot dräkten
    const cape_ = [C - .012, C + .02]; W.wrap(coat, a => cape_[0] - .055 - .035 * Math.exp(-((side(a) / .34) ** 2)), C + .05, { out: .021, rows: 5, snug: .05 }); W.trim(trim, a => cape_[0] - .055 - .035 * Math.exp(-((side(a) / .34) ** 2)), .01, { out: .025, snug: .05 }); W.wrap(deep, F.neckY - .02, F.neckY + .028, { out: .009, rows: 3 }); W.trim(trim, F.neckY + .028, .008, { out: .012 }); gem(C - .03, 0, 1.15, .034)
    // lösa ärmar som börjar under axeln, med beslag över och under
    const d0 = F.half - .13; if (!show) sleeves(pale, -.05, d0 + .02, { out: .007 }); W.both('arm', pale, d0, aL - .07, { out: .011, flare: .055, puff: .016, rows: 14 }); W.both('arm', trim, aL - .082, aL - .062, { out: .064, flare: .012, rows: 2 }); band('arm', d0, .02); W.both('arm', deep, aL - .15, aL - .01, { out: .008, rows: 6 }); band('arm', aL - .02, .012)
    for (const [n, s] of [['R', -1], ['L', 1]]) k.add('arm' + n, 'gem', G, [s * (F.armAt(d0) + .018), -d0, 0], [.018, .034, .034], [0, 0, 0], .4)
    // rocken: lång bak, öppen fram, foder i ljus ton och tofsar i hörnen
    const A = f ? [show > 1 ? .95 : .72, TAU - (show > 1 ? .95 : .72)] : [.6, TAU - .6]; W.skirt(pale, L, { arc: A, trim, flare: .2, top, out: .017 }); W.skirt(mix(coat, '#ffffff', .25), L * .72, { arc: [PI - .62, PI + .62], trim, flare: .21, top, out: .026 }); W.skirt(coat, show > 1 && f ? .3 : .4, { arc: [-.24, .24], trim, flare: .12, top: top - .02, out: .024 })
    for (const s of [-1, 1]) { W.skirt(coat, .24, { arc: s > 0 ? [.78, 1.36] : [-1.36, -.78], trim, flare: .34, top: top - .01, out: .038 }); const a = s * .62, y = top - .06, r = F.rad(max(0, y), a) + .05, p = [sin(a) * r, y, cos(a) * r]; k.add('hips', 'orb', trim, p, .022).add('hips', 'cone', trim, [p[0], y - .034, p[2]], [.026, .03, .026]).add('hips', 'cyl', coat, [p[0], y - .085, p[2]], [.02, .085, .02]) }
    // två bälten i kors
    const cross = s => W.strap(hide, [[top + .012, s * PI], [top - .004, s * 2], [top - .03, s * .8], [top - .036, 0], [top - .01, -s * .8]], .03, { out: .03, steps: 20 }); cross(1); cross(-1); W.wrap(hide, top - .012, top + .022, { out: .025, rows: 3 }); W.trim(trim, top + .022, .007, { out: .029 }); gem(top - .012, .18, 1.1, .036); if (f) gem(top - .005, -1.1, .8, .034)
    // remmar runt låren
    if (f && show) { band('leg', .17, .02, hide, .01); band('leg', .235, .012, hide, .01); for (const [n, s] of [['R', -1], ['L', 1]]) { const p = F.leg(.17, 0); k.add('leg' + n, 'gem', trim, [0, -.17, p[2] + .016], [.034, .044, .012]).add('leg' + n, 'gem', G, [0, -.17, p[2] + .021], [.018, .026, .012], [0, 0, 0], .4); void s } }
    boots(hide, f && show ? knee + (show > 1 ? .16 : .04) : lL - .3, { cuff: trim }); for (const n of 'RL') { const p = F.leg(knee + .2, 0); k.add('shin' + n, 'gem', G, [0, -.2, p[2] + .018], [.02, .034, .012], [0, 0, 0], .4) }
    if (at > 1) { plate(metal, trim, k, -1, .84 + at * .02); if (at > 3) plate(metal, trim, k, 1, .84 + at * .02) } bracer(deep)
  }
  if (outfit === 'own') { // egen garderob: varje del väljs för sig
    hem = waist - .006; const top_ = TOPS.includes(o.top) ? o.top : 'blouse', bot = BOTTOMS.includes(o.bottom) ? o.bottom : 'mini', legs = o.legs ?? 'thigh', shoes = o.shoes ?? 'boots', two = o.accent ?? shade(coat, .55), lc = o.legColor ?? '#2a2434', low = ['mini', 'plaid', 'leather', 'shorts', 'cheeky', 'brief', 'sarong', 'battle'].includes(bot) && ['crop', 'bikini', 'plate', 'halter'].includes(top_), wy = low ? .13 : waist
    const ruffle = (y, col, len = .03, arc) => W.skirt(col, len, { top: y, flare: .5, pleat: .006, arc, f: 'drape' }), bow = (y, a, col, s = 1) => { const r = F.rad(y, a) + .02, p = [sin(a) * r, y, cos(a) * r]; for (const q of [-1, 1]) k.add('hips', lock(.07 * s, .05 * s, .1, .4, 4), col, p, 1, [.15, a, q * 1.8]).add('hips', lock(.12 * s, .032 * s, .1, .3, 4), col, p, 1, [PI - .12, a, q * .22]); k.add('hips', 'orb', trim, p, .02 * s) }
    // ---- överdel ----

    if (top_ === 'blouse') { upper(show > 1 ? 1 : 0, under, { edge: under }); if (show < 2) collar(under, .026); sleeves(under, -.05, aL - .035, { puff: .004 }); W.cuff('arm', coat, aL - .04, .028, { out: .014 }); const z = F.rad(C - .03, 0, .05) + .016; if (!o.scarf) k.add('hips', lock(.12, .07, .12, .4, 5), '#f7f1e4', [0, C - .01, z - .006], 1, [PI - .16, 0, 0]).add('hips', lock(.085, .055, .12, .4, 5), '#fffaf0', [0, C - .004, z + .004], 1, [PI - .2, 0, 0]).add('hips', 'gem', trim, [0, C - .014, z + .014], [.036, .044, .014]).add('hips', 'gem', c.gem, [0, C - .014, z + .019], [.021, .028, .014], [0, 0, 0], .5) }
    if (top_ === 'vest') { upper(show > 1 ? 1 : 0, under, { edge: under }); sleeves(under, -.05, show > 1 ? .2 : aL - .035, { puff: .012 }); const V = a => (side(a) < .5 ? B.y - B.r * .5 : side(a) < 1 ? B.y - B.r * .5 + (C - B.y + B.r * .5) * ease(.5, 1, side(a)) : C); W.wrap(coat, waist - .07, V, { out: .017, snug: .045, f: 'brocade' }); W.trim(trim, V, .012, { out: .021, snug: .045 }); for (let i = 0; i < 4; i++) k.add('hips', 'orb', trim, [0, .16 + i * .055, F.rad(.16 + i * .055, 0, .045) + .02], [.013, .013, .008]); k.add('hips', 'gem', trim, [0, C - .01, F.rad(C - .02, 0) + .024], [.034, .04, .014]).add('hips', 'gem', c.gem, [0, C - .01, F.rad(C - .02, 0) + .029], [.02, .026, .014], [0, 0, 0], .5) }
    if (top_ === 'corset') { upper(2, under, { edge: under, straps: false }); W.wrap(coat, waist - .08, a => (f ? bT - .03 - .01 * cos(a * 2) : .5), { out: .015, snug: .02, f: 'corset' }); W.trim(trim, a => (f ? bT - .03 - .01 * cos(a * 2) : .5), .011, { out: .019, snug: .02 }); lace(waist, ub + .03); if (show < 3) { sleeves(under, .05, .22, { puff: .03, f: 'drape' }); W.cuff('arm', coat, .055, .014, { out: .012 }); W.cuff('arm', coat, .22, .016, { out: .014 }) } if (show < 2) for (const s of [-1, 1]) W.strap(coat, [[bT - .02, s * .75], [C - .01, s * .8], [C + .03, s * 1.2], [C, s * 2.2]], .018, { out: .007, steps: 14 }) }
    if (top_ === 'crop') { W.wrap(coat, a => ub - .035 + .01 * cos(a * 2), show > 1 ? vee(.05 + B.r * 1.5) : crew, { out: .01, snug: .03, f: 'knit' }); W.trim(two, a => ub - .03 + .01 * cos(a * 2), .022, { out: .013, f: null }); W.trim(two, show > 1 ? vee(.05 + B.r * 1.5) : crew, .014, { out: .013, snug: .03, f: null }); sleeves(coat, -.05, show > 2 ? .07 : show ? .14 : aL - .04, { f: 'knit' }); W.cuff('arm', two, show > 2 ? .07 : show ? .14 : aL - .045, .018, { out: .013 }) }
    if (top_ === 'bikini') { upper(3, coat, { edge: trim }); W.wrap(coat, crop, sweet, { out: .012, snug: .018, f: 'brocade' }); choker(two) }
    if (top_ === 'shoulder') { W.wrap(coat, waist - .06, a => bT + .012 - .02 * cos(a), { out: .01, snug: .03 }); ruffle(bT + .03, under, .075); W.trim(trim, bT + .026, .012, { out: .024, snug: .04 }); sleeves(coat, .1, aL - .04, { flare: .05, f: 'sleeve' }); W.cuff('arm', under, .1, .03, { out: .018 }) }
    if (top_ === 'jacket') { upper(show > 1 ? 3 : 1, under); W.wrap(coat, ub - .06, C + .002, { arc: [.62, TAU - .62], out: .018, snug: .05, f: 'leather' }); for (const s of [-1, 1]) { W.strap(trim, [[ub - .06, s * .62], [C, s * .62]], .012, { out: .023, snug: .05, steps: 14 }); W.strap(two, [[.42, s * .66], [.52, s * .8], [C, s * .92]], .04, { out: .025, snug: .05, steps: 10 }) } sleeves(coat, -.05, aL - .06, { out: .014, f: 'leather' }); W.cuff('arm', two, aL - .07, .04, { out: .02 }) }
    if (top_ === 'shirt') { upper(min(show, 2), under); if (show < 3) sleeves(under, -.05, show > 1 ? .24 : aL - .035); if (show < 2) collar(under, .028) }
    if (top_ === 'coat') { upper(show, under); W.wrap(coat, waist - .02, C + .002, { arc: [.5, TAU - .5], out: .018, snug: .05 }); for (const s of [-1, 1]) W.strap(trim, [[waist - .02, s * .5], [C, s * .5]], .014, { out: .023, snug: .05, steps: 14 }); W.skirt(coat, lL - .18, { arc: [.6, TAU - .6], trim, flare: .18, out: .018 }); sleeves(coat, -.05, aL - .03, { out: .014 }) }
    if (top_ === 'halter') { const V = vee(.04 + B.r * 2.05, .5), H = a => side(a) < .95 ? V(a) : C - (C - bT + .03) * ease(.95, 1.45, side(a)); W.wrap(coat, low ? a => ub - .05 + .02 * cos(a * 2) : waist - .04, H, { out: .011, snug: .016, f: 'bodice' }); W.trim(trim, H, .011, { out: .015, snug: .016 }); W.trim(two, low ? a => ub - .046 + .02 * cos(a * 2) : waist - .036, .016, { out: .015 }); W.wrap(two, F.neckY - .012, F.neckY + .03, { out: .008, rows: 3, f: null }); k.add('hips', 'gem', trim, [0, F.neckY + .004, F.rad(F.neckY, 0) + .012], [.03, .04, .014]).add('hips', 'gem', c.gem, [0, F.neckY + .004, F.rad(F.neckY, 0) + .018], [.018, .026, .014], [0, 0, 0], .5) }
    if (top_ === 'plate') { // stridsrustning: kupade plåtar, guldkant, sten i mitten och en axelplåt
      const lo = a => ub - .012 + .016 * cos(a * 2), P = metal; W.wrap(shade(P, .7), a => lo(a) - .03, a => lo(a) + .02, { out: .014, f: 'leather' }); W.wrap(P, lo, sweet, { out: .019, snug: .012, f: 'metal' }); W.trim(trim, sweet, .014, { out: .024, snug: .012 }); W.trim(trim, lo, .012, { out: .024, snug: .012 }); W.trim(trim, a => lo(a) - .03, .008, { out: .018 }); const z = F.rad(B.y - B.r * .3, 0) + .024; k.add('hips', 'gem', trim, [0, B.y - B.r * .3, z], [.058, .084, .02]).add('hips', 'gem', c.gem, [0, B.y - B.r * .3, z + .008], [.036, .054, .022], [0, 0, 0], .6)
      for (const s of [-1, 1]) W.strap(trim, [[bT - .004, s * .62], [C - .03, s * .6], [C + .03, s * .85], [C + .04, s * 1.7], [C + .02, s * 2.4], [bT, s * 2.7]], .016, { out: .008, steps: 22 }); plate(P, trim, k, -1, .92 + at * .02); if (show < 3) plate(P, trim, k, 1, .92 + at * .02); W.both('arm', P, F.half + .05, aL - .03, { out: .015, flare: .004, rows: 7, f: 'metal' }); W.cuff('arm', trim, F.half + .055, .014, { out: .021 }) }
    // ---- nederdel ----
    /** Högt skuren linje: från grenen upp mot höften, med valfri täckning baktill. */
    const cut = (h, back = .3) => a => { const q = side(a); return q < PI / 2 ? -.104 + (h + .104) * ease(.16, 1.3, q) ** .85 : -.092 + (h + .092) * ease(back, 1.35, PI - q) }
    if (bot === 'cheeky' || bot === 'shorts') W.gusset(coat, .005); if (['brief', 'sarong', 'battle'].includes(bot)) W.gusset(bot === 'battle' ? shade(coat, .6) : coat, .005)
    if (bot === 'cheeky') { W.wrap(coat, cut(show > 1 ? .0 : -.03, show > 2 ? .3 : .55), wy, { out: .008, snug: .1, f: 'bodice' }); W.trim(two, cut(show > 1 ? .0 : -.03, show > 2 ? .3 : .55), .012, { out: .011, snug: .1 }); belt(wy, hide, .036) }
    if (['brief', 'sarong', 'battle'].includes(bot)) { const e = cut(show > 1 ? .055 : .03, show > 2 ? .25 : .5); W.wrap(bot === 'battle' ? shade(coat, .6) : coat, e, wy - .01, { out: .0075, snug: .1, f: bot === 'battle' ? 'leather' : 'bodice' }); W.trim(trim, e, .009, { out: .011, snug: .1 }); W.trim(trim, wy - .008, .013, { out: .013 }); if (bot === 'brief') for (const s of [-1, 1]) { bow(wy - .02, s * 1.45, two, .9) } }
    if (bot === 'sarong') { W.skirt(coat, lL - .28, { arc: [.62, PI + 1.35], top: wy, flare: .14, trim, f: 'silk', out: .016 }); W.skirt(two, .3, { arc: [.5, 1.7], top: wy + .004, flare: .24, trim, f: 'silk', out: .026 }); W.wrap(two, wy - .02, wy + .016, { out: .02, rows: 3, f: 'silk' }); bow(wy, .75, two, 1.3) }
    if (bot === 'battle') { for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + .52; if (cos(a) > .7) continue; W.skirt(i % 2 ? metal : shade(metal, .84), show > 1 ? .16 : .21, { arc: [a - .48, a + .48], out: i % 2 ? .026 : .02, flare: .3, top: wy - .006, trim, f: ['metal', 1, 1] }) } W.skirt(coat, .5, { arc: [-.26, .26], out: .03, flare: .14, top: wy, trim }); W.skirt(coat, .56, { arc: [PI - .4, PI + .4], out: .03, flare: .12, top: wy, trim }); belt(wy, hide, .036, .03) }
    const M = [.385, .35, .315, .29][show]
    if (['mini', 'plaid', 'skater', 'leather', 'layers'].includes(bot) && f) shorts(two, .012)
    if (bot === 'mini') { W.skirt(coat, M, { top: wy + .005, pleat: .013, flare: .34, f: 'pleat' }); W.wrap(two, wy - .016, wy + .02, { out: .023, rows: 3, f: null }) }
    if (bot === 'plaid') { W.skirt(coat, M, { top: wy + .005, pleat: .013, flare: .34, f: 'plaid' }); W.wrap(coat, wy - .016, wy + .02, { out: .023, rows: 3, f: null }) }
    if (bot === 'skater') { W.skirt(coat, M + .02, { top: wy + .005, flare: .5, f: 'silk' }); W.skirt(under, M + .035, { top: wy - .012, flare: .41, out: -.004, f: 'lace' }); belt(wy, two, .036) }
    if (bot === 'leather') { W.skirt(coat, M - .02, { top: wy + .005, flare: .04, arc: [-1.02, TAU - 1.14], f: 'leather' }); for (let i = 0; i < 4; i++) W.strap(trim, [[wy - .05 - i * .04, 1.0], [wy - .07 - i * .04, 1.3]], .006, { out: .03, steps: 3 }); belt(wy, hide, .034) }
    if (bot === 'layers') { for (let i = 0; i < 3; i++) W.skirt(i % 2 ? under : coat, M * (.55 + i * .3), { top: wy, flare: .42 - i * .03, out: .02 - i * .006, trim: i % 2 ? undefined : trim, f: i % 2 ? 'lace' : 'drape' }); belt(wy, two, .036) }
    if (bot === 'long') { shorts(two, .03); W.skirt(coat, lL - .12, { arc: show ? [-.12, TAU - .62] : undefined, trim, flare: .13, f: 'hem' }); belt(waist, two, .036) }
    if (bot === 'shorts') { W.wrap(coat, -.118, wy, { out: .009, snug: .07, f: null }); W.both('leg', coat, -.05, [.16, .13, .11, .1][show], { out: .009, snug: .07, rows: 9, cols: 16, flare: .005, f: null }); W.cuff('leg', two, [.16, .13, .11, .1][show], .02, { out: .016 }); belt(wy, hide) }
    if (bot === 'trousers') { pants(coat === two ? c.trousers : two, lL - .2); belt(waist, hide) }
    // ---- ben ----
    const T_ = { boots: knee + .06, long: .24, ankle: lL - .12, heels: lL, sandals: lL, bare: lL }[shoes] ?? knee
    if (legs === 'stocking') W.both('leg', lc, .02, min(lL, T_ + .02), { out: .0035, rows: 16, cols: 14, f: ['silk', 1, 1] }); if (legs === 'net') W.both('leg', skin, .02, min(lL, T_ + .02), { out: .0035, rows: 16, cols: 14 })
    if (legs === 'net') { k.cloak('net', 1.5, 3); for (const n of 'RL') k.cloth('leg' + n, 18, 14, (i, j) => { const d = .02 + (min(lL, T_ + .02) - .02) * i / 17, a = j / 14 * TAU, p = F.leg(d, a, .005), [u, v] = F.bend(d); p.push({ ['leg' + n]: u, ['shin' + n]: v }); return p }, mix(skin, lc, .25), true); k.cloak(null) }
    if (legs === 'thigh' || legs === 'garter') { highs(lc, .25, legs === 'garter' ? two : lc); if (legs === 'garter') for (const n of 'RL') for (const a of [-.5, .5]) k.cloth('leg' + n, 7, 2, (i, j) => { const d = .04 + .21 * i / 6, p = F.leg(d, a + (j - .5) * .16, .009); p.push({ ['leg' + n]: 1 }); return p }, two) }
    if (legs === 'knee') highs(lc, knee - .03, two)
    if (legs === 'straps') for (const d of [.16, .2]) W.cuff('leg', hide, d, .014, { out: .009 })
    // ---- skor ----
    const sc = o.shoeColor ?? hide
    if (shoes === 'boots') boots(sc, knee + .06); if (shoes === 'ankle') boots(sc, lL - .12, { heel: f ? .042 : .016 }); if (shoes === 'long') { W.both('leg', sc, .26, lL + .012, { out: .0115, rows: 18, cols: 14, f: 'boot' }); W.both('leg', two, .24, .285, { out: .017, flare: .004, rows: 3 }); for (const n of 'RL') W.shoe(n, sc, { heel: f ? .045 : .014 }) }
    if (shoes === 'heels') for (const n of 'RL') { W.shoe(n, skin, { heel: .058, bare: true }); W.shoe(n, sc, { heel: .058, wide: 1.1 }); W.cuff('leg', sc, lL - .02, .014, { out: .006 }) }
    if (shoes === 'sandals' || shoes === 'bare') for (const n of 'RL') { W.shoe(n, skin, { heel: .01, bare: true }); if (shoes === 'sandals') { k.add('shin' + n, 'box', sc, [n === 'L' ? .004 : -.004, -(F.S.leg * .52) + .006, .056], [.082, .014, .24]) } } if (shoes === 'sandals') for (const d of [lL - .02, lL - .07, lL - .13, lL - .2]) W.cuff('leg', sc, d, .011, { out: .006 })
    if (o.charm) bow(wy, 1.1, two, 1.2); if (at > 2) plate(metal, trim, k, -1, .84 + at * .02)
  }
  if (outfit === 'plain') {
    if (f) { upper(min(show, 2), under, { edge: under, straps: false }); if (show < 3) sleeves(under, show > 1 ? .06 : -.05, show ? .2 : .32, { puff: .026 }); W.wrap(coat, .06, a => (side(a) < 1 ? B.y - B.r * .3 : ub + .06), { out: .017, snug: .035 }); lace(.15, ub + .02); for (const s of [-1, 1]) W.strap(coat, [[B.y - B.r * .32, s * .85], [C - .004, s * .95], [C - .004, s * 2.2], [ub + .06, s * 2.6]], .026, { out: .015, steps: 14 }); W.skirt(coat, show > 1 ? .5 : .82, { flare: .26, pleat: .01, trim: shade(coat, .75) }); W.both('leg', '#e6dcc8', knee - .05, lL, { out: .004, rows: 7 }); boots(hide, lL - .15, { heel: .02 }) }
    else { upper(min(show, 2), coat); sleeves(o.sleeve ?? coat, -.05, show > 1 ? .26 : aL - .03); pants(c.trousers, lL - .28); W.skirt(coat, .3, { arc: show > 1 ? [.42, TAU - .42] : undefined, trim: shade(coat, .75) }); boots(hide, lL - .26) }
    belt(waist); k.add('hips', 'round', hide, [-F.rad(.06, 1.57) - .035, .03, .03], [.075, .1, .1])
  }
  if (o.apron) { W.skirt(o.apron, f ? .5 : .5, { arc: [-.8, .8], out: .028, flare: f ? .26 : .12, top: waist + .01 }); W.wrap(o.apron, waist - .01, f ? a => B.y - B.r * .2 - .02 * side(a) : .5, { arc: [-.62, .62], out: .024, snug: .06 }) }
  void bare
}

const molds = {}
const looks = new Pool(36, M => { M.geometry.dispose(); M.gone = true })
/** Stod för figurer som inte har något eget kön angivet. */
export const sexOf = o => o.sex ?? (o.soft ? 'f' : 'm')
/**
 * @param {object} o sex, bust, muscle, hips, show, hair, hairColor, coat, trim, trousers, eyes, outfit, weapon, scarf, cape
 */
/** Lite ljusare och rosigare än färgprovet, som hud i en tecknad serie. Mörk hud behåller sitt djup. */
const fair = c => { const l = new T.Color(c).getHSL({}).l; return mix(c, '#ffe9de', l > .72 ? .42 : l > .5 ? .26 : .1) }
export function person(o) {
  const key = JSON.stringify({ ...o, build: undefined }) // längden är bara en skala, samma modell duger
  const sex = sexOf(o), kind = o.orc ? o.rough ? 'hag' : sex === 'f' ? 'f' : 'orc' : o.rough ? 'hag' : sex, show = o.show ?? 1, outfit = o.outfit ?? 'plain', heavy = outfit === 'knight'
  const F = figure({ sex, bust: o.bust ?? .42, muscle: o.muscle ?? (sex === 'f' ? .15 : .4), hips: o.hips ?? .5, butt: o.butt ?? o.hips ?? .5, orc: o.orc }), skinOf = o.beast && o.full ? o.fur : o.orc ? mix(o.skin ?? '#7f9a5c', '#e6f0c8', .16) : fair(o.skin ?? SKIN), hy = HY, P = o.face ? { ...PLAIN, ...o.face } : PLAIN
  const [model, let_] = looks.take(key, () => {
    const at = o.at ?? 1, k = new Kit(), skin = skinOf, coat = o.coat ?? '#2d4468', trim = o.trim ?? (at === 1 ? GOLD : LOOK[at].trim), fine = o.fine ? 1.6 : 1, W = new Tailor(k, F, fine, skin), hide = o.boots ?? LEATHER
    k.fine = !!o.fine; skeleton(k, F.S); clothe(k, W, F, o, { skin, coat, trim, at, show, outfit, hide, under: o.under ?? '#e9e0cf', dark: o.dark ?? shade(coat, .5), trousers: o.trousers ?? '#3a3547', metal: at ? LOOK[at].metal : '#8a7f78', gem: LOOK[max(1, at)].gem })
    const palm = heavy ? shade(STEEL, .55) : outfit === 'alchemist' || outfit === 'smith' ? shade(hide, .8) : o.glove ?? (o.beast ? o.fur ?? '#8a6a4c' : skin), nails = o.beast ? '#efe6d2' : undefined, big = (F.f ? .82 : 1 + F.m * .08) * (heavy ? 1.1 : 1)
    for (const n of 'RL') if (!(n === (o.weapon === 'bow' ? 'L' : 'R') && o.weapon)) openHand(k, n, palm, { big, wrist: F.f ? 1.04 : 1.38, nails })
    const back = heavy ? .165 : outfit === 'mage' ? .14 : .128
    W.sew(); W.hide(); if (o.cape) mantle(k, F, W, o.cape, trim, { width: F.S.shoulder + .02, back, len: outfit === 'hunter' ? .6 : heavy ? 1.02 : .98, half: outfit === 'hunter' })
    if (o.scarf) muffler(k, F, W, o.scarf, trim === o.scarf ? '#e6dcc8' : trim, heavy)
    // huvud
    headAndNeck(k, F, kind, skin, hy, P, o.fine ? 1.35 : .85); let chains = []
    if (o.beast) beastly(k, o, F)
    if (o.demon) hellish(k, o, F, skin, trim)
    const lobes = o.beast ? [] : [-1, 1].map(s => ear(k, s, skin, hy, { long: o.elf ? .15 : o.demon ? .135 : o.orc ? .115 : 0, tilt: o.orc ? -.28 : 0, kind, P, fine: o.fine ? 1 : .75 }))
    if (o.orc) for (const s of [-1, 1]) { const t = o.rough ? 1.7 : F.f ? .75 : 1.2; k.add('head', 'cone', '#f0e8d2', [s * (F.f ? .024 : .036), hy - .1 + t * .012, .108 + (o.rough ? .012 : 0)], [.015 * t, .036 * t, .015 * t], [.16, 0, -s * .12]) }
    if (o.rings ?? (o.elf && F.f || o.orc && !o.rough || o.demon && F.f)) for (const p of lobes) earring(k, p, trim, o.gem ?? LOOK[max(1, at)].gem)
    const hatted = outfit === 'mage' && o.hat !== false
    chains = hairdo(k, o.hair ?? 'messy', o.hairColor ?? INK, hy, kind === 'hag' ? sex : kind, { hat: hatted, helm: o.helm, fine: o.fine ? 1 : .7, trim, face: P, over: (o.cape ? .05 : 0) + (o.scarf ? .03 : 0) })
    if (o.helm) { const H = STEEL, g = headGeo(kind).head; k.add('head', g, H, [0, hy + .012, -.006], [1.2, 1.16, 1.2]).add('head', 'box', INK, [0, hy - .012, .164], [.18, .024, .02]).add('head', 'box', trim, [0, hy + .06, .168], [.022, .2, .022]).add('head', 'cyl', '#8a94a3', [0, hy - .13, .01], [.24, .05, .25]).add('head', lathe([[.155, -.012], [.166, 0], [.155, .012]], 16), trim, [0, hy + .03, -.004], [1, 1, 1.06]); for (let i = 0; i < 7; i++) k.add('head', lock(.19 + i * .035, .07, -.55), o.plume ?? '#a93a3f', [0, hy + .19 - i * .016, .07 - i * .04], 1, [-.45 - i * .16, 0, 0]) }
    if (o.horns) for (const s of [-1, 1]) k.add('head', lock(.34 * o.horns, .085, -.75, .9, 9), o.hornColor ?? '#2a2028', [s * .085, hy + .11, .01], 1, [-.55, 0, -s * .75]).add('head', lathe([[.036, 0], [.042, .012], [.034, .026]], 10), trim, [s * .092, hy + .125, .006], 1, [-.55, 0, -s * .75])
    if (o.beard && !F.f) beard(k, o.hairColor ?? INK, hy, kind, o.beard === 'long', P)
    if (o.crown) { k.add('head', lathe([[.13, 0], [.136, .02], [.13, .045]], 18), '#ffcf4a', [0, hy + .085, -.006], [1, 1, 1.06], [-.1, 0, 0]); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; k.add('head', 'cone', '#ffcf4a', [sin(a) * .128, hy + .148 + cos(a) * .012, cos(a) * .136 - .012], [.045, .085, .02], [0, a, 0]); if (i % 2 === 0) k.add('head', 'gem', '#c8504a', [sin(a) * .137, hy + .11 + cos(a) * .012, cos(a) * .145 - .008], .026) } }
    if (outfit === 'regalia' && F.f && !o.helm) { const g = LOOK[max(1, at)].gem, x = HEAD.x * .98, y = hy + .07; k.add('head', 'gem', g, [x, y, .02], [.022, .036, .036], [0, 0, .2], .4); for (let i = 0; i < 3; i++) k.add('head', lock(.12 - i * .018, .034, .3, .35), i === 1 ? '#f4efe6' : trim, [x + .004, y + .006, .0 - i * .018], 1, [-.5 - i * .5, 0, -.25]); k.add('head', 'cyl', o.coat ?? '#5b8fc4', [x + .006, y - .055, .02], [.012, .07, .012]) }
    if (hatted) { k.add('head', lathe([[.02, .012], [.29, -.022], [.3, 0], [.17, .026], [.128, .09], [.085, .22]], 20), coat, [0, hy + .1, -.012], 1, [-.14, 0, 0]).add('head', lock(.26, .175, -.75, 1, 9), coat, [0, hy + .29, -.045], 1, [-.35, 0, .3]).add('head', lathe([[.142, 0], [.148, .02], [.138, .04]], 18), trim, [0, hy + .13, -.018], 1, [-.14, 0, 0]).add('head', 'gem', LOOK[max(1, at)].gem, [0, hy + .152, .13], [.03, .04, .016], [0, 0, 0], 1) }
    if (outfit === 'alchemist' && !hatted) { k.add('head', lathe([[.139, -.012], [.145, 0], [.139, .012]], 18), hide, [0, hy + .082, -.012], [1, 1, 1.06], [-.18, 0, 0]); for (const s of [-1, 1]) k.add('head', 'cyl', '#8a6a3c', [s * .05, hy + .118, .152], [.082, .05, .082], [PI / 2 - .35, s * .25, 0]).add('head', 'cyl', '#e3a23f', [s * .052, hy + .128, .178], [.06, .012, .06], [PI / 2 - .35, s * .25, 0], .8) }
    if (outfit === 'smith') k.add('head', lathe([[.137, -.02], [.146, 0], [.14, .03]], 18), o.scarf ?? '#a93a3f', [0, hy + .07, -.01], [1, 1, 1.06], [-.16, 0, 0]).add('head', lock(.14, .05, -.3, .3), o.scarf ?? '#a93a3f', [.03, hy + .03, -.15], 1, [PI + .5, 0, -.3])
    if (o.glasses) for (const s of [-1, 1]) k.add('head', new T.TorusGeometry(.034, .0032, 5, 20), GOLD, [s * .051, hy - .036, .128], 1, [0, s * .3, 0]).add('head', 'box', GOLD, [s * .108, hy - .03, .082], [.003, .004, .09], [0, s * .28, 0]); if (o.glasses) k.add('head', 'box', GOLD, [0, hy - .03, .143], [.03, .004, .004])
    if (o.weapon) { const n = o.weapon === 'bow' ? 'L' : 'R'; weapons[o.weapon](k, 'hand' + n, LOOK[o.wt ?? 1], o.wt ?? 1); fist(k, n, palm, { big: big * 1.02, thick: { hammer: .033, flask: .024, bow: .028 }[o.weapon] ?? .025, nails }) }
    if (o.shield && o.shield !== 'none') {
      k.bone('shield', 'foreL', o.shield === 'tower' ? .19 : .14, -.22, .02); const low = o.shield === 'tower' ? -.27 : 0, w = o.shield === 'tower' ? 1 : .62, h = o.shield === 'tower' ? 1 : .55, c = o.shieldColor ?? coat
      const sh = (e, z) => sheet([[-.36 * w - e, .62 * h + e, z - .1], [0, .74 * h + e, z], [.36 * w + e, .62 * h + e, z - .1], [.38 * w + e, -.3 * h, z - .1], [0, -.82 * h - e, z - .02], [-.38 * w - e, -.3 * h, z - .1], [0, -.1, z + .06]], [[0, 6, 1], [1, 6, 2], [2, 6, 3], [3, 6, 4], [4, 6, 5], [5, 6, 0]])
      k.add('shield', sh(.05, .06), trim, [0, low, 0], 1, [0, PI / 2, 0]).add('shield', sh(0, .1), c, [0, low, 0], 1, [0, PI / 2, 0]).add('shield', 'gem', trim, [.19, low, 0], [.08, .34, .24])
    }
    const M = k.bake(2.2); M.chains = chains; M.nets = k.nets ?? []; M.palm = { color: palm, big }; for (const a of [M.geometry.index, ...Object.values(M.geometry.attributes)]) a.onUpload(function () { this.array = null }) // ligger nu på grafikkortet, kopian behövs inte
    return M
  })
  const rig = spawn(model); (rig.drops ??= []).push(let_); rig.headAt = new T.Vector3(0, hy, 0); rig.kind = 'human'; rig.palm = model.palm; rig.muzzle = o.beast && o.full; rig.height = 2.12; rig.eye = F.S.leg + F.S.torso * 1.07 + hy - .036; rig.sex = sex; if (o.build) { rig.root.scale.set(o.build[0], o.build[1], o.build[0]); rig.height *= o.build[1]; rig.eye *= o.build[1] }
  solids(rig, o, F, heavy, { swordsman: .4, hunter: .3, mage: .86, alchemist: .7, guild: .6, plain: .6, knight: .3, smith: .3, regalia: .8, own: { long: .8, trousers: .1, shorts: .1 }[o.bottom] ?? .3 }[outfit] ?? 0); hang(rig, model.nets); rig.spread = clear(F, model.nets[0]); rig.headSize = 1 + .1 * P.head; rig.bones.head.scale.setScalar(rig.headSize); attachHair(rig, model.chains)
  if (o.weapon === 'bow') { // bågsträngen följer dragarhanden
    const g = new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute([0, .72, -.33, 0, 0, -.33, 0, -.72, -.33], 3))
    rig.cord = new T.Line(g, new T.LineBasicMaterial({ color: '#efe6d2' })); rig.cord.frustumCulled = false; rig.bones.wpn.add(rig.cord)
  }
  if (o.helm) rig.face = () => {}; else attachFace(rig, { iris: o.eyes ?? '#4f86b8', brow: o.hairColor && o.hair !== 'bald' ? shade(o.hairColor, .72) : INK, skin: skinOf, kind, makeup: o.makeup, scar: o.scar, mark: o.mark, slit: o.demon || o.slit, fine: o.fine, face: P, open: ['bald', 'slick'].includes(o.hair) })
  return rig
}

// ---------- Orcher och gobliner ----------
export function brute(kind) {
  const model = molds[kind] ??= (() => {
    const k = new Kit(), gob = kind.startsWith('goblin') || kind === 'chief', boss = kind === 'general', chief = kind === 'chief'
    const skin = gob ? '#8ea347' : boss ? '#5c7a48' : '#6b8a4f', dark = gob ? '#75893b' : boss ? '#4b663f' : '#587544', hide = gob ? '#6d4a37' : '#6a4a41', iron = boss ? '#4a4652' : '#5b5d68', cloth = gob ? '#7f8f3a' : '#8c2f35'
    const S = gob ? { leg: .56, torso: .62, shoulder: .24, arm: .74, hipW: .13, cape: true } : { leg: .82, torso: 1.02, shoulder: .5, arm: 1.06, hipW: .21, cape: true }
    skeleton(k, S); const t = gob ? .62 : 1
    k.add('hips', lathe([[0, -.16], [.24, -.12], [.31, .02], [.3, .2], [.28, .3]], 12), hide, [0, 0, 0], [t * 1.15, t, t])
    k.add('chest', lathe([[.27, -.2], [.31, 0], [.42, .26], [.4, .42], [.22, .55], [.16, .6]], 13), skin, [0, 0, 0], [t * 1.22, t, t * .92])
    k.add('chest', 'orb', dark, [0, -.05 * t, .16 * t], [.52 * t, .42 * t, .4 * t])
    k.add('hips', 'cyl', LEATHER, [0, .16 * t, 0], [.68 * t, .13 * t, .6 * t]).add('hips', 'orb', boss || chief ? GOLD : '#d8ccb0', [0, .16 * t, .3 * t], [.2 * t, .2 * t, .12 * t])
    for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; k.add('hips', lock(.42 * t, .26 * t, .08, .25, 3), i % 2 ? hide : cloth, [sin(a) * .29 * t, .1 * t, cos(a) * .25 * t], 1, [PI - cos(a) * .16, 0, sin(a) * .16]) }
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
      k.add('arm' + n, 'orb', skin, [0, 0, 0], .36 * t).add('arm' + n, limb(.165 * t, .125 * t, S.arm * .5), skin).add('fore' + n, limb(.14 * t, .1 * t, S.arm * .46), skin).add('fore' + n, 'cyl', iron, [0, -S.arm * .28, 0], [.29 * t, .24 * t, .29 * t])
      s < 0 ? k.add('hand' + n, 'orb', dark, [0, 0, 0], .2 * t) : openHand(k, n, dark, { big: 2.1 * t, nails: '#ddd2bd' })
      k.add('leg' + n, limb(.18 * t, .14 * t, S.leg * .5), hide).add('shin' + n, limb(.145 * t, .1 * t, S.leg * .4), skin).add('shin' + n, 'orb', LEATHER, [0, -S.leg * .45, .07 * t], [.27 * t, .2 * t, .46 * t]).add('shin' + n, 'cyl', LEATHER, [0, -S.leg * .32, 0], [.28 * t, .2 * t, .28 * t])
      if (!gob && (s < 0 || boss)) { k.add('arm' + n, 'orb', iron, [s * .04, .08, 0], [.5, .4, .5]); for (let i = 0; i < (boss ? 3 : 2); i++) k.add('arm' + n, 'cone', '#ddd2bd', [s * (.08 + i * .08), .3 - i * .09, 0], [.12, .36, .12], [0, 0, -s * (.25 + i * .4)]) }
    }
    // huvud: underbett, betar, öron
    const hy = gob ? .16 : .2, hs = gob ? .52 : .56
    k.add('head', headGeo('hag').head, skin, [0, hy, .04], [hs * 4.06, hs * 3.02, hs * 3.57]).add('head', 'orb', dark, [0, hy - .14, .13], gob ? [.3, .2, .3] : [.44, .27, .36])
    k.add('head', gob ? lock(.3, .13, -.4, 1) : 'round', gob ? skin : dark, [0, hy, gob ? .24 : .3], gob ? 1 : [.13, .12, .13], gob ? [PI / 2 + .3, 0, 0] : [0, 0, 0])
    for (const s of [-1, 1]) {
      k.add('head', lock(gob ? .5 : .28, gob ? .2 : .16, .1, .4), skin, [s * hs * .45, hy + .02, 0], 1, [-.25, 0, -s * 1.3])
      k.add('head', 'cone', '#e9dfc6', [s * .11, hy - (gob ? .08 : .05), gob ? .27 : .3], gob ? [.045, .12, .045] : [.075, .24, .075], [.12, 0, -s * .1])
    }
    if (gob) { k.add('head', lathe([[.33, -.02], [.3, .1], [.16, .3], [.02, .44]], 10), chief ? '#8a6a3c' : cloth, [0, hy + .1, -.04], 1, [-.3, 0, 0]); if (chief) for (let i = 0; i < 5; i++) k.add('head', 'cone', GOLD, [sin(i * 1.26) * .27, hy + .26, cos(i * 1.26) * .27 - .05], [.09, .22, .09]) }
    else if (boss) { k.add('head', headGeo('orc').head, iron, [0, hy + .12, -.05], [2.62, 1.66, 2.36]).add('head', 'box', GOLD, [0, hy + .1, .27], [.08, .3, .06]); for (const s of [-1, 1]) k.add('head', lock(.72, .2, -.5, 1), '#ddd2bd', [s * .28, hy + .18, 0], 1, [.1, 0, -s * 1.0]).add('chest', 'orb', '#7b6f6a', [s * .3, .5, -.12], [.5, .3, .5]); for (let i = 0; i < 5; i++) k.add('chest', 'ball', '#ddd2bd', [(i - 2) * .14, .4 - Math.abs(i - 2) * -.03, .36], .13) }
    else { k.add('head', 'orb', INK, [0, hy + .22, -.08], [.26, .2, .34]); for (let i = 0; i < 4; i++) k.add('head', lock(.3, .12, -.4), INK, [0, hy + .26 - i * .05, .02 - i * .1], 1, [-.5 - i * .3, 0, 0]); k.add('chest', 'box', LEATHER, [0, .15, .02], [.12, .95, .86], [0, 0, .75]) }
    if (boss || chief) { const w = t * .5, p = [], tr = []; for (let i = 0; i <= 6; i++) { const s = i / 6 * 2 - 1; p.push([s * w, 0, -.12], [s * w * 1.3, -.62 * t - (i % 2) * .1, -.2 - (i % 2) * .05]); if (i) { const b = i * 2; tr.push([b - 2, b - 1, b], [b, b - 1, b + 1]) } } k.add('cape', sheet(p, tr), cloth).add('cape2', sheet(p.map(([x, y, z]) => [x * 1.25, y, z]), tr), cloth) }
    const w = { orc: 'axe', orcspear: 'spear', general: 'greataxe', goblin: 'dagger', goblinthrower: 'flask', chief: 'axe' }[kind]
    weapons[w](k, 'handR', LOOK[1], 1); fist(k, 'R', dark, { big: 2 * t, thick: .04, nails: '#ddd2bd' })
    return k.bake(3)
  })()
  const rig = spawn(model), gob = kind.startsWith('goblin') || kind === 'chief'
  rig.headAt = new T.Vector3(0, gob ? .16 : .2, .045); rig.kind = 'brute'
  const t = gob ? .62 : 1, L = gob ? .56 : .82, F = gob ? .74 : 1.06, boss = kind === 'general'
  body(rig, [['chest', [0, -.05 * t, 0], [0, .3 * t, 0], .4 * t, [1.2, 1, .95]], ['hips', [0, -.05 * t, 0], [0, .2 * t, 0], .32 * t, [1.15, 1, 1]], ['head', [0, gob ? .16 : .2, .02], [0, gob ? .3 : .22, 0], boss ? .36 : .3],
    ...['R', 'L'].flatMap(n => [['leg' + n, [0, 0, 0], [0, -L * .45, 0], .18 * t], ['shin' + n, [0, 0, 0], [0, -L * .4, 0], .15 * t], ['arm' + n, [0, 0, 0], [0, -F * .48, 0], .17 * t], ['fore' + n, [0, 0, 0], [0, -F * .44, 0], .15 * t]])])
  rig.grip = outline[{ orc: 'axe', orcspear: 'spear', general: 'greataxe', goblin: 'dagger', goblinthrower: 'flask', chief: 'axe' }[kind]]
  { const h = gob ? .52 : .56; attachFace(rig, { kind: 'hag', skin: gob ? '#8ea347' : boss ? '#5c7a48' : '#6b8a4f', iris: gob ? '#e8cf5a' : boss ? '#e2673f' : '#e0b94c', brow: gob ? '#5b6b30' : '#3f5433' }, [h * 4.06, h * 3.02, h * 3.57]) }
  const scale = { orc: 1.18, orcspear: 1.12, general: 2.05, goblin: 1.02, goblinthrower: .98, chief: 1.75 }[kind]
  rig.root.scale.setScalar(scale); rig.height = (gob ? 1.65 : 2.45) * scale; rig.scale = scale
  return rig
}

/** Runväktare: samma skelett som orcherna, byggd av sten som hålls ihop av en runa. */
const rocks = { rune: ['#77707f', '#615a6c', '#76884f', '#79c9c4'], crystal: ['#6a5f8a', '#4d4668', '#8a7fc0', '#ff9ae0'], obsidian: ['#3a3344', '#2a2434', '#5b3a3a', '#ff7a3a'] }
export function golem(kind = 'rune') {
  const model = molds['golem' + kind] ??= (() => {
    const k = new Kit(), [a, b, moss, rune] = rocks[kind]; k.cloak(kind === 'rune' ? null : 'metal', 1, 1)
    skeleton(k, { cape: false, leg: .95, torso: 1.25, shoulder: .85, arm: 1.7, hipW: .34 })
    k.add('hips', 'round', b, [0, .05, 0], [1.0, .7, .8]).add('chest', 'ball', a, [0, .2, 0], [1.9, 1.5, 1.35], [.2, .4, 0]).add('chest', 'ball', b, [.35, .6, -.15], [1.2, .8, 1.0], [0, 1, .3]).add('chest', 'ball', moss, [-.35, .82, -.1], [1.1, .34, .9], [0, 0, .12])
    k.add('chest', 'gem', rune, [0, .3, .62], [.4, .62, .22], [0, 0, 0], 1); for (const s of [-1, 1]) k.add('chest', 'box', rune, [s * .38, .34, .56], [.3, .05, .1], [0, s * .5, s * .5], 1)
    k.add('head', 'ball', a, [0, .15, .12], [.85, .7, .75], [0, .5, 0]).add('head', 'box', b, [0, .3, .4], [.75, .18, .3], [.3, 0, 0]); for (const s of [-1, 1]) k.add('head', 'box', rune, [s * .17, .17, .5], [.19, .08, .06], [0, 0, s * .25], 1)
    k.add('head', 'cone', moss, [.1, .5, 0], [.5, .25, .5])
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
      k.add('arm' + n, 'ball', a, [s * .1, .05, 0], [.95, .85, .9], [s, 0, .4]).add('arm' + n, 'ball', b, [0, -.5, 0], [.55, .8, .6]).add('arm' + n, 'gem', rune, [s * .4, .3, .1], [.16, .34, .16], [0, 0, -s * .4], 1)
      k.add('fore' + n, 'ball', a, [0, -.38, 0], [.75, 1.0, .75], [0, s, 0]).add('fore' + n, 'box', rune, [0, -.35, .36], [.07, .42, .05], [0, 0, 0], 1).add('hand' + n, 'ball', b, [0, -.12, .05], [.85, .75, .85], [.4, 0, 0])
      k.add('leg' + n, 'ball', a, [0, -.25, 0], [.62, .75, .65]).add('shin' + n, 'ball', b, [0, -.32, .06], [.75, .6, .9])
    }
    k.cloak(null); if (kind !== 'rune') { const C = kind === 'crystal' ? ['#ff9ae0', '#9fe8ff', '#c9a6ff'] : ['#ff7a3a', '#ffb04a', '#ff4a3a']; for (const [bone, p, s, r] of [['chest', [-.6, 1, -.2], .9, [.2, 0, .5]], ['chest', [.7, 1.05, -.25], 1.1, [-.2, 0, -.5]], ['chest', [.1, 1.2, -.5], .8, [-.7, 0, 0]], ['armL', [.4, .4, 0], .7, [0, 0, -.7]], ['armR', [-.4, .4, 0], .7, [0, 0, .7]], ['foreL', [.3, -.2, .1], .5, [0, 0, -1.2]], ['foreR', [-.3, -.2, .1], .5, [0, 0, 1.2]], ['head', [0, .55, 0], .6, [0, 0, .1]]]) k.add(bone, 'gem', C[Math.floor(Math.abs(p[0]) * 10) % 3], p, [.34 * s, 1.25 * s, .34 * s], r, .75) }
    return k.bake(3)
  })()
  const rig = spawn(model); rig.kind = 'brute'; rig.height = 3.1; rig.face = null; return rig
}
