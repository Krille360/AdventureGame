/** Det som bor under jorden: skelett, spindlar, gastar, minotaurer och värre saker. */
import * as T from 'three'
import { G } from '../core/game.js'
import { Kit, limb, lock, lathe, sheet, spawn } from '../gfx/kit.js'
import { person, skeleton, weapons, golem } from './humanoid.js'
import { fist, openHand } from './hands.js'
import { headGeo } from './face.js'
import { slime } from './beasts.js'
import { LOOK } from '../core/gear.js'
import { sin, cos, abs, PI, TAU, damp, clamp, max, pick } from '../core/math.js'

const BONE = '#e6dcc4', OLD = '#c4b799', INK = '#1d1626', cache = {}
/** Skelett. gear = sword, bow, staff. robe = kappa och huva, crown = för den som en gång styrde. */
export function bones({ gear = 'sword', robe, crown, helm, glow = '#8ff0ff', scale = 1, wt = 0, tone = BONE } = {}) {
  const key = JSON.stringify(['bones', gear, robe, crown, helm, glow, wt, tone]), model = cache[key] ??= (() => {
    const k = new Kit(), S = { leg: 1.02, torso: .74, shoulder: .2, arm: .76, hipW: .09, cape: !!robe }; skeleton(k, S); const o = OLD
    // bäcken, ryggrad och revben
    k.add('hips', 'orb', tone, [0, .02, 0], [.3, .16, .2]).add('hips', 'orb', INK, [0, .0, .05], [.13, .12, .14]); for (const s of [-1, 1]) k.add('hips', 'orb', o, [s * .11, .05, 0], [.15, .17, .13]); for (let i = 0; i < 5; i++) k.add('hips', 'round', i % 2 ? tone : o, [0, .11 + i * .052, -.02], [.075, .055, .075])
    for (let i = 0; i < 6; i++) k.add('chest', new T.TorusGeometry(1, .1, 5, 18, PI * 1.72), i % 2 ? tone : o, [0, .01 + i * .052, -.005], [.108 + .038 * sin((i + 1.2) / 6 * PI), .1, .15], [PI / 2 + .12, 0, PI * .64]); k.add('chest', 'box', tone, [0, .15, .1], [.035, .26, .02]).add('chest', 'cyl', o, [0, .15, -.09], [.05, .36, .05]); for (const s of [-1, 1]) k.add('chest', 'cyl', tone, [s * .1, .31, .03], [.03, .2, .03], [0, 0, s * 1.35]).add('chest', 'orb', o, [s * .1, .22, -.09], [.12, .16, .03])
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
      k.add('arm' + n, 'orb', o, [0, 0, 0], .075).add('arm' + n, limb(.026, .02, S.arm * .47), tone).add('fore' + n, 'orb', o, [0, .01, 0], .06).add('fore' + n, limb(.017, .015, S.arm * .44), tone, [.014, 0, 0]).add('fore' + n, limb(.014, .013, S.arm * .44), o, [-.014, 0, 0])
      k.add('leg' + n, 'orb', o, [0, 0, 0], .09).add('leg' + n, limb(.034, .027, S.leg * .46), tone).add('shin' + n, 'orb', o, [0, .01, .01], .085).add('shin' + n, limb(.026, .02, S.leg * .44), tone).add('shin' + n, 'orb', o, [0, -S.leg * .47, .045], [.07, .05, .2]); if (!(s < 0) || gear === 'staff') openHand(k, n, tone, { big: .82 }); void s
    }
    // kraniet
    for (let i = 0; i < 4; i++) k.add('chest', 'round', i % 2 ? tone : o, [0, .33 + i * .045, -.025], [.065, .05, .065])
    for (let i = 0; i < 3; i++) k.add('head', 'round', i % 2 ? o : tone, [0, .0 + i * .046, -.028 - i * .004], [.066 + i * .004, .054, .068 + i * .004]) // halsen ända upp i skallen
    k.add('head', headGeo('m').head, tone, [0, .17, -.005], [.98, .98, 1]).add('head', 'box', o, [0, .045, .05], [.12, .07, .13], [.1, 0, 0]); for (const s of [-1, 1]) k.add('head', 'orb', INK, [s * .05, .165, .118], [.068, .072, .05]).add('head', 'orb', glow, [s * .05, .163, .138], [.026, .03, .018], [0, 0, 0], 1); k.add('head', 'cone', INK, [0, .115, .14], [.034, .05, .02]); for (let i = -3; i <= 3; i++) k.add('head', 'box', '#fff6e0', [i * .017, .078, .13 - abs(i) * .004], [.013, .026, .012])
    if (helm) k.cloak('metal', 2, 1).add('head', lathe([[.165, -.02], [.17, .06], [.13, .17], [.02, .225]], 16), '#7d6f63', [0, .19, -.005], [1, 1, 1.06]).cloak(null).add('head', 'cone', '#8a7a6c', [0, .44, 0], [.05, .1, .05]).add('chest', lathe([[.16, 0], [.21, .06], [.17, .3], [.1, .37]], 14), '#6f645c', [0, -.02, -.01], [1, 1, .78])
    if (crown) for (let i = 0; i < 9; i++) { const a = i / 9 * TAU; k.add('head', 'cone', '#ffcf4a', [sin(a) * .132, .3, cos(a) * .138], [.05, .14 + (i % 2) * .05, .02], [0, a, 0]).add('head', 'gem', glow, [sin(a) * .14, .265, cos(a) * .146], .03, [0, 0, 0], .8) } if (crown) k.add('head', lathe([[.136, 0], [.142, .02], [.136, .045]], 18), '#ffcf4a', [0, .24, 0], [1, 1, 1.05])
    if (robe) { const n = 13, rag = (r0, r1, y0, y1, bone, col, tail) => k.cloth(bone, 7, n, (i, j) => { const t = i / 6, a = j / n * TAU, r = r0 + (r1 - r0) * t + (j % 2) * .02 * t, y = y0 + (y1 - y0) * t - (i === 6 ? (j % 3) * tail : 0), low = clamp((t - .15) * 1.2) * .8, L = sin(a) > 0; return [sin(a) * r, y, cos(a) * r * .8, bone === 'hips' ? { hips: 1 - low, [L ? 'legL' : 'legR']: low * .5, [L ? 'shinL' : 'shinR']: low * .5 } : { [bone]: 1 }] }, col, true); k.cloak('hem', 3, 1); rag(.17, .36, .2, -.92, 'hips', robe, .07); k.cloak('brocade', 3, 1); rag(.13, .22, .4, -.1, 'chest', robe, 0); k.cloak('sleeve', 1, 1); for (const n2 of 'RL') k.cloth('fore' + n2, 5, 11, (i, j) => { const t = i / 4, a = j / 11 * TAU, r = .05 + t * .1; return [sin(a) * r, .04 - t * .34, cos(a) * r, { ['fore' + n2]: 1 }] }, robe, true).cloth('arm' + n2, 4, 11, (i, j) => { const t = i / 3, a = j / 11 * TAU, r = .075; return [sin(a) * r, .05 - t * .42, cos(a) * r, { ['arm' + n2]: 1 }] }, robe, true); k.cloak('leather', 2, 1); k.add('head', lathe([[.17, -.08], [.2, .05], [.185, .18], [.09, .27], [.02, .3]], 16), robe, [0, .17, -.045], [1.02, 1, 1.02], [-.12, 0, 0]).cloak(null) } else k.cloth('hips', 4, 9, (i, j) => { const t = i / 3, a = j / 8 * PI * 1.5 + .8, r = .16 + t * .05; return [sin(a) * r, .06 - t * .34 - (i === 3 ? j % 3 * .06 : 0), cos(a) * r * .8, { hips: 1 }] }, '#5b4a4a')
    if (gear !== 'none') { const h = gear === 'bow' ? 'L' : 'R'; if (gear === 'staff') { weapons.staff(k, 'handR', { gem: glow, trim: '#b9a06a', metal: '#cfd6da' }, 5) } else weapons[gear](k, 'hand' + h, LOOK[wt], wt); fist(k, h, tone, { big: .86, thick: .025 }); if (gear === 'bow') openHand(k, 'R', tone, { big: .82 }) }
    return k.bake(2.4)
  })()
  const rig = spawn(model); rig.kind = 'brute'; rig.face = null; if (gear === 'bow') { const g = new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute([0, .72, -.33, 0, 0, -.33, 0, -.72, -.33], 3)); rig.cord = new T.Line(g, new T.LineBasicMaterial({ color: '#efe6d2' })); rig.cord.frustumCulled = false; rig.bones.wpn.add(rig.cord) } rig.height = 2.1 * scale; rig.scale = scale; rig.root.scale.setScalar(scale); return rig
}

