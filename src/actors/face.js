/**
 * Huvud och ansikte. Skallen har käke, haka, kindben och näsa. Ansiktet målas i
 * hög upplösning och ligger som en hinna på samma yta, sett rakt framifrån, så
 * att ögonen aldrig dras ut på kinderna.
 */
import * as T from 'three'
import { ramp, paint } from '../gfx/toon.js'
import { Pool } from '../gfx/kit.js'
import { ease } from './body.js'
import { carve, rod, melt } from './hands.js'
import { sin, cos, PI, TAU, abs, max, min, lerp, sqrt } from '../core/math.js'

export const HEAD = { x: .128, y: .172, z: .15, up: .138 }
/** Miner: 0 öppen, 1 blink, 2 arg, 3 smärta, 4 glad, 5 pratar, 6 orolig, 7 skeptisk. */
export const MOOD = { calm: 0, shut: 1, angry: 2, pain: 3, glad: 4, talk: 5, worried: 6, doubt: 7 }

/** Mjuk kurva genom [y, värde], stigande y. */
const line_ = P => y => { const n = P.length; if (y <= P[0][0]) return P[0][1]; if (y >= P[n - 1][0]) return P[n - 1][1]; let i = 1; while (P[i][0] < y) i++; const a = P[max(0, i - 2)], b = P[i - 1], c = P[i], d = P[min(n - 1, i + 1)], h = c[0] - b[0], t = (y - b[0]) / h, m0 = (c[1] - a[1]) / (c[0] - a[0] || 1) * h, m1 = (d[1] - b[1]) / (d[0] - b[0] || 1) * h, t2 = t * t, t3 = t2 * t; return (2 * t3 - 3 * t2 + 1) * b[1] + (t3 - 2 * t2 + t) * m0 + (-2 * t3 + 3 * t2) * c[1] + (t3 - t2) * m1 }
const upper = [[.0, .995], [.2, 1], [.4, .955], [.6, .84], [.78, .655], [.9, .45], [.97, .25], [1, 0]]
/** Ansiktets kontur rakt framifrån: halva bredden på varje höjd, från hakspets till hjässa. */
const wide = {
  f: line_([[-1, .07], [-.985, .13], [-.95, .235], [-.88, .405], [-.78, .605], [-.66, .778], [-.52, .90], [-.36, .967], [-.18, .99], ...upper]),
  m: line_([[-1, .12], [-.985, .21], [-.95, .335], [-.88, .485], [-.78, .64], [-.66, .775], [-.52, .875], [-.36, .935], [-.18, .975], ...upper]),
  o: line_([[-1, .26], [-.97, .36], [-.9, .5], [-.8, .65], [-.66, .81], [-.52, .92], [-.36, .97], [-.18, .985], ...upper]),
}
/** Profilen: hur långt fram pannan, kinderna och hakan når, och hur långt bak nacken går. */
const fore = line_([[-1, .74], [-.965, .83], [-.9, .885], [-.8, .9], [-.7, .905], [-.6, .915], [-.45, .93], [-.3, .945], [-.1, .955], [.1, .985], [.3, 1], [.5, .955], [.7, .83], [.85, .63], [.95, .39], [1, 0]])
const rear = line_([[-1, .34], [-.7, .46], [-.5, .6], [-.3, .8], [-.1, .96], [.1, 1], [.4, .985], [.7, .8], [.9, .5], [1, 0]])
/** Käklinjen: vid hakan ligger den längst ned, vid käkvinkeln högre, och under örat går den över i nacken. */
const jaws = {
  // kvinnlig: en liten haka och en käke som stiger mjukt mot örat, så att kinden är rund även snett framifrån
  f: line_([[0, -1], [.16, -.985], [.32, -.94], [.5, -.865], [.7, -.77], [.9, -.67], [1.1, -.575], [1.3, -.49], [1.5, -.42], [1.75, -.35], [2.2, -.26], [PI, -.20]]),
  m: line_([[0, -1], [.22, -.99], [.45, -.95], [.7, -.88], [.95, -.79], [1.18, -.68], [1.38, -.57], [1.56, -.485], [1.8, -.40], [2.2, -.30], [PI, -.24]]),
  o: line_([[0, -1], [.25, -.995], [.5, -.965], [.8, -.9], [1.05, -.815], [1.25, -.725], [1.42, -.62], [1.58, -.53], [1.8, -.47], [2.2, -.45], [PI, -.46]]),
}
const sort = kind => kind === 'f' ? 'f' : kind === 'orc' || kind === 'hag' ? 'o' : 'm'
export const jawline = (a, kind = 'm') => jaws[sort(kind)](abs(a))
const jawAt = (y, jawCurve) => { let lo = 0, hi = 1.8; for (let i = 0; i < 16; i++) { const m = (lo + hi) / 2; jawCurve(m) < y ? lo = m : hi = m } return lo }
const spread = {}; for (const k in wide) spread[k] = line_(Array.from({ length: 41 }, (_, i) => { const y = -1 + i / 20; return [y, wide[k](y) / (y < jaws[k](PI / 2) ? max(.24, sin(min(PI / 2, jawAt(y, jaws[k])))) : 1)] }))
const bump = (v, c, s) => Math.exp(-(((v - c) / s) ** 2))
/** Reglagen i skaparen, alla från -1 till 1. */
export const PLAIN = { width: 0, jaw: 0, chin: 0, point: 0, cheeks: 0, nose: 0, eyes: 0, gap: 0, eyeY: 0, tilt: 0, mouth: 0, mouthY: 0, brows: 0, ears: 0, head: 0 }

/**
 * En punkt på skallen: a runt om (0 fram), y från hakspetsen -1 till hjässan 1.
 * Under käklinjen viker ytan in mot halsen, så att det blir en riktig haka och
 * käke. P är reglagen. Svaret är i meter från huvudets mitt.
 */
