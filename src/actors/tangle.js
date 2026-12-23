/**
 * Håller isär kropp, kläder och vapen. Varje figur har enkla kroppsvolymer
 * (kapslar fästa vid ben). När posen är satt vrids vapnet, manteln och
 * halsduken ut tills inget ligger inne i kroppen, oavsett vilken rörelse som spelas.
 */
import * as T from 'three'
import { max, min, hypot } from '../core/math.js'

const V = () => new T.Vector3(), Q = () => new T.Quaternion(), p = V(), l = V(), w = V(), o = V(), lever = V(), turn = V(), hit = V(), q = Q(), h = Q(), ONE = Q()

export const push = hit

/** Provpunkter längs varje vapen, i vapnets egna mått: [x, y, z, radie]. */
const row = (a, b, n, r) => Array.from({ length: n }, (_, i) => [0, a + (b - a) * i / (n - 1), 0, r])
export const outline = {
  sword: row(.3, 1.22, 5, .05), dagger: row(.2, .6, 2, .05), flask: [[0, .15, 0, .1]], lance: row(-.75, 1.75, 9, .05), spear: row(-.75, 1.75, 9, .05),
  hammer: [...row(-.34, .8, 6, .05), [0, 1.08, .24, .25], [0, 1.08, -.24, .25], [0, 1.08, 0, .27], [0, 1.4, 0, .08]],
  staff: [...row(-.78, 1.0, 8, .04), [0, 1.2, 0, .17], [0, 1.42, 0, .1]],
  bow: [-.72, -.48, -.24, .24, .48, .72].map(y => [0, y, -y * y * .6, .05]),
  axe: [...row(-.24, .7, 4, .06), [0, .9, .25, .2], [0, .9, 0, .16], [0, .87, -.2, .1]],
  greataxe: [...row(-.6, .8, 6, .07), [0, 1.25, .35, .3], [0, 1.25, -.35, .3], [0, 1.7, 0, .15]],
}

/** Kroppen som kapslar: [ben, från, till, radie, [skala], vad den stoppar]. w = vapen, c = tyg. */
export function body(rig, list) { rig.body = list.filter(c => rig.bones[c[0]]).map(([b, a, e, r, s = [1, 1, 1], stops = 'wc']) => ({ name: b, bone: rig.bones[b], a, e, r, s, stops, inv: new T.Matrix4() })) }

const ready = (rig, kind, skip) => { rig.bones.hips.updateWorldMatrix(false, true); const L = []; for (const c of rig.body) if (c.stops.includes(kind) && !skip?.(c)) { c.inv.copy(c.bone.matrixWorld).invert(); L.push(c) } return L }
/** Hur långt in i kapseln punkten ligger. Vägen ut hamnar i hit, i världens riktningar. */
export function inside(c, x, y, z, r) {
  p.set(x, y, z).applyMatrix4(c.inv); const [sx, sy, sz] = c.s, { a, e } = c, px = p.x / sx, py = p.y / sy, pz = p.z / sz
  const ex = e[0] - a[0], ey = e[1] - a[1], ez = e[2] - a[2], L = ex * ex + ey * ey + ez * ez, t = L ? max(0, min(1, ((px - a[0] / sx) * ex + (py - a[1] / sy) * ey + (pz - a[2] / sz) * ez) / L)) : 0
  let nx = px - a[0] / sx - ex * t, ny = py - a[1] / sy - ey * t, nz = pz - a[2] / sz - ez * t; const d = hypot(nx, ny, nz), deep = c.r + r - d; if (deep <= .003) return 0
  if (d < 1e-4) { nx = 0; ny = 0; nz = 1 } else { nx /= d; ny /= d; nz /= d }
  const m = c.bone.matrixWorld.elements; nx *= deep * sx; ny *= deep * sy; nz *= deep * sz
  hit.set(m[0] * nx + m[4] * ny + m[8] * nz, m[1] * nx + m[5] * ny + m[9] * nz, m[2] * nx + m[6] * ny + m[10] * nz); return deep
}
/** Vrider ett ben så att punkten w flyttas åt håll push. */
function swing(bone, fix, push, gain = 1) {
  o.setFromMatrixPosition(bone.matrixWorld); lever.subVectors(w, o); const n = lever.lengthSq(); if (n < .01) return
  turn.crossVectors(lever, push).multiplyScalar(gain / n); const a = min(.5, turn.length()); if (a < 1e-5) return; q.setFromAxisAngle(turn.normalize(), a)
  bone.parent.getWorldQuaternion(h); q.premultiply(l2.copy(h).invert()).multiply(h); fix.premultiply(q); bone.quaternion.premultiply(q); bone.updateWorldMatrix(false, true)
}
const l2 = Q()

