/**
 * Huvud och ansikte. Skallen har käke, haka, kindben och näsa. Ansiktet målas i
 * hög upplösning och ligger som en hinna på samma yta, sett rakt framifrån, så
 * att ögonen aldrig dras ut på kinderna.
 */
import * as T from 'three'
import { ramp, paint } from '../gfx/toon.js'
import { ease } from './body.js'
import { sin, cos, PI, TAU, abs, max, sqrt } from '../core/math.js'

export const HEAD = { x: .137, y: .172, z: .15, up: .166 }
/** Miner: 0 öppen, 1 blink, 2 arg, 3 smärta, 4 glad, 5 pratar, 6 orolig, 7 skeptisk. */
export const MOOD = { calm: 0, shut: 1, angry: 2, pain: 3, glad: 4, talk: 5, worried: 6, doubt: 7 }

/** En punkt på skallen: a runt om (0 fram), y från hakan -1 till hjässan 1. Svaret är i meter från huvudets mitt. */
export function skull(a, y, kind = 'f', out = 0) {
  const f = kind === 'f', o = kind === 'orc' || kind === 'hag', s = sin(a), c = cos(a), ring = sqrt(max(0, 1 - Math.abs(y) ** (y < 0 ? 2.5 : 2.15)))
  const t = max(0, (-.12 - y) / .88), jaw = f ? 1 - .45 * t ** 1.45 : o ? 1 - .2 * t ** 2 : 1 - .32 * t ** 1.8
  let x = s * ring * jaw, z = c * ring
  if (c < 0 && y < -.05) z *= 1 - .62 * ease(-.05, -.85, y) // nacken går in ovanför halsen
  if (c > 0) { z *= 1 - (f ? .1 : .05) * t; z += .05 * ease(.0, -.35, y) * (1 - ease(-.6, -.95, y)) * c ** 3 } z += (f ? .3 : o ? .42 : .36) * t ** 1.6 * (1 - ring * .4)
  x *= 1 + .035 * Math.exp(-(((y + .36) / .18) ** 2)) * ease(.2, .9, abs(s)) // kindben
  if (c > .8) { const nose = o ? .1 : f ? .062 : .082, w = o ? .02 : .011; z += nose * Math.exp(-((x / (w * 11)) ** 2)) * (y > -.47 ? Math.exp(-(((y + .47) / .17) ** 2)) : Math.exp(-(((y + .47) / .05) ** 2))); z -= .02 * Math.exp(-(((y + .2) / .11) ** 2)) * Math.exp(-(((abs(x) - .42) / .22) ** 2)) }
  const w = o ? 1.06 : 1; return [x * HEAD.x * w + s * out, y * HEAD.y + (y > .5 ? out * (y - .5) * 1.6 : 0), z * HEAD.z * (o ? 1.04 : 1) + c * out]
}
const geos = {}
/** Hela huvudet, och hinnan som ansiktet målas på. */
export function headGeo(kind) {
  return geos[kind] ??= (() => {
    const make = (cols, rows, at, uv) => { const g = new T.BufferGeometry(), P = [], U = [], I = []; for (let i = 0; i <= rows; i++) for (let j = 0; j <= cols; j++) { const p = at(i / rows, j / cols); P.push(...p); if (uv) U.push(...uv(p)); if (i && j) { const a = (i - 1) * (cols + 1) + j - 1, b = a + 1, c = a + cols + 1, d = c + 1; I.push(a, c, b, b, c, d) } } g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); if (uv) g.setAttribute('uv', new T.Float32BufferAttribute(U, 2)); g.setIndex(I); g.computeVertexNormals()
      // lugna normaler: skuggan ska ligga som i en tecknad bild, inte följa varje buckla
      const N = g.attributes.normal, v = new T.Vector3(), q = new T.Vector3(); for (let i = 0; i < N.count; i++) { q.set(P[i * 3] / HEAD.x, P[i * 3 + 1] / HEAD.y * .16, P[i * 3 + 2] / HEAD.z).normalize(); v.fromBufferAttribute(N, i).lerp(q, .84).normalize(); N.setXYZ(i, v.x, v.y, v.z) } return g }
    const yOf = t => cos(t * PI)
    return { head: make(38, 26, (t, u) => skull((u - .5) * TAU + PI, yOf(t), kind)), face: make(26, 26, (t, u) => skull((u - .5) * 2.7, .5 - 1.44 * t, kind, .0012), ([x, y]) => [x / (HEAD.x * 2.1) + .5, (y + HEAD.y * .2) / (HEAD.x * 2.1) + .5]) }
  })()
}

