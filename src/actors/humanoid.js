/** Människor, orcher och gobliner. Samma skelett, olika proportioner och kläder. */
import * as T from 'three'
import { Kit, limb, lock, lathe, sheet, spawn } from '../gfx/kit.js'
import { ramp, paint } from '../gfx/toon.js'
import { LOOK } from '../core/gear.js'
import { sin, cos, PI, TAU } from '../core/math.js'

const INK = '#2a2434', GOLD = '#c99a45', STEEL = '#aab4c0', LEATHER = '#6d4634', SKIN = '#f2c7a0'

// ---------- Ansikten ----------
const faces = {}
/** Fyra rutor: öppen, blink, ilsken/ropande, smärta. */
function faceTexture({ iris = '#4f86b8', brow = INK, soft = false, orc = false, goblin = false }) {
  return faces[[iris, brow, soft, orc, goblin]] ??= (() => {
    const c = document.createElement('canvas'); c.width = 1024; c.height = 256
    const g = c.getContext('2d'); g.lineCap = g.lineJoin = 'round'
    for (let f = 0; f < 4; f++) {
      g.save(); g.translate(f * 256 + 128, 128)
      for (const s of [-1, 1]) {
        g.save(); g.scale(s, 1); g.translate(52, 6)
        const line = (w, col, fn) => { g.lineWidth = w; g.strokeStyle = col; g.beginPath(); fn(); g.stroke() }
        if (orc || goblin) {
          const h = f === 1 ? 2 : f === 2 ? 15 : 11
          g.fillStyle = INK; g.beginPath(); g.ellipse(0, 0, 31, h + 7, -.22, 0, TAU); g.fill()
          g.fillStyle = iris; g.beginPath(); g.ellipse(0, 0, 25, h, -.22, 0, TAU); g.fill()
          g.fillStyle = INK; g.beginPath(); g.ellipse(-3, 0, goblin ? 4 : 5, h * .95, 0, 0, TAU); g.fill()
          line(orc ? 15 : 10, brow, () => { g.moveTo(-33, -8); g.lineTo(34, -30) })
        } else if (f === 1) line(6, INK, () => { g.moveTo(-27, 6); g.quadraticCurveTo(0, 18, 28, 4) })
        else if (f === 3) line(7, INK, () => { g.moveTo(-24, -10); g.lineTo(14, 4); g.lineTo(-24, 16) })
        else {
          const tall = soft ? 34 : 29
          g.save(); g.beginPath(); g.moveTo(-27, -8); g.quadraticCurveTo(-4, -tall - 6, 28, -14); g.quadraticCurveTo(29, 18, 10, tall - 4); g.quadraticCurveTo(-18, tall, -27, -8); g.closePath(); g.fillStyle = '#f7f1e6'; g.fill(); g.clip()
          g.fillStyle = iris; g.beginPath(); g.ellipse(1, 1, 18, 27, 0, 0, TAU); g.fill()
          g.fillStyle = '#0006'; g.fillRect(-30, -40, 60, 32)
          g.fillStyle = INK; g.beginPath(); g.ellipse(1, 2, 8, 14, 0, 0, TAU); g.fill()
          g.fillStyle = '#fff'; g.beginPath(); g.ellipse(-s * 7 , -10, 6, 7, 0, 0, TAU); g.fill(); g.restore()
          line(f === 2 ? 11 : 9, INK, () => { g.moveTo(-29, -7); g.quadraticCurveTo(-5, -tall - 8, 31, -13) })
          line(4, INK, () => { g.moveTo(-10, 28); g.lineTo(13, 27) })
          if (soft) line(5, INK, () => { g.moveTo(27, -15); g.lineTo(37, -21) })
        }
        if (!orc && !goblin) line(7, brow, () => f === 2 ? (g.moveTo(-28, -34), g.lineTo(27, -53)) : (g.moveTo(-24, -47), g.quadraticCurveTo(4, -57, 30, -46)))
        g.restore()
      }
      g.strokeStyle = '#8d5545'; g.lineWidth = 4
      if (!orc && !goblin) {
        g.beginPath(); g.moveTo(-3, 42); g.lineTo(3, 45); g.stroke()
        g.strokeStyle = '#6e3035'; g.lineWidth = 5; g.beginPath()
        if (f > 1) { g.fillStyle = '#6e3035'; g.ellipse(0, 72, 14, f === 2 ? 11 : 7, 0, 0, TAU); g.fill() }
        else { g.moveTo(-12, 69); g.quadraticCurveTo(0, soft ? 78 : 73, 13, 67); g.stroke() }
      }
      g.restore()
    }
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.repeat.set(.25, 1); return t
  })()
}
/** Huvudform med haka. Ansiktet är en bit av samma yta, strax utanpå. */
const chin = v => { const t = Math.max(0, -v.y / .5); v.x *= 1 - .36 * t * t; v.z = v.z * (1 - .24 * t * t) + .06 * t; return v }
const deform = (g, k = 1) => { const P = g.attributes.position, v = new T.Vector3(); for (let i = 0; i < P.count; i++) { chin(v.fromBufferAttribute(P, i)).multiplyScalar(k); P.setXYZ(i, v.x, v.y, v.z) } g.computeVertexNormals(); return g }
const headGeo = deform(new T.SphereGeometry(.5, 18, 14))
const faceGeo = deform(new T.SphereGeometry(.5, 14, 14, PI / 2 - .82, 1.64, PI / 2 - .78, 1.62), 1.012)