/** Skölden: vinklas i greppet och trycker undan armen. */
export function shieldClear(rig, dt) {
  const S = rig.bones.shield, pts = rig.rim, arm = rig.bones.armL; if (!S || !pts || !rig.body) return
  const F = rig.guardFix ??= Q(), G = rig.tiltFix ??= Q(), L = ready(rig, 's'), push = V(), k = 1 - Math.exp(-dt * 10); F.slerp(ONE, k); G.slerp(ONE, k); arm.quaternion.premultiply(F); S.quaternion.premultiply(G); arm.updateWorldMatrix(false, true); for (const c of L) c.inv.copy(c.bone.matrixWorld).invert()
  for (let i = 0; i < 12; i++) { let deep = 0; for (const [x, y, z, r] of pts) { l.set(x, y, z).applyMatrix4(S.matrixWorld); for (const c of L) { const d = inside(c, l.x, l.y, l.z, r); if (d > deep) { deep = d; push.copy(hit); w.copy(l) } } } if (!deep) break; if (i % 3 < 2) swing(S, G, push, 1); else { swing(arm, F, push, .8); for (const c of L) c.inv.copy(c.bone.matrixWorld).invert() } }
}
/** Vapnet i handen: först vrids greppet, och räcker inte det flyttas armen. */
export function holdClear(rig, dt) {
  const wpn = rig.bones.wpn, pts = rig.grip; if (!wpn || !pts || !rig.body) return
  const side = wpn.parent.name.at(-1), arm = rig.bones['arm' + side], F = rig.fix ??= { wpn: Q(), arm: Q() }, k = Math.exp(-dt * 10)
  F.wpn.slerp(ONE, 1 - k); F.arm.slerp(ONE, 1 - k); wpn.quaternion.premultiply(F.wpn); arm.quaternion.premultiply(F.arm)
  const L = ready(rig, 'w', c => c.name === 'fore' + side || c.name === 'arm' + side), push = V()
  for (let i = 0; i < 10; i++) {
    let deep = 0; for (const [x, y, z, r] of pts) { l.set(x, y, z).applyMatrix4(wpn.matrixWorld); for (const c of L) { const d = inside(c, l.x, l.y, l.z, r); if (d > deep) { deep = d; push.copy(hit); w.copy(l) } } }
    if (!deep) break; const near = o.setFromMatrixPosition(wpn.matrixWorld).distanceTo(w) < .3
    if (near || i > 5) swing(arm, F.arm, push, .9); if (!near) swing(wpn, F.wpn, push, i > 5 ? .5 : 1.05)
  }
}

/** Mäter hur djupt vapen, sköld och mantel ligger inne i kroppen just nu. Används av testet. */
export function tangled(rig) {
  const out = { weapon: 0, shield: 0, cape: 0, at: '' }, side = rig.bones.wpn?.parent.name.at(-1), see = (k, stop, b, pts, skip) => { if (b && pts) for (const c of ready(rig, stop, skip)) for (const [x, y, z, r = .025] of pts) { l.set(x, y, z).applyMatrix4(b.matrixWorld); const d = inside(c, l.x, l.y, l.z, r); if (d > out[k]) { out[k] = d; out.at = k + '>' + c.name } } }
  if (!rig.body) return out; see('weapon', 'w', rig.bones.wpn, rig.grip, c => c.name === 'fore' + side || c.name === 'arm' + side); see('shield', 's', rig.bones.shield, rig.rim); if (rig.cloak) for (const n of ['cape', 'cape2', 'cape3']) see('cape', 'c', rig.bones[n], [-1, 0, 1].flatMap(x => [.5, 1].map(y => [x * rig.cloak[0] * 1.1, -rig.cloak[1] * y, 0]))); return out
}

/** Tyg som hänger i en kedja av ben: lyfts bakåt tills det går fritt. spots = provpunkter [x, y, z] per ben. */
export function hangClear(rig, chain, spots, lift, dt) {
  const L = ready(rig, 'c')
  chain.forEach((n, i) => {
    const b = rig.bones[n]; lift[i] = (lift[i] ?? 0) * Math.exp(-dt * 7); b.rotation.x += lift[i]; b.updateWorldMatrix(false, true)
    for (let k = 0; k < 5; k++) {
      let more = 0; for (const [x, y, z] of spots[i]) { l.set(x, y, z).applyMatrix4(b.matrixWorld); for (const c of L) if (inside(c, l.x, l.y, l.z, .025)) { p.copy(hit).transformDirection(l3.copy(b.matrixWorld).invert()); const out = hit.length(), back = max(.35, -p.z); more = max(more, out / back / max(.12, -y)) } }
      if (!more) break; more = min(.4, more); lift[i] += more; b.rotation.x += more; b.updateWorldMatrix(false, true)
    }
    if (lift[i] > 1.9) lift[i] = 1.9
  })
}
const l3 = new T.Matrix4()
