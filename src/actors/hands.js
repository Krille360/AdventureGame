/**
 * Händer. En öppen hand har två leder, knogar och fingertoppar, och kan knytas.
 * En hand som håller ett vapen byggs runt skaftet, så att greppet alltid sitter
 * hur vapnet än vrids.
 */
import * as T from 'three'
import { sin, cos, PI, atan2, hypot, damp, max, min, abs } from '../core/math.js'

const ease = (a, b, v) => { const t = min(1, max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t) }
export const melt = (a, b, k) => { const h = max(k - abs(a - b), 0) / k; return min(a, b) - h * h * k * .25 }
/** Avståndet till en avsmalnande stav mellan två punkter. flat = hur tunn den är i x-led. */
export const rod = (p, q, r0, r1, flat = 1) => { const d = [(q[0] - p[0]) / flat, q[1] - p[1], q[2] - p[2]], l = d[0] ** 2 + d[1] ** 2 + d[2] ** 2 || 1e-9; return (x, y, z) => { const X = (x - p[0]) / flat, Y = y - p[1], Z = z - p[2], t = min(1, max(0, (X * d[0] + Y * d[1] + Z * d[2]) / l)); return hypot(X - d[0] * t, Y - d[1] * t, Z - d[2] * t) - r0 - (r1 - r0) * t } }
/** Handflatan smälter ihop till en form, och varje finger smälter in i den men aldrig i varandra. */
const joined = (palm, fingers, k) => (x, y, z) => { let a = 1; for (const f of palm) a = melt(a, f(x, y, z), k); let best = a; for (const F of fingers) { let b = 1; for (const f of F) b = melt(b, f(x, y, z), k * .22); best = min(best, melt(a, b, k * .62)) } return best }
/** Gör en sammanhängande yta av en form: ett nät av punkter där formen byter tecken, dragna exakt till ytan. */
export function carve(f, lo, hi, step) {
  const N = lo.map((v, i) => Math.ceil((hi[i] - v) / step) + 1), [nx, ny, nz] = N, val = new Float32Array(nx * ny * nz), id = (i, j, k) => i + nx * (j + ny * k), cell = new Int32Array(nx * ny * nz).fill(-1), P = [], I = [], M = []
  for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) val[id(i, j, k)] = f(lo[0] + i * step, lo[1] + j * step, lo[2] + k * step)
  const E = step * .15, grad = p => { const g = [0, 1, 2].map(i => { const a = [...p], b = [...p]; a[i] += E; b[i] -= E; return f(...a) - f(...b) }), l = hypot(...g) || 1; return g.map(v => v / l) }
  for (let k = 0; k < nz - 1; k++) for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
    const c = [0, 0, 0]; let n = 0; const at = q => val[id(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]
    for (let q = 0; q < 8; q++) for (const b of [1, 2, 4]) if (!(q & b)) { const u = at(q), w = at(q | b); if (u < 0 !== w < 0) { const t = u / (u - w); c[0] += (q & 1) + (b === 1 ? t : 0); c[1] += (q >> 1 & 1) + (b === 2 ? t : 0); c[2] += (q >> 2) + (b === 4 ? t : 0); n++ } }
    if (!n) continue; const p = [lo[0] + (i + c[0] / n) * step, lo[1] + (j + c[1] / n) * step, lo[2] + (k + c[2] / n) * step]; let g = grad(p); for (let it = 0; it < 2; it++) { const d = max(-step * .5, min(step * .5, f(...p))); for (let a = 0; a < 3; a++) p[a] -= g[a] * d; g = grad(p) } cell[id(i, j, k)] = P.length / 3; P.push(...p); M.push(...g)
  }
  const quad = (a, b, c, d, flip) => { if (a < 0 || b < 0 || c < 0 || d < 0) return; flip ? I.push(a, c, b, b, c, d) : I.push(a, b, c, b, d, c) }
  for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) { const u = val[id(i, j, k)] < 0
    if (u !== val[id(i + 1, j, k)] < 0) quad(cell[id(i, j - 1, k - 1)], cell[id(i, j, k - 1)], cell[id(i, j - 1, k)], cell[id(i, j, k)], !u)
    if (u !== val[id(i, j + 1, k)] < 0) quad(cell[id(i - 1, j, k - 1)], cell[id(i, j, k - 1)], cell[id(i - 1, j, k)], cell[id(i, j, k)], u)
    if (u !== val[id(i, j, k + 1)] < 0) quad(cell[id(i - 1, j - 1, k)], cell[id(i, j - 1, k)], cell[id(i - 1, j, k)], cell[id(i, j, k)], !u) }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(M, 3)); g.setIndex(I); return g
}
const made = {}

