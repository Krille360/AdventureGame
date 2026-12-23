/**
 * Hår: frisyrer av kluster som följer skallen, och en liten fysikmotor som låter
 * dem svänga. Varje fritt hängande del sitter i en kedja av ben. Kedjan har
 * tröghet, tyngd och vind, och trycks alltid ut ur kropp, armar och rygg.
 */
import * as T from 'three'
import { skull, HEAD, PLAIN } from './face.js'
import { ease } from './body.js'
import { inside, push } from './tangle.js'
import { behind } from './drape.js'
import { lock as tuftOf } from '../gfx/kit.js'
import { sin, cos, PI, TAU, abs, max, min, hypot } from '../core/math.js'

export const STYLES = {
  f: [['long', 'Long'], ['halfup', 'Half-up with side braids'], ['crown', 'Crown braid'], ['layers', 'Long layers'], ['flow', 'Flowing, very long'], ['hime', 'Princess cut'], ['wavy', 'Wavy'], ['tail', 'Ponytail'], ['side', 'Side tail'], ['twin', 'Twin tails'], ['braid', 'Braid'], ['lowtwin', 'Two low braids'], ['drill', 'Ringlets'], ['bob', 'Bob'], ['bun', 'Bun'], ['chignon', 'Low chignon'], ['wolf', 'Wolf cut'], ['short', 'Short'], ['messy', 'Messy'], ['spiky', 'Spiky'], ['bald', 'None']],
  m: [['messy', 'Messy'], ['short', 'Short'], ['spiky', 'Spiky'], ['wolf', 'Wolf cut'], ['slick', 'Swept back'], ['halfup', 'Half-up'], ['layers', 'Layered'], ['long', 'Long'], ['flow', 'Very long'], ['tail', 'Ponytail'], ['wavy', 'Wavy'], ['braid', 'Braid'], ['bun', 'Topknot'], ['bald', 'None']],
}
const lerp = (a, b, t) => a + (b - a) * t

