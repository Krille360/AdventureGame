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
  const t = max(0, (-.12 - y) / .88), jaw = f ? 1 - .5 * t ** 1.25 : o ? 1 - .2 * t ** 2 : 1 - .32 * t ** 1.8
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
    const f = kind === 'f', hag = kind === 'hag', low = mix(skin, '#8a2f3a', .42), warm = mix(skin, '#e0565a', .5), lash = mix(brow, INK, .8)
    const line = (w, col, fn) => { g.lineWidth = w; g.strokeStyle = col; g.beginPath(); fn(); g.stroke() }, fill = (col, fn) => { g.fillStyle = col; g.beginPath(); fn(); g.fill() }
    for (let e = 0; e < 8; e++) {
      g.save(); g.beginPath(); g.rect(e % 4 * S, (e >> 2) * S, S, S); g.clip(); g.translate((e % 4 + .5) * S, ((e >> 2) + .5) * S); g.scale(S / 512, S / 512)
      for (const s of [-1, 1]) {
        // rodnad med några snabba streck
        const k = f ? 1 : .45, b = g.createRadialGradient(s * 142, 74, 4, s * 142, 74, 56); b.addColorStop(0, warm + (e === 4 ? 'aa' : f ? '66' : '33')); b.addColorStop(1, warm + '00'); g.fillStyle = b; g.fillRect(s * 142 - 60, 14, 120, 120)
        if (f && !hag) for (let i = 0; i < 3; i++) line(2.6, warm + 'aa', () => { g.moveTo(s * (130 + i * 11) - 4, 82); g.lineTo(s * (130 + i * 11) + 4, 68) }); void k
        g.save(); g.scale(s, 1); g.translate(f ? 96 : 92, f ? 8 : 6)
        eye(e, s); g.restore()
      }
      nose(); mouth(e); if (scar) { line(5, mix(skin, '#7a2f35', .55), () => { g.moveTo(52, -72); g.quadraticCurveTo(82, 0, 74, 86) }); line(2, mix(skin, '#fff', .3), () => { g.moveTo(56, -70); g.quadraticCurveTo(86, 0, 78, 84) }) } if (hag) wrinkles()
      g.restore()
    }
    function eye(e, s) {
      if (e === 1) { line(f ? 9 : 8, lash, () => { g.moveTo(-46, 16); g.quadraticCurveTo(2, f ? 42 : 30, 50, 8) }); if (f) { line(5, lash, () => { g.moveTo(44, 12); g.lineTo(64, 14) }); line(4, lash, () => { g.moveTo(34, 20); g.lineTo(50, 30) }) } brows(e, s); return }
      if (e === 4) { line(f ? 10 : 9, lash, () => { g.moveTo(-46, 22); g.quadraticCurveTo(2, -40, 50, 18) }); if (f) line(5, lash, () => { g.moveTo(46, 12); g.lineTo(64, 4) }); brows(e, s); return }
      if (e === 3) { line(9, lash, () => { g.moveTo(-40, -16); g.lineTo(26, 8); g.lineTo(-40, 32) }); brows(e, s); return }
      const drop = e === 2 ? (f ? 12 : 8) : e === 7 ? (f ? 22 : 13) : 0, H = f ? 50 : hag ? 24 : 31, W = f ? 52 : 47, bot = f ? 43 : hag ? 18 : 25, inn = e === 2 ? 10 : 0
      const lid = () => { g.moveTo(-W, 12 + inn * .6); g.bezierCurveTo(-W * .62, -H * .9 + drop + inn, W * .3, -H - 10 + drop, W, -12 + drop * .6) }
      g.save(); g.beginPath(); lid(); g.bezierCurveTo(W * .94, bot * .5, W * .5, bot, 0, bot); g.bezierCurveTo(-W * .42, bot, -W * .82, bot * .7, -W, 12 + inn * .6); g.closePath(); g.fillStyle = hag ? '#efe2b8' : '#fdf9f4'; g.fill(); g.clip()
      // iris: mörk ring, färg som lyser nedtill, stråk, pupill och stjärnljus
      const rx = f ? 32 : hag ? 13 : 23, ry = f ? 43 : hag ? 15 : 28, ix = 3, iy = f ? 0 : -1, G = g.createLinearGradient(0, iy - ry, 0, iy + ry); G.addColorStop(0, shade(iris, .18)); G.addColorStop(.42, shade(iris, .75)); G.addColorStop(.75, iris); G.addColorStop(1, shade(iris, 1.8))
      fill(shade(iris, .13), () => g.ellipse(ix, iy, rx + 2, ry + 2, 0, 0, TAU)); fill(G, () => g.ellipse(ix, iy, rx - 2, ry - 2, 0, 0, TAU))
      for (let i = 0; i < 9; i++) { const a = PI * (.12 + i / 8 * .76); line(f ? 2.6 : 2, shade(iris, 2.2) + '66', () => { g.moveTo(ix + cos(a) * rx * .46, iy + sin(a) * ry * .46); g.lineTo(ix + cos(a) * rx * .84, iy + sin(a) * ry * .86) }) }
      if (hag) fill(INK, () => g.ellipse(ix, iy, 3.5, ry * .8, 0, 0, TAU)); else fill(shade(iris, .07), () => g.ellipse(ix, iy + 1, rx * .36, ry * .42, 0, 0, TAU))
      if (f) fill(shade(iris, 3) + '55', () => g.ellipse(ix, iy + ry * .62, rx * .6, ry * .22, 0, 0, TAU))
      g.fillStyle = shade(iris, .1) + '77'; g.fillRect(-W, -H - 24, W * 2, 34 + drop) // lockets skugga
      fill('#ffffff', () => g.ellipse(ix - s * rx * .36, iy - ry * .34 + drop * .5, rx * .32, ry * .27, -.3 * s, 0, TAU)); fill('#ffffffee', () => g.ellipse(ix + s * rx * .4, iy + ry * .36, rx * .15, ry * .13, 0, 0, TAU)); if (f) fill('#ffffffcc', () => g.arc(ix + s * rx * .1, iy + ry * .62, 3, 0, TAU))
      g.restore()
      // övre fransraden: tunn vid näsan, tjock utåt, med spets
      fill(lash, () => { lid(); if (f) { g.lineTo(W + 17, -28 + drop * .5); g.quadraticCurveTo(W + 5, -19 + drop * .5, W + 2, -4 + drop * .6); g.bezierCurveTo(W * .35, -H + 9 + drop, -W * .5, -H * .62 + drop + inn, -W, 14 + inn * .6) } else { g.lineTo(W + 5, -7 + drop * .6); g.bezierCurveTo(W * .3, -H + 1 + drop, -W * .5, -H * .62 + drop + inn, -W, 15 + inn * .6) } })
      if (f) { for (const [x, y, u, v] of [[W - 12, -30, W + 2, -46], [W - 26, -39, W - 16, -56]]) line(5, lash, () => { g.moveTo(x, y + drop * .6); g.lineTo(u, v + drop * .5) }); line(4, lash, () => { g.moveTo(8, bot + 1); g.quadraticCurveTo(W * .66, bot - 2, W * .9, bot * .35) }); line(3, lash, () => { g.moveTo(W * .72, bot * .72); g.lineTo(W * .86, bot * .98) }) } else line(3.2, lash + 'cc', () => { g.moveTo(-6, bot + 1); g.quadraticCurveTo(W * .5, bot, W * .8, bot * .4) })
      line(3, low, () => { g.moveTo(-W * .66, -H * .78 + drop * .7); g.quadraticCurveTo(W * .1, -H - 24 + drop * .6, W * .86, -H * .62 + drop * .4) }) // vecket ovanför
      if (makeup) { g.globalAlpha = .55; line(9, makeup, () => { g.moveTo(-W * .3, -H - 4 + drop * .6); g.quadraticCurveTo(W * .3, -H - 14 + drop * .6, W + 4, -32 + drop * .5) }); g.globalAlpha = 1 }
      if (!f) line(2.6, low + 'aa', () => { g.moveTo(-W * .5, bot + 13); g.quadraticCurveTo(-4, bot + 19, W * .3, bot + 14) }); brows(e, s)
    }
    function brows(e, s) { // [inre x, inre y, mitt y, yttre y]
      const up = f ? -82 : -52, [a, m, o] = e === 2 ? [up + 30, up + 8, up - 8] : e === 3 || e === 6 ? [up - 20, up - 6, up + 16] : e === 4 ? [up - 4, up - 20, up - 2] : e === 7 ? s > 0 ? [up - 8, up - 26, up - 10] : [up + 18, up + 12, up + 10] : [up + 6, up - (f ? 10 : 5), up + (f ? 6 : 2)], w = f ? 7 : hag ? 17 : 13
      fill(brow, () => { g.moveTo(-46, a - w * .5); g.quadraticCurveTo(12, m - w * .6, 56, o); g.quadraticCurveTo(10, m + w * .7, -46, a + w * .5) })
    }
    function nose() {
      if (hag) { line(6, low, () => { g.moveTo(-26, 96); g.quadraticCurveTo(-34, 112, -16, 116); g.moveTo(26, 96); g.quadraticCurveTo(34, 112, 16, 116) }); return }
      if (f) { fill(low + '99', () => g.ellipse(3, 96, 9, 3.6, .1, 0, TAU)); fill('#ffffff77', () => g.ellipse(-2, 76, 3.4, 6, 0, 0, TAU)) } else { line(4.4, low, () => { g.moveTo(10, 30); g.quadraticCurveTo(17, 66, 21, 90); g.quadraticCurveTo(18, 100, 2, 102) }); fill(low + '44', () => { g.moveTo(10, 40); g.lineTo(22, 92); g.lineTo(6, 94) }) }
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