/** Spindel med åtta ledade ben. */
export function spider({ color = '#4a3f5a', mark = '#d94a5a', scale = 1, queen } = {}) {
  const model = cache['spider' + color + queen] ??= (() => {
    const k = new Kit(), dark = new T.Color(color).multiplyScalar(.6).getStyle(); k.bone('body', null, 0, .62, 0).bone('head', 'body', 0, .02, .34).bone('tail', 'body', 0, .1, -.3)
    k.add('body', 'orb', color, [0, 0, .05], [.62, .42, .7]).add('head', 'orb', dark, [0, .02, .08], [.4, .34, .36]).cloak('scale', 2, 1).add('tail', 'orb', color, [0, .16, -.5], [1.02, .92, 1.26], [-.25, 0, 0]).cloak(null); for (let i = 0; i < 4; i++) k.add('tail', 'gem', mark, [0, .52 - i * .05, -.22 - i * .24], [.2 - i * .03, .1, .2], [-.4, 0, 0], .35)
    for (const [x, y, s] of [[.09, .1, .085], [.17, .13, .06], [.06, .18, .05], [.14, .2, .04]]) for (const q of [-1, 1]) k.add('head', 'orb', '#ff5a4a', [q * x, y, .24 - x * .5], s, [0, 0, 0], .9); for (const q of [-1, 1]) k.add('head', lock(.24, .08, .5, .8), '#e6dcc4', [q * .08, -.06, .22], 1, [PI - .5, 0, q * .2])
    for (let i = 0; i < 26; i++) { const a = i * 2.4, y = (i % 9) / 9; k.add('tail', lock(.13, .035, .3), dark, [sin(a) * .46 * cos(y - .4), .12 + y * .42, -.5 + cos(a) * .56], 1, [cos(a) * .8, 0, -sin(a) * .8]) }
    if (queen) { for (let i = 0; i < 7; i++) { const a = (i - 3) * .42; k.add('head', 'cone', '#ffcf4a', [sin(a) * .17, .27, cos(a) * .1], [.05, .2, .05], [-.2, 0, -a * .6]) } for (let i = 0; i < 5; i++) k.add('tail', lock(.5, .13, .5), mark, [0, .62 - i * .06, -.1 - i * .22], 1, [-1 - i * .1, 0, 0]) }
    for (let i = 0; i < 4; i++) for (const [q, n] of [[-1, 'R'], [1, 'L']]) { const a = .75 + i * .62, dx = sin(a) * q, dz = cos(a), id = n + i; k.bone('a' + id, 'body', dx * .24, .02, dz * .26 + .05).bone('b' + id, 'a' + id, dx * .5, .42, dz * .5).bone('c' + id, 'b' + id, dx * .42, -.5, dz * .42)
      const seg = (b, v, r0, r1, c) => { const l = Math.hypot(...v), g = new T.CylinderGeometry(r1, r0, l, 7).translate(0, l / 2, 0), e = new T.Euler().setFromQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 1, 0), new T.Vector3(...v).normalize())); k.add(b, g, c, [0, 0, 0], 1, [e.x, e.y, e.z]) }; seg('a' + id, [dx * .5, .42, dz * .5], .075, .055, color); k.add('b' + id, 'orb', mark, [0, 0, 0], .12); seg('b' + id, [dx * .42, -.5, dz * .42], .055, .04, dark); seg('c' + id, [dx * .14, -.54, dz * .14], .04, .008, dark) }
    return k.bake(2)
  })()
  const rig = spawn(model); rig.kind = 'beast'; rig.scale = scale; rig.root.scale.setScalar(scale); rig.height = 1.25 * scale; let ph = Math.random() * 6, dead0 = 0; const st = { c: 0, b: 0, u: 0 }
  rig.animate = (dt, { speed = 0, crouch = 0, bite = 0, up = 0, dead = false } = {}) => {
    const B = rig.bones, m = clamp(speed / 2.4); ph += dt * (2 + speed / scale * 3.1); st.c = damp(st.c, crouch, 14, dt); st.b = damp(st.b, bite, 18, dt); st.u = damp(st.u, up, 12, dt); dead0 = damp(dead0, dead ? 1 : 0, 5, dt)
    B.body.position.y = .62 * (1 - st.c * .35 - dead0 * .5) + sin(ph * 2) * .03 * m; B.body.rotation.set(st.c * .22 - st.u * .4 - st.b * .12, 0, dead0 * PI); if (dead0 > .1) B.body.position.y = .62 - .3 * dead0; B.head.rotation.x = -st.b * .5; B.tail.rotation.x = sin(ph * .5) * .05 + st.b * .3
    for (let i = 0; i < 4; i++) for (const [q, n] of [[-1, 'R'], [1, 'L']]) { const p = ph + (i + (q > 0 ? 1 : 0)) % 2 * PI, s = sin(p) * .42 * m, l = max(0, cos(p)) * .38 * m; B['a' + n + i].rotation.set(0, s * q * -1 + (i < 2 ? -q * st.b * .5 : 0), q * (l + dead0 * .9 + (i === 0 ? st.b * .7 : 0))); B['b' + n + i].rotation.set(0, 0, -q * (l * .5 + dead0 * 1.3)) }
  }
  return rig
}