function attachFace(rig, look, size) {
  const map = faceTexture(look).clone(); map.needsUpdate = true
  const m = new T.Mesh(faceGeo, paint(new T.MeshToonMaterial({ map, gradientMap: ramp, transparent: true, alphaTest: .15, polygonOffset: true, polygonOffsetFactor: -2 })))
  m.scale.setScalar(size); m.position.copy(rig.headAt); m.receiveShadow = true; rig.bones.head.add(m)
  rig.face = i => { map.offset.x = i * .25 }
}

// ---------- Kropp ----------
function skeleton(k, o) {
  const { leg, torso, shoulder, arm, hipW } = o
  k.bone('hips', null, 0, leg, 0).bone('chest', 'hips', 0, torso * .45, 0).bone('head', 'chest', 0, torso * .62, .02)
  for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
    k.bone('arm' + n, 'chest', s * shoulder, torso * .42, 0).bone('fore' + n, 'arm' + n, 0, -arm * .5, 0).bone('hand' + n, 'fore' + n, 0, -arm * .47, 0)
    k.bone('leg' + n, 'hips', s * hipW, -.02, 0).bone('shin' + n, 'leg' + n, 0, -leg * .48, 0)
  }
  k.bone('cape', 'chest', 0, torso * .46, -.15).bone('cape2', 'cape', 0, -.5, -.02)
}

const hero = { leg: .92, torso: .82, shoulder: .27, arm: .74, hipW: .115 }

function hairdo(k, style, color, y) {
  const L = (p, r, len, w, b = .2) => k.add('head', lock(len, w, b), color, [p[0], p[1] + y, p[2]], 1, r)
  k.add('head', headGeo, color, [0, y + .045, -.045], [.63, .62, .64])
  const messy = style === 'messy', long = style === 'long', tail = style === 'tail', short = style === 'short'
  // lugg
  for (let i = -3; i <= 3; i++) L([i * .078, .2 - Math.abs(i) * .015, .235 - Math.abs(i) * .026], [PI - .42 + (i % 2) * .1, 0, i * .11 + (messy ? .16 : .05)], .15 + (i % 2 ? .05 : 0) + (Math.abs(i) === 3 ? .15 : 0), .12, -.1)
  for (const s of [-1, 1]) L([s * .265, .12, .11], [PI - .1, 0, s * .1], long ? .62 : .34, .15, -.05)
  // frisyrer med egen form
  if (style === 'bald') return
  if (style === 'bob') { for (let i = -5; i <= 5; i++) L([Math.sin(i * .42) * .27, .1, -Math.cos(i * .42) * .24], [PI + .06, 0, -i * .05], .5, .22, .06); for (let i = 0; i < 10; i++) { const a = i / 10 * TAU; L([sin(a) * .16, .2, cos(a) * .14 - .05], [cos(a) * 1.4 - .35, 0, -sin(a) * 1.4], .16, .22, -.4) } return }
  if (style === 'spiky') { for (let i = 0; i < 17; i++) { const a = i * 2.4, r = Math.sqrt(i / 17); L([sin(a) * .2 * r, .2 - r * .05, cos(a) * .17 * r - .06], [cos(a) * 1.05 * r - .3, 0, -sin(a) * 1.1 * r], .42 - r * .08 + .05 * sin(i * 3), .18, -.12) } for (let i = -3; i <= 3; i++) L([i * .085, .02, -.25], [PI + .7, 0, -i * .16], .34, .17, .1); return }
  // krona och nacke
  const n = messy ? 15 : short ? 11 : 12
  for (let i = 0; i < n; i++) {
    const a = i / n * TAU, up = messy ? .23 : .15
    L([sin(a) * .17, .19, cos(a) * .15 - .05], [cos(a) * (messy ? 1.15 : 1.4) - .35, 0, -sin(a) * (messy ? 1.2 : 1.4)], up + .06 * sin(i * 5), .2, messy ? -.35 : -.4)
  }
  for (let i = -3; i <= 3; i++) L([i * .085, .02, -.25], [PI + .3, 0, -i * .09], (long ? .95 : messy ? .4 : .3) - Math.abs(i) * .04, .18, .16)
  if (long) for (let i = -2; i <= 2; i++) L([i * .1, .08, -.3], [PI + .16, 0, -i * .07], .85, .2, .1)
  if (style === 'twin') for (const s of [-1, 1]) { k.add('head', 'ball', GOLD, [s * .27, y + .16, -.12], .13); for (let i = -1; i <= 1; i++) L([s * .29, .16, -.13], [PI + .35, i * .3, s * (.42 + i * .12)], .86, .19, .2) }
  if (style === 'bun') { k.add('head', 'round', color, [0, y + .34, -.2], [.27, .24, .27]).add('head', 'cyl', GOLD, [0, y + .26, -.17], [.16, .05, .16], [-.4, 0, 0]) }
  if (style === 'braid') { for (let i = 0; i < 6; i++) k.add('head', 'orb', i % 2 ? color : color, [sin(i * 2) * .02, y - .04 - i * .13, -.31 - i * .012], [.17 - i * .014, .17, .15 - i * .01]); k.add('head', 'ball', GOLD, [0, y - .82, -.38], .09); L([0, -.76, -.38], [PI + .1, 0, 0], .16, .1, .1) }
  if (tail) { k.add('head', 'ball', GOLD, [0, y + .2, -.33], .14); for (let i = -1; i <= 1; i++) L([0, .2, -.34], [PI + .8, i * .3, i * .22], .72, .2, .32) }
}