export function skull(a, y, kind = 'f', out = 0, P = PLAIN, scalp = false) {
  a = Math.atan2(sin(a), cos(a)); const f = kind === 'f', o = kind === 'orc' || kind === 'hag', K = o ? 'o' : f ? 'f' : 'm', yj = scalp && cos(a) < .3 ? min(jawline(a, kind), -.60) : jawline(a, kind)
  if (y < yj - .001) { const r = skull(a, yj, kind, out, P, scalp), t = ease(0, .34, yj - y), n = [sin(a) * .052, r[1] + (cos(a) > -.1 ? .028 + .03 * max(0, cos(a)) : lerp(.028, -.075, ease(-.1, -.8, cos(a)))) * t, cos(a) * .05 - .012]; return [r[0] + (n[0] - r[0]) * t, n[1], r[2] + (n[2] - r[2]) * t] }
  const s = sin(a), c = cos(a), low = 1 - ease(-.1, .35, y); let w = spread[K](y) * (1 + low * (.07 * P.width + .13 * P.jaw * bump(y, -.62, .26) + .07 * P.cheeks * bump(y, -.34, .2) - .3 * P.point * bump(y, -.98, .14)))
  if (c < 0) { const n = -c; w *= 1 - .34 * ease(-.12, -.62, y) * n } // nacken går in ovanför halsen
  let x = s * w, z = c > 0 ? c * fore(y) : c * rear(y)
  if (c > 0) {
    const full = bump(y, -.36, .24) * sin(2 * abs(a)) ** 2; x *= 1 + .022 * full; z *= 1 + .075 * full // kindernas rundning snett fram
    const X = abs(x)
    z += (o ? .09 : (f ? .052 : .078) * (1 + .5 * P.nose)) * Math.exp(-((x / (o ? .2 : f ? .1 : .115)) ** 2)) * (y > -.53 ? Math.exp(-(((y + .53) / .2) ** 2)) : Math.exp(-(((y + .53) / .055) ** 2))) // näsan
    // ögonhålor med en rundad ögonglob i, ett lock som skjuter ut ovanför och en liten kant under: så får blicken djup från alla håll
    if (!o) { const ex = (f ? .447 : .41) + P.gap * .053, ey = (f ? -.268 : -.236) + P.eyeY * .055, sz = 1 + P.eyes * .2, u = (X - ex) / ((f ? .235 : .215) * sz), v = (y - ey) / ((f ? .165 : .115) * sz), e = u * u + v * v
      z -= .060 * ease(1.25, .72, e) - .050 * sqrt(max(0, 1 - e * .92)) * ease(1.1, .8, e); z += .020 * bump(Math.sqrt(e), 1.22, .20) * ease(-.1, .7, v) + .010 * bump(Math.sqrt(e), 1.2, .16) * ease(.1, -.7, v); z -= .030 * bump(y, ey + .06, .16) * bump(X, .17, .085) // inre ögonvrån sluttar in mot näsryggen
      z += .020 * bump(y, ey + .30, .10) * bump(X, .36, .28) + .018 * bump(y, -.46, .10) * bump(X, .52, .16) } // ögonbrynsbåge och kindben
    else z -= .034 * bump(y, -.17, .13) * bump(X, .46, .24)
    z -= .016 * bump(y, -.10, .08) * bump(X, 0, .11); z += (f ? .016 : .030) * bump(X, 0, .075) * ease(-.56, -.45, y) * ease(-.06, -.2, y) // näsrot och näsrygg
    z += (f ? .013 : .01) * bump(y, -.695, .06) * bump(X, 0, .17) - .012 * bump(y, -.79, .055) * bump(X, 0, .22) + (f ? .012 : .024) * bump(y, -.9, .08) * bump(X, 0, .2) // läppar, gropen under och hakan
  }
  { const r = max(0, 1 - (y - yj) / .1), q = 1 - .05 * r * r * (1 - bump(a, 0, .5) * .4) * ease(-.25, .25, c); x *= q; z *= q } // käkens underkant är rundad, inte vass
  const drop = y < -.2 ? (y + .2) * HEAD.y * ((P.chin < 0 ? .06 : .17) * P.chin - (o ? 0 : f ? .13 : .08)) : 0, g = o ? 1.05 : 1
  return [x * HEAD.x * g + s * out, y * HEAD.y + drop + (y > .5 ? out * (y - .5) * 1.6 : 0), z * HEAD.z * (o ? 1.03 : 1) + c * out]
}
const geos = {}
/** Hela huvudet, och hinnan som ansiktet målas på. */
export function headGeo(kind, fine, P = PLAIN) {
  const K = Object.keys(geos); if (K.length > 120) for (const k of K.slice(0, 60)) { geos[k].head.dispose(); geos[k].face.dispose(); delete geos[k] }
  return geos[kind + (fine ? '+' : '') + Object.values(P).join()] ??= (() => { const q = fine ? 2.2 : 1.4, n = v => Math.round(v * q)
    const make = (cols, rows, at, uv, calm) => { const g = new T.BufferGeometry(), V = [], U = [], I = []; for (let i = 0; i <= rows; i++) for (let j = 0; j <= cols; j++) { const p = at(i / rows, j / cols); V.push(...p); if (uv) U.push(...uv(p)); if (i && j) { const a = (i - 1) * (cols + 1) + j - 1, b = a + 1, c = a + cols + 1, d = c + 1; I.push(a, c, b, b, c, d) } } g.setAttribute('position', new T.Float32BufferAttribute(V, 3)); if (uv) g.setAttribute('uv', new T.Float32BufferAttribute(U, 2)); g.setIndex(I); g.computeVertexNormals()
      // lugna normaler i ansiktet så att skuggan ligger som i en tecknad bild, men käken får behålla sin kant
      const N = g.attributes.normal, v = new T.Vector3(), q = new T.Vector3(), W = cols + 1; if (!uv) for (let i = 0; i <= rows; i++) { v.fromBufferAttribute(N, i * W); q.fromBufferAttribute(N, i * W + cols); v.add(q).normalize(); for (const k of [i * W, i * W + cols]) N.setXYZ(k, v.x, v.y, v.z) }
      for (let i = 0; i < N.count; i++) { q.set(V[i * 3] / HEAD.x, V[i * 3 + 1] / HEAD.y * .3, V[i * 3 + 2] / HEAD.z).normalize(); v.fromBufferAttribute(N, i); v.lerp(q, calm(Math.floor(i / W) / rows) * (v.y < -.55 ? .25 : 1)).normalize(); N.setXYZ(i, v.x, v.y, v.z) } return g }
    const turn = (t, a) => { const yj = jawline(a, kind), u = .83; return t < u ? cos(t / u * Math.acos(yj)) : yj - .34 * (t - u) / (1 - u) }
    return { head: make(n(38), n(30), (t, u) => { const a = (u - .5) * TAU + PI; return skull(a, turn(t, Math.atan2(sin(a), cos(a))), kind, 0, P) }, null, t => t > .8 ? .2 : .66), face: make(n(fine ? 40 : 30), n(fine ? 40 : 30), (t, u) => { const a = (u - .5) * 2.74; return skull(a, .56 + (jawline(a, kind) + .012 - .56) * t, kind, .0019, P) }, ([x, y]) => [x / (HEAD.x * 2.1) + .5, (y + HEAD.y * .2) / (HEAD.x * 2.1) + .5], () => .5) }
  })()
}

