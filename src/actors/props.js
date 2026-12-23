/**
 * Det folk har i händerna. Allt är byggt kring en punkt mitt i greppet, med
 * föremålets längdaxel längs handens tumriktning, så att fingrarna alltid sluter
 * om rätt ställe. När något ska till munnen räknar armen ut vägen dit själv, i
 * stället för att en färdig rörelse gissar hur lång armen är.
 */
import * as T from 'three'
import { toon } from '../gfx/toon.js'
import { Kit, lathe } from '../gfx/kit.js'
import { fist } from './hands.js'
import { HEAD } from './face.js'
import { sin, PI, clamp, smooth, max, sqrt } from '../core/math.js'

const mats = {}, M = c => mats[c] ??= toon({ color: c, side: T.DoubleSide }), part = (g, geo, c, p = [0, 0, 0], s = [1, 1, 1], r = [0, 0, 0]) => { const m = new T.Mesh(geo, M(c)); m.position.set(...p); m.scale.set(...s); m.rotation.set(...r); g.add(m); return g }
const box = new T.BoxGeometry(), cyl = new T.CylinderGeometry(.5, .5, 1, 14), orb = new T.SphereGeometry(.5, 14, 10), cone = new T.ConeGeometry(.5, 1, 8), Q = PI / 2
const flask = lathe([[0, -.062], [.036, -.058], [.043, -.03], [.034, .004], [.014, .03], [.013, .062], [.018, .066]], 14).rotateX(Q), skin = lathe([[0, -.09], [.05, -.07], [.062, -.02], [.04, .04], [.014, .072], [.013, .1]], 14).rotateX(Q)
/** Varje sak: hur den ser ut, hur långt det är från greppet till den ände som ska mot munnen, och hur hårt man håller. */
const make = {
  bottle: { top: .07, curl: 1.0, build: (g, c = '#c8504a') => part(part(part(g, flask, c), cyl, '#e6eef0', [0, 0, .046], [.03, .04, .03], [Q, 0, 0]), cyl, '#6d4634', [0, 0, .071], [.03, .016, .03], [Q, 0, 0]) },
  waterskin: { top: .105, curl: .85, build: g => part(part(g, skin, '#8c6a4c'), cyl, '#efe6d2', [0, 0, .1], [.03, .018, .03], [Q, 0, 0]) },
  mug: { top: .05, curl: 1.0, build: g => { part(g, cyl, '#a8794a', [0, 0, -.005], [.078, .11, .078], [Q, 0, 0]); part(g, cyl, '#5b4a3d', [0, 0, .03], [.083, .012, .083], [Q, 0, 0]); part(g, cyl, '#5b4a3d', [0, 0, -.04], [.083, .012, .083], [Q, 0, 0]); part(g, orb, '#f3ead6', [0, 0, .052], [.074, .074, .03]); return part(g, new T.TorusGeometry(.03, .008, 6, 14), '#7a5638', [.055, 0, -.005], [1, 1, 1], [Q, 0, 0]) } },
  meat: { top: .1, curl: 1.15, build: (g, c = '#a8643c') => part(part(part(g, cyl, '#f0e8d6', [0, 0, 0], [.02, .16, .02], [Q, 0, 0]), orb, '#f0e8d6', [0, 0, -.08], [.036, .03, .03]), orb, c, [0, 0, .1], [.09, .085, .13]) },
  skewer: { top: .13, curl: 1.25, build: (g, c = '#b06a38') => { part(g, cyl, '#8a6a4c', [0, 0, .05], [.008, .3, .008], [Q, 0, 0]); for (let i = 0; i < 3; i++) part(g, box, i % 2 ? '#c8504a' : c, [0, 0, .07 + i * .045], [.04, .04, .034], [0, 0, i]); return g } },
  bread: { top: .075, curl: .8, build: g => { part(g, orb, '#c9904a', [0, 0, .02], [.075, .06, .15]); for (let i = -1; i < 2; i++) part(g, orb, '#e6bd78', [0, .026, .02 + i * .035], [.05, .012, .014]); return g } },
  fish: { top: .1, curl: 1.05, build: (g, c = '#8fa6b5') => { part(g, orb, c, [0, 0, .05], [.05, .035, .16]); part(g, cone, c, [0, 0, -.045], [.055, .05, .02], [Q, 0, 0]); for (const s of [-1, 1]) part(g, orb, '#2a2434', [s * .017, .01, .11], [.01, .01, .01]); return g } },
  apple: { top: .035, curl: .7, build: (g, c = '#c04a3f') => part(part(g, orb, c, [0, 0, .01], [.07, .066, .07]), cyl, '#6d4634', [0, 0, .05], [.008, .03, .008], [Q, 0, 0]) },
  leaf: { top: .06, curl: 1.2, build: g => { for (let i = 0; i < 4; i++) part(g, orb, ['#7fa356', '#93b052'][i % 2], [sin(i * 2) * .02, 0, .04 + i * .014], [.045, .006, .07], [0, i * .7, i]); return g } },
  book: { top: 0, curl: .5, build: g => { part(g, box, '#7c2f38', [-.012, 0, .02], [.02, .2, .15]); part(g, box, '#f3ead6', [.0, 0, .02], [.016, .19, .14]); return g } },
  quill: { top: .1, curl: 1.2, build: g => part(part(g, cyl, '#efe6d2', [0, 0, .02], [.007, .14, .007], [Q, 0, 0]), cone, '#e9eef2', [0, 0, .12], [.03, .16, .006], [Q, 0, 0]) },
  ladle: { top: 0, curl: 1.25, build: g => part(part(g, cyl, '#8a6a4c', [0, 0, -.1], [.018, .36, .018], [Q, 0, 0]), orb, '#8a6a4c', [0, 0, -.28], [.08, .08, .05]) },
  rag: { top: 0, curl: .3, build: g => part(part(g, orb, '#e6dcc8', [.0, -.03, 0], [.05, .05, .13]), orb, '#d8cbb2', [.01, -.05, .03], [.04, .05, .08]) },
  lute: { build: g => { g.rotation.set(.1, .15, -.95); part(g, orb, '#a8643c', [0, 0, 0], [.26, .32, .12]); part(g, orb, '#d9a867', [0, 0, .024], [.235, .3, .1]); part(g, cyl, '#2a2434', [0, .02, .074], [.07, .008, .07], [Q, 0, 0]); part(g, box, '#6b4538', [0, .3, .02], [.036, .38, .026]); part(g, box, '#4d3430', [0, .51, 0], [.06, .09, .026], [-.5, 0, 0]); for (const x of [-.009, .009]) part(g, box, '#efe6d2', [x, .19, .076], [.003, .54, .003], [.05, 0, 0]); return g } },
}
/** Rörelse → [föremål, ben, plats]. */
const held = { write: [['quill', 'handR'], ['book', 'handL']], toast: [['mug', 'handR']], stir: [['ladle', 'handR']], wipe: [['rag', 'handR']], eat: [['meat', 'handL']], drink: [['bottle', 'handL']], pick: [['leaf', 'handL']], lute: [['lute', 'chest', [.04, -.05, .2]]] }
/** Var i en öppen hand greppet sitter. */
const palm = n => [n === 'R' ? .026 : -.026, -.088, .004]
/** Visar rätt sak för rörelsen. what = { id, color } när hjälten äter eller dricker något bestämt. */
export function props(rig, name, what) {
  const want = held[name], sig = want ? name + (what?.id ?? '') + (what?.color ?? '') : null; if (rig.held === sig || !want && !rig.held) return
  for (const g of rig.items ?? []) g.visible = false; rig.held = sig; if (!want) { rig.grab = null; return } rig.grab = {}
  rig.items ??= []; for (const [base, bone0, at] of want) {
    const bone = rig.bones.gripL && ['eat', 'drink', 'pick'].includes(name) ? 'handR' : bone0 // bågskytten äter med högern
    if (rig.bones.wpn && bone === 'hand' + (rig.bones.gripR ? 'R' : 'L')) continue // handen är upptagen av vapnet
    const id = what && ['eat', 'drink'].includes(name) ? what.id ?? base : base, key = id + (what?.color ?? ''); let g = rig.items.find(q => q.name === key && q.parent === rig.bones[bone]); if (!g) { g = new T.Group(); const inner = new T.Group(); make[id].build(inner, what?.color); g.add(inner); g.name = key; g.position.set(...at ?? palm(bone.at(-1))); g.traverse(m => { m.castShadow = true }); rig.bones[bone].add(g); rig.items.push(g) } g.visible = true
    if (bone.startsWith('hand')) rig.grab[bone.at(-1)] = make[id]
  }
}