const shade = (hex, k) => '#' + new T.Color(hex).multiplyScalar(k).getHexString(), mix = (a, b, t) => '#' + new T.Color(a).lerp(new T.Color(b), t).getHexString()
const INK = '#221a2b', faces = {}
/** Åtta miner sida vid sida. fine = dubbel upplösning för hjälten och den man pratar med. */
function faceTexture({ iris = '#4f86b8', brow = INK, skin = '#f2c7a0', kind = 'f', makeup, scar, fine }) {
  const S = fine ? 512 : 256
  return faces[[iris, brow, skin, kind, makeup, scar, S]] ??= (() => {
    const c = document.createElement('canvas'); c.width = S * 4; c.height = S * 2; const g = c.getContext('2d'); g.lineCap = g.lineJoin = 'round'
    const f = kind === 'f', hag = kind === 'hag', low = mix(skin, '#8a3a3a', .46), warm = mix(skin, '#f0605f', .55), lash = mix(brow, INK, .8)
    const line = (w, col, fn) => { g.lineWidth = w; g.strokeStyle = col; g.beginPath(); fn(); g.stroke() }, fill = (col, fn) => { g.fillStyle = col; g.beginPath(); fn(); g.fill() }
    for (let e = 0; e < 8; e++) {
      g.save(); g.beginPath(); g.rect(e % 4 * S, (e >> 2) * S, S, S); g.clip(); g.translate((e % 4 + .5) * S, ((e >> 2) + .5) * S); g.scale(S / 512, S / 512)
      for (const s of [-1, 1]) {
        // rodnad med några snabba streck
        const k = f ? 1 : .45, b = g.createRadialGradient(s * 128, 82, 4, s * 128, 82, 62); b.addColorStop(0, warm + (e === 4 ? '99' : f ? '5c' : '2a')); b.addColorStop(1, warm + '00'); g.fillStyle = b; g.fillRect(s * 128 - 64, 18, 128, 128)
        if (f && !hag) for (let i = 0; i < 3; i++) line(2, warm + '77', () => { g.moveTo(s * (118 + i * 10) - 3, 88); g.lineTo(s * (118 + i * 10) + 4, 77) }); void k
        g.save(); g.scale(s, 1); g.translate(f ? 96 : 92, f ? 8 : 6)
        eye(e, s); g.restore()
      }
      nose(); mouth(e); if (scar) { line(5, mix(skin, '#7a2f35', .55), () => { g.moveTo(52, -72); g.quadraticCurveTo(82, 0, 74, 86) }); line(2, mix(skin, '#fff', .3), () => { g.moveTo(56, -70); g.quadraticCurveTo(86, 0, 78, 84) }) } if (hag) wrinkles()
      g.restore()
    }
    function eye(e, s) {
      const fine_ = mix(lash, skin, .25)
      if (e === 1) { line(f ? 7 : 6.5, lash, () => { g.moveTo(-46, 18); g.quadraticCurveTo(2, f ? 42 : 32, 50, 10) }); if (f) line(4, lash, () => { g.moveTo(44, 14); g.quadraticCurveTo(54, 14, 62, 9) }); line(2.4, low + 'aa', () => { g.moveTo(-34, -8); g.quadraticCurveTo(4, -20, 44, -6) }); brows(e, s); return }
      if (e === 4) { line(f ? 8 : 7.5, lash, () => { g.moveTo(-46, 22); g.quadraticCurveTo(2, -38, 50, 18) }); if (f) line(4, lash, () => { g.moveTo(46, 13); g.quadraticCurveTo(56, 14, 64, 8) }); brows(e, s); return }
      if (e === 3) { line(8, lash, () => { g.moveTo(-40, -16); g.lineTo(26, 8); g.lineTo(-40, 32) }); brows(e, s); return }
      const drop = e === 2 ? (f ? 12 : 8) : e === 7 ? (f ? 22 : 13) : 0, H = f ? 54 : hag ? 24 : 34, W = f ? 54 : 48, bot = f ? 46 : hag ? 18 : 28, inn = e === 2 ? 10 : 0
      const lid = () => { g.moveTo(-W, 14 + inn * .6); g.bezierCurveTo(-W * .7, -H * .86 + drop + inn, W * .22, -H - 14 + drop, W, -10 + drop * .6) }
      g.save(); g.beginPath(); lid(); g.bezierCurveTo(W * .96, bot * .55, W * .5, bot, 0, bot); g.bezierCurveTo(-W * .46, bot, -W * .84, bot * .72, -W, 14 + inn * .6); g.closePath(); const Wh = g.createLinearGradient(0, -H, 0, bot); Wh.addColorStop(0, hag ? '#d9caa0' : '#cfc3d6'); Wh.addColorStop(.42, hag ? '#efe2b8' : '#fffdfb'); Wh.addColorStop(1, hag ? '#efe2b8' : '#fffdfb'); g.fillStyle = Wh; g.fill(); g.clip()
      // iris: färgad kant, djup upptill och ljus som samlas nedtill, facetter runt pupillen och två runda glansdagrar
      const rx = f ? 36 : hag ? 13 : 26, ry = f ? 47 : hag ? 15 : 32, ix = 2, iy = f ? 1 : 0, hot = mix(shade(iris, 1.55), '#ffd9f2', .28), G = g.createLinearGradient(0, iy - ry, 0, iy + ry); G.addColorStop(0, shade(iris, .2)); G.addColorStop(.34, shade(iris, .5)); G.addColorStop(.62, iris); G.addColorStop(1, hot)
      fill(shade(iris, .2), () => g.ellipse(ix, iy, rx + 1, ry + 1, 0, 0, TAU)); fill(G, () => g.ellipse(ix, iy, rx - 2.6, ry - 2.6, 0, 0, TAU))
      if (!hag) { g.save(); g.beginPath(); g.ellipse(ix, iy, rx - 3, ry - 3, 0, 0, TAU); g.clip(); fill(hot + '66', () => g.ellipse(ix, iy + ry * .74, rx * .86, ry * .46, 0, 0, TAU)); for (let i = 0; i < 13; i++) { const a = PI * (.06 + i / 12 * .88), q = i % 2 ? .78 : .9; line(f ? 2.2 : 1.7, mix(iris, '#ffffff', .55) + '77', () => { g.moveTo(ix + cos(a) * rx * .5, iy + sin(a) * ry * .5); g.lineTo(ix + cos(a) * rx * q, iy + sin(a) * ry * q) }) } line(2.2, shade(iris, .42) + 'aa', () => g.ellipse(ix, iy, rx * .62, ry * .64, 0, .2, PI - .2)); g.restore() }
      if (hag) fill(INK, () => g.ellipse(ix, iy, 3.5, ry * .8, 0, 0, TAU)); else { const P = g.createLinearGradient(0, iy - ry * .5, 0, iy + ry * .5); P.addColorStop(0, shade(iris, .06)); P.addColorStop(1, shade(iris, .22)); fill(P, () => g.ellipse(ix, iy + 1, rx * .37, ry * .42, 0, 0, TAU)) }
      { const Sh = g.createLinearGradient(0, -H - 14 + drop, 0, -H + 34 + drop); Sh.addColorStop(0, shade(iris, .1) + 'cc'); Sh.addColorStop(1, shade(iris, .1) + '00'); g.fillStyle = Sh; g.fillRect(-W, -H - 24, W * 2, 60 + drop) } // lockets skugga
      fill('#ffffff', () => g.ellipse(ix - s * rx * .36, iy - ry * .34 + drop * .5, rx * .3, ry * .25, -.35 * s, 0, TAU)); fill('#ffffffee', () => g.ellipse(ix + s * rx * .42, iy + ry * .4, rx * .16, ry * .14, 0, 0, TAU)); if (f) fill('#ffffffbb', () => g.arc(ix - s * rx * .1, iy - ry * .66 + drop * .5, 3.4, 0, TAU))
      g.restore()
      // övre fransraden är en enda mjuk form: hårfin vid näsan, fyllig utåt och avslutad i en liten svepande spets
      fill(lash, () => { lid(); if (f) { g.bezierCurveTo(W + 5, -13 + drop * .6, W + 11, -16 + drop * .5, W + 16, -23 + drop * .5); g.bezierCurveTo(W + 13, -8 + drop * .5, W + 6, -1 + drop * .6, W - 1, 0 + drop * .6); g.bezierCurveTo(W * .3, -H + 1 + drop, -W * .56, -H * .62 + drop + inn, -W, 16 + inn * .6) } else { g.lineTo(W + 5, -8 + drop * .6); g.bezierCurveTo(W * .3, -H - 1 + drop, -W * .54, -H * .64 + drop + inn, -W, 16 + inn * .6) } })
      if (f) { fill(lash, () => { g.moveTo(W - 24, -36 + drop * .7); g.quadraticCurveTo(W - 10, -40 + drop * .6, W - 1, -48 + drop * .5); g.quadraticCurveTo(W - 5, -34 + drop * .6, W - 12, -24 + drop * .6) }); line(2.6, fine_, () => { g.moveTo(-2, bot + .5); g.quadraticCurveTo(W * .6, bot, W * .9, bot * .42) }); line(2.2, fine_, () => { g.moveTo(W * .74, bot * .74); g.quadraticCurveTo(W * .84, bot * .86, W * .94, bot * .86) }) } else line(2.4, fine_ + 'bb', () => { g.moveTo(0, bot + 1); g.quadraticCurveTo(W * .5, bot, W * .8, bot * .46) })
      line(2.2, low, () => { g.moveTo(-W * .5, -H * .86 + drop * .7); g.quadraticCurveTo(W * .16, -H - 25 + drop * .6, W * .86, -H * .62 + drop * .4) }) // vecket ovanför
      if (makeup) { g.globalAlpha = .45; line(9, makeup, () => { g.moveTo(-W * .3, -H - 5 + drop * .6); g.quadraticCurveTo(W * .3, -H - 17 + drop * .6, W + 4, -34 + drop * .5) }); g.globalAlpha = 1 }
      brows(e, s)
    }
    function brows(e, s) { // [inre x, inre y, mitt y, yttre y]
      const up = f ? -82 : -52, [a, m, o] = e === 2 ? [up + 30, up + 8, up - 8] : e === 3 || e === 6 ? [up - 20, up - 6, up + 16] : e === 4 ? [up - 4, up - 20, up - 2] : e === 7 ? s > 0 ? [up - 8, up - 26, up - 10] : [up + 18, up + 12, up + 10] : [up + 6, up - (f ? 10 : 5), up + (f ? 6 : 2)], w = f ? 5.5 : hag ? 17 : 11
      fill(hag ? brow : mix(brow, skin, f ? .28 : .14), () => { g.moveTo(-46, a - w * .5); g.quadraticCurveTo(12, m - w * .6, 56, o); g.quadraticCurveTo(10, m + w * .7, -46, a + w * .5) })
    }
    function nose() {
      if (hag) { line(6, low, () => { g.moveTo(-26, 96); g.quadraticCurveTo(-34, 112, -16, 116); g.moveTo(26, 96); g.quadraticCurveTo(34, 112, 16, 116) }); return }
      if (f) { line(3.2, low, () => { g.moveTo(-4, 97); g.quadraticCurveTo(2, 100, 8, 96) }); fill('#ffffff88', () => g.ellipse(-2, 78, 3, 5, 0, 0, TAU)) } else { line(3, low + 'cc', () => { g.moveTo(13, 62); g.quadraticCurveTo(17, 78, 19, 90); g.quadraticCurveTo(16, 99, 3, 101) }); fill(low + '2e', () => { g.moveTo(9, 34); g.lineTo(20, 92); g.lineTo(5, 95) }) }
    }
    function mouth(e) {
      const y = f ? 142 : 146, dark = '#6a2630', lip = f ? mix(warm, '#d0405a', makeup ? .6 : .22) : low, w = f ? 25 : hag ? 58 : 33
      if (hag && e !== 5) { line(7, dark, () => { g.moveTo(-w, y + 6); g.quadraticCurveTo(0, y - (e === 4 ? -22 : 10), w, y + 6) }); return }
      if (e === 2 || e === 3) { fill(dark, () => { g.moveTo(-w, y - 9); g.quadraticCurveTo(0, y - 18, w, y - 9); g.quadraticCurveTo(w * .8, y + 18, 0, y + 18); g.quadraticCurveTo(-w * .8, y + 18, -w, y - 9) }); fill('#fff', () => { g.moveTo(-w * .8, y - 9); g.quadraticCurveTo(0, y - 16, w * .8, y - 9); g.lineTo(w * .7, y - 2); g.lineTo(-w * .7, y - 2) }) }
      else if (e === 4) { fill(dark, () => { g.moveTo(-w - 4, y - 11); g.quadraticCurveTo(0, y + 2, w + 4, y - 11); g.quadraticCurveTo(w * .7, y + 25, 0, y + 25); g.quadraticCurveTo(-w * .7, y + 25, -w - 4, y - 11) }); fill('#e58a8c', () => g.ellipse(0, y + 17, w * .5, 7, 0, 0, TAU)); fill('#fff', () => { g.moveTo(-w * .85, y - 8); g.quadraticCurveTo(0, y + 3, w * .85, y - 8); g.quadraticCurveTo(0, y + 10, -w * .85, y - 8) }) }
      else if (e === 5) { fill(dark, () => g.ellipse(0, y, w * .62, 13, 0, 0, TAU)); fill('#e58a8c', () => g.ellipse(0, y + 7, w * .38, 5, 0, 0, TAU)) }
      else { const q = e === 6 ? -7 : e === 7 ? -1 : 6; if (f) { fill(lip, () => { g.moveTo(-w * .82, y); g.quadraticCurveTo(-w * .3, y - 7, 0, y - 3); g.quadraticCurveTo(w * .3, y - 7, w * .82, y); g.quadraticCurveTo(0, y + 15, -w * .82, y) }); fill('#ffffff66', () => g.ellipse(-3, y + 7, 7, 2, 0, 0, TAU)) } line(f ? 4 : 5, dark, () => { g.moveTo(-w, y - (e === 7 ? -3 : q * .5)); g.quadraticCurveTo(0, y + q, w, y - (e === 7 ? 7 : q * .5)) }); if (!f) line(3, low, () => { g.moveTo(-10, y + 20); g.quadraticCurveTo(0, y + 24, 10, y + 20) }) }
    }
    function wrinkles() { for (const s of [-1, 1]) { line(4, low, () => { g.moveTo(s * 44, 96); g.quadraticCurveTo(s * 74, 130, s * 66, 160) }); line(4, low, () => { g.moveTo(s * 70, 42); g.quadraticCurveTo(s * 100, 56, s * 134, 40) }) } for (let i = 0; i < 3; i++) line(4, low + 'aa', () => { g.moveTo(-60, -96 - i * 16); g.quadraticCurveTo(0, -86 - i * 16, 60, -96 - i * 16) }); for (const [x, y] of [[96, 118], [-60, 116], [30, -76]]) { fill(mix(skin, '#5a3a2a', .5), () => g.arc(x, y, 8, 0, TAU)); fill(mix(skin, '#fff', .3), () => g.arc(x - 2, y - 3, 3, 0, TAU)) } }
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.repeat.set(.25, .5); t.anisotropy = 4; return t
  })()
}
/** Sätter ansiktet på huvudet. rig.face(i) byter min. */
export function attachFace(rig, look, size = 1) {
  const map = faceTexture(look).clone(); map.needsUpdate = true; const m = new T.Mesh(headGeo(look.kind).face, paint(new T.MeshToonMaterial({ map, gradientMap: ramp, transparent: true, alphaTest: .04, polygonOffset: true, polygonOffsetFactor: -2 })))
  Array.isArray(size) ? m.scale.set(...size) : m.scale.setScalar(size); m.position.copy(rig.headAt); m.receiveShadow = true; m.renderOrder = 1; rig.bones.head.add(m); rig.mask = m; rig.face = i => { map.offset.set(i % 4 * .25, i < 4 ? .5 : 0) }; rig.face(0)
}