/**
 * Huvudet och halsen som ett enda skinn. Ytan går från hjässan ned till käklinjen,
 * viker in under hakan och bakhuvudet i en mjuk båge och följer halsen ned till
 * kragen, så att det aldrig finns någon skarv mellan huvud och kropp. F = figuren.
 */
export function headAndNeck(k, F, kind, skin, hy, P = PLAIN, fine = 1) {
  const cols = Math.round(60 * fine), A = Math.round(40 * fine), B = Math.round(15 * fine), D = Math.round(7 * fine), rows = A + B + D + 1, dz = .006, y0 = F.neckY, top = Array.from({ length: cols }, (_, j) => {
    const a0 = j / cols * TAU, a = a0 - .42 * sin(a0), w = Math.atan2(sin(a), cos(a)), c = cos(a), yj = jawline(w, kind), J = skull(w, yj, kind, 0, P), H = [J[0], J[1] + hy, J[2]], low = y0 + (c > 0 ? lerp(.02, -.012, c) : lerp(.02, -.004, -c)), N = q => { const p = F.torso(q, w, .0009); return [p[0], q - y0, p[2] - dz] }
    // hörnet under käken: inåt till strupen fram, en mjuk urgröpning i nacken bak
    const n = N(low), lift = c > 0 ? lerp(.026, .03, c) : lerp(.026, .02, -c), b = ease(.15, -.75, c), C = [n[0] * (1.02 + .30 * b), max(n[1] + lift + .022 * b, H[1] - lerp(.012, .098, b)), n[2] * (1.02 + .62 * b)], E = [H[0] + (C[0] - H[0]) * lerp(.34, .10, b), H[1] - lerp(.005, .046, b) * (1 - .4 * abs(c) * (1 - b)) - .002, H[2] + (C[2] - H[2]) * lerp(.34, .07, b)] // i nacken löper bakhuvudet ned i halsen i en enda mjuk båge
    return { w, yj, H, E, C, n, N, low }
  })
  const rests = [], at = (i, j) => { const q = top[j % cols]; if (i <= A) { const p = skull(q.w, cos(i / A * Math.acos(q.yj)), kind, 0, P); return [p[0], p[1] + hy, p[2]] } if (i <= A + B) { const t = (i - A) / B, u = 1 - t; return [0, 1, 2].map(m => u * u * u * q.H[m] + 3 * u * u * t * q.E[m] + 3 * u * t * t * q.C[m] + t * t * t * q.n[m]) } return q.N(q.low - (q.low - y0 + .055) * (i - A - B) / D) }
  k.cloth('head', rows, cols, (i, j) => { const p = at(i, j), h = i <= A ? 1 : ease(-.045, .062, p[1]), t = (i - A) / B, front = max(0, cos(top[j].w)), shade = i <= A ? 0 : i <= A + B ? .5 * sin(min(1, t * 1.15) * PI) ** .8 * (.45 + .55 * front) + .2 * t * front : .2 * front * (1 - (i - A - B) / D); rests.push(p); return [...p, { head: h, chest: 1 - h }, undefined, [shade, i > A ? .12 : .04]] }, skin, true, g => {
    const N = g.attributes.normal, v = new T.Vector3(), q = new T.Vector3(); for (let n = 0; n < N.count; n++) { const i = Math.floor(n / cols), m = i <= A ? .6 * (1 - ease(.8, 1, i / A)) : 0; if (!m) continue; const p = rests[n]; q.set(p[0] / HEAD.x, (p[1] - hy) / HEAD.y * .3, p[2] / HEAD.z).normalize(); v.fromBufferAttribute(N, n).lerp(q, m).normalize(); N.setXYZ(n, v.x, v.y, v.z) }
  })
}

/**
 * Ett öra i ett stycke: ett skålat blad med kant, inneröra och snibb.
 * long = längden på alv- och orcöron, annars ett människoöra. Svaret är var snibben sitter.
 */