const plate = (c, k, s, big) => { // lager av axelplåtar
  const n = s < 0 ? 'R' : 'L'
  for (let i = 0; i < 3; i++) k.add('arm' + n, lathe([[0, .1], [.12, .08], [.165, 0], [.17, -.05]], 10), i % 2 ? GOLD : c, [s * (.03 + i * .012), .06 - i * .09, 0], big * (1.05 - i * .1), [0, 0, s * .32])
}

/** Vapen byggs längs +y från handens grepp. */
const weapons = {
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
    k.bone('wpn', b, 0, -.04, 0).bone('string', 'wpn', 0, 0, -.02)
    const pts = []; for (let i = 0; i <= 10; i++) { const t = i / 5 - 1; pts.push(new T.Vector3(0, t * .72, .2 - t * t * .34 + (Math.abs(t) > .8 ? (Math.abs(t) - .8) * .5 : 0))) }
    k.add('wpn', new T.TubeGeometry(new T.CatmullRomCurve3(pts), 14, .024 + t * .002, 6), t > 3 ? L.metal : '#7a4c33').add('wpn', 'cyl', INK, [0, 0, .2], [.06, .2, .06]).add('wpn', 'gem', t ? L.gem : GOLD, [0, .5, .14], [.06, .15, .06], [0, 0, 0], t > 2 ? 1 : 0).add('wpn', 'gem', t ? L.gem : GOLD, [0, -.5, .14], [.06, .15, .06], [0, 0, 0], t > 2 ? 1 : 0); if (t > 2) for (const s of [-1, 1]) k.add('wpn', lock(.24, .07, .5), L.trim, [0, s * .66, -.06], 1, [s > 0 ? -.4 : PI + .4, 0, 0])
  },
  flask(k, b) {
    k.bone('wpn', b, 0, -.1, .04).add('wpn', lathe([[0, -.09], [.09, -.06], [.1, .02], [.04, .1], [.035, .18]], 10), '#9fd36a', [0, 0, 0], 1, [0, 0, 0], .6).add('wpn', 'cyl', LEATHER, [0, .19, 0], [.06, .05, .06])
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
function beastly(k, o, hy) {
  const { beast, fur = '#8a6a4c', full } = o, pale = o.pale ?? '#eadfc8', T4 = [0, 1, 2, 3]
  for (const s of [-1, 1]) {
    if (beast === 'hare') k.add('head', lock(.62, .17, -.25, .45), fur, [s * .13, hy + .2, -.02], 1, [-.1, 0, -s * .16]).add('head', lock(.5, .09, -.25, .4), '#e8b0a8', [s * .13, hy + .24, .025], 1, [-.1, 0, -s * .16])
    else if (beast === 'bear' || beast === 'lion') k.add('head', 'orb', fur, [s * .23, hy + .24, -.02], [.21, .21, .12]).add('head', 'orb', pale, [s * .23, hy + .235, .035], [.12, .12, .06])
    else { const h = beast === 'fox' ? .4 : .32; k.add('head', 'cone', fur, [s * .19, hy + .36, -.02], [.23, h, .13], [-.08, 0, -s * .24]).add('head', 'cone', beast === 'fox' ? pale : '#e0a8a0', [s * .19, hy + .34, .035], [.12, h * .66, .06], [-.08, 0, -s * .24]); if (beast === 'fox') k.add('head', 'cone', '#3a2d33', [s * .22, hy + .47, -.03], [.1, .15, .07], [-.08, 0, -s * .24]) }
    // pälsklädda underarmar och klor
    const n = s < 0 ? 'R' : 'L'; k.add('fore' + n, limb(.083, .07, .3), fur, [0, -.03, 0], 1.12).add('hand' + n, 'orb', fur, [0, -.04, .01], [.15, .17, .16]); for (const i of [-1, 0, 1]) k.add('hand' + n, 'cone', '#efe6d2', [i * .035, -.13, .04], [.024, .07, .024], [PI, 0, 0])
  }
  if (full) { const L = beast === 'hare' ? .15 : beast === 'cat' ? .17 : .24; k.add('head', 'orb', pale, [0, hy - .115, .21], [.25, .18, L]).add('head', 'orb', '#2a2434', [0, hy - .065, .2 + L * .48], [.09, .06, .07]); for (const s of [-1, 1]) k.add('head', lock(.2, .12, .2), pale, [s * .24, hy - .12, .06], 1, [PI - .5, 0, s * .9]) }
  if (beast === 'lion') for (let i = 0; i < 15; i++) { const a = i / 15 * TAU; k.add('head', lock(.36, .19, -.2), o.mane ?? '#9a4f2a', [sin(a) * .22, hy + cos(a) * .22, -.02], 1, [-.35, 0, -a]) }
  const base = beast === 'bear' || beast === 'hare' ? .06 : .05; k.bone('tail0', 'hips', 0, base, -.17); if (beast === 'bear' || beast === 'hare') { k.add('tail0', 'orb', beast === 'hare' ? '#f3ece0' : fur, [0, 0, -.05], beast === 'hare' ? .2 : .16); return }
  for (const i of T4.slice(1)) k.bone('tail' + i, 'tail' + (i - 1), 0, 0, -.2)
  const w = beast === 'fox' ? [.09, .2, .26, .2] : beast === 'wolf' ? [.09, .16, .19, .13] : [.075, .07, .065, .06]; for (const i of T4) k.add('tail' + i, 'orb', i === 3 && beast === 'fox' ? pale : i === 3 && beast === 'lion' ? o.mane ?? '#9a4f2a' : i % 2 && o.stripe ? o.stripe : fur, [0, 0, -.1], [w[i], w[i], i === 3 && beast === 'lion' ? .2 : .3])
  if (beast === 'lion') k.add('tail3', 'orb', o.mane ?? '#9a4f2a', [0, 0, -.18], [.15, .15, .2])
}

const looks = {}
/**
 * @param {object} o hair, hairColor, coat, trim, trousers, eyes, outfit, weapon, scarf, cape, soft
 */
export function person(o) {
  const key = JSON.stringify({ ...o, build: undefined }) // kroppsbyggnaden är bara en skala, samma modell duger
  const model = looks[key] ??= (() => {
    const at = o.at ?? 1, k = new Kit(), skin = o.beast && o.full ? o.fur : o.skin ?? SKIN, { coat = '#2d4468', trim = at === 1 ? GOLD : LOOK[at].trim, trousers = '#3a3547', under = '#e6dcc8', outfit } = o, heavy = outfit === 'knight', S = heavy ? { ...hero, shoulder: .33, hipW: .14 } : hero
    skeleton(k, S)
    // bål: midja, bröst, krage
    k.add('hips', lathe([[0, -.12], [.15, -.1], [.185, 0], [.16, .16], [.145, .24]], 12), heavy ? STEEL : trousers, [0, 0, 0], [heavy ? 1.35 : 1.1, 1, heavy ? 1.1 : .86])
    k.add('chest', lathe([[.142, -.16], [.17, 0], [.215, .2], [.205, .3], [.11, .4], [.062, .44], [.06, .52]], 14), coat, [0, 0, 0], [heavy ? 1.42 : 1.12, 1, heavy ? 1.15 : .82])
    k.add('chest', 'cyl', skin, [0, .46, .01], [.13, .14, .13])
    k.add('hips', 'cyl', LEATHER, [0, .13, 0], [heavy ? .48 : .37, .075, heavy ? .4 : .29]).add('hips', 'box', trim, [0, .13, heavy ? .2 : .145], [.09, .085, .03])
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
      const sleeve = heavy ? STEEL : o.sleeve ?? coat
      k.add('arm' + n, limb(.088, .07, .37), sleeve, [0, 0, 0], heavy ? 1.35 : 1)
      k.add('fore' + n, limb(.07, .05, .33), heavy ? STEEL : o.bare ? skin : sleeve, [0, 0, 0], heavy ? 1.35 : 1)
      k.add('fore' + n, 'cyl', o.bracer ?? LEATHER, [0, -.2, 0], [.155, .2, .155]).add('fore' + n, 'cyl', trim, [0, -.1, 0], [.165, .03, .165])
      k.add('hand' + n, 'orb', heavy ? INK : o.glove ?? skin, [0, -.04, .01], heavy ? [.17, .18, .17] : [.115, .15, .13]).add('hand' + n, 'orb', heavy ? INK : o.glove ?? skin, [-s * .05, -.02, .05], [.05, .1, .06])
      k.add('leg' + n, limb(.112, .082, .45), heavy ? STEEL : trousers, [0, 0, 0], heavy ? 1.2 : 1)
      k.add('shin' + n, limb(.084, .06, .38), heavy ? STEEL : trousers, [0, 0, 0], heavy ? 1.2 : 1)
      k.add('shin' + n, limb(.098, .078, .27), heavy ? '#8a94a3' : o.boots ?? LEATHER, [0, -.12, 0]).add('shin' + n, 'cyl', trim, [0, -.13, 0], [.215, .04, .215])
      k.add('shin' + n, 'orb', heavy ? '#8a94a3' : o.boots ?? LEATHER, [0, -.425, .055], [.165, .13, .31])
      if (heavy) k.add('shin' + n, 'gem', trim, [0, .01, .1], [.17, .22, .1])
    }
    // kläder per yrke
    const skirt = (len, w, c, open) => { for (let i = 0; i < 9; i++) { const a = i / 9 * TAU + .35; if (open && Math.abs(a - PI * 2) < .5) continue; k.add('hips', lock(len, .24, .1, .22, 3), c, [sin(a) * .15, .1, cos(a) * .115], [1.05, 1, w], [PI - cos(a) * .17, 0, sin(a) * .17]) } }
    const plateC = at ? LOOK[at].metal : '#8a7f78'; if (outfit !== 'knight' && outfit !== 'guild' && outfit !== 'plain' && at > 2) { plate(plateC, k, 1, .82 + at * .03); if (outfit !== 'swordsman') plate(plateC, k, -1, .82 + at * .03) } if (at > 3 && outfit !== 'knight' && outfit !== 'plain') for (const n of 'RL') k.add('shin' + n, 'gem', plateC, [0, .01, .08], [.15, .2, .09])
    if (outfit === 'swordsman') { if (at) plate(at > 1 ? plateC : '#7f8a9c', k, -1, .95 + at * .02); skirt(.52, .8, coat, true); k.add('chest', 'box', LEATHER, [.02, .13, .165], [.06, .5, .03], [0, 0, .68]).add('chest', 'gem', '#7cc0dc', [0, .27, .19], [.09, .12, .05]).add('hips', 'box', LEATHER, [.2, .05, .03], [.07, .16, .15]) }
    if (outfit === 'knight') {
      const kp = at < 1 ? '#8f8078' : at > 3 ? LOOK[at].metal : STEEL; plate(kp, k, -1, 1.45 + at * .03); plate(kp, k, 1, 1.45 + at * .03); k.add('chest', 'gem', trim, [0, .16, .235], [.2, .3, .07]).add('chest', 'cyl', '#8a94a3', [0, .37, 0], [.38, .16, .34]).add('chest', 'box', trim, [0, .02, .2], [.42, .035, .05])
      for (let i = 0; i < 7; i++) { const a = i / 7 * TAU + .45; k.add('hips', 'box', i % 2 ? STEEL : '#8a94a3', [sin(a) * .23, -.06, cos(a) * .19], [.2, .3, .035], [-cos(a) * .22, a, 0]) }
      k.add('hips', lock(.62, .3, .05, .12, 3), coat, [0, .1, .19], 1, [PI - .08, 0, 0])
    }
    if (outfit === 'hunter') {
      skirt(.36, .9, coat, true); k.add('chest', lathe([[.27, .16], [.2, .32], [.12, .43]], 10), '#5b4a37', [0, 0, 0], [1.08, 1, .9]).add('chest', 'box', LEATHER, [0, .1, .16], [.055, .52, .03], [0, 0, -.7])
      k.add('chest', 'cyl', LEATHER, [-.1, .12, -.21], [.17, .58, .15], [.1, 0, .42]); for (let i = 0; i < 5; i++) k.add('chest', 'gem', ['#c5533f', '#e3d3b0'][i % 2], [-.24 + sin(i * 2) * .035, .45, -.23 + cos(i * 2) * .035], [.05, .18, .05], [.1, 0, .42])
      k.add('chest', lathe([[.17, .34], [.22, .43], [.16, .5]], 10), coat, [0, 0, -.05], 1)
    }
    if (outfit === 'mage') {
      skirt(.86, 1.1, coat); skirt(.8, 1.0, coat); k.add('hips', lock(.8, .2, .03, .12, 3), trim, [0, .12, .16], [1, 1, .5], [PI - .06, 0, 0]).add('chest', lathe([[.26, .2], [.2, .33], [.1, .45]], 12), trim, [0, 0, 0], [1.12, 1, .92]).add('chest', 'gem', '#8fd0ea', [0, .3, .2], [.09, .13, .06], [0, 0, 0], 1)
      for (const n of 'RL') k.add('fore' + n, lathe([[.07, 0], [.12, -.25], [.165, -.36]], 10), coat, [0, 0, 0], 1)
    }
    if (outfit === 'alchemist') {
      skirt(.72, .95, coat, true); k.add('chest', 'box', under, [0, .13, .15], [.2, .42, .05]).add('chest', 'box', LEATHER, [0, .1, .175], [.05, .56, .03], [0, 0, .7])
      for (let i = -2; i <= 2; i++) { const c = ['#9fd36a', '#e07a45', '#86c5df', '#c98bd1', '#e3c35a'][i + 2]; k.add('hips', lathe([[0, -.06], [.045, -.045], [.048, .01], [.018, .05], [.018, .09]], 8), c, [i * .075, .09, .175 - i * i * .012], 1, [0, 0, 0], .5) }
      k.add('hips', 'round', LEATHER, [.25, -.04, -.02], [.17, .24, .26]).add('hips', 'box', '#82573f', [.29, .03, -.02], [.12, .12, .28])
    }
    if (outfit === 'plain') { skirt(.44, .95, coat); k.add('chest', 'box', under, [0, .3, .14], [.13, .2, .06]).add('hips', 'round', LEATHER, [-.22, -.02, .02], [.14, .18, .18]) }
    if (o.apron) k.add('hips', lock(.66, .42, .03, .1, 3), o.apron, [0, .14, .17], 1, [PI - .05, 0, 0]).add('chest', 'box', o.apron, [0, .12, .165], [.26, .36, .03])
    if (o.beard) for (let i = -2; i <= 2; i++) k.add('head', lock(.24 - Math.abs(i) * .04, .13, .1), o.hairColor, [i * .07, .08, .22 - Math.abs(i) * .03], 1, [PI - .25, 0, i * .14])
    if (outfit === 'guild') { skirt(.62, 1, coat); k.add('chest', 'box', under, [0, .2, .15], [.17, .34, .05]).add('chest', 'gem', '#b8434a', [0, .36, .16], [.2, .1, .06]) }
    if (o.scarf) {
      k.add('chest', lathe([[.1, .36], [.19, .4], [.2, .47], [.12, .52]], 12), o.scarf, [0, 0, .015], [1, 1, .95]).bone('scarf0', 'chest', .1, .44, -.13)
      for (let i = 0; i < 5; i++) { if (i) k.bone('scarf' + i, 'scarf' + (i - 1), 0, -.2, 0); k.add('scarf' + i, 'box', i === 4 ? trim : o.scarf, [0, -.1, 0], [.15 - i * .008, .215, .03]).add('scarf' + i, 'box', o.scarf, [.1, -.08 - i * .02, -.03], [.1, .2, .025], [0, 0, .2]) }
    }
    if (o.cape) {
      const W = heavy ? .34 : .27
      const drape = (y0, y1, w0, w1) => { const p = [], t = []; for (let i = 0; i <= 6; i++) { const s = i / 6 * 2 - 1, z = -.05 * cos(s * 1.4) - (i % 2) * .025; p.push([s * w0, y0, z], [s * w1, y1, z * 1.3]); if (i) { const b = i * 2; t.push([b - 2, b - 1, b], [b, b - 1, b + 1]) } } return sheet(p, t) }
      k.add('cape', drape(0, -.52, W * .72, W * 1.05), o.cape).add('cape2', drape(0, -.52, W * 1.05, W * 1.3), o.cape).add('cape2', drape(-.47, -.52, W * 1.29, W * 1.31), trim)
    }
    // huvud
    const hy = .235
    k.add('head', headGeo, skin, [0, hy, 0], [.545, .575, .55])
    if (o.beast) beastly(k, o, hy)
    else for (const s of [-1, 1]) o.elf ? k.add('head', lock(.34, .1, .1, .5), skin, [s * .25, hy, -.01], 1, [-.2, 0, -s * 1.25]) : k.add('head', 'orb', skin, [s * .262, hy - .02, .0], [.06, .13, .1])
    if (o.helm) { k.add('head', headGeo, STEEL, [0, hy + .035, -.03], [.66, .66, .68]); k.add('head', 'box', INK, [0, hy + .02, .31], [.4, .055, .05]).add('head', 'box', trim, [0, hy + .1, .32], [.055, .42, .05]).add('head', 'cyl', '#8a94a3', [0, hy - .2, .02], [.5, .1, .5]); for (let i = 0; i < 6; i++) k.add('head', lock(.34 + i * .06, .13, -.55), o.plume ?? '#a93a3f', [0, hy + .33 - i * .03, .12 - i * .075], 1, [-.45 - i * .16, 0, 0]) }
    else hairdo(k, o.hair ?? 'messy', o.hairColor ?? INK, hy)
    if (o.crown) { k.add('head', 'cyl', '#ffcf4a', [0, hy + .27, -.02], [.46, .1, .46]); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; k.add('head', 'cone', '#ffcf4a', [sin(a) * .21, hy + .37, cos(a) * .21 - .02], [.09, .18, .05], [0, a, 0]); if (i % 2 === 0) k.add('head', 'gem', '#c8504a', [sin(a) * .235, hy + .28, cos(a) * .235 - .02], .06) } }
    if (outfit === 'mage' && o.hat !== false) { k.add('head', lathe([[.05, .02], [.52, -.03], [.54, 0], [.3, .06], [.2, .2], [.12, .42]], 16), coat, [0, hy + .2, -.03], 1, [-.16, 0, 0]).add('head', lock(.42, .28, -.7, 1), coat, [0, hy + .58, -.1], 1, [-.35, 0, .3]).add('head', 'cyl', trim, [0, hy + .3, -.05], [.55, .07, .55], [-.16, 0, 0]) }
    if (outfit === 'alchemist') for (const s of [-1, 1]) k.add('head', 'cyl', '#8a6a3c', [s * .115, hy + .2, .27], [.19, .08, .19], [PI / 2 - .5, 0, 0]).add('head', 'cyl', '#e3a23f', [s * .115, hy + .218, .305], [.14, .03, .14], [PI / 2 - .5, 0, 0], .8)
    if (o.glasses) for (const s of [-1, 1]) k.add('head', new T.TorusGeometry(.075, .009, 5, 16), GOLD, [s * .1, hy - .02, .285], 1, [0, s * .25, 0])
    if (o.weapon) weapons[o.weapon](k, o.weapon === 'bow' ? 'handL' : 'handR', LOOK[o.wt ?? 1], o.wt ?? 1)
    if (o.shield && o.shield !== 'none') {
      k.bone('shield', 'foreL', .06, -.24, .02)
      const w = o.shield === 'tower' ? 1 : .62, h = o.shield === 'tower' ? 1 : .55, c = o.shieldColor ?? coat
      const sh = (e, z) => sheet([[-.36 * w - e, .62 * h + e, z - .1], [0, .74 * h + e, z], [.36 * w + e, .62 * h + e, z - .1], [.38 * w + e, -.3 * h, z - .1], [0, -.82 * h - e, z - .02], [-.38 * w - e, -.3 * h, z - .1], [0, -.1, z + .06]], [[0, 6, 1], [1, 6, 2], [2, 6, 3], [3, 6, 4], [4, 6, 5], [5, 6, 0]])
      k.add('shield', sh(.05, .06), trim, [0, 0, 0], 1, [0, PI / 2, 0]).add('shield', sh(0, .1), c, [0, 0, 0], 1, [0, PI / 2, 0]).add('shield', 'gem', trim, [.19, 0, 0], [.08, .34, .24])
    }
    return k.bake(2.4)
  })()
  const rig = spawn(model); rig.headAt = new T.Vector3(0, .235, 0); rig.kind = 'human'; rig.height = 2.25; if (o.build) { rig.root.scale.set(o.build[0], o.build[1], o.build[0]); rig.height *= o.build[1] }
  if (o.weapon === 'bow') { // bågsträngen följer dragarhanden
    const g = new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute([0, .72, -.13, 0, 0, -.13, 0, -.72, -.13], 3))
    rig.cord = new T.Line(g, new T.LineBasicMaterial({ color: '#efe6d2' })); rig.cord.frustumCulled = false; rig.bones.wpn.add(rig.cord)
  }
  if (o.helm) rig.face = () => {}; else attachFace(rig, { iris: o.eyes ?? '#4f86b8', brow: o.hairColor ?? INK, soft: o.soft }, .55)
  return rig
}