// ---------- Armen som når fram ----------
const S = new T.Vector3(), P = new T.Vector3(), D = new T.Vector3(), E = new T.Vector3(), pole = new T.Vector3(), X = new T.Vector3(), Y = new T.Vector3(), Z = new T.Vector3(), down = new T.Vector3(0, -1, 0), q0 = new T.Quaternion(), q1 = new T.Quaternion(), q2 = new T.Quaternion(), m = new T.Matrix4(), inv = new T.Matrix4()
/** Böjer armen så att det handen håller hamnar i punkten to (i bröstets mått). dir = åt vilket håll föremålets topp pekar. */
export function reach(rig, n, to, dir, w, top) {
  const B = rig.bones, arm = B['arm' + n], fore = B['fore' + n], hand = B['hand' + n], s = n === 'R' ? -1 : 1, a = -fore.position.y, b = -hand.position.y, g = palm(n); S.copy(arm.position)
  // handleden ska sitta så att handflatan, inte handleden, når målet
  Z.copy(dir).normalize(); P.copy(to).addScaledVector(Z, -top)
  for (let k = 0; k < 3; k++) {
    D.subVectors(P, S); if (k) { Y.copy(E).sub(P).normalize() } else Y.set(-s * .3, .6, -.5); X.crossVectors(Y, Z).normalize(); Y.crossVectors(Z, X); E.copy(P).addScaledVector(X, -g[0]).addScaledVector(Y, -g[1]).addScaledVector(Z, -g[2]) // E = handleden
    D.subVectors(E, S); let l = D.length(); const L = clamp(l, .12, (a + b) * .985); D.multiplyScalar(1 / l); l = L; const c = clamp((a * a + l * l - b * b) / (2 * a * l), -1, 1), h = a * sqrt(max(0, 1 - c * c)); pole.set(s * .75, -1, -.15); pole.addScaledVector(D, -pole.dot(D)).normalize(); E.copy(S).addScaledVector(D, a * c).addScaledVector(pole, h) // E = armbågen
  }
  X.crossVectors(Y, Z).normalize(); const wrist = P.clone().addScaledVector(X, -g[0]).addScaledVector(Y, -g[1]).addScaledVector(Z, -g[2])
  D.subVectors(E, S).normalize(); q0.setFromUnitVectors(down, D); arm.quaternion.slerp(q0, w)
  D.subVectors(wrist, E).normalize().applyQuaternion(q1.copy(arm.quaternion).invert()); q1.setFromUnitVectors(down, D); fore.quaternion.slerp(q1, w)
  m.makeBasis(X, Y, Z); q2.setFromRotationMatrix(m); q0.copy(arm.quaternion).multiply(fore.quaternion).invert().multiply(q2); hand.quaternion.slerp(q0, w)
}
const mouth = new T.Vector3(), tip = new T.Vector3()
/** Efter posen: för mat och dryck till munnen. t = tid i rörelsen, dur = hela längden. */
export function serve(rig, name, t, dur) {
  if (!rig.grab || !['eat', 'drink', 'toast'].includes(name)) return; const n = name === 'toast' || rig.bones.gripL ? 'R' : 'L', it = rig.grab[n]; if (!it) return
  const u = t / dur, w = name === 'toast' ? smooth(clamp((t - .8) / .35)) * smooth(clamp((2.1 - t) / .3)) : smooth(clamp(u / .22)) * smooth(clamp((1 - u) / .2)); if (w < .01) return
  const B = rig.bones; B.chest.updateWorldMatrix(true, false); B.head.updateWorldMatrix(false, false); inv.copy(B.chest.matrixWorld).invert(); const sip = name === 'eat' ? .5 + .5 * sin(t * 15) : smooth(clamp((u - .2) / .25)), s = n === 'R' ? -1 : 1
  mouth.set(0, rig.headAt.y - HEAD.y * .62, HEAD.z * (rig.muzzle ? 1.35 : .96) + (name === 'eat' ? .012 + .02 * (1 - sip) : .004)).applyMatrix4(B.head.matrixWorld).applyMatrix4(inv)
  // flaskan lutas mer ju längre man dricker, maten hålls snett uppåt
  name === 'eat' ? tip.set(-s * .5, .62, -.6) : tip.set(-s * .3, .62 - sip * .82, -1); reach(rig, n, mouth, tip, w, it.top)
}

