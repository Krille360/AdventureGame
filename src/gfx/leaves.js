/** Lövkronor och stammar som delas av skogen och städernas stora träd. */
import * as T from 'three'
import { rng, sin, cos, PI, TAU } from '../core/math.js'

export function leafTexture(kind) {
  const c = document.createElement('canvas'); c.width = c.height = 128
  const g = c.getContext('2d'), r = rng(kind === 'pine' ? 5 : 31)
  for (let i = 0; i < (kind === 'pine' ? 34 : 26); i++) {
    const a = r() * TAU, d = Math.sqrt(r()) * 42, x = 64 + cos(a) * d, y = 64 + sin(a) * d
    g.save(); g.translate(x, y); g.rotate(kind === 'pine' ? PI / 2 + (r() - .5) * .9 : a + (r() - .5))
    const v = 205 + r() * 50; g.fillStyle = `rgb(${v},${v},${v})`
    g.beginPath(); kind === 'pine' ? g.ellipse(0, 0, 19, 3.6, 0, 0, TAU) : g.ellipse(0, 0, 15, 8, 0, 0, TAU); g.fill(); g.restore()
  }
  const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; return t
}

/** Lövkrona av många små kort med klotnormaler, så att ljuset faller mjukt över hela kronan. */
export function crown(lobes, cards, size, pine) {
  const pos = [], nor = [], uv = [], color = [], idx = [], r = rng(99), v = new T.Vector3(), n = new T.Vector3(), a = new T.Vector3(), b = new T.Vector3()
  const total = lobes.reduce((k, l) => k + l[3] ** 2, 0)
  for (const [x, y, z, rad] of lobes) {
    for (let i = 0, N = Math.round(cards * rad * rad / total); i < N; i++) {
      const t = (i + .5) / N, ph = Math.acos(1 - 2 * t), th = i * 2.39996
      n.set(sin(ph) * cos(th), cos(ph), sin(ph) * sin(th))
      if (pine) n.y = n.y * .55 - .1
      v.set(x + n.x * rad, y + n.y * rad * (pine ? .7 : .86), z + n.z * rad)
      a.set(r() - .5, r() - .5, r() - .5).cross(n).normalize(); b.crossVectors(n, a)
      const w = size * (.8 + r() * .5), base = pos.length / 3
      const out = v.clone().sub(new T.Vector3(0, lobes[0][1] * .8, 0)).normalize().lerp(n, .55).normalize()
      for (const [i2, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
        pos.push(v.x + a.x * i2 * w + b.x * j * w, v.y + a.y * i2 * w + b.y * j * w, v.z + a.z * i2 * w + b.z * j * w)
        nor.push(out.x, out.y, out.z); uv.push((i2 + 1) / 2, (j + 1) / 2)
        const k = .72 + .3 * Math.max(0, Math.min(1, out.y * .5 + .6)); color.push(k * (.98), k, k * 1.02)
      }
      idx.push(base, base + 1, base + 2, base, base + 2, base + 3)
    }
  }
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3))
  g.setAttribute('uv', new T.Float32BufferAttribute(uv, 2)); g.setAttribute('color', new T.Float32BufferAttribute(color, 3)); g.setIndex(idx)
  return g
}
export function trunk(h, r0, pine) {
  const g = new T.CylinderGeometry(r0 * .45, r0, h, 7, 4), P = g.attributes.position
  for (let i = 0; i < P.count; i++) { const y = P.getY(i) / h + .5; P.setX(i, P.getX(i) + (pine ? 0 : sin(y * 3) * .16)); if (y < .1) { P.setX(i, P.getX(i) * 1.5); P.setZ(i, P.getZ(i) * 1.5) } P.setY(i, (y) * h - .3) }
  g.computeVertexNormals(); return g
}