/** Öppen hand i ett enda stycke: handflatan mot kroppen, tummen framåt. big = tjockare handske. */
export function openHand(k, n, color, { big = 1, wrist = 1, nails } = {}) {
  const s = n === 'R' ? -1 : 1, b = 'hand' + n, S = big * 1.13, fine = k.fine !== false, Z = [.0268, .0092, -.0086, -.0252], Y = [-.081, -.0855, -.0825, -.0755], L = [.063, .071, .066, .051], R = [.0083, .0086, .0083, .0072], m = -s
  const F = Z.map((z, i) => { let p = [0, Y[i], z], a = .03 + i * .012; const out = [[...p]]; for (const q of [.45, .3, .25]) { a += .07; p = [p[0] + m * sin(a) * L[i] * q, p[1] - cos(a) * L[i] * q, p[2] + z * .05 * q]; out.push([...p]) } return out })
  const M = made[n + S.toFixed(3) + wrist + fine] ??= (() => {
    const e = v => v.map(q => q * S), w = wrist * (big > 1.5 ? S : 1), palm = Z.map((z, i) => rod(e([-m * .001, -.004, z * .42]), e([0, Y[i] + .002, z * .98]), .0125 * S, .0104 * S, .92))
    palm.push(rod(e([m * .004, -.016, .011]), e([m * .009, -.047, .028]), .0128 * S, .0118 * S), rod(e([m * .003, -.018, -.013]), e([m * .004, -.055, -.0225]), .0118 * S, .0105 * S), rod([0, .046, 0], [0, .012, 0], .015 * w, .0216 * w, .84), rod([0, .012, 0], [0, -.008, 0], .0216 * w, .0222 * w, .82))
    const fingers = F.map((P, i) => [0, 1, 2].map(j => rod(e(P[j]), e(P[j + 1]), R[i] * S * [1.04, .95, .88][j], R[i] * S * [.95, .88, .74][j])))
    { const P = [[m * .006, -.026, .024], [m * .011, -.052, .0405], [m * .013, -.074, .0475], [m * .0125, -.093, .049]]; fingers.push([0, 1, 2].map(j => rod(e(P[j]), e(P[j + 1]), .0118 * S * [1.05, .92, .84][j], .0118 * S * [.92, .84, .66][j]))) }
    return carve(joined(palm, fingers, .015 * S), e([-.034, -.172, -.045]), [.034 * S, .036, .066 * S], (fine ? .0036 : .0058) * S)
  })()
  const kn = -.083 * S, tp = kn - .031 * S; k.bone('fing' + n, b, 0, kn, 0).bone('tip' + n, 'fing' + n, 0, tp - kn, 0)
  k.shape(b, M, color, (x, y, z) => { if (y < -.06 * S && z > .0385 * S && y > -.108 * S) return { [b]: 1 }; const f = ease(kn + .008 * S, kn - .010 * S, y), t = ease(tp + .008 * S, tp - .008 * S, y); return { [b]: 1 - f, ['fing' + n]: f * (1 - t), ['tip' + n]: f * t } }, (x, y) => [.16 * Math.exp(-(((y - kn) / (.012 * S)) ** 2)) * (x * m < 0 ? 1 : .3), .5 * ease(-.12 * S, -.15 * S, y) + .3 * Math.exp(-(((y - kn) / (.011 * S)) ** 2)) * (x * m < 0 ? 1 : .2)])
  if (nails) for (const P of F) { const q = P[3].map(v => v * S); k.add('tip' + n, 'cone', nails, [q[0], q[1] - tp - .014 * S, q[2]], [.012 * S, .034 * S, .012 * S], [PI, 0, 0]) }
}
/** Knuten hand runt ett skaft längs y. Handleden pekar mot +z. */
export function fist(k, n, color, { big = 1, thick = .028, nails } = {}) {
  const s = n === 'R' ? -1 : 1, b = 'grip' + n, S = big * 1.1, w = .0178 * S, r0 = .0088 * S, R = thick * .8 + r0 * .9, fine = k.fine !== false; k.bone(b, 'wpn', 0, 0, 0)
  const M = made['f' + n + S.toFixed(3) + R.toFixed(4) + fine] ??= (() => {
    const on = (a, y, r = R) => [s * sin(a) * r, y, cos(a) * r], palm = [0, 1, 2, 3].map(i => rod([s * .004, (1.5 - i) * w * .55, R + .066 * S], on(1.35, (1.5 - i) * w, R + r0 * .7), .0135 * S, .0115 * S))
    palm.push(rod([s * .002, w * .8, R + .055 * S], [-s * R * .5, w * 1.5, R + .014 * S], .013 * S, .0115 * S), rod([0, 0, R + .09 * S], [0, 0, R + .06 * S], .0185 * S, .021 * S))
    const chain = (A, y, r) => A.slice(1).map((a, j) => rod(on(A[j], y), on(a, y), r * (1 - j * .045), r * (.955 - j * .045))), fingers = [0, 1, 2, 3].map(i => chain([1.35, 2.1, 2.85, 3.6, 4.3, 4.9], (1.5 - i) * w, r0 * (i === 3 ? .9 : 1.04)))
    { const y = 1.55 * w + r0 * .7, P = [[-s * R * .5, w * 1.4, R + .012 * S], [-s * (R + r0 * .6), y, R * .2], [-s * (R * .75 + r0), y * .97, -R * .85], [-s * R * .2, y * .9, -R - r0 * 1.2]]; fingers.push([0, 1, 2].map(j => rod(P[j], P[j + 1], .0116 * S * (1 - j * .1), .0116 * S * (.9 - j * .1)))) }
    const X = R + .034 * S; return carve(joined(palm, fingers, .013 * S), [-X, -w * 3.1, -R - .03 * S], [X, w * 3.4, R + .118 * S], (fine ? .0038 : .0062) * S)
  })()
  k.shape(b, M, color, () => ({ [b]: 1 }), (x, y, z) => [0, .25 * ease(R * .2, -R, z)])
  if (nails) for (let i = 0; i < 4; i++) k.add(b, 'cone', nails, [-s * (R + .006), (1.5 - i) * w, -R * .1], [.012 * S, .03 * S, .012 * S], [PI / 2, 0, 0])
}

const v = new T.Vector3(), inv = new T.Quaternion()
/** Vrider greppet runt skaftet så att handleden möter underarmen, och böjer fria fingrar. */
export function flex(rig, curl, dt) {
  const B = rig.bones, F = rig.curl ??= { L: .4, R: .4 }
  if (B.wpn) { const n = B.gripR ? 'R' : 'L', g = B['grip' + n]; if (g) { v.set(0, 1, 0).applyQuaternion(inv.copy(B.wpn.quaternion).invert()); if (hypot(v.x, v.z) > .12) { const to = atan2(v.x, v.z), d = Math.atan2(sin(to - g.rotation.y), cos(to - g.rotation.y)); g.rotation.y += d * (1 - Math.exp(-22 * dt)) } } }
  for (const n of 'LR') { const f = B['fing' + n]; if (!f) continue; const c = F[n] = damp(F[n], curl[n], 14, dt), s = n === 'R' ? 1 : -1; f.rotation.z = s * c * .95; B['tip' + n].rotation.z = s * c * 1.15 }
}