/** Gast: huva, tomma ärmar och ett sken där ansiktet borde vara. */
export function wraith({ color = '#3f4a6a', glow = '#9fe8ff', scale = 1 } = {}) {
  const model = cache['wraith' + color] ??= (() => {
    const k = new Kit(), dark = new T.Color(color).multiplyScalar(.62).getStyle(), n = 15; k.bone('body', null, 0, 1.25, 0).bone('t0', 'body', 0, -.35, -.04).bone('t1', 't0', 0, -.42, -.05).bone('head', 'body', 0, .42, .02); for (const [s, q] of [[-1, 'R'], [1, 'L']]) k.bone('arm' + q, 'body', s * .24, .28, .04).bone('fore' + q, 'arm' + q, s * .06, -.34, .1)
    k.cloak('drape', 2, 1).cloth('body', 11, n, (i, j) => { const t = i / 10, a = j / n * TAU, r = (.14 + .22 * Math.min(1, t * 2.2) - .16 * max(0, t - .5)) + (j % 2) * .03 * t, u = max(0, t - .3) / .7; return [sin(a) * r, .38 - t * 1.6 - (i === 10 ? (j % 3) * .16 : 0), cos(a) * r * .82, { body: 1 - Math.min(1, u * 1.6), t0: Math.min(1, u * 1.6) * (1 - u), t1: u }] }, color, true)
    k.cloak('leather', 2, 1).add('head', lathe([[.13, -.12], [.23, .02], [.225, .17], [.12, .31], [.03, .4]], 16), dark, [0, .04, -.05], [1, 1, 1.06], [-.16, 0, 0]).cloak(null).add('head', 'orb', '#0d0a14', [0, .1, .08], [.32, .36, .3]); for (const s of [-1, 1]) k.add('head', 'orb', glow, [s * .06, .12, .215], [.05, .03, .02], [0, 0, s * .35], 1)
    for (const [s, q] of [[-1, 'R'], [1, 'L']]) { k.cloak('sleeve', 1, 1).cloth('arm' + q, 6, 9, (i, j) => { const t = i / 5, a = j / 9 * TAU, r = .06 + t * .1; return [s * .06 * t + sin(a) * r, .04 - t * .42, .1 * t + cos(a) * r, { ['arm' + q]: 1 - t * .7, ['fore' + q]: t * .7 }] }, color, true).cloak(null); for (let f = 0; f < 4; f++) k.add('fore' + q, lock(.24, .035, .4, .8), glow, [s * (f - 1.5) * .035, -.06, .06], 1, [PI - .7, 0, (f - 1.5) * .22], .55) }
    k.add('body', 'gem', glow, [0, .16, .24], [.1, .15, .05], [0, 0, 0], 1); return k.bake(2)
  })()
  const rig = spawn(model, { material: undefined }); rig.kind = 'beast'; rig.scale = scale; rig.root.scale.setScalar(scale); rig.height = 2.05 * scale; rig.mat.transparent = true; rig.mat.opacity = .9; let ph = Math.random() * 6; const st = { b: 0, c: 0, d: 0 }
  rig.animate = (dt, { speed = 0, crouch = 0, bite = 0, dead = false } = {}) => { const B = rig.bones, m = clamp(speed / 4); ph += dt; st.b = damp(st.b, bite, 16, dt); st.c = damp(st.c, crouch, 10, dt); st.d = damp(st.d, dead ? 1 : 0, 2.4, dt); B.body.position.y = 1.25 + sin(ph * 1.8) * .1 - st.d * 1.05; B.body.rotation.x = m * .35 + st.b * .4 - st.c * .3; B.t0.rotation.x = m * .5 + sin(ph * 2.2) * .12; B.t1.rotation.x = m * .4 + sin(ph * 2.2 - 1) * .2; B.head.rotation.x = -m * .3; for (const [s, q] of [[-1, 'R'], [1, 'L']]) { B['arm' + q].rotation.set(-.35 - st.c * 1.6 - st.b * .9 + sin(ph * 1.6 + s) * .1, 0, s * (.2 + st.c * .4)); B['fore' + q].rotation.x = -.4 + st.b * .6 } rig.mat.opacity = .9 * (1 - st.d * .8) }
  return rig
}