/** Bygger frisyren. hy = huvudets mitt över huvudbenet. chains fylls med det som ska röra sig. */
export function hairdo(k, style, color, hy, kind, { hat, helm, fine = 1, trim = '#c99a45', face: P = PLAIN, over = 0 } = {}) {
  const chains = [], f = kind === 'f' || kind === 'hag'; if (style === 'bald') return chains
  const loft = y => hat || helm ? 0 : (style === 'slick' ? .008 : f ? .034 : .024) * ease(f ? .15 : .5, 1, y) // frisyren har volym över hjässan
  const at = (a, y, out = .012) => { if (y > -.55) { const p = skull(a, y, kind, out, P, true); return [p[0], p[1] + hy + loft(y), p[2]] } const p = skull(a, -.3, kind, out, P, true); return [p[0], y * HEAD.y + hy, p[2]] } // nedanför skallen hänger det rakt
  /** Som at, men nedanför öronen faller håret rakt ned från sitt bredaste ställe. */
  const hang = (a, y, out) => { if (y > .02) return at(a, y, out); const p = skull(a, .02, kind, out, P, true), k = 1 - .10 * ease(0, -2.5, y); return [p[0] * k, y * HEAD.y + hy, p[2] * k - (cos(a) < 0 ? over * ease(-.5, -1.6, y) : 0)] }
  const chain = (name, from, dir, n, len, o = {}) => { const L = len / n; let parent = 'head'; const p = from; for (let i = 0; i < n; i++) { k.bone(name + i, parent, ...(i ? dir.map(v => v * L) : p)); parent = name + i } chains.push({ name, n, L, dir, ...o }); return { name, n, L, from, dir } }
  /** Vikter för en punkt en bit u (meter) ned i en kedja. */
  const along = (c, u) => { if (u <= 0) return { head: 1 }; const v = u / c.L, i = min(c.n - 1, Math.floor(v)), w = v - i, e = w * w * .5, b = (1 - w) ** 2 * .5; if (i === 0) return { [c.name + 0]: 1 - e * (c.n > 1 ? 1 : 0), ...(c.n > 1 ? { [c.name + 1]: e } : {}) }; return { [c.name + (i - 1)]: b * .5, [c.name + i]: 1 - b * .5 - (i < c.n - 1 ? e : 0), ...(i < c.n - 1 ? { [c.name + (i + 1)]: e } : {}) } }
  /** En hårslinga längs en bana. w = bredd, flat = tjocklek. bind(t, punkt) ger vikter. */
  const strand = (pts, w, { flat = .42, bind, col = color, root = .6, tip = 1, steps = 8, twist = 0, taper = 1.45 } = {}) => {
    const C = new T.CatmullRomCurve3(pts.map(p => new T.Vector3(...p))), n = max(4, Math.round(steps * fine * (fine < 1 ? 1.15 : 2.1))), X = fine < 1 ? 7 : 10, side = new T.Vector3(), out = new T.Vector3(), tan = new T.Vector3(), q = new T.Vector3()
    k.band = .42; k.cloak('hair', 1, 1); k.cloth('head', n + 1, X, (i, j) => {
      const t = i / n, a = j / X * TAU + PI / X; C.getPoint(t, q); C.getTangent(t, tan); out.set(q.x, (q.y - hy) * .35, q.z + .01).normalize(); side.crossVectors(tan, out).normalize(); out.crossVectors(side, tan).normalize(); if (twist) side.applyAxisAngle(tan, twist * t)
      const r = w * .5 * (t < .35 ? lerp(root, 1, ease(0, .35, t)) : (1 - ((t - .35) / .65) ** 2.1) * (1 - tip) + tip * (1 - ((t - .35) / .65) ** taper)), x = cos(a) * r, z = sin(a) * r * flat; return [q.x + side.x * x + out.x * z, q.y + side.y * x + out.y * z, q.z + side.z * x + out.z * z, bind?.(t, q) ?? { head: 1 }]
    }, col, true); k.band = 0; k.cloak(null)
  }
  // hätta: täcker skallen från hårfästet och bakåt
  const back = style === 'short' || style === 'spiky' || style === 'slick' || style === 'messy' && !f || ['bun', 'tail', 'chignon', 'lowtwin'].includes(style) ? -.5 : -.56
  const edge = a => { const s = abs(Math.atan2(sin(a), cos(a))); return s < .95 ? lerp(f ? .5 : .56, .42, ease(.2, .95, s)) : s < 1.5 ? lerp(.42, -.12, ease(.95, 1.5, s)) : s < 1.95 ? lerp(-.12, -.03, ease(1.5, 1.75, s)) : lerp(-.02, back, ease(1.72, 2.2, s)) }
  const R = Math.round(27 * fine) + 3, Cn = Math.round(78 * fine) + 8; k.band = .42; k.cloak('hair', 6, 1); k.cloth('head', R, Cn, (i, j) => { const a = j / Cn * TAU, t = i / (R - 1), y = lerp(.995, edge(a), t ** .8), p = skull(a, y, kind, helm ? .004 : hat ? .008 : .018 + .018 * sin((.25 + t * .75) * PI), P, true); return [p[0], p[1] + hy + loft(y), p[2], { head: 1 }] }, color, true); k.band = 0; k.cloak(null)
  if (helm) return chains
  const S = (a, ys, w, o = {}) => strand(ys.map(([y, u, da = 0]) => at(a + da, y, u)), w, o)

  // ---------- Lugg ----------
  const part = { slick: 0, hime: 0, side: -.35, long: .18, flow: .12, wavy: -.28, halfup: -.12, crown: .3, layers: -.3, lowtwin: .1, drill: 0, chignon: -.4 }[style] ?? .22, low = hat ? .02 : 0
  if (style === 'hime') for (let i = -4; i <= 4; i++) S(i * .19, [[hat ? .55 : .9, .012], [.55, .024], [.2, .024], [-.02 - (i % 2 ? .035 : 0), .016]], .05, { tip: .55, flat: .3 })
  else if (style === 'slick') { for (let i = -5; i <= 5; i++) { const a = i * .24; strand([at(a * .85, .47, .004), at(a * .95, .72, .04), [at(a, .8, .02)[0] * 1.05, hy + HEAD.y * 1.13, .0], [at(a, .8, .02)[0], hy + HEAD.y * .72, -HEAD.z * .98], at(PI - i * .2, -.1, .012)], .07, { tip: .6, root: .8, steps: 12, flat: .5 }) } }
  else {
    const len = { short: .02, bun: .05, tail: .02, spiky: .1, messy: .0, wolf: -.06, halfup: -.04, layers: .0, drill: -.03, crown: .02, chignon: .04 }[style] ?? -.02
    /**
     * Luggen är ett enda sammanhängande hårfall från virveln, klippt i några breda, mjukt spetsiga
     * tofsar. cuts = var tofsarna möts, längs pannan från höger till vänster tinning.
     */
    const fall_ = (cuts, reach, y0, lift, drop, grow, seed) => {
      const per = fine < 1 ? 6 : 11, C = (cuts.length - 1) * per + 1, R = fine < 1 ? 10 : 20; k.band = .42; k.cloak('hair', 3, 1); k.cloth('head', R, C, (i, j) => {
        const c = min(cuts.length - 2, Math.floor(j / per)), q = j / per - c, lo = cuts[c], hi = cuts[c + 1], mid = (lo + hi) / 2, s = q * 2 - 1, t = i / (R - 1), u = lo + (hi - lo) * q, w = hi - lo, away = mid - part
        const tip = drop - .30 * abs(away) ** 1.7 * grow + [.0, .05, -.05, .03, -.03, .06, -.02, .04][(c + seed) % 8], y = lerp(y0, tip + (.2 + w * .28) * abs(s) ** 1.35, t ** .92)
        const pull = 1 - .5 * t ** 4, lean = (away > 0 ? 1 : -1) * w * .24 * t ** 2.4, b = (mid + (u - mid) * pull + lean) * reach, A = lerp(part * .7 + u * .5, b, ease(0, .55, t))
        const out = .013 + lift * sin(min(1, t * 1.08) * PI * .80) + .0075 * (1 - s * s) * ease(.1, .7, t) - .004 * ease(.8, 1, t), p = at(A, y, out); return [p[0], p[1], p[2], { head: 1 }]
      }, color); k.band = 0; k.cloak(null)
    }
    const j = [0, .03, -.02, .02, -.03, .02, 0]
    if (f) { fall_([-1, -.74, -.46, -.2, .08, .36, .66, 1].map((v, i) => v + (j[i] ?? 0)), 1.12, hat ? .52 : .97, .028, len - .13 + low, .9, style.length); if (!hat) fall_([part - .58, part - .32, part - .05, part + .22, part + .5], 1.0, .97, .038, len - .05, .75, style.length + 3) }
    else { const wild = style === 'spiky' || style === 'messy'; fall_([-1, -.62, -.25, .12, .5, 1], 1.0, hat ? .52 : .97, wild ? .034 : .024, len + low, .7, style.length); if (!hat) fall_([part - .5, part - .1, part + .3, part + .62], .95, .97, wild ? .046 : .032, len + .1, .6, style.length + 2) }
    // ett par lösa hårstrån som bryter upp kanten
    if (f && !hat) for (const [u, L] of [[-.6, -.16], [.16, -.1], [.74, -.2]]) S(part * .5 + u * .34, [[.9, .03], [.6, .046, u * .3], [.2, .042, u * .55], [len + L, .022, u * .78 + (u > 0 ? .05 : -.05)]], .010, { tip: 1, flat: .6, taper: 1 })
    if (f && ['messy', 'twin', 'bob', 'wolf', 'side'].includes(style) && !hat) strand([[0, hy + HEAD.y * 1.02, .01], [.008, hy + HEAD.y * 1.3, .018], [.03, hy + HEAD.y * 1.38, .05], [.045, hy + HEAD.y * 1.27, .075]], .014, { tip: 1, flat: .7 }) // ett ostyrigt strå
  }
  // ---------- Sidolockar ----------
  const lock = { long: 1.35, flow: f ? 2 : 1.4, hime: .62, wavy: 1.3, twin: .75, tail: .72, side: .8, braid: .75, bun: .72, bob: .5, halfup: 1.05, crown: .95, layers: 1.15, lowtwin: .55, drill: .6, chignon: .85, wolf: .55, short: .3, messy: f ? .55 : .22, spiky: .22, slick: 0 }[style] ?? .3
  if (lock) for (const [s, n] of [[-1, 'R'], [1, 'L']]) {
    const top = at(s * .98, .3, .026), len = HEAD.y * (.35 + lock * 1.35), c = lock > .4 ? chain('hs' + n, at(s * 1.18, -.05, .02), [0, -1, 0], lock > 1 ? 3 : 2, len) : null, bind = c && ((t, q) => along(c, c.from[1] - q.y)), end = -.05 - len / HEAD.y, wave = ['wavy', 'crown', 'chignon'].includes(style) ? .014 : style === 'layers' ? .009 : 0
    strand([at(s * .5, .8, .016), top, hang(s * 1.04, -.12, .018), hang(s * 1.06, lerp(-.12, end, .55), .012 + wave), hang(s * 1.04, end, .0 - wave)], style === 'hime' ? .07 : .078, { bind, tip: style === 'hime' ? .5 : .97, steps: 16, flat: .30, root: .7, taper: 1.7 }); if (style !== 'hime') strand([at(s * .72, .8, .012), at(s * 1.14, .28, .020), hang(s * 1.24, -.16, .022), hang(s * 1.30, lerp(-.12, end, .5), .030 + wave), hang(s * 1.16, end * .9, .016 - wave)], .07, { bind, tip: .97, steps: 14, flat: .3, taper: 1.6 }); if (fine >= 1 && style !== 'hime') strand([at(s * .8, .7, .018), at(s * 1.0, .1, .026), hang(s * 1.06, lerp(-.1, end, .5), .018 + wave), hang(s * .98, end * .86, .006 - wave)], .016, { bind, tip: 1, steps: 11, taper: 1 }); if (!['halfup', 'crown', 'chignon', 'lowtwin', 'bun', 'tail'].includes(style)) strand([at(s * 1.05, .7, .012), at(s * 1.42, .2, .02), hang(s * 1.5, -.18, .012), hang(s * 1.5, lerp(-.2, end, .75), .006)], .055, { bind, steps: 11, taper: 1.2 })
  }
  // ---------- Bakhår ----------
  const spread = f ? 1.32 : 1.2, fall = { long: f ? .52 : .3, flow: f ? .86 : .6, hime: .6, wavy: .5, wolf: .2, halfup: f ? .6 : .34, crown: .55, layers: f ? .56 : .32 }[style]
  if (fall) {
    const cols = [-1, 0, 1].map((s, i) => chain('hb' + i, at(PI + s * .85, -.35, .016), [0, -1, 0], fall > .7 ? 6 : fall > .3 ? 4 : 2, fall)), n = fine < 1 ? 13 : 19
    for (let layer = 0; layer < 2; layer++) for (let i = 0; i < n - layer; i++) {
      const u = (i + layer * .5) / (n - 1) * 2 - 1, a = PI - u * spread, L = fall * (1 - .16 * abs(u) ** 2 - [0, .09, .03, .14, .05, .11, .01][i % 7] - layer * (style === 'wolf' ? .3 : style === 'layers' ? .34 : .12)), end = -.35 - L / HEAD.y, o = .032 - layer * .010, g = (u + 1), ci = min(1, Math.floor(g)), cw = g - ci, wv = style === 'wavy' || style === 'crown' ? (t => sin(t * 9 + i) * .016) : (t => sin(t * 4.2 + i * .8) * .005 * t)
      const bind = (t, q) => { const d = cols[1].from[1] - q.y, A = along(cols[ci], d), B = along(cols[ci + 1], d), W = {}; for (const b in A) W[b] = (W[b] ?? 0) + A[b] * (1 - cw); for (const b in B) W[b] = (W[b] ?? 0) + B[b] * cw; return W }
      strand([at(a, layer ? .6 : .97, .0), at(a, layer ? .42 : .74, .006 + o * .6), at(a, .34, .010 + o * .8), at(a, .04, .008 + o), hang(a, -.35, .008 + o), ...[.3, .6, .85].map(t => hang(a, lerp(-.35, end, t), .006 + o + wv(t))), hang(a + (style === 'wolf' ? u * .3 : 0), end, style === 'wolf' ? .05 : style === 'layers' ? .03 : .004 + wv(1))], (style === 'hime' ? .078 : .074) * (fine < 1 ? 1 : .86), { bind, tip: style === 'hime' ? .45 : .96, root: .5, steps: 15, flat: .34, taper: style === 'hime' ? 1.7 : 1.25 })
    }
  }
  if (style === 'bob') for (let l = 0; l < 2; l++) for (let i = 0; i < 12; i++) { const a = PI + ((i + l * .5) / 11 * 2 - 1) * 1.6; S(a, [[l ? .6 : .96, .006], [.62, .02], [.2, .034], [-.3, .036], [-.86, .012]], .07, { tip: .6 }) }
  if (['short', 'messy', 'spiky', 'tail', 'side', 'twin', 'braid', 'bun', 'lowtwin', 'drill', 'chignon'].includes(style)) {
    const wild = style === 'spiky' ? 1 : style === 'messy' ? .45 : 0, n = wild ? 10 : 11
    for (let l = 0; l < (wild ? 3 : 2); l++) for (let i = 0; i < n; i++) { const a = PI + ((i + l * .5) / (n - 1) * 2 - 1) * 1.75, y0 = [.97, .55, .1][l], y1 = y0 - (wild ? .62 : .85); if (wild) { const j = sin(i * 3.1 + l * 2.3), r = .042 + wild * .034 + j * .012; strand([at(a, y0, .01), at(a + j * .05, y0 - .24, .026 + wild * .008), at(a + j * .12, y0 - .5 + wild * .1 * (2 - l), r), at(a + j * .16, y0 - .72 + wild * .22 * (2 - l), r + .03 * wild + .004)], wild > .8 ? .1 : .104, { tip: .95, root: .95, steps: 7, flat: .4 }) } else if (['tail', 'side', 'twin', 'braid', 'bun', 'lowtwin', 'drill', 'chignon'].includes(style)) { if (l) continue; const two = ['twin', 'lowtwin', 'drill'].includes(style), kx = style === 'side' ? 1.9 : two ? (a < PI ? 1.95 : TAU - 1.95) : PI, ky = { braid: -.25, chignon: -.16, lowtwin: -.42 }[style] ?? .48; strand([at(a, style === 'chignon' || style === 'lowtwin' ? .9 : back + .02, .004), at(a, style === 'chignon' || style === 'lowtwin' ? .35 : .0, .014), at(lerp(a, kx, .8), ky, .02)], .098, { tip: .35, root: .95, steps: 7, flat: .16 }) } else strand([at(a, y0, .012), at(a, (y0 + y1) / 2, .028), at(a, y1, .01)], .068, { tip: .9, steps: 6 }) }
    if (wild) for (let i = 0; i < 10; i++) { const a = i / 10 * TAU + .3, r = .62, up = .1 + .2 * wild + .06 * sin(i * 2.7), b = at(a, .72, .012); strand([b, [b[0] * .96, b[1] + HEAD.y * .24, b[2] * .96], [sin(a) * HEAD.x * r * (.95 + .3 * wild), hy + HEAD.y * (1.03 + up * .7), cos(a) * HEAD.z * r - .012], [sin(a) * HEAD.x * r * (1.05 + .6 * wild), hy + HEAD.y * (1.04 + up * 1.25), cos(a) * HEAD.z * r - .04]], .11, { steps: 7, flat: .42, root: .95 }) }
  }
  // ---------- Uppsatt ----------
  const tail = (name, p, dir, len, w, n = 5) => { const c = chain(name, p, dir, n, len); k.add('head', 'ball', trim, p, .05); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU, u = [cos(a) * w * .5, 0, sin(a) * w * .5], P = t => [p[0] + dir[0] * len * t + u[0] * sin(min(1, t * 1.5 + .12) * PI) ** .8 * (1 - t * .5), p[1] + dir[1] * len * t, p[2] + dir[2] * len * t + u[2] * sin(min(1, t * 1.5 + .12) * PI) ** .8 * (1 - t * .5)]; const L = 1 - (i % 3) * .07; strand([p, P(.12), P(.34), P(.62), P(.84), P(L)], w * 1.05, { bind: (t, q) => along(c, hypot(q.x - p[0], q.y - p[1], q.z - p[2])), steps: 12, tip: 1, flat: .7 }) } }
  if (style === 'tail') tail('hp', hat ? at(PI, -.1, .03) : at(PI, .5, .035), [0, -.94, -.34], f ? .56 : .36, .085)
  if (style === 'side') tail('hp', at(1.9, .2, .035), [.2, -.97, -.05], .5, .08)
  if (style === 'twin') for (const [s, n] of [[-1, 'R'], [1, 'L']]) tail('ht' + n, at(s * 1.85, hat ? .1 : .5, .03), [s * .3, -.95, -.08], .58, .078)
  if (style === 'braid') { const p = at(PI, -.25, .03), len = .52, c = chain('hp', p, [0, -.99, -.12], 5, len); k.band = .4; for (let i = 0; i < 9; i++) { const t = i / 9, r = .034 * (1 - t * .4); for (const s of [-1, 1]) k.add('head', 'orb', color, [p[0] + s * .014 * (i % 2 ? 1 : .6), p[1] - len * t, p[2] - len * .12 * t], [r * 1.9, r * 2.3, r * 1.7], [0, 0, s * .5], 0, along(c, len * t)) } k.band = 0; k.add('head', 'ball', trim, [p[0], p[1] - len * .97, p[2] - .06], .045, [0, 0, 0], 0, along(c, len * .97)); strand([[p[0], p[1] - len * .96, p[2] - .06], [p[0], p[1] - len * 1.06, p[2] - .065], [p[0], p[1] - len * 1.16, p[2] - .07]], .05, { bind: () => along(c, len), steps: 5 }) }
  if (style === 'bun') { const p = f ? at(PI, .62, .03) : at(PI, .8, .03); k.band = .5; k.add('head', 'orb', color, [p[0], p[1] + .03, p[2] - .012], [.11, .095, .1]); k.band = 0; k.add('head', 'cyl', trim, [p[0], p[1] + .004, p[2] + .004], [.075, .022, .075], [-.8, 0, 0]); for (let i = 0; i < 5; i++) { const a = i * 1.26; strand([[p[0] + cos(a) * .02, p[1] + .05, p[2] + sin(a) * .02], [p[0] + cos(a) * .058, p[1] + .045, p[2] - .01 + sin(a) * .052], [p[0] + cos(a + .9) * .05, p[1] - .002, p[2] - .012 + sin(a + .9) * .046]], .045, { steps: 5 }) } }
  /** En fläta längs en bana: varje länk är två tofsar som viker sig över varandra. */
  const plait = (pts, w, bind, thin = .75) => { const Cv = new T.CatmullRomCurve3(pts.map(p => new T.Vector3(...p))), L = Cv.getLength(), n = Math.round(L / (w * .62)), p = new T.Vector3(), t = new T.Vector3(), o = new T.Vector3(), x = new T.Vector3(), M = new T.Matrix4(), e = new T.Euler(); k.band = .45; for (let i = 0; i < n; i++) { const u = (i + .5) / n, s = i % 2 ? 1 : -1, q = w * (1 - (1 - thin) * u); Cv.getPointAt(u, p); Cv.getTangentAt(u, t); o.set(p.x, (p.y - hy) * .4, p.z).normalize(); x.crossVectors(t, o).normalize(); o.crossVectors(x, t); t.addScaledVector(x, -s * .75).normalize(); x.crossVectors(t, o).normalize(); e.setFromRotationMatrix(M.makeBasis(x, t, o)); const c = [p.x + (x.x * s * .2 + o.x * .06) * q, p.y + (x.y * s * .2 + o.y * .06) * q, p.z + (x.z * s * .2 + o.z * .06) * q]; k.add('head', 'orb', color, c, [q * .66, q * 1.3, q * .6], [e.x, e.y, e.z], 0, bind?.(p)) } k.band = 0 }
  /** En knut av slingor som lindas om varandra. */
  const knot = (p, r, out) => { const n = new T.Vector3(...out).normalize(), a = new T.Vector3(0, 1, 0).cross(n).normalize(), b = new T.Vector3().crossVectors(n, a), pt = (u, R, h) => [0, 1, 2].map(i => p[i] + (a.getComponent(i) * cos(u) + b.getComponent(i) * sin(u)) * R + n.getComponent(i) * h); k.band = .5; k.add('head', 'orb', color, pt(0, 0, r * .3), [r * 1.75, r * 1.75, r * 1.5]); k.band = 0; for (let i = 0; i < 7; i++) { const u = i / 7 * TAU; strand([pt(u, r * .95, 0), pt(u + .6, r * 1.02, r * .45), pt(u + 1.4, r * .72, r * .95), pt(u + 2.2, r * .2, r * 1.12)], r * .8, { steps: 7, flat: .5, root: .8, tip: .8 }) } }
  if (style === 'halfup') { for (const s of [-1, 1]) { plait([at(s * .95, .42, .03), at(s * 1.35, .36, .034), at(s * 1.8, .3, .034), at(s * 2.3, .28, .034), at(s * 2.8, .28, .036)], .042); for (const [y0, y1] of [[.62, .42], [.52, .34]]) strand([at(s * .8, y0 + .1, .016), at(s * 1.5, y0, .026), at(s * 2.3, y1 + .06, .03), at(s * 2.85, y1, .036)], .04, { steps: 9, tip: .7, flat: .4 }) } knot(at(PI, .3, .026), f ? .045 : .036, [0, .15, -1]); if (f) { for (const s of [-1, 1]) k.add('head', tuftOf(.1, .042, .25, .4, 5), trim, at(PI + s * .16, .24, .05), 1, [-.5, 0, s * 2.35]); k.add('head', 'gem', trim, at(PI, .2, .075), [.03, .034, .02]) } }
  if (style === 'crown') { const R0 = []; for (let i = 0; i <= 16; i++) { const a = .5 + i / 16 * (TAU - 1); R0.push(at(a, .58 - .2 * sin((a - .5) / (TAU - 1) * PI), .03)) } plait(R0, .05, null, 1); for (let i = 0; i < 5; i++) { const a = 1.1 + i * 1.02, p = at(a, .56 - .2 * sin((a - .5) / (TAU - 1) * PI), .058); for (let j = 0; j < 5; j++) k.add('head', 'orb', i % 2 ? '#f4efe6' : trim, [p[0] + cos(a) * cos(j * 1.257) * .012, p[1] + sin(j * 1.257) * .012, p[2] - sin(a) * cos(j * 1.257) * .012], .013); k.add('head', 'orb', '#e7b84f', [p[0] * 1.02, p[1], p[2] * 1.02], .01) } }
  if (style === 'lowtwin') for (const [s, n] of [[-1, 'R'], [1, 'L']]) { const p = at(s * 1.95, -.42, .02), len = .5, c = chain('ht' + n, p, [s * .06, -.99, .12], 5, len), end = t => [p[0] + s * .06 * len * t, p[1] - len * t, p[2] + .12 * len * t]; plait([p, end(.33), end(.66), end(.94)], .056, q => along(c, p[1] - q.y), .62); k.add('head', 'orb', trim, end(.95), [.034, .026, .034], [0, 0, 0], 0, along(c, len * .95)); strand([end(.93), end(1.04), end(1.18)], .05, { bind: () => along(c, len), steps: 5 }) }
  if (style === 'drill') for (const [s, n] of [[-1, 'R'], [1, 'L']]) { const p = at(s * 1.9, hat ? .1 : .4, .035), len = .44, c = chain('ht' + n, p, [s * .22, -.97, -.02], 4, len, { stiff: 1.5 }), at2 = (t, u, R) => [p[0] + s * (.22 * len * t + .02) + cos(u) * R, p[1] - len * .97 * t, p[2] + sin(u) * R]; for (let m = 0; m < 3; m++) strand(Array.from({ length: 22 }, (_, i) => { const t = i / 21; return at2(t, m / 3 * TAU + t * 15, .036 * (1 - t * .55) * min(1, t * 6 + .3)) }), .06, { bind: (t, q) => along(c, p[1] - q.y), steps: 24, tip: .85, root: .8, flat: .38 }); k.add('head', 'ball', trim, p, .05); for (const q of [-1, 1]) k.add('head', tuftOf(.1, .05, .2, .4, 5), trim, p, 1, [0, 0, q * 1.2 - s * .4]) }
  if (style === 'chignon') { knot(at(PI, -.2, .02), .062, [0, -.1, -1]); plait([at(2.35, .04, .03), at(2.75, .1, .036), at(PI, .13, .04), at(TAU - 2.75, .1, .036), at(TAU - 2.35, .04, .03)], .032, null, 1); k.add('head', tuftOf(.16, .012, 0, 1, 4), trim, at(PI - .35, .02, .05), 1, [0, 0, 2.2]).add('head', 'gem', trim, at(PI - .38, .06, .055), [.026, .036, .02]) }
  return chains
}