// ---------- Orcher och gobliner ----------
export function brute(kind) {
  const model = looks[kind] ??= (() => {
    const k = new Kit(), gob = kind.startsWith('goblin') || kind === 'chief', boss = kind === 'general', chief = kind === 'chief'
    const skin = gob ? '#8ea347' : boss ? '#5c7a48' : '#6b8a4f', dark = gob ? '#75893b' : boss ? '#4b663f' : '#587544', hide = gob ? '#6d4a37' : '#6a4a41', iron = boss ? '#4a4652' : '#5b5d68', cloth = gob ? '#7f8f3a' : '#8c2f35'
    const S = gob ? { leg: .56, torso: .62, shoulder: .24, arm: .74, hipW: .13 } : { leg: .82, torso: 1.02, shoulder: .5, arm: 1.06, hipW: .21 }
    skeleton(k, S); const t = gob ? .62 : 1
    k.add('hips', lathe([[0, -.16], [.24, -.12], [.31, .02], [.3, .2], [.28, .3]], 12), hide, [0, 0, 0], [t * 1.15, t, t])
    k.add('chest', lathe([[.27, -.2], [.31, 0], [.42, .26], [.4, .42], [.22, .55], [.16, .6]], 13), skin, [0, 0, 0], [t * 1.22, t, t * .92])
    k.add('chest', 'orb', dark, [0, -.05 * t, .16 * t], [.52 * t, .42 * t, .4 * t])
    k.add('hips', 'cyl', LEATHER, [0, .16 * t, 0], [.68 * t, .13 * t, .6 * t]).add('hips', 'orb', boss || chief ? GOLD : '#d8ccb0', [0, .16 * t, .3 * t], [.2 * t, .2 * t, .12 * t])
    for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; k.add('hips', lock(.42 * t, .26 * t, .08, .25, 3), i % 2 ? hide : cloth, [sin(a) * .29 * t, .1 * t, cos(a) * .25 * t], 1, [PI - cos(a) * .16, 0, sin(a) * .16]) }
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
      k.add('arm' + n, 'orb', skin, [0, 0, 0], .36 * t).add('arm' + n, limb(.165 * t, .125 * t, S.arm * .5), skin).add('fore' + n, limb(.14 * t, .1 * t, S.arm * .46), skin).add('fore' + n, 'cyl', iron, [0, -S.arm * .28, 0], [.29 * t, .24 * t, .29 * t])
      k.add('hand' + n, 'round', dark, [0, -.05, 0], .25 * t)
      k.add('leg' + n, limb(.18 * t, .14 * t, S.leg * .5), hide).add('shin' + n, limb(.145 * t, .1 * t, S.leg * .4), skin).add('shin' + n, 'orb', LEATHER, [0, -S.leg * .45, .07 * t], [.27 * t, .2 * t, .46 * t]).add('shin' + n, 'cyl', LEATHER, [0, -S.leg * .32, 0], [.28 * t, .2 * t, .28 * t])
      if (!gob && (s < 0 || boss)) { k.add('arm' + n, 'orb', iron, [s * .04, .08, 0], [.5, .4, .5]); for (let i = 0; i < (boss ? 3 : 2); i++) k.add('arm' + n, 'cone', '#ddd2bd', [s * (.08 + i * .08), .3 - i * .09, 0], [.12, .36, .12], [0, 0, -s * (.25 + i * .4)]) }
    }
    // huvud: underbett, betar, öron
    const hy = gob ? .16 : .2, hs = gob ? .52 : .56
    k.add('head', headGeo, skin, [0, hy, .04], [hs * 1.04, hs * .98, hs]).add('head', 'orb', dark, [0, hy - .14, .13], gob ? [.3, .2, .3] : [.44, .27, .36])
    k.add('head', gob ? lock(.3, .13, -.4, 1) : 'round', gob ? skin : dark, [0, hy, gob ? .24 : .3], gob ? 1 : [.13, .12, .13], gob ? [PI / 2 + .3, 0, 0] : [0, 0, 0])
    for (const s of [-1, 1]) {
      k.add('head', lock(gob ? .5 : .28, gob ? .2 : .16, .1, .4), skin, [s * hs * .45, hy + .02, 0], 1, [-.25, 0, -s * 1.3])
      k.add('head', 'cone', '#e9dfc6', [s * .11, hy - (gob ? .08 : .05), gob ? .27 : .3], gob ? [.045, .12, .045] : [.075, .24, .075], [.12, 0, -s * .1])
    }
    if (gob) { k.add('head', lathe([[.33, -.02], [.3, .1], [.16, .3], [.02, .44]], 10), chief ? '#8a6a3c' : cloth, [0, hy + .1, -.04], 1, [-.3, 0, 0]); if (chief) for (let i = 0; i < 5; i++) k.add('head', 'cone', GOLD, [sin(i * 1.26) * .27, hy + .26, cos(i * 1.26) * .27 - .05], [.09, .22, .09]) }
    else if (boss) { k.add('head', headGeo, iron, [0, hy + .1, -.04], [.67, .56, .66]).add('head', 'box', GOLD, [0, hy + .1, .27], [.08, .3, .06]); for (const s of [-1, 1]) k.add('head', lock(.72, .2, -.5, 1), '#ddd2bd', [s * .28, hy + .18, 0], 1, [.1, 0, -s * 1.0]).add('chest', 'orb', '#7b6f6a', [s * .3, .5, -.12], [.5, .3, .5]); for (let i = 0; i < 5; i++) k.add('chest', 'ball', '#ddd2bd', [(i - 2) * .14, .4 - Math.abs(i - 2) * -.03, .36], .13) }
    else { k.add('head', 'orb', INK, [0, hy + .22, -.08], [.26, .2, .34]); for (let i = 0; i < 4; i++) k.add('head', lock(.3, .12, -.4), INK, [0, hy + .26 - i * .05, .02 - i * .1], 1, [-.5 - i * .3, 0, 0]); k.add('chest', 'box', LEATHER, [0, .15, .02], [.12, .95, .86], [0, 0, .75]) }
    if (boss || chief) { const w = t * .5, p = [], tr = []; for (let i = 0; i <= 6; i++) { const s = i / 6 * 2 - 1; p.push([s * w, 0, -.12], [s * w * 1.3, -.62 * t - (i % 2) * .1, -.2 - (i % 2) * .05]); if (i) { const b = i * 2; tr.push([b - 2, b - 1, b], [b, b - 1, b + 1]) } } k.add('cape', sheet(p, tr), cloth).add('cape2', sheet(p.map(([x, y, z]) => [x * 1.25, y, z]), tr), cloth) }
    const w = { orc: 'axe', orcspear: 'spear', general: 'greataxe', goblin: 'dagger', goblinthrower: 'flask', chief: 'axe' }[kind]
    weapons[w](k, 'handR', LOOK[1], 1)
    return k.bake(3)
  })()
  const rig = spawn(model), gob = kind.startsWith('goblin') || kind === 'chief'
  rig.headAt = new T.Vector3(0, gob ? .16 : .2, .045); rig.kind = 'brute'
  attachFace(rig, gob ? { iris: '#e8cf5a', brow: '#5b6b30', goblin: true } : { iris: kind === 'general' ? '#e2673f' : '#e0b94c', brow: '#3f5433', orc: true }, gob ? .53 : .57)
  const scale = { orc: 1.18, orcspear: 1.12, general: 2.05, goblin: 1.02, goblinthrower: .98, chief: 1.75 }[kind]
  rig.root.scale.setScalar(scale); rig.height = (gob ? 1.65 : 2.45) * scale; rig.scale = scale
  return rig
}