/** Minotaur: orcskelett med tjurhuvud, man och en yxa ingen annan orkar lyfta. */
export function minotaur({ color = '#6b4a34', scale = 1.75, boss } = {}) {
  const model = cache['mino' + color + boss] ??= (() => {
    const k = new Kit(), dark = new T.Color(color).multiplyScalar(.66).getStyle(), S = { leg: .86, torso: 1.08, shoulder: .54, arm: 1.12, hipW: .22, cape: true }; skeleton(k, S)
    k.add('hips', lathe([[0, -.16], [.25, -.12], [.33, .02], [.31, .2], [.28, .32]], 14), dark).add('chest', lathe([[.27, -.2], [.32, 0], [.46, .26], [.45, .44], [.25, .58], [.2, .66]], 15), color, [0, 0, 0], [1.26, 1, .95]); for (const s of [-1, 1]) k.add('chest', 'orb', new T.Color(color).offsetHSL(0, 0, .05).getStyle(), [s * .19, .3, .27], [.42, .32, .26]); for (let i = 0; i < 6; i++) k.add('chest', 'orb', dark, [(i % 2 ? 1 : -1) * .09, .1 - Math.floor(i / 2) * .13, .27], [.17, .12, .1])
    k.cloak('leather', 3, 1).add('hips', 'cyl', '#5b3a2a', [0, .2, 0], [.74, .16, .62]).cloak(null).add('hips', 'gem', '#d9a441', [0, .2, .33], [.24, .28, .1]); k.cloak('hem', 2, 1); for (const a of [0, PI]) k.cloth('hips', 5, 4, (i, j) => { const t = i / 4, q = a + (j - 1.5) * .3, r = .33 + t * .06; return [sin(q) * r, .14 - t * .62, cos(q) * r * .9, { hips: 1 }] }, boss ? '#7c2f38' : '#5b4a3d'); k.cloak(null)
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) { k.add('arm' + n, 'orb', color, [0, 0, 0], .42).add('arm' + n, limb(.185, .14, S.arm * .5), color).add('fore' + n, limb(.155, .1, S.arm * .46), dark).cloak('metal', 2, 1).add('fore' + n, 'cyl', '#8a7a5a', [0, -S.arm * .28, 0], [.32, .26, .32]).cloak(null); s < 0 || openHand(k, n, dark, { big: 2.1, nails: '#3a2d33' }); k.add('leg' + n, limb(.21, .15, S.leg * .5), dark).add('shin' + n, limb(.15, .085, S.leg * .42), dark).add('shin' + n, 'bell', '#2a2028', [0, -S.leg * .47, .04], [.26, .16, .32]); for (let i = 0; i < 5; i++) k.add('shin' + n, lock(.26, .1, .1), dark, [sin(i * 1.3) * .09, -.16, cos(i * 1.3) * .09], 1, [PI + cos(i * 1.3) * .3, 0, -sin(i * 1.3) * .3]) }
    k.add('head', 'orb', color, [0, .2, .04], [.44, .44, .5]).add('head', 'orb', dark, [0, .08, .32], [.3, .26, .36]).add('head', 'orb', '#2a2028', [0, .1, .48], [.24, .14, .1]).add('head', new T.TorusGeometry(.055, .014, 6, 16), '#ffcf4a', [0, .02, .52]); for (const s of [-1, 1]) k.add('head', lock(.62, .19, .62, 1, 9), '#e6dcc4', [s * .17, .34, .02], 1, [.35, 0, -s * 1.25]).add('head', lock(.24, .13, .2), color, [s * .22, .24, -.04], 1, [-.2, 0, -s * 1.75]).add('head', 'orb', '#ff7a3a', [s * .12, .25, .25], [.06, .05, .04], [0, 0, 0], .9)
    for (let i = 0; i < 16; i++) { const a = PI + (i / 15 - .5) * 3.4; k.add('head', lock(.36, .13, -.3), dark, [sin(a) * .17, .3 - (i % 3) * .1, cos(a) * .16], 1, [-1.3 * -cos(a) - .4, 0, -sin(a) * 1.4]) } if (boss) { k.cloak('metal', 2, 1); for (const s of [-1, 1]) k.add('arm' + (s < 0 ? 'R' : 'L'), 'orb', '#8a6a3c', [s * .05, .08, 0], [.6, .46, .58]); k.cloak(null) }
    weapons.greataxe(k, 'handR'); fist(k, 'R', dark, { big: 2.2, thick: .045 }); return k.bake(3)
  })()
  const rig = spawn(model); rig.kind = 'brute'; rig.face = null; rig.scale = scale; rig.root.scale.setScalar(scale); rig.height = 2.5 * scale; return rig
}
const hellwear = { outfit: 'own', legs: 'thigh', shoes: 'long', accent: '#7c2f38', legColor: '#1f1626', shoeColor: '#2a1f28' }
const knightly = [
  { sex: 'f', hair: 'flow', show: 2, bust: 1.1, hips: .8, butt: 1, ...hellwear, top: 'plate', bottom: 'battle' }, { sex: 'm', hair: 'wolf', muscle: .95, show: 2, cape: '#1f1626' }, { sex: 'f', hair: 'tail', show: 2, bust: .8, muscle: .6, butt: .9, hairColor: '#7c2f48', skin: '#a98fb0', ...hellwear, top: 'halter', bottom: 'leather', wings: 1 },
  { sex: 'f', hair: 'wavy', show: 3, bust: 1.3, hips: .9, butt: 1.2, hairColor: '#2a1f28', skin: '#d8a0a0', ...hellwear, top: 'plate', bottom: 'sarong', legs: 'garter', wings: 1.1 }, { sex: 'm', hair: 'slick', muscle: .75, show: 1, cape: '#1f1626', wings: 0 }, { sex: 'f', hair: 'hime', show: 1, bust: .7, outfit: 'regalia', coat: '#7c2f38', main: '#2f1f2a' },
]
/** Avgrundens riddare: vackra, bleka och helt utan medlidande. */
export function demon(o = pick(knightly), scale = 1.12) { const r = person({ demon: true, mark: '#d8344a', skin: '#b9a2b8', hairColor: '#e6dfea', eyes: '#ff4a3a', outfit: 'knight', helm: false, weapon: 'sword', wt: 5, at: 4, coat: '#4a1f33', trim: '#c04a3a', horns: 1, hornColor: '#2a1f28', ...o }); r.root.scale.setScalar(scale); r.scale = scale; r.height *= scale; return r }
/** Avgrundens hjärta, som en gång var en drottning. */
export function abyssQueen() { const r = demon({ sex: 'f', fine: true, hair: 'flow', hairColor: '#f2e6f2', eyes: '#ff3a5a', skin: '#cdb4cc', outfit: 'regalia', show: 3, bust: 1.2, hips: .9, butt: 1.1, muscle: .4, wings: 1.5, mark: '#ff5a7a', coat: '#8a1f3a', main: '#2f1420', trim: '#e0b04a', cape: '#2a0f1c', wt: 9, at: 5, horns: 1.7, crown: true, makeup: '#7a1f3a' }, 1.9); return r }
export { golem, slime }
void G; void sheet