const lobes = {} // färdiga öron
/** Ett rundat öra i ett stycke: ytterkant, inre veck, hörselgång och snibb. Mätt med x framåt, y uppåt och z utåt. */
function shell(big, fine, long = 0) {
  return lobes[big.toFixed(2) + fine + long] ??= (() => {
    const e = v => v.map(q => q * big), blob = (c, r) => { const [x0, y0, z0] = e(c), [a, b, d] = e(r), m = min(a, b, d); return (x, y, z) => { const q = Math.hypot((x - x0) / a, (y - y0) / b, (z - z0) / d); return (q - 1) * m * (q < 1 ? 1 : max(1, q * .6)) } }, line = (P, r0, r1) => P.slice(1).map((p, i) => rod(e(P[i]), e(p), big * lerp(r0, r1, i / (P.length - 1)), big * lerp(r0, r1, (i + 1) / (P.length - 1))))
    const rim = line([[.007, .004, .005], [.0125, .013, .0075], [.0125, .023, .009], [.006, .0315, .010], [-.004, .034, .011], [-.0135, .029, .012], [-.018, .018, .0125], [-.0178, .006, .0115], [-.0145, -.006, .010], [-.009, -.016, .008], [-.003, -.0225, .006]], .0034, .0032), fold = line([[.001, .0235, .006], [-.0065, .018, .0085], [-.0095, .009, .009], [-.0095, -.001, .008], [-.005, -.0105, .0065]], .0022, .0030)
    if (long) { // spetsigt öra: samma skål och snibb nedtill, och en kant som löper ut i en smal spets
      const L = long / big, edge = line([[.010, .000, .004], [.0165, .016, .006], [.0165, L * .32, .007], [.0105, L * .62, .0065], [.0035, L * .86, .005], [-.001, L, .0035]], .0030, .0014), under = line([[-.001, L, .0035], [-.0055, L * .84, .0055], [-.0125, L * .58, .008], [-.0185, L * .30, .010], [-.0185, .010, .010], [-.0135, -.007, .009], [-.006, -.018, .006]], .0014, .0032), inner = line([[.004, L * .42, .005], [-.0065, L * .24, .0065], [-.0100, .012, .0075], [-.0070, -.004, .006]], .0014, .0026)
      const leaf = [blob([-.0005, L * .40, 0], [.0165, L * .57, .0036]), blob([.0005, -.0135, .0025], [.0095, .0095, .0045]), blob([.002, .004, -.006], [.013, .020, .010])], cup = blob([.0015, .008, .0118], [.0085, .017, .0104])
      return carve((x, y, z) => { let d = 1; for (const q of leaf) d = melt(d, q(x, y, z), .006 * big); d = -melt(-d, cup(x, y, z), .004 * big); let r = 1; for (const q of [...edge, ...under, ...inner]) r = min(r, q(x, y, z)); return melt(d, r, .0045 * big) }, e([-.028, -.030, -.020]), e([.024, L + .008, .020]), (fine ? .0026 : .0042) * big)
    }
    const body = [blob([-.002, .008, .0005], [.0165, .0265, .0042]), blob([.002, -.0205, .003], [.0085, .0095, .0048]), blob([.0125, -.002, .0045], [.0045, .0055, .0045]), blob([.004, .004, -.006], [.013, .022, .009])], bowl = blob([.0025, .002, .0125], [.0085, .0125, .0112])
    const f = (x, y, z) => { let d = 1; for (const q of body) d = melt(d, q(x, y, z), .006 * big); d = -melt(-d, bowl(x, y, z), .004 * big); let r = 1; for (const q of rim) r = melt(r, q(x, y, z), .0015 * big); for (const q of fold) r = melt(r, q(x, y, z), .0015 * big); return melt(d, r, .0045 * big) }
    return carve(f, e([-.028, -.038, -.018]), e([.024, .044, .024]), (fine ? .0021 : .0036) * big)
  })()
}
/** Ytan inuti örat är mörkare i gropen och mellan vecken, som en tecknare lägger det. */
const hollow = (x, y, z) => [min(1, 1.0 * Math.exp(-(((x - .0025) / .0062) ** 2 + ((y - .001) / .0095) ** 2)) * ease(.012, .004, z) + .7 * Math.exp(-(((Math.hypot(x + .0015, (y - .010) * .72) - .0128) / .0024) ** 2)) * ease(.0105, .007, z) * ease(.004, -.002, x) + .55 * Math.exp(-(((x - .003) / .005) ** 2 + ((y - .0275) / .003) ** 2)) * ease(.0095, .007, z)), .34]
export function ear(k, s, skin, hy, { long = 0, kind = 'f', P = PLAIN, tilt = 0, fine = 1 } = {}) {
  const big = 1 + .3 * P.ears, at = skull(s * 1.5, -.2, kind, 0, P), D = new T.Vector3(), W = new T.Vector3(), N = new T.Vector3()
  if (long) { D.set(s * .8, .36 + tilt, -.48).normalize(); N.set(s * .22, -.05, 1) } else { D.set(s * .16, 1, -.24).normalize(); N.set(s * .86, .0, .5) }
  N.addScaledVector(D, -N.dot(D)).normalize(); W.crossVectors(N, D).normalize() // W pekar längs bladets bredd
  {
    const q = big * (long ? 1.05 : kind === 'f' ? 1.12 : 1.22), M = shell(q, fine >= 1, long && long * big), F = W.clone().multiplyScalar((long ? W.y : W.z) < 0 ? -1 : 1), flip = new T.Vector3().crossVectors(F, D).dot(N) < 0, g = M.clone(), P2 = g.attributes.position, N2 = g.attributes.normal, v = new T.Vector3(), O = long ? [at[0] * .93, hy + at[1] + .006, -.002] : [at[0] * .995, hy + at[1] + .002, .004]
    const put = (A, o) => { for (let i = 0; i < A.count; i++) { v.fromBufferAttribute(A, i); A.setXYZ(i, F.x * v.x + D.x * v.y + N.x * v.z + o[0], F.y * v.x + D.y * v.y + N.y * v.z + o[1], F.z * v.x + D.z * v.y + N.z * v.z + o[2]) } }, L = M.attributes.position; let n = 0; put(P2, O); put(N2, [0, 0, 0]); if (flip) { const I = g.index.array; for (let i = 0; i < I.length; i += 3) { const t = I[i]; I[i] = I[i + 1]; I[i + 1] = t } }
    k.shape('head', g, skin, () => ({ head: 1 }), () => { const x = L.getX(n) / q, y = L.getY(n) / q, z = L.getZ(n) / q, r = long ? [min(1, .95 * Math.exp(-(((x - .001) / .006) ** 2 + ((y - .007) / .014) ** 2)) * ease(.011, .004, z) + .55 * ease(.0062, .0035, z) * ease(-.001, .002, z) * ease(.02, .05, y) * ease(1, .6, y / (long * big / q))), .4] : hollow(x, y, z); n++; return r }); g.dispose()
    v.set(...long ? [-.002, -.0215, .004] : [.002, -.0285, .003]).multiplyScalar(q); return [O[0] + F.x * v.x + D.x * v.y + N.x * v.z, O[1] + F.y * v.x + D.y * v.y + N.y * v.z, O[2] + F.z * v.x + D.z * v.y + N.z * v.z]
  }
}
/** Ett örhänge med krok i snibben, så att det hänger och inte svävar. */
export function earring(k, [x, y, z], metal, stone, drop = .022) { k.add('head', new T.TorusGeometry(.0075, .0018, 6, 14), metal, [x, y - .004, z], 1, [0, PI / 2, 0]).add('head', 'cyl', metal, [x, y - .011 - drop * .3, z], [.0026, drop * .6, .0026]).add('head', 'gem', stone, [x, y - .013 - drop, z], [.014, drop * 1.3, .014], [0, 0, 0], .15) }

