/**
 * Händer. En öppen hand har två leder, knogar och fingertoppar, och kan knytas.
 * En hand som håller ett vapen byggs runt skaftet, så att greppet alltid sitter
 * hur vapnet än vrids.
 */
import * as T from 'three'
import { sin, cos, PI, atan2, hypot, damp } from '../core/math.js'

const pill = (r, l) => new T.CapsuleGeometry(r, l, 5, 11)
const pills = {}, seg = (r, l) => pills[r + '|' + l] ??= pill(r, l)
const up = new T.Vector3(0, 1, 0), a = new T.Vector3(), q = new T.Quaternion(), e = new T.Euler()
/** En fingerled från p till q2. */
function bit(k, bone, color, p, t, r) { a.set(t[0] - p[0], t[1] - p[1], t[2] - p[2]); const l = a.length(); e.setFromQuaternion(q.setFromUnitVectors(up, a.normalize())); k.add(bone, seg(r, +l.toFixed(3)), color, [(p[0] + t[0]) / 2, (p[1] + t[1]) / 2, (p[2] + t[2]) / 2], 1, [e.x, e.y, e.z]) }

/** Öppen hand: handflatan mot kroppen, tummen framåt. big = tjockare handske. */
export function openHand(k, n, color, { big = 1, nails } = {}) {
  const s = n === 'R' ? -1 : 1, b = 'hand' + n, w = .027 * big
  // handleden är lika smal som underarmen och går över i handflatan utan kant
  { const P = [[.0215, .05], [.0225, .015], [.026, -.008], [.037, -.034], [.05, -.062], [.054, -.082], [.049, -.1], [.03, -.112], [.0, -.115]], rows = 26, cols = 18, cr = new T.SplineCurve(P.map(([r, y]) => new T.Vector2(r, y))), g = v => Math.max(.0001, v); k.cloth(b, rows, cols, (i, j) => { const q = cr.getPoint(i / (rows - 1)), a2 = j / cols * PI * 2, w0 = Math.min(1, Math.max(0, (.02 - q.y) / .06)), rr = g(q.x) * (1 + (big - 1) * w0); return [sin(a2) * rr * (.86 - .26 * w0) + s * .003 * w0, q.y, cos(a2) * rr, { [b]: 1 }] }, color, true) }

  k.bone('fing' + n, b, -s * .002, -.102, 0).bone('tip' + n, 'fing' + n, 0, -.052, 0)
  const L = [.05, .058, .054, .042]
  for (let i = 0; i < 4; i++) { const z = (1.5 - i) * w, l = L[i], r = (i === 3 ? .0135 : .0155) * big, dy = i === 3 ? .01 : i === 0 ? .004 : 0; bit(k, 'fing' + n, color, [0, dy, z], [0, dy - l, z * 1.03], r); bit(k, 'tip' + n, color, [0, .052 + dy - l, z * 1.03], [0, .052 + dy - l - .036, z], r * .9); if (nails) k.add('tip' + n, 'cone', nails, [0, .052 + dy - l - .062, z], [.018, .045, .018], [PI, 0, 0]) }
  bit(k, b, color, [-s * .012, -.045, .046 * big], [-s * .022, -.088, .075 * big], .0175 * big); bit(k, b, color, [-s * .022, -.088, .075 * big], [-s * .026, -.122, .074 * big], .0155 * big)
}
/** Knuten hand runt ett skaft längs y. Handleden pekar mot +z. */
export function fist(k, n, color, { big = 1, thick = .028, nails } = {}) {
  const s = n === 'R' ? -1 : 1, b = 'grip' + n, w = .029 * big, R = thick + .014 * big; k.bone(b, 'wpn', 0, 0, 0)
  k.add(b, 'orb', color, [s * .012, 0, R + .022], [.088 * big, .122 * big, .07 * big]).add(b, 'orb', color, [s * .004, 0, R + .06], [.082 * big, .086 * big, .08 * big])
  for (let i = 0; i < 4; i++) { const y = (1.5 - i) * w, r = (i === 3 ? .0145 : .0165) * big, x0 = s * (R + .012), P = [[x0, y, R * .75], [x0 * .98, y, -R * .75], [-s * R * .15, y, -R - .014], [-s * (R + .004), y, -R * .35]]; for (let j = 0; j < 3; j++) bit(k, b, color, P[j], P[j + 1], j === 2 ? r * .92 : r); if (nails) k.add(b, 'cone', nails, [-s * (R + .01), y, -R * .1], [.018, .04, .018], [PI / 2, 0, 0]) }
  // tummen läggs om från andra sidan, strax under pekfingret
  bit(k, b, color, [-s * (R + .006), w * 1.1, R + .012], [-s * (R + .014), w * 1.55, -R * .15], .0185 * big); bit(k, b, color, [-s * (R + .014), w * 1.55, -R * .15], [-s * R * .45, w * 1.5, -R - .026], .0165 * big)
}

const v = new T.Vector3(), inv = new T.Quaternion()
/** Vrider greppet runt skaftet så att handleden möter underarmen, och böjer fria fingrar. */
export function flex(rig, curl, dt) {
  const B = rig.bones, F = rig.curl ??= { L: .4, R: .4 }
  if (B.wpn) { const n = B.gripR ? 'R' : 'L', g = B['grip' + n]; if (g) { v.set(0, 1, 0).applyQuaternion(inv.copy(B.wpn.quaternion).invert()); if (hypot(v.x, v.z) > .12) { const to = atan2(v.x, v.z), d = Math.atan2(sin(to - g.rotation.y), cos(to - g.rotation.y)); g.rotation.y += d * (1 - Math.exp(-22 * dt)) } } }
  for (const n of 'LR') { const f = B['fing' + n]; if (!f) continue; const c = F[n] = damp(F[n], curl[n], 14, dt), s = n === 'R' ? 1 : -1; f.rotation.z = s * c * .95; B['tip' + n].rotation.z = s * c * 1.15 }
}