/** Djurfolkets och skäggens lösa tofsar byggs med samma slingor. */
export function beard(k, color, hy, kind, long, P = PLAIN) {
  const tuft = (P, w, n = 7) => { const C = new T.CatmullRomCurve3(P.map(p => new T.Vector3(...p))), q = new T.Vector3(); k.cloth('head', n + 1, 6, (i, j) => { const t = i / n, a = j / 6 * TAU, r = w * (.35 + .65 * sin(min(1, t * 1.6 + .25) * PI * .5)) * (1 - t ** 2.4) + .0008; C.getPoint(t, q); return [q.x + cos(a) * r, q.y, q.z + sin(a) * r * .5, { head: 1 }] }, color, true) }, at = (a, y, o) => { const p = skull(a, y, kind, o, P, true); return [p[0], p[1] + hy, p[2]] }
  for (let i = -5; i <= 5; i++) { const a = i * .26, u = abs(i) / 5, y0 = -.8 + .62 * u ** 1.5, L = (long ? .14 : .05) * (1 - u * .75), e = at(a * .82, min(y0 - .12, -.88 + .3 * u), .012); tuft([at(a, y0, .003), at(a * .95, y0 - .1, .013), e, [e[0] * .85, e[1] - L, e[2] + .012]], .026) }
  for (const s of [-1, 1]) tuft([at(s * .02, -.565, .004), at(s * .16, -.585, .009), at(s * .32, -.66, .007), at(s * .42, -.76, .004)], .011)
}