const shade = (hex, k) => '#' + new T.Color(hex).multiplyScalar(k).getHexString(), mix = (a, b, t) => '#' + new T.Color(a).lerp(new T.Color(b), t).getHexString()
const INK = '#221a2b', faces = new Pool(8, t => { t.dispose(); t.image.width = t.image.height = 1 })
/** Åtta miner sida vid sida. fine = dubbel upplösning för hjälten och den man pratar med. */
function faceTexture({ iris = '#4f86b8', brow = INK, skin = '#f2c7a0', kind = 'f', makeup, scar, mark, slit, fine, open, face: P = PLAIN }) {
  const S = fine ? 1024 : 384
  return faces.take([iris, brow, skin, kind, makeup, scar, mark, slit, S, P.eyes, P.gap, P.eyeY, P.tilt, P.mouth, P.mouthY, P.brows, open].join('|'), () => {
    const c = document.createElement('canvas'); c.width = S * 4; c.height = S * 2; const g = c.getContext('2d'); g.lineCap = g.lineJoin = 'round'
    const f = kind === 'f', hag = kind === 'hag', low = mix(skin, '#8a3a3a', .46), warm = mix(skin, '#f0605f', .55), lash = mix(brow, INK, .8)
    const line = (w, col, fn) => { g.lineWidth = w; g.strokeStyle = col; g.beginPath(); fn(); g.stroke() }, fill = (col, fn) => { g.fillStyle = col; g.beginPath(); fn(); g.fill() }
    for (let e = 0; e < 8; e++) {
      g.save(); g.beginPath(); g.rect(e % 4 * S, (e >> 2) * S, S, S); g.clip(); g.translate((e % 4 + .5) * S, ((e >> 2) + .5) * S); g.scale(S / 512, S / 512)
      // luggens mjuka skugga över pannan och en varm ton längs käken, som i en färgad serie
      if (!open) { const G = g.createLinearGradient(0, -214, 0, -92); G.addColorStop(0, mix(skin, '#9a4a58', .5) + 'b8'); G.addColorStop(.55, mix(skin, '#b0606a', .42) + '66'); G.addColorStop(1, mix(skin, '#b0606a', .4) + '00'); g.fillStyle = G; g.fillRect(-256, -256, 512, 170) }
      for (const s of [-1, 1]) {
        // rodnad med några snabba streck
        const b = g.createRadialGradient(s * 134, 104, 4, s * 134, 104, 56); b.addColorStop(0, warm + (e === 4 ? 'a0' : f ? '58' : '22')); b.addColorStop(.6, warm + (e === 4 ? '50' : f ? '30' : '14')); b.addColorStop(1, warm + '00'); g.fillStyle = b; g.save(); g.translate(0, 104); g.scale(1, .58); g.translate(0, -104); g.fillRect(s * 134 - 62, 40, 124, 128); g.restore()
        if (f && e === 4) for (let i = 0; i < 3; i++) line(1.7, mix(skin, '#e0504f', .62) + '88', () => { g.moveTo(s * (112 + i * 9) - 2.5, 87); g.lineTo(s * (112 + i * 9) + 3.5, 77) })
        // djup: skugga i ögonhålan mot näsan och under brynet, och en ljus kindknota
        if (!hag) { const X = s * ((f ? 109 : 100) + P.gap * 13), Y = (f ? 22 : 12) - P.eyeY * 18, soft = (x, y, r, sx, sy, col, a) => { const G = g.createRadialGradient(0, 0, 0, 0, 0, r); G.addColorStop(0, col + a); G.addColorStop(.55, col + Math.round(parseInt(a, 16) * .42).toString(16).padStart(2, '0')); G.addColorStop(1, col + '00'); g.save(); g.translate(x, y); g.scale(sx, sy); g.fillStyle = G; g.fillRect(-r, -r, r * 2, r * 2); g.restore() }, deep = mix(skin, '#a04a52', .62), lit = mix(skin, '#ffffff', .62)
          soft(X - s * 52, Y - 26, 46, .8, 1.15, deep, f ? '6c' : '88'); soft(X + s * 4, Y - 52, 74, 1, .42, deep, f ? '66' : '78'); soft(X + s * 56, Y - 4, 34, .7, 1, deep, '48'); soft(X, Y + 58, 60, 1, .30, deep, f ? '42' : '4c'); soft(X + s * 10, Y + 82, 58, 1, .42, lit, f ? '78' : '5a') }
        g.save(); g.scale(s, 1); g.translate((f ? 109 : 100) + P.gap * 13, (f ? 22 : 12) - P.eyeY * 18); g.rotate(-P.tilt * .16); g.scale((1 + P.eyes * .2) * (f ? 1.03 : 1.06), (1 + P.eyes * .2) * (f ? 1.0 : 1.0))
        eye(e, s); g.restore()
      }
      if (mark) for (const s of [-1, 1]) { for (const [x, l, w] of [[104, 62, 9], [84, 40, 7]]) fill(mark, () => { g.moveTo(s * (x - w), 70); g.quadraticCurveTo(s * x, 66, s * (x + w), 68); g.quadraticCurveTo(s * (x - 4), 70 + l * .5, s * (x - 20), 70 + l); g.quadraticCurveTo(s * (x - 14), 70 + l * .5, s * (x - w), 70) }) } if (mark) fill(mark, () => { g.moveTo(0, -150); g.quadraticCurveTo(5, -122, 12, -112); g.quadraticCurveTo(4, -104, 0, -84); g.quadraticCurveTo(-4, -104, -12, -112); g.quadraticCurveTo(-5, -122, 0, -150) })
      nose(); g.save(); g.translate(0, (f ? 163 : 156) - P.mouthY * 14); g.scale(1 + P.mouth * .32, 1 + P.mouth * .18); g.translate(0, -148); mouth(e); g.restore(); if (scar) { line(5, mix(skin, '#7a2f35', .55), () => { g.moveTo(52, -72); g.quadraticCurveTo(82, 0, 74, 86) }); line(2, mix(skin, '#fff', .3), () => { g.moveTo(56, -70); g.quadraticCurveTo(86, 0, 78, 84) }) } if (hag) wrinkles()
      g.restore()
    }
    function eye(e, s) {
      const soft = mix(lash, skin, .42), W = f ? 52 : 47, ink = (y0, y1) => { const G = g.createLinearGradient(-W, 0, W, 0), m = mix(lash, '#7a3a3a', .42); void y0; void y1; G.addColorStop(0, m); G.addColorStop(.3, lash); G.addColorStop(1, lash); return G }
      // slutna ögon: en enda fjädrande båge
      if (e === 1 || e === 4) { const up = e === 4, y0 = up ? 20 : 12, c = up ? -34 : f ? 44 : 34, y1 = up ? 12 : 4; fill(ink(), () => { g.moveTo(-W + 6, y0); g.quadraticCurveTo(2, c - 4, W, y1); g.lineTo(W + (f ? 13 : 4), y1 - (f ? 9 : 2)); g.quadraticCurveTo(W + 4, y1 + 6, W - 3, y1 + 7); g.quadraticCurveTo(2, c + (f ? 9 : 7), -W + 6, y0) }); if (f && !up) for (const [x, y, l] of [[W * .5, 22, 11], [W * .78, 14, 12]]) line(2.6, lash, () => { g.moveTo(x, y); g.lineTo(x + l * .8, y + l * .8) }); line(2, low + '99', () => { g.moveTo(-34, up ? -26 : -14); g.quadraticCurveTo(4, up ? -44 : -28, 46, up ? -20 : -12) }); brows(e, s); return }
      if (e === 3) { fill(lash, () => { g.moveTo(-42, -20); g.quadraticCurveTo(0, -8, 32, 9); g.quadraticCurveTo(0, 16, -42, 34); g.quadraticCurveTo(-6, 16, 14, 9); g.quadraticCurveTo(-6, 0, -42, -20) }); brows(e, s); return }
      const drop = e === 2 ? (f ? 11 : 7) : e === 7 ? (f ? 18 : 11) : e === 6 ? -3 : 0, H = f ? 52 : hag ? 24 : 31, bot = f ? 49 : hag ? 18 : 28, inn = e === 2 ? 11 : 0, yi = (f ? 15 : 11) + inn * .5, yo = (f ? -7 : -4) + drop * .5
      const lid = (o = 0) => { g.moveTo(-W, yi - o * .1); g.bezierCurveTo(-W * .78, -H * .62 + drop + inn - o, -W * .28, -H - 5 + drop + inn * .5 - o, W * .1, -H + drop - o); g.bezierCurveTo(W * .5, -H + 6 + drop - o, W * .86, -H * .52 + drop * .8 - o * .8, W, yo - o * .5) }
      // vitan, med lockets blåaktiga skugga
      g.save(); g.beginPath(); lid(); g.bezierCurveTo(W * .98, bot * .5, W * .62, bot, W * .06, bot + 1); g.bezierCurveTo(-W * .46, bot, -W * .82, bot * .78, -W, yi); g.closePath(); const Wh = g.createLinearGradient(0, -H, 0, bot); Wh.addColorStop(0, hag ? '#cdbb8a' : '#b9b2d2'); Wh.addColorStop(.36, hag ? '#efe2b8' : '#e9e5f2'); Wh.addColorStop(.6, hag ? '#efe2b8' : '#fffefd'); g.fillStyle = Wh; g.fill(); g.clip()
      // iris: mörk kant, djup skugga upptill, mättad mitt och ljus som samlas i en skål nedtill
      const rx = f ? 38 : hag ? 13 : 27, ry = f ? 54 : hag ? 15 : 35, ix = f ? 1 : 1, iy = f ? -8 : -5, hot = mix(shade(iris, 1.5), '#ffffff', .34), mid = shade(iris, 1.12), G = g.createLinearGradient(0, iy - ry, 0, iy + ry); G.addColorStop(0, shade(iris, .16)); G.addColorStop(.36, shade(iris, .46)); G.addColorStop(.6, iris); G.addColorStop(.86, mid); G.addColorStop(1, hot)
      fill(shade(iris, .15), () => g.ellipse(ix, iy, rx, ry, 0, 0, TAU)); fill(G, () => g.ellipse(ix, iy, rx - 3, ry - 3, 0, 0, TAU))
      if (!hag) {
        g.save(); g.beginPath(); g.ellipse(ix, iy, rx - 3, ry - 3, 0, 0, TAU); g.clip()
        const B = g.createRadialGradient(ix, iy + ry * .82, 2, ix, iy + ry * .7, rx * .95); B.addColorStop(0, hot + 'ee'); B.addColorStop(.5, hot + '77'); B.addColorStop(1, hot + '00'); g.fillStyle = B; g.fillRect(ix - rx, iy, rx * 2, ry)
        for (let i = 0; i < 13; i++) { const a = PI * (.05 + i / 12 * .9), q = [.94, .7, .84, .62][i % 4]; line(f ? 1.7 : 1.3, (i % 3 ? mix(iris, '#ffffff', .6) : shade(iris, .5)) + (i % 3 ? '6c' : '55'), () => { g.moveTo(ix + cos(a) * rx * .44, iy + 2 + sin(a) * ry * .44); g.lineTo(ix + cos(a) * rx * q, iy + 2 + sin(a) * ry * q) }) }
        line(f ? 2.4 : 1.8, shade(iris, .34) + 'cc', () => g.ellipse(ix, iy + 1, rx * .6, ry * .6, 0, .12, PI - .12)); line(f ? 2 : 1.5, hot + 'aa', () => g.ellipse(ix, iy + 1, rx * .82, ry * .84, 0, .5, PI - .5)); g.restore()
        if (slit) { fill(shade(iris, .06), () => { g.moveTo(ix, iy - ry * .66); g.quadraticCurveTo(ix + rx * .26, iy, ix, iy + ry * .66); g.quadraticCurveTo(ix - rx * .26, iy, ix, iy - ry * .66) }) } else { const P = g.createRadialGradient(ix, iy + 3, 2, ix, iy + 1, rx * .56); P.addColorStop(0, shade(iris, .05)); P.addColorStop(.72, shade(iris, .1)); P.addColorStop(1, shade(iris, .1) + '00'); g.fillStyle = P; g.save(); g.translate(ix, iy + 1); g.scale(1, 1.24); g.translate(-ix, -iy - 1); g.fillRect(ix - rx, iy - ry, rx * 2, ry * 2); g.restore() }
      } else fill(INK, () => g.ellipse(ix, iy, 3.5, ry * .8, 0, 0, TAU))
      { const Sh = g.createLinearGradient(0, -H + drop, 0, -H + 36 + drop); Sh.addColorStop(0, shade(iris, .08) + 'dd'); Sh.addColorStop(1, shade(iris, .1) + '00'); g.fillStyle = Sh; g.fillRect(-W, -H - 24, W * 2, 62 + drop) }
      // glansdagrar: en stor uppe mot ljuset, en liten mitt emot, och en svag i skålen. De sitter åt samma håll i båda ögonen
      const lx = -s; fill('#ffffff', () => g.ellipse(ix + lx * rx * .36, iy - ry * .3 + drop * .5, rx * .27, ry * .23, -.32 * -lx, 0, TAU)); fill('#ffffffe6', () => g.ellipse(ix - lx * rx * .40, iy + ry * .36, rx * .13, ry * .12, 0, 0, TAU)); if (f) { fill('#ffffffcc', () => g.arc(ix + lx * rx * .02, iy - ry * .5 + drop * .5, 3.2, 0, TAU)); fill('#ffffff55', () => g.ellipse(ix + lx * rx * .1, iy + ry * .7, rx * .34, ry * .09, 0, 0, TAU)) }
      g.restore()
      // övre fransraden: en mjuk sammanhängande form som är hårfin vid näsan och slutar i en svepande spets
      const th = f ? 15 : hag ? 6 : 9, wx = W + (f ? 15 : 4), wy = yo - (f ? 15 : 3)
      fill(ink(), () => { g.moveTo(-W - 1, yi + 2); g.bezierCurveTo(-W * .80, -H * .66 + drop + inn - 1, -W * .3, -H - 6 - th * .7 + drop + inn * .5, W * .1, -H - th * .8 + drop); g.bezierCurveTo(W * .54, -H + 4 - th * .8 + drop, W * .9, -H * .54 - th * .8 + drop * .8, wx, wy); g.bezierCurveTo(W + 9, yo - 2, W + 4, yo + 6, W - 1, yo + 6); g.bezierCurveTo(W * .82, -H * .4 + drop * .8, W * .48, -H + 9 + drop, W * .1, -H + 4 + drop); g.bezierCurveTo(-W * .26, -H + drop + inn * .5, -W * .74, -H * .5 + drop + inn, -W - 1, yi + 2) })
      if (f) { for (const [x, y, dx, dy, w] of [[W * .60, -H + 6, 9, -11, 6], [W * .82, -H * .62, 12, -10, 6], [W * .34, -H - 4, 5, -9, 5]]) fill(lash, () => { const q = drop * .85; g.moveTo(x - w * .6, y + q - 1); g.quadraticCurveTo(x + dx * .4, y + dy * .5 + q, x + dx, y + dy + q); g.quadraticCurveTo(x + dx * .7, y + dy * .2 + q, x + w * .7, y + 5 + q) }) } // tre små fransar växer ur bandet
      // undre linjen är bara antydd
      line(f ? 2.4 : 2.2, soft, () => { g.moveTo(-W * .34, bot + 1); g.quadraticCurveTo(W * .5, bot + 3, W * .86, bot * .5) }); if (f) { line(3, lash, () => { g.moveTo(W * .56, bot * .86); g.quadraticCurveTo(W * .8, bot * .68, W * .93, bot * .3) }); for (const [x, y] of [[W * .66, bot * .82], [W * .82, bot * .62]]) line(1.9, lash, () => { g.moveTo(x, y); g.lineTo(x + 6, y + 6) }) }
      line(f ? 2.3 : 2, low + 'cc', () => { g.moveTo(-W * .62, -H * .86 + drop * .7); g.bezierCurveTo(-W * .2, -H - 21 + drop * .7, W * .4, -H - 19 + drop * .6, W * .94, -H * .62 - 8 + drop * .4) }) // vecket ovanför
      if (makeup) { g.globalAlpha = .4; line(10, makeup, () => { g.moveTo(-W * .3, -H - 11 + drop * .7); g.quadraticCurveTo(W * .4, -H - 14 + drop * .6, W + 6, -28 + drop * .5) }); g.globalAlpha = 1 }
      brows(e, s)
    }
    function brows(e, s) { // [inre x, inre y, mitt y, yttre y]
      const up = f ? -84 : -54, [a, m, o] = e === 2 ? [up + 30, up + 8, up - 8] : e === 3 || e === 6 ? [up - 20, up - 6, up + 16] : e === 4 ? [up - 4, up - 20, up - 2] : e === 7 ? s > 0 ? [up - 8, up - 26, up - 10] : [up + 18, up + 12, up + 10] : [up + 6, up - (f ? 10 : 5), up + (f ? 6 : 2)], w = (f ? 6 : hag ? 17 : 11) * (1 + P.brows * .55)
      fill(hag ? brow : mix(brow, skin, f ? .30 : .14), () => { g.moveTo(-46, a - w * .3); g.bezierCurveTo(-20, a - w - (a - m) * .5, 20, m - w * .9, 60, o); g.bezierCurveTo(24, m + w * .3, -16, a - (a - m) * .5 + w * .5, -46, a + w * .6); g.quadraticCurveTo(-50, a, -46, a - w * .3) })
    }
    function nose() { g.save(); g.translate(0, f ? 20 : 10); noseAt(); g.restore() }
    function noseAt() {
      if (hag) { line(6, low, () => { g.moveTo(-26, 96); g.quadraticCurveTo(-34, 112, -16, 116); g.moveTo(26, 96); g.quadraticCurveTo(34, 112, 16, 116) }); return }
      if (f) { // skugga längs ena sidan av näsryggen, ljus på ryggen och en dager på tippen
        const G = g.createLinearGradient(3, 0, 26, 0); G.addColorStop(0, low + '62'); G.addColorStop(1, low + '00'); fill(G, () => { g.moveTo(5, 18); g.quadraticCurveTo(6, 62, 10, 92); g.quadraticCurveTo(22, 88, 26, 74); g.quadraticCurveTo(20, 40, 24, 14) })
        const H = g.createLinearGradient(0, 14, 0, 88); H.addColorStop(0, '#ffffff00'); H.addColorStop(.6, '#ffffff4a'); H.addColorStop(1, '#ffffff10'); fill(H, () => g.ellipse(-2, 54, 4.5, 36, 0, 0, TAU)); fill('#ffffff9a', () => g.ellipse(-1, 83, 3.6, 4.6, 0, 0, TAU)); fill(low + '3c', () => { g.moveTo(-1, 93); g.quadraticCurveTo(6, 86, 7, 95); g.quadraticCurveTo(3, 100, -3, 98) }); line(2, mix(low, '#8a2f3a', .3), () => { g.moveTo(-3, 97); g.quadraticCurveTo(1, 100, 5, 97) }) } else { line(3, low + 'cc', () => { g.moveTo(13, 62); g.quadraticCurveTo(17, 78, 19, 90); g.quadraticCurveTo(16, 99, 3, 101) }); fill(low + '2e', () => { g.moveTo(9, 34); g.lineTo(20, 92); g.lineTo(5, 95) }) }
    }
    function mouth(e) {
      const y = f ? 150 : 152, dark = '#6a2630', lip = f ? mix(warm, '#d0405a', makeup ? .6 : .22) : low, w = f ? 27 : hag ? 58 : 31
      if (hag && e !== 5) { line(7, dark, () => { g.moveTo(-w, y + 6); g.quadraticCurveTo(0, y - (e === 4 ? -22 : 10), w, y + 6) }); return }
      if (e === 2 || e === 3) { fill(dark, () => { g.moveTo(-w, y - 9); g.quadraticCurveTo(0, y - 18, w, y - 9); g.quadraticCurveTo(w * .8, y + 18, 0, y + 18); g.quadraticCurveTo(-w * .8, y + 18, -w, y - 9) }); fill('#fff', () => { g.moveTo(-w * .8, y - 9); g.quadraticCurveTo(0, y - 16, w * .8, y - 9); g.lineTo(w * .7, y - 2); g.lineTo(-w * .7, y - 2) }) }
      else if (e === 4) { fill(dark, () => { g.moveTo(-w - 4, y - 11); g.quadraticCurveTo(0, y + 2, w + 4, y - 11); g.quadraticCurveTo(w * .7, y + 25, 0, y + 25); g.quadraticCurveTo(-w * .7, y + 25, -w - 4, y - 11) }); fill('#e58a8c', () => g.ellipse(0, y + 17, w * .5, 7, 0, 0, TAU)); fill('#fff', () => { g.moveTo(-w * .85, y - 8); g.quadraticCurveTo(0, y + 3, w * .85, y - 8); g.quadraticCurveTo(0, y + 10, -w * .85, y - 8) }) }
      else if (e === 5) { fill(dark, () => g.ellipse(0, y, w * .62, 13, 0, 0, TAU)); fill('#e58a8c', () => g.ellipse(0, y + 7, w * .38, 5, 0, 0, TAU)) }
      else { const q = e === 6 ? -7 : e === 7 ? -1 : 6; if (f) { if (makeup) fill(lip, () => { g.moveTo(-w * .82, y); g.quadraticCurveTo(-w * .3, y - 7, 0, y - 3); g.quadraticCurveTo(w * .3, y - 7, w * .82, y); g.quadraticCurveTo(0, y + 16, -w * .82, y) }); else { const L = g.createRadialGradient(0, y + 5, 1, 0, y + 5, 20); L.addColorStop(0, lip + 'aa'); L.addColorStop(1, lip + '00'); g.fillStyle = L; g.save(); g.translate(0, y + 5); g.scale(1, .5); g.translate(0, -y - 5); g.fillRect(-24, y - 20, 48, 50); g.restore() } if (!makeup) { const U = mix(lip, skin, .25); fill(U + '8c', () => { g.moveTo(-w * .78, y - 2); g.quadraticCurveTo(-w * .34, y - 6.5, 0, y - 3.5); g.quadraticCurveTo(w * .34, y - 6.5, w * .78, y - 2); g.quadraticCurveTo(0, y + 5, -w * .78, y - 2) }); fill(U + '78', () => { g.moveTo(-w * .62, y + 3); g.quadraticCurveTo(0, y + 17, w * .62, y + 3); g.quadraticCurveTo(0, y + 7, -w * .62, y + 3) }); const D = g.createRadialGradient(0, 0, 0, 0, 0, 17); D.addColorStop(0, low + '66'); D.addColorStop(1, low + '00'); g.save(); g.translate(0, y + 19); g.scale(1.1, .36); g.fillStyle = D; g.fillRect(-20, -20, 40, 40); g.restore() } fill('#ffffffa0', () => g.ellipse(-2, y + 9, 6.5, 2, 0, 0, TAU)) } line(f ? 2.8 : 4.2, f ? '#8a3340' : dark, () => { g.moveTo(-w, y - (e === 7 ? -3 : q * .7)); g.bezierCurveTo(-w * .5, y + q * .9, w * .5, y + q * .9, w, y - (e === 7 ? 7 : q * .7)) }); if (!f) line(3, low, () => { g.moveTo(-10, y + 20); g.quadraticCurveTo(0, y + 24, 10, y + 20) }) }
    }
    function wrinkles() { for (const s of [-1, 1]) { line(4, low, () => { g.moveTo(s * 44, 96); g.quadraticCurveTo(s * 74, 130, s * 66, 160) }); line(4, low, () => { g.moveTo(s * 70, 42); g.quadraticCurveTo(s * 100, 56, s * 134, 40) }) } for (let i = 0; i < 3; i++) line(4, low + 'aa', () => { g.moveTo(-60, -96 - i * 16); g.quadraticCurveTo(0, -86 - i * 16, 60, -96 - i * 16) }); for (const [x, y] of [[96, 118], [-60, 116], [30, -76]]) { fill(mix(skin, '#5a3a2a', .5), () => g.arc(x, y, 8, 0, TAU)); fill(mix(skin, '#fff', .3), () => g.arc(x - 2, y - 3, 3, 0, TAU)) } }
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.repeat.set(.25, .5); t.anisotropy = 4; return t
  })
}
/** Sätter ansiktet på huvudet. rig.face(i) byter min. */
export function attachFace(rig, look, size = 1) {
  const [tex, drop] = faceTexture(look), map = tex.clone(); (rig.drops ??= []).push(drop); map.needsUpdate = true; const m = new T.Mesh(headGeo(look.kind, look.fine, look.face).face, paint(new T.MeshToonMaterial({ map, gradientMap: ramp, transparent: true, alphaTest: .04, polygonOffset: true, polygonOffsetFactor: -8, polygonOffsetUnits: -40 }), { skin: true }))
  Array.isArray(size) ? m.scale.set(...size) : m.scale.setScalar(size); m.position.copy(rig.headAt); m.receiveShadow = true; m.renderOrder = 1; rig.bones.head.add(m); rig.mask = m; rig.face = i => { map.offset.set(i % 4 * .25, i < 4 ? .5 : 0) }; rig.face(0)
}