/** Runväktare: samma skelett som orcherna, byggd av sten som hålls ihop av en runa. */
export function golem() {
  const model = looks.golem ??= (() => {
    const k = new Kit(), a = '#77707f', b = '#615a6c', moss = '#76884f', rune = '#79c9c4'
    skeleton(k, { leg: .95, torso: 1.25, shoulder: .85, arm: 1.7, hipW: .34 })
    k.add('hips', 'round', b, [0, .05, 0], [1.0, .7, .8]).add('chest', 'ball', a, [0, .2, 0], [1.9, 1.5, 1.35], [.2, .4, 0]).add('chest', 'ball', b, [.35, .6, -.15], [1.2, .8, 1.0], [0, 1, .3]).add('chest', 'ball', moss, [-.35, .82, -.1], [1.1, .34, .9], [0, 0, .12])
    k.add('chest', 'gem', rune, [0, .3, .62], [.4, .62, .22], [0, 0, 0], 1); for (const s of [-1, 1]) k.add('chest', 'box', rune, [s * .38, .34, .56], [.3, .05, .1], [0, s * .5, s * .5], 1)
    k.add('head', 'ball', a, [0, .15, .12], [.85, .7, .75], [0, .5, 0]).add('head', 'box', b, [0, .3, .4], [.75, .18, .3], [.3, 0, 0]); for (const s of [-1, 1]) k.add('head', 'box', rune, [s * .17, .17, .5], [.19, .08, .06], [0, 0, s * .25], 1)
    k.add('head', 'cone', moss, [.1, .5, 0], [.5, .25, .5])
    for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
      k.add('arm' + n, 'ball', a, [s * .1, .05, 0], [.95, .85, .9], [s, 0, .4]).add('arm' + n, 'ball', b, [0, -.5, 0], [.55, .8, .6]).add('arm' + n, 'gem', rune, [s * .4, .3, .1], [.16, .34, .16], [0, 0, -s * .4], 1)
      k.add('fore' + n, 'ball', a, [0, -.38, 0], [.75, 1.0, .75], [0, s, 0]).add('fore' + n, 'box', rune, [0, -.35, .36], [.07, .42, .05], [0, 0, 0], 1).add('hand' + n, 'ball', b, [0, -.12, .05], [.85, .75, .85], [.4, 0, 0])
      k.add('leg' + n, 'ball', a, [0, -.25, 0], [.62, .75, .65]).add('shin' + n, 'ball', b, [0, -.32, .06], [.75, .6, .9])
    }
    return k.bake(3)
  })()
  const rig = spawn(model); rig.kind = 'brute'; rig.height = 3.1; rig.face = null; return rig
}