// ---------- Verktyg ----------
const steel = '#c3ccd2', haft = '#7a5140', tools = {
  axe: k => k.add('t', 'cyl', haft, [0, .22, 0], [.034, .72, .034]).add('t', 'box', steel, [0, .52, .055], [.022, .15, .13]).add('t', 'box', '#8b93a0', [0, .52, -.02], [.046, .09, .06]),
  saw: k => { k.add('t', 'cyl', haft, [0, 0, 0], [.036, .16, .036]).add('t', 'box', steel, [0, .38, .03], [.006, .6, .1]); for (let i = 0; i < 12; i++) k.add('t', 'cone', steel, [0, .12 + i * .048, .088], [.008, .03, .04], [Q, 0, 0]) },
  knife: k => k.add('t', 'cyl', haft, [0, 0, 0], [.03, .14, .03]).add('t', 'gem', steel, [0, .17, 0], [.012, .24, .045]),
  pickaxe: k => k.add('t', 'cyl', haft, [0, .24, 0], [.036, .78, .036]).add('t', 'cone', '#8b93a0', [0, .58, .13], [.05, .28, .05], [Q - .25, 0, 0]).add('t', 'cone', '#8b93a0', [0, .58, -.13], [.05, .28, .05], [-Q + .25, 0, 0]).add('t', 'box', '#6f7785', [0, .59, 0], [.06, .07, .09]),
  hammer: k => k.add('t', 'cyl', haft, [0, .1, 0], [.03, .4, .03]).add('t', 'box', '#8b93a0', [0, .3, 0], [.06, .075, .15]),
  rod: (k, c = '#a8794a') => k.add('t', 'cyl', '#5b4a3d', [0, .02, 0], [.036, .3, .036]).add('t', 'cyl', c, [0, .7, 0], [.02, 1.2, .02]).add('t', 'cyl', c, [0, 1.75, 0], [.011, .95, .011]).add('t', 'orb', '#d9a441', [0, .16, .03], [.05, .05, .05]),
}
/** Byter ut det handen håller mot ett verktyg, eller lägger tillbaka vapnet. */
export function wield(rig, id, color) {
  const key = id ? id + (color ?? '') : null; if ((rig.tool?.key ?? null) === key) return; if (rig.tool) { for (const g of [rig.tool.g, rig.tool.off]) if (g) { g.removeFromParent(); g.geometry.dispose() } rig.tool = null; const B = rig.bones; if (B.wpn) B.wpn.scale.setScalar(1); if (rig.cord) rig.cord.visible = true } if (!id) return
  const inFist = !!rig.bones.gripR, k = new Kit(); k.bone('wpn', null, 0, 0, 0).bone('t', 'wpn', 0, 0, 0); tools[id](k, color); if (inFist) fist(k, 'R', rig.palm?.color ?? '#f2c7a0', { big: rig.palm?.big ?? 1, thick: .018 }); const g = new T.Mesh(k.bake(1).geometry, toon({ vertexColors: true, side: T.DoubleSide })); g.castShadow = true
  rig.bones.handR.add(g); if (!inFist) { g.position.set(...palm('R')); g.rotation.set(Q, 0, 0) } else rig.bones.wpn.scale.setScalar(.001)
  let off = null; if (rig.bones.gripL) { rig.bones.wpn.scale.setScalar(.001); rig.cord.visible = false; const h = new Kit(); h.bone('wpn', null, 0, 0, 0); fist(h, 'L', rig.palm?.color ?? '#f2c7a0', { big: rig.palm?.big ?? 1, thick: .02 }); off = new T.Mesh(h.bake(1).geometry, g.material); off.position.set(0, -.05, 0); off.rotation.set(1.3, 0, 0); rig.bones.handL.add(off) }
  rig.tool = { key, id, g, inFist, off }
}
/** Verktyget följer vapenbenets vinkel, så att alla hugg ser likadana ut oavsett yrke. */
export function follow(rig) { const t = rig.tool; if (!t?.inFist) return; t.g.position.copy(rig.bones.wpn.position); t.g.quaternion.copy(rig.bones.wpn.quaternion); }
/** Spetsen på verktyget i världen. */
export const toolTip = (rig, y, out) => { rig.tool.g.updateWorldMatrix(true, false); return out.set(0, y, 0).applyMatrix4(rig.tool.g.matrixWorld) }