// ---------- Fysiken ----------
const bk = new T.Vector3(), sd = new T.Vector3(), root = new T.Vector3(), want = new T.Vector3(), v = new T.Vector3(), d = new T.Vector3(), r0 = new T.Vector3(), q = new T.Quaternion(), pq = new T.Quaternion(), hq = new T.Quaternion(), iq = new T.Quaternion()
/** Kopplar kedjorna till en levande figur. */
export function attachHair(rig, chains) { rig.hair = chains.filter(c => rig.bones[c.name + 0]).map(c => ({ ...c, b: Array.from({ length: c.n }, (_, i) => rig.bones[c.name + i]), dir: new T.Vector3(...c.dir).normalize(), p: Array.from({ length: c.n + 1 }, () => new T.Vector3()), o: Array.from({ length: c.n + 1 }, () => new T.Vector3()), live: false })) }
/** Ett steg. wind = [x, z] i världen. */
export function sway(rig, dt, time, wind = [0, 0]) {
  const H = rig.hair; if (!H?.length || dt <= 0) return
  const head = rig.bones.head; rig.root.updateWorldMatrix(true, false); rig.bones.hips.updateWorldMatrix(false, true); head.getWorldQuaternion(hq); const scale = rig.root.scale.y * head.scale.y, L = [], cape = rig.nets?.find(n => n.name === 'cp' && n.live), tail = rig.nets?.find(n => n.name === 'sb' && n.live); if (rig.hug) (rig.chestInv ??= new T.Matrix4()).copy(rig.bones.chest.matrixWorld).invert(); bk.set(0, 0, -1).transformDirection(rig.bones.chest.matrixWorld); sd.set(1, 0, 0).transformDirection(rig.bones.chest.matrixWorld); for (const c of rig.body ?? []) if (c.stops.includes('h')) { c.inv.copy(c.bone.matrixWorld).invert(); L.push(c) }
  dt = min(dt, .034)
  for (const c of H) {
    c.b[0].getWorldPosition(root); if (!c.live || c.p[0].distanceToSquared(root) > 1.4 || abs(hq.dot(c.was ??= hq.clone())) < .88) { d.copy(c.dir).applyQuaternion(hq); for (let i = 0; i <= c.n; i++) { c.p[i].copy(root).addScaledVector(d, c.L * scale * i); c.o[i].copy(c.p[i]) } c.live = true }
    (c.was ??= hq.clone()).copy(hq); c.p[0].copy(root); const seg = c.L * scale, keep = Math.exp(-3.4 * dt), stiff = c.stiff ?? 1
    for (let i = 1; i <= c.n; i++) {
      const p = c.p[i], o = c.o[i], gust = sin(time * 2.3 + p.x * .7 + p.z * .9 + i * .5) * .5 + .6; v.subVectors(p, o).multiplyScalar(keep); o.copy(p); p.add(v); p.y -= 9.8 * dt * dt * .82; p.x += wind[0] * gust * dt * dt; p.z += wind[1] * gust * dt * dt
      // håret vill tillbaka till sin form, mest vid roten
      d.copy(c.dir).applyQuaternion(hq); want.copy(c.p[i - 1]).addScaledVector(d, seg); p.lerp(want, (1 - Math.exp(-dt * (i === 1 ? 15 : 7 / i))) * stiff)
      for (let it = 0; it < 2; it++) { for (const s of L) if (inside(s, p.x, p.y, p.z, .022 * scale)) p.add(push); rig.hug?.(p, .04); if (tail) behind(tail, p, bk, sd, .03); if (cape) behind(cape, p, bk, sd, .035); v.subVectors(p, c.p[i - 1]); const l = v.length() || 1e-5; p.copy(c.p[i - 1]).addScaledVector(v, seg / l) }
    }
  }
  // bakhårets tre kedjor hålls ihop, så att håret rör sig som ett sjok
  const mid = H.find(c => c.name === 'hb1'); if (mid) for (const c of H) if (c.name === 'hb0' || c.name === 'hb2') { const m = c.p[0].distanceTo(mid.p[0]) * 1.12; for (let i = 1; i <= c.n; i++) { v.subVectors(c.p[i], mid.p[i]); const l = v.length(); if (l > m) { v.multiplyScalar((l - m) / l * .5); c.p[i].sub(v); mid.p[i].add(v.multiplyScalar(.5)) } } }
  // vrid benen så att de pekar längs kedjan
  for (const c of H) {
    pq.copy(hq); for (let i = 0; i < c.n; i++) { v.subVectors(c.p[i + 1], c.p[i]).normalize().applyQuaternion(iq.copy(pq).invert()); q.setFromUnitVectors(c.dir, v); c.b[i].quaternion.copy(q); pq.multiply(q) }
  }
  void r0
}
/** På håll hänger håret stilla. */
export function still(rig) { for (const c of rig.hair ?? []) if (c.live) { c.live = false; for (const b of c.b) b.quaternion.identity() } }
/** Hur djupt håret ligger inne i kroppen just nu. Används av testet. */
export function hairClash(rig) { let deep = 0, at = ''; for (const c of rig.hair ?? []) for (let i = 1; i <= c.n; i++) for (const s of rig.body) if (s.stops.includes('h')) { const e = inside(s, c.p[i].x, c.p[i].y, c.p[i].z, 0); if (e > deep) { deep = e; at = c.name + '>' + s.name } } return { deep, at } }
