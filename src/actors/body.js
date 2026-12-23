/**
 * Kroppen som en matematisk yta. Bål, armar och ben beskrivs av radier längs
 * kroppen, och allt som ligger utanpå (skjortor, korsetter, strumpor, plåt) är
 * samma yta lite längre ut. Därför kan kläder aldrig skära igenom kroppen, och
 * halsringning, bar midja och bara axlar är bara andra kanter på samma tyg.
 */
import { weave } from './drape.js'
import { sin, cos, PI, TAU, abs, max, min, sqrt, hypot, lerp } from '../core/math.js'

export const ease = (a, b, v) => { const t = min(1, max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t) }
/** Mjukt största värde, så att två former smälter ihop. */
const blend = (a, b, k) => { const h = max(k - abs(a - b), 0) / k; return max(a, b) + h * h * k * .25 }
/** Mjuk kurva genom punkter [läge, v1, v2, …]. */
function curve(P) {
  return x => {
    const n = P.length; if (x <= P[0][0]) return P[0].slice(1); if (x >= P[n - 1][0]) return P[n - 1].slice(1)
    let i = 1; while (P[i][0] < x) i++; const a = P[max(0, i - 2)], b = P[i - 1], c = P[i], d = P[min(n - 1, i + 1)], h = c[0] - b[0], t = (x - b[0]) / h, t2 = t * t, t3 = t2 * t
    return b.slice(1).map((v, j) => { const k = j + 1, m0 = (c[k] - a[k]) / (c[0] - a[0] || 1) * h, m1 = (d[k] - b[k]) / (d[0] - b[0] || 1) * h; return (2 * t3 - 3 * t2 + 1) * v + (t3 - 2 * t2 + t) * m0 + (-2 * t3 + 3 * t2) * c[k] + (t3 - t2) * m1 })
  }
}

/**
 * Måtten för en figur. sex f/m, bust 0–1.6, muscle 0–1, hips 0–1, butt 0–1.5.
 * Alla höjder i bålen räknas från höftleden.
 */
export function figure({ sex = 'm', bust = .45, muscle = .4, hips = .5, butt = .5, orc = false } = {}) {
  const f = sex === 'f', m = min(1.3, muscle + (orc ? .22 : 0)), h = hips - .5, bt = f ? butt : butt * .55 + m * .12
  const S = f ? { leg: 1.03, torso: .7, shoulder: .182 + m * .022, arm: .7, up: .398, hipW: .092 + h * .012 } : { leg: 1.04, torso: .77, shoulder: .222 + m * .055, arm: .77, up: .405, hipW: .086 + m * .008 }
  const chestY = S.torso * .45, armY = S.torso * (.45 + S.up), neckY = S.torso * 1.07
  // [höjd, halv bredd, djup fram, djup bak]
  const T = f
    ? curve([[-.17, .006, .012, .012], [-.14, .02, .036, .046], [-.1, .05, .05, .06], [-.035, .17 + h * .038 + bt * .01, .09, .108 + h * .03], [.045, .175 + h * .046 + bt * .013, .094, .118 + h * .03], [.13, .149 + h * .026 + bt * .006, .088, .086 + h * .008], [.225, .108 + m * .012, .074, .068], [.31, .114 + m * .012, .08, .072], [.4, .136 + m * .014, .09, .086 + m * .008], [.5, .152 + m * .018, .092, .094 + m * .01], [.565, .162 + m * .02, .079, .089 + m * .01], [.594, .154 + m * .02, .067, .078 + m * .006], [.618, .128 + m * .018, .057, .069], [.64, .1 + m * .014, .051, .062], [.662, .077 + m * .01, .048, .055], [.688, .059 + m * .006, .045, .05], [.72, .048 + m * .004, .044, .046], [.8, .042 + m * .004, .043, .042]])
    : curve([[-.17, .008, .008, .008], [-.1, .06, .05, .05], [-.035, .148 + m * .014, .092, .106], [.05, .146 + m * .012, .093, .11], [.15, .134 + m * .01, .09, .092], [.25, .126 + m * .01, .088 + m * .004, .082 + m * .004], [.36, .143 + m * .024, .096 + m * .01, .092 + m * .012], [.47, .166 + m * .042, .102 + m * .018, .1 + m * .024], [.565, .18 + m * .044, .098 + m * .018, .1 + m * .024], [.645, .196 + m * .048, .076 + m * .012, .088 + m * .018], [.682, .194 + m * .046, .064, .076 + m * .012], [.712, .15 + m * .034, .056, .064 + m * .006], [.74, .096 + m * .02, .052, .057], [.772, .058 + m * .012, .05, .052], [.88, .05 + m * .01, .049, .049]])
  // byst eller bröstmuskler: två former som smälter ihop med bålen
  const B = f ? { x: .067 + bust * .017, y: .474 - bust * .02, z: .05 + bust * .028, r: .048 + bust * .054, up: 1.5, down: 1.0 - bust * .03, deep: 1.04 + bust * .17 } : { x: .08 + m * .012, y: .535, z: .046 + m * .012, r: .078 + m * .012, up: .72, down: .62, deep: .62 + m * .2 }
  // rumpan: två former baktill, på samma sätt
  const G = { x: .07 + bt * .012 + h * .012, y: -.016 - bt * .012, z: -.044 - bt * .015, r: (f ? .08 : .066) + bt * .026, up: 1.45, down: 1.12, deep: .98 + bt * .1 }
  let graze = 0 // hur djupt strålen går genom formen: tangerar den bara ska sammansmältningen vara noll, annars blir det ett hack
  const soft = () => ease(0, .6, graze), meet = (r, e, k) => { const q = ease(0, .34, graze); return blend(r, e > r ? r + (e - r) * q : e, .001 + k * soft()) }
  const swell = (y, a, B) => { // var strålen från ryggraden lämnar formen
    let best = 0; graze = 0; const sx = sin(a), cz = cos(a), v = (y - B.y) / (B.r * (y > B.y ? B.up : B.down)); if (abs(v) >= 1) return 0; const rr = sqrt(1 - v * v), q = v * v, kz = B.up ? v > 0 ? 1 - .74 * q : 1 - .34 * q * q : 1, kx = v > 0 ? 1 - .24 * q : 1 // formen reser sig mjukt ur bålen upptill i stället för som en hylla
    for (const s of [-1, 1]) { const A = B.r * rr, D = B.r * B.deep * rr, ox = -s * B.x * kx / A, oz = -B.z * kz / D, dx = sx / A, dz = cz / D, a2 = dx * dx + dz * dz, b2 = ox * dx + oz * dz, c2 = ox * ox + oz * oz - 1, d = b2 * b2 - a2 * c2; if (d > 0) { const q = (-b2 + sqrt(d)) / a2; if (q > best) best = q; graze = max(graze, sqrt(d) / a2 / B.r) } } return best
  }
  /** Avståndet från ryggraden till huden på höjd y åt håll a (0 = rakt fram). snug: tyg spänner över dalen mellan brösten. */
  const rad = (y, a, snug = .014) => {
    const [w, df, db] = T(y), p = 2.25, s = abs(sin(a)), c = abs(cos(a)), r = 1 / ((s / w) ** p + (c / (cos(a) > 0 ? df : db)) ** p) ** (1 / p); if (cos(a) < -.1) { const e = y < .12 ? swell(y, a, G) : 0; return e ? meet(r, e, .03 + ease(.0, .1, y) * .03 + (snug - .014) * .8) : r }
    const e = swell(y, a, B), top = f ? ease(.15, .95, (y - B.y) / (B.r * B.up)) * (.02 + bust * .035) : 0; let q = e ? meet(r, e, snug + top) : r
    if (!f && m > .3 && cos(a) > .6) q -= .0045 * m * (Math.exp(-((sin(a) * r / .012) ** 2)) * ease(.08, .16, y) * (1 - ease(.44, .5, y)) + [.2, .275, .35].reduce((t, k) => t + Math.exp(-(((y - k) / .009) ** 2)) * (abs(sin(a) * r) < .075 ? 1 : 0), 0) * .8)
    return q
  }
  /**
   * Bål, armar och ben är en enda sammanhängande yta. Varje del mäts som ett avstånd, avstånden smälter
   * ihop mjukt, och alla punkter flyttas ut till samma gemensamma yta med samma lutning och samma vikter.
   * Huden överlappar i skarvarna, och ett plagg som tar slut vid en lem sjunker in under lemmens yta.
   */
  const armY_ = S.torso * (.45 + S.up), capD = f ? .06 : .066, capV = f ? .062 + m * .008 : .078 + m * .016, legY = -.02, legD = .05
  const sdT = (x, y, z, sn, g) => { const r = hypot(x, z) - rad(y, Math.atan2(x, z), sn); return r / sqrt(1 + g * g) }
  const slope = (x, y, z, sn) => { const a = Math.atan2(x, z); return max(-3, min(3, (rad(y + .008, a, sn) - rad(y - .008, a, sn)) / .016)) }
  // axeln sluttar utåt: högst mot nacken, lägst ytterst på överarmen
  const sdA = (x, y, z) => { const dx = abs(x) - S.shoulder, d = armY_ - y, q = (capD - d + .42 * max(-.03, dx)) , R = armR(max(d, capD))[0]; return q < 0 ? hypot(dx, z) - R : hypot(dx, z, q * R / capV) - R }
  /** Insidan av låret är plattare än utsidan, så att det alltid finns ett litet mellanrum mellan benen. */
  const slim = r => min(1, (S.hipW - .015) / r)
  const sdL = (x, y, z, n) => { const d = legY - y, [r, zc, k] = legR(max(d, legD)), X = (n ? n * x : abs(x)) - S.hipW, dx = X / (X < 0 ? .5 + .5 * k * slim(r * k) : .5 + .5 * k); return d > legD ? hypot(dx, z - zc) - r : hypot(dx, z - zc, (legD - d) * r / .1) - r }
  /** Flyttar en punkt till den gemensamma ytan. mine = 't' för bålen, 'a' för armen, 'l' för benet. */
  const memo = new Map()
  const fuse = (p, mine, sn, key, side) => {
    const M = memo.get(key); if (M) return M
    let [x, y, z] = p; const up = y > .3; let g = slope(x, y, z, sn); const lim = up ? sdA : side ? (x, y, z) => sdL(x, y, z, side) : sdL
    const Kf = (x, y) => up ? (f ? .062 : .07) * ease(armY_ - .17, armY_ - .07, y) * ease(.06, .12, abs(x)) : (f ? .07 : .055) * (1 - ease(.06, .14, y)) * ease(-.21, -.11, y) * (y < -.02 ? lerp(1, ease(.02, .07, abs(x)), ease(-.02, -.07, y)) : 1)
    const u = (x, y, z) => { const K = Kf(x, y); if (K < .002) return mine === 't' ? sdT(x, y, z, sn, g) : lim(x, y, z); const a = sdT(x, y, z, sn, g), b = lim(x, y, z), h = max(K - abs(a - b), 0) / K; return min(a, b) - h * h * K * .25 }
    const E = .003, own = (x, y, z) => { const a = sdT(x, y, z, sn, g), b = lim(x, y, z); return mine === 't' ? b - a : a - b }; let o = own(x, y, z), n; const o0 = o
    if (o > -.1) for (let i = 0; i < 8; i++) { if (i) g = slope(x, y, z, sn); const v = u(x, y, z); if (abs(v) < .0004 && i) break; const gx = u(x + E, y, z) - v, gy = u(x, y + E, z) - v, gz = u(x, y, z + E) - v, l = hypot(gx, gy, gz) || 1, t = max(-.02, min(.02, v)); x -= gx / l * t; y -= gy / l * t; z -= gz / l * t }
    if (side && !up && x * side < .005) x = .005 * side // låren går aldrig över på varandras sida
    { const e = .006; n = [u(x + e, y, z) - u(x - e, y, z), u(x, y + e, z) - u(x, y - e, z), u(x, y, z + e) - u(x, y, z - e)]; const l = hypot(...n) || 1; n = n.map(v => v / l) }
    o = own(x, y, z); const r = { x, y, z, n, o, gone: o0 < (up ? -.03 : -.05) || mine === 't' && !up && y < -.108 && abs(x) < .062, deep: mine === 't' && !up ? ease(-.095, -.112, p[1]) * ease(.1, .06, abs(x)) : 0, own: mine === 't' ? .012 : .019,  w: mine !== 't' ? 1 : up ? ease(armY_ - .17, armY_ - .1, p[1]) * ease(.06, .12, abs(p[0])) : 1 - ease(.05, .14, p[1]) }; if (key !== undefined) memo.set(key, r); return r
  }
  const fieldU = (x, y, z, sn) => { const a = sdT(x, y, z, sn, slope(x, y, z, sn)), b = y > .3 ? sdA(x, y, z) : sdL(x, y, z), K = y > .3 ? .062 : .07, h = max(K - abs(a - b), 0) / K; return min(a, b) - h * h * K * .25 }
  const put = (p, q, out) => { const s = max(q.deep, out > .002 ? ease(q.own, q.own + .015, -q.o) : 0), o = out * (1 - s) - .007 * s, l = hypot(p[0], p[2]) || 1, w = q.w, v = 1 - w; const px = p[0], pz = p[2]; p[0] = q.x + (q.n[0] * w + px / l * v) * o; p[1] = q.y + q.n[1] * w * o; p[2] = q.z + (q.n[2] * w + pz / l * v) * o; p.nrm = q.n; p.mute = q.o < .004; p.drop = q.o < -.04 || q.gone; return p }
  /** Vikterna beror bara på var på kroppen punkten sitter, inte på vilken del den hör till. */
  const armW = (x, y) => { const t = ease(armY_ - .07, armY_ - .16, y); return ease(S.shoulder - .05 + .03 * t, S.shoulder + .04 - .02 * t, abs(x)) }
  const legW = (x, y, z) => { const d = legY - y; return ease(-.075, .075, d + .5 * (abs(x) - S.hipW) + (z < 0 ? .35 : .1) * z) * (ease(0, .05, abs(x)) * (1 - ease(.05, .12, d)) + ease(.05, .12, d)) }
  const torso = (y, a, out = 0, snug) => {
    const r = rad(y, a, snug), sx = sin(a), cz = cos(a), p = [sx * r, y, cz * r]
    if (y > armY_ - .17 && abs(p[0]) > .06 && y < armY_ + .08 || y < .14) return put(p, fuse(p, 't', snug, 't' + y.toFixed(4) + '|' + a.toFixed(3) + '|' + snug), out)
    // ytans verkliga lutning i stället för trianglarnas: bysten blir helt slät hur ljuset än faller
    const E = snug === undefined ? .009 : .016, da = E / r, ga = (rad(y, a + da, snug) - rad(y, a - da, snug)) / (2 * da * r), gy = (rad(y + E, a, snug) - rad(y - E, a, snug)) / (2 * E), l = hypot(1, ga, gy); p.nrm = [(sx - ga * cz) / l, -gy / l, (cz + ga * sx) / l]
    p[0] += sx * out; p[2] += cz * out; return p
  }
  const spineAt = (y, x = 0, z = 0) => { const w = spine(y), n = x > 0 ? 'L' : 'R'; if (y < .15) { const g = legW(x, y, z); if (g > .001) { w.hips *= 1 - g; w['leg' + n] = g } return w } const k = y > armY_ - .21 ? armW(x, y) * ease(armY_ - .21, armY_ - .15, y) : 0; if (k > .001) { for (const b in w) w[b] *= 1 - k; w['arm' + n] = k } return w }
  const spine = y => { const t = ease(chestY - .16, chestY + .06, y), n = ease(neckY - .03, neckY + .09, y) * .55; return { hips: 1 - t, chest: t * (1 - n), head: t * n } }
  // armar och ben: radie längs lemmen, tyngdpunkt framåt eller bakåt, bredd mot djup
  const aL = S.arm * .97, half = S.arm * .5, lL = S.leg * .965, knee = S.leg * .48
  const armR = f ? curve([[-.05, .02, 0, 1], [-.03, .041 + m * .008, 0, 1], [.02, .05 + m * .01, 0, 1], [.12, .044 + m * .013, .003, 1], [half - .06, .035 + m * .007, 0, 1], [half, .0335 + m * .004, 0, 1], [half + .09, .037 + m * .008, 0, .96], [aL - .1, .026 + m * .003, 0, .9], [aL, .0225, 0, .8]])
    : curve([[-.05, .018, 0, 1], [-.034, .038 + m * .014, 0, 1], [-.004, .054 + m * .02, 0, 1], [.05, .062 + m * .026, 0, 1], [.14, .056 + m * .026, .006, 1], [half - .06, .045 + m * .012, .002, 1], [half, .043 + m * .009, 0, 1], [half + .09, .049 + m * .016, 0, .96], [aL - .1, .034 + m * .006, 0, .88], [aL, .03 + m * .003, 0, .78]])
  const legR = f ? curve([[-.05, .07 + h * .012, -.004, 1], [.02, .103 + h * .022 + bt * .009, -.006 - bt * .008, 1], [.07, .106 + h * .025 + bt * .011, -.005 - bt * .008, 1], [.14, .1 + h * .024 + bt * .011 + m * .006, -.001 - bt * .004, 1], [.25, .083 + h * .017 + bt * .008 + m * .008, .005, 1], [knee - .07, .061 + h * .006 + bt * .003 + m * .004, .006, 1], [knee - .01, .0545 + m * .003, .007, 1], [knee + .05, .0495 + m * .003, -.002, 1], [knee + .14, .0565 + m * .009, -.013, 1], [knee + .3, .041 + m * .003, -.007, 1], [lL - .04, .03, 0, 1], [lL, .031, .002, 1.05]])
    : curve([[-.05, .07, 0, 1], [.02, .086 + m * .012, 0, 1], [.1, .088 + m * .02, .002, 1], [.25, .082 + m * .02, .006, 1], [knee - .06, .067 + m * .008, .006, 1], [knee, .062 + m * .006, .004, 1], [knee + .06, .058 + m * .006, -.004, 1], [knee + .15, .064 + m * .016, -.012, 1], [knee + .3, .05 + m * .006, -.006, 1], [lL - .04, .037, 0, 1], [lL, .037, .002, 1.05]])
  const limb = (R, d, a, out) => { const [r, z, k] = R(d); return [sin(a) * (r * k + out), d < 0 ? -d * (S.arm < .75 ? .66 : .72) : -d, cos(a) * (r + out) + z] }
  /** Ben med knäskål: en rundad skål framtill, en grop under den och mjuka sidor. */
  const shank = (d, a, out, n) => {
    const p = limb(legR, d, a, 0), c = max(0, cos(a)), [r, , k] = legR(max(d, 0)); if (n && p[0] * n < 0) p[0] *= slim(r * k)
    p[2] += c ** 5 * ((f ? .0085 : .010) * Math.exp(-(((d - knee + .002) / .025) ** 2)) - .0042 * Math.exp(-(((d - knee - .043) / .016) ** 2)) - .003 * Math.exp(-(((d - knee + .05) / .02) ** 2))); p[0] *= 1 - .05 * Math.exp(-(((d - knee - .012) / .03) ** 2))
    p[0] += sin(a) * out; p[2] += cos(a) * out; return p
  }
  /** Hudens egna toner: [skugga, rodnad] i en punkt på bålen, som en tecknare lägger dem med mjuk pensel. */
  const g_ = (v, s) => Math.exp(-((v / s) ** 2)), near = v => v
  const hue = (y, a) => {
    const r = rad(y, a), x = sin(a) * r, X = abs(x), front = cos(a) > 0, top = f ? .66 : .735; let d = 0, b = 0
    if (front) {
      if (f) { const q = min(1, bust * 1.6), lo = B.y - B.r * B.down; d += .62 * q * g_(x, .012 + bust * .004) * ease(lo, B.y - B.r * .2, y) * (1 - ease(B.y + B.r * .75, B.y + B.r * 1.25, y)); d += .5 * q * g_(y - lo - .004, .016) * ease(B.x + B.r * 1.1, B.x, X); b += .22 * q * g_(X - B.x, B.r * .8) * g_(y - B.y - B.r * .4, B.r * .7) }
      else { d += .34 * g_(y - (B.y - B.r * B.down), .014) * ease(.2, .1, X) + .26 * g_(x, .012) * ease(.3, .42, y) * (1 - ease(.6, .66, y)); d += m * .2 * g_(x, .011) * ease(.1, .16, y) * (1 - ease(.4, .46, y)) }
      d += .20 * g_(x, .013) * ease(.14, .2, y) * (1 - ease(.32, .42, y)) + .16 * g_(X - (.075 + (y - .05) * .5), .016) * ease(-.03, .03, y) * (1 - ease(.12, .2, y)) // maglinje och höftben
      d += .26 * g_(y - (top - .022 + .012 * ease(.3, 1.1, abs(a))), .009) * ease(.03, .06, X) * (1 - ease(.13, .17, X)); d += .22 * g_(x, .018) * g_(y - top - .012, .02)
    } else {
      d += .24 * g_(x, .014) * ease(.09, .2, y) * (1 - ease(.52, .64, y)) + .2 * g_(X - .036, .012) * g_(y - .1, .014)
      d += (f ? .78 : .5) * g_(x, .012 + bt * .003) * (1 - ease(.035, .1, y)); b += (f ? .2 : .08) * g_(X - G.x, .045) * g_(y - G.y - .02, .04) * ease(-.03, .03, y)
    }
    const calm = ease(.05, .16, y); return [near(d) * calm, b * calm] // höfter och ben har samma rena ton, skuggan kommer bara från ljuset
  }
  /** Samma sak för en lem. d = längs lemmen, a = riktning, s = sida. */
  const limbHue = (leg, d, a, s) => {
    const front = cos(a), inner = -sin(a) * s; if (!leg) return [.12 * ease(.12, .2, d) * ease(.2, 1, inner) + .2 * g_(d - half, .02) * ease(.3, 1, front), 0 * d + .42 * g_(d - half, .03) * ease(.1, 1, -front)]
    return [.62 * g_(hypot(sin(a) / .62, (d - knee) / .031) - 1, .2) * (.3 + .7 * ease(-.02, .02, d - knee)) * ease(.2, .6, front) + .12 * g_(d - knee, .05) * ease(.4, 1, -front) + .08 * ease(.2, 1, -front) * ease(knee + .1, knee + .2, d), .5 * g_(d - knee, .03) * ease(.3, 1, front) + .34 * ease(lL - .06, lL, d)]
  }
  return {
    hue, limbHue, S, f, m, bust, armY, chestY, neckY, aL, lL, half, knee, B, rad, torso, spine, soft: f,
    arm: (d, a, out = 0, n = 0, snug, tip) => { if (!n || d > .2) return limb(armR, d, a, out); const p = limb(armR, d, a, 0); if (tip) { p[0] *= .04; p[2] *= .04 } const q = [p[0] + n * S.shoulder, p[1] + armY_, p[2]]; put(q, fuse(q, 'a', snug, 'a' + n + d.toFixed(4) + '|' + a.toFixed(3) + (tip ? 't' : '')), out); q[0] -= n * S.shoulder; q[1] -= armY_; return q },
    leg: (d, a, out = 0, n = 0, snug) => { if (!n || d > .3) return shank(d, a, out, n); const p = shank(d, a, 0, n), q = [p[0] + n * S.hipW, p[1] + legY, p[2]]; put(q, fuse(q, 'l', snug, 'l' + n + d.toFixed(4) + '|' + a.toFixed(3) + '|' + snug, n), out); q[0] -= n * S.hipW; q[1] -= legY; return q },
    /** Vikterna för en punkt på armen eller benet, i lemmens egna mått: { ben: vikt }. */
    limbSkin: (leg, d, p, n) => { const s = n > 0 ? 'L' : 'R', g = leg ? max(ease(.13, .22, d), legW(p[0] + n * S.hipW, p[1] + legY, p[2])) : max(ease(.14, .21, d), armW(p[0] + n * S.shoulder, p[1] + armY_)), w = ease(-.07, .07, d - (leg ? knee : half)); return leg ? { ['leg' + s]: (1 - w) * g, ['shin' + s]: w * g, hips: 1 - g } : { ['arm' + s]: (1 - w) * g, ['fore' + s]: w * g, chest: 1 - g } },
    /** Hur långt ut den färdiga kroppen når på höjd y: åt håll A från ryggraden, eller rakt fram vid sidledes läge x. */
    reach: (A, y, off = 0) => { let r = .42; for (let i = 0; i < 9; i++) r -= fieldU(sin(A) * r, y, cos(A) * r) - off; return max(.03, r) },
    front: (x, y, off = 0) => { let z = .46; for (let i = 0; i < 12; i++) z -= fieldU(x, y, z, .05) - off; return max(.02, z) },
    spineAt, armAt: d => armR(d)[0], legAt: d => legR(d)[0], U: fieldU,
    elbow: d => { const w = ease(half - .06, half + .06, d); return [1 - w, w] }, G, butt: bt, bend: d => { const w = ease(knee - .07, knee + .07, d); return [1 - w, w] },
    /** Hur mycket höften syns utanför linjen, för kjolar. */
    hip: a => rad(.03, a), waistY: f ? .19 : .16,
  }
}

/** Verktyg för att klä en figur. Varje plagg är en bit av kroppsytan, flyttad utåt. */
/** Tyg sitter nära kroppen. Ordningen mellan lagren behålls, men avstånden krymps; plåt får stå ut. */
const fit = (o, f) => o <= .004 || f === 'metal' || Array.isArray(f) && f[0] === 'metal' ? o : .004 + (o - .004) * .58
const turn = (a, from) => ((a - from) % TAU + TAU) % TAU
export class Tailor {
  constructor(k, F, fine = 1, bare) { this.k = k; this.F = F; this.q = fine; this.bare = bare; this.layers = [] }
  /** Väljer tyg för ett plagg. Hud får aldrig något mönster. */
  cut(color, f, u, v = 1) { if (color === this.bare || !f) this.k.cloak(null); else Array.isArray(f) ? this.k.cloak(f[0], f[1] ?? u, f[2] ?? v) : this.k.cloak(f, u, v) }
  /** Bokför vilken del av kroppen varje plagg täcker, så att det som ligger dolt under kan tas bort i hide(). */
  layer(part, f, o) { this.layers.push({ part, clear: f === 'net' || f === 'lace', ...o }); return this.layers.length - 1 }
  /** Tar bort allt som ligger helt dolt under ett annat plagg. Det som inte finns kan aldrig sticka igenom. */
  hide() {
    const { k, layers } = this, { cov, tri } = k; if (!cov) return this; const tops = new Map(), by = {}; layers.forEach((q, i) => (by[q.part] ??= []).push(i))
    const over = v => { let r = tops.get(v); if (r === undefined) { const c = cov.get(v); r = null; if (c) { const me = layers[c[0]]; for (const i of by[me.part]) { const q = layers[i]; if (i !== c[0] && !q.clear && q.out > me.out + .0012 && q.over(c[1], c[2])) (r ??= []).push(i) } } tops.set(v, r) } return r }
    const out = []; for (let i = 0; i < tri.length; i += 3) { const a = over(tri[i]), b = a && over(tri[i + 1]), c = b && over(tri[i + 2]); if (!(c && a.some(q => b.includes(q) && c.includes(q)))) out.push(tri[i], tri[i + 1], tri[i + 2]) } k.tri = out; k.cov = null; return this
  }
  /** Plagg runt höften följer låren bara så långt som tyget räcker (benen slR och slL), sedan tar det stopp och glider över huden. */
  taut(w) { for (const n of 'LR') if (w['leg' + n]) { w['sl' + n] = w['leg' + n]; delete w['leg' + n] } }
  n(v, lo = 3) { return max(lo, Math.round(v * this.q)) }
  /**
   * Plagg runt bålen. lo och hi är kanternas höjd som funktion av riktningen.
   * arc = [från, till] öppnar plagget, annars går det hela varvet.
   */
  wrap(color, lo, hi, { out = .008, arc, snug, rows, puff = 0, lift, f = 'bodice' } = {}) {
    out = fit(out, f)
    this.cut(color, f, { bodice: 1, corset: 2, metal: 2, lace: 5, brocade: 3, scale: 4, knit: 3, leather: 2 }[f] ?? 2, { lace: 3, brocade: 2, scale: 4, silk: 1 }[f] ?? 1)
    if (out && out < .03 && (typeof hi === 'function' || hi > .5)) this.thick = max(this.thick ?? 0, out) // hur tjocka kläderna är över bröstet, för det som läggs utanpå
    const { k, F } = this, L = typeof lo === 'function' ? lo : () => lo, H = typeof hi === 'function' ? hi : () => hi, C = this.q < 1.2 ? 52 : 112, id = this.layer('hips', f, { out, over: (y, A) => (!arc || turn(A, arc[0]) > .08 && turn(A, arc[0]) < arc[1] - arc[0] - .08) && y > L(A) + (y < .1 ? .032 : .016) && y < H(A) - .016 }), put = (y, A, t) => { const p = F.torso(y, A, out + (puff ? puff * sin(t * PI) : 0) + (lift ? lift(y, A) : 0), snug); p.push(F.spineAt(p[1], p[0], p[2])); if (color === this.bare) p[5] = F.hue(y, A); else this.taut(p[3]); const v = (H(A) - y) / (H(A) - L(A) || 1); if (this.k.fabric) p.push([A / TAU, min(1, max(0, v))]); p.cov = [id, y, A]; return p }
    // alla plagg delar samma rutnät, så att lager på lager aldrig skär genom varandra
    const w = j => { const u = j / C * TAU; return u - .17 * sin(u * 2) } // tätare fram och bak, där det buktar
    let g0 = 0, n = C; if (arc) { g0 = Math.floor(arc[0] / TAU * C) + 3; while (w(g0) > arc[0]) g0--; let g1 = g0 + 1; while (w(g1) < arc[1]) g1++; n = g1 - g0 + 1 } const a = j => arc ? min(arc[1], max(arc[0], w(g0 + j))) : w(j)
    if (rows) k.cloth('hips', rows, n, (i, j) => { const A = a(j), t = i / (rows - 1), y = H(A) + (L(A) - H(A)) * t; return put(y, A, t) }, color, !arc)
    else { let top = -9, bot = 9; for (let j = 0; j < n; j++) { top = max(top, H(a(j))); bot = min(bot, L(a(j))) } const Y = this.levels(), r0 = Y.findIndex(y => y <= top + 1e-6), up = max(0, r0 < 1 ? 0 : r0 - (Y[r0] < top - 1e-6 ? 1 : 0)); let R = 1; while (Y[up + R - 1] > bot && up + R < Y.length) R++; R = max(2, R); k.cloth('hips', R, n, (i, j) => { const A = a(j), h = H(A), l = min(h, L(A)); return put(min(h, max(l, Y[up + i])), A, i / (R - 1)) }, color, !arc) } this.k.cloak(null); return this
  }
  /** Höjderna för tygets rader, uppifrån och ned: tätare där bysten eller rumpan buktar ut, så att trianglarna blir lika stora överallt. */
  levels() {
    if (this.lv) return this.lv; const { F } = this, step = this.q < 1.2 ? .021 : .0085, Y = [], A = [0, .25, .5, .8, 1.15, 1.6, 2.2, 2.7, 3]; let y = F.neckY + .12
    while (y > -.32) { Y.push(y); let g = 0; for (const a of A) g = max(g, abs(F.rad(y - .004, a, .02) - F.rad(y + .001, a, .02)) / .005, abs(F.rad(y - .012, a, .02) - F.rad(y - .006, a, .02)) / .006); y -= max(step * .26, step / sqrt(1 + g * g)) } return this.lv = Y
  }
  /** Smal kant längs en linje på bålen. */
  trim(color, at, w = .012, { out = .012, arc, snug, f: m = 'metal' } = {}) { if (typeof at === 'function') { const [a0, a1] = arc ?? [-PI, PI], n = this.n(34 * (a1 - a0) / TAU, 6) * 2; return this.strap(color, Array.from({ length: n + 1 }, (_, i) => { const a = a0 + (a1 - a0) * i / n, e = (a1 - a0) / n; return [(at(a) * 2 + at(a - e) + at(a + e) + at(a - e * 2) * .5 + at(a + e * 2) * .5) / 5, a] }), w, { out: out + .0015, snug, steps: n / this.q * 1.3, f: m === 'metal' ? 'metal' : m, long: arc ? 2 : 6 }) }
    const f = () => at; return this.wrap(color, a => f(a) - w / 2, a => f(a) + w / 2, { out, arc, snug, rows: 2, f: m === 'metal' ? ['metal', 6, 1] : m }) }
  /** Grenen: en smal bit tyg eller hud som går mellan benen, från framsidan till baksidan. */
  gusset(color, out = 0, y0 = -.098) {
    this.cut(color, null); const { k, F } = this, R = this.n(12), zf = F.rad(y0, 0) + out, zr = F.rad(y0, PI) + out; k.cloth('hips', R, 9, (i, j) => { const t = i / (R - 1), s = j / 4 - 1, e = abs(t * 2 - 1), w = .019 + .024 * e ** 3, y = y0 + .012 * e ** 6 - (.034 + out) * sin(t * PI) ** .8, c = (1 - cos(t * PI)) / 2; return [s * w, y + .010 * s * s * (1 - e), zf + (-zr - zf) * c, { hips: 1 }] }, color, false); k.cloak(null); return this
  }
  /** Rem eller snöre längs punkter [höjd, riktning] på bålen. */
  strap(color, pts, w = .02, { out = .012, snug, steps = 12, f, long } = {}) {
    out = fit(out)
    this.cut(color, f, 1, 1)
    const { k, F } = this, n = this.n(steps, 5), raw = t => { const u = t * (pts.length - 1), i = min(pts.length - 2, Math.floor(u)), f = u - i, a = pts[i], b = pts[i + 1]; return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f] }
    // lika långa bitar längs den verkliga ytan, även upp och ned över en byst
    const N = max(24, n * 3), len = [0]; { let q; for (let i = 0; i <= N; i++) { const [y, a] = raw(i / N), r = F.rad(y, a, snug), p = [sin(a) * r, y, cos(a) * r]; if (q) len.push(len[i - 1] + hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2])); q = p } }
    const at = t => { const s = t * len[N]; let i = 0, j = N; while (j - i > 1) { const m = (i + j) >> 1; if (len[m] <= s) i = m; else j = m } return raw((i + (s - len[i]) / (len[j] - len[i] || 1)) / N) }
    k.cloth('hips', n, 2, (i, j) => { const t = i / (n - 1), [y, a] = at(t), [y2, a2] = at(min(1, t + .02)), [y1, a1] = at(max(0, t - .02)), r = F.rad(y, a), dy = y2 - y1, da = (a2 - a1) * r, l = hypot(dy, da) || 1, s = (j - .5) * w, Y = y + da / l * s, A = a - dy / l * s / r, p = F.torso(Y, A, out, snug); p.push(F.spineAt(p[1], p[0], p[2])); if (color !== this.bare) this.taut(p[3]); if (f) p.push([t * (long ?? pts.length), j]); return p }, color); this.k.cloak(null); return this
  }
  /** Tyg eller hud runt en arm eller ett ben, från d0 till d1 längs lemmen. */
  tube(kind, n, color, d0, d1, { out = 0, flare = 0, rows = 14, cols = 12, puff = 0, cap = false, edge, snug, f } = {}) {
    out = fit(out, f); puff *= .85
    this.cut(color, f !== undefined ? f : (rows <= 3 ? ['metal', 3, 1] : kind === 'arm' ? 'sleeve' : 'stocking'), kind === 'arm' ? 1 : 2, 1)
    const { k, F } = this, leg = kind === 'leg', A = kind + n, R = this.n(rows > 4 ? rows * 1.35 : rows, 3), C = this.n(cols * 1.4, 9), lim = leg ? F.leg : F.arm, id = this.layer(A, f, { out, over: d => d > (cap ? -1 : d0 + .014) && d < d1 - .02 - (edge ? .05 : 0) })
    // tätare rader kring knäet så att knäskålen syns
    const N = 48, sum = [0]; if (leg && R > 8) for (let i = 0; i < N; i++) sum.push(sum[i] + 1 + 2.4 * Math.exp(-(((d0 + (d1 - d0) * (i + .5) / N - F.knee) / .06) ** 2))); const tight = u => { const s = u * sum[N]; let i = 0; while (i < N - 1 && sum[i + 1] < s) i++; return (i + (s - sum[i]) / (sum[i + 1] - sum[i])) / N }
    k.cloth(A, R + (cap ? 1 : 0), C, (i, j) => { const q = cap ? max(0, i - 1) : i, a = j / C * TAU, t = cap ? (q / (R - 1)) ** 1.5 : leg && R > 8 ? tight(q / (R - 1)) : q / (R - 1), e = edge && i === R - 1 + (cap ? 1 : 0) ? edge(a) : 0, d = d0 + (d1 - d0) * t + e, o = out + flare * t * t + puff * sin(min(1, t * 1.15) * PI) ** .8, s = n === 'L' ? 1 : -1, p = lim(d, a, o, s, snug, cap && i === 0); p.push(F.limbSkin(leg, d, p, s)); p.cov = [id, d, a]; if (color === this.bare) p[5] = F.limbHue(leg, d, a, n === 'L' ? 1 : -1); return p }, color, true); this.k.cloak(null); return this
  }
  both(kind, color, d0, d1, o) { for (const n of 'RL') this.tube(kind, n, color, d0, d1, o); return this }
  /** Kant runt en lem. */
  cuff(kind, color, d, h = .016, o = {}) { return this.both(kind, color, d - h / 2, d + h / 2, { rows: 2, out: .008, ...o }) }
  /** Hur långt ut kroppen når på höjd y åt håll A, med låren inräknade. */
  girth(A, y) { const F = this.F, a = F.rad(max(y, 0), A, .05); if (y > .08) return a; const key = A.toFixed(3) + '|' + y.toFixed(3), M = this.gm ??= new Map(); let v = M.get(key); if (v === undefined) M.set(key, v = max(a * ease(-.3, -.1, y), F.reach(A, y) + .006 * ease(.08, .0, y))); return v }
  /**
   * Rock eller kjol. Alla lager på samma figur delar ett enda nät av tyg (drape.js), som sys
   * ihop i sew() när man vet hur långt det längsta når. arc 0 är rakt fram.
   */
  skirt(color, len, o = {}) {
    const { arc, top = .15, flare = .16, out = .012, pleat = 0, hem = 0, trim, short = 0, f } = o, frill = top > .3
    if (!frill) { this.low = min(this.low ?? 0, top - len); if (!arc || arc[1] - arc[0] > 3) this.wide = max(this.wide ?? 0, out + flare * .5) }
    const make = () => {
      const cloth_ = f ?? (pleat ? 'pleat' : trim && len > .28 ? 'hem' : 'drape'), full = arc ? (arc[1] - arc[0]) / TAU : 1; this.cut(color, cloth_, max(1, Math.round({ pleat: 3, plaid: 3, hem: 4, brocade: 5, silk: 3 }[cloth_] ?? 3) * full * 2) / 2, { brocade: max(1, Math.round(len * 5)) }[cloth_] ?? 1)
      const { k, F, net } = this, loop = !arc, C = this.n(arc ? 34 * (arc[1] - arc[0]) / TAU : 34, 5) * (pleat ? 2 : 1), R = max(4, this.n(len / .034, 5)), a = j => arc ? arc[0] + (arc[1] - arc[0]) * j / (C - 1) : j / C * TAU
      const spot = (d, A, j, more = 0) => { const y = top - d, u = ease(0, .2, d), r = (frill ? F.rad(y, A) : this.girth(A, y)) + out * .7 + (frill ? 0 : .005) + more + flare * (frill ? .8 * d : 1.55 * max(0, d - .03) ** 1.45) * (.86 + .14 * abs(sin(A))) + (pleat && j % 2 ? pleat * u : 0); return [sin(A) * r, y, cos(A) * r, frill ? F.spine(y) : net.bind(((A / TAU) % 1 + 1) % 1 * net.C, (net.y0 - y) / net.step)] }
      const L = (A, j) => len - (hem && j % 2 ? hem : 0) - short * max(0, cos(A)) ** 2
      k.cloth('hips', R, C, (i, j) => spot(L(a(j), j) * i / (R - 1), a(j), j), color, loop)
      k.cloak(null); if (trim) { k.cloak('metal', 8, 1); k.cloth('hips', 2, C, (i, j) => spot(L(a(j), j) - (i ? 0 : .022), a(j), j, .004), trim, loop); k.cloak(null) }
    }
    frill ? make() : (this.loom ??= []).push(make); return this
  }
  /** Syr ihop alla kjolar och rockar till ett nät av ben och bygger dem. */
  sew() {
    if (!this.loom) return null; const y0 = .03, span = y0 - this.low, C = this.q < 1.2 ? 10 : 14, R = max(3, min(this.q < 1.2 ? 5 : 6, Math.round(span / .13) + 1)), step = span / (R - 1), w = this.wide ?? .05
    const grid = Array.from({ length: C }, (_, c) => Array.from({ length: R }, (_, r) => { const A = c / C * TAU, y = y0 - r * step, q = this.girth(A, y) + w * .4 + .14 * r * step; return [sin(A) * q, y, cos(A) * q] }))
    this.net = Object.assign(weave(this.k, 'sk', 'hips', grid, { loop: true, legs: true, stops: 'k', gap: .012, bend: .06, stiff: grid[0].map((_, r) => [30, 9, 6, 4.2, 3.4, 3][r]), drag: 1.5, flap: .6, lift: -.55 }), { y0, step }); (this.k.nets ??= []).push(this.net); for (const f of this.loom) f(); this.loom = null; return this.net
  }
  /** Sko i ett stycke, från häl till tå. h = klackens höjd. */
  shoe(n, color, { sole = '#2a2434', heel = .012, wide = 1, point = .5, bare } = {}) {
    const { k, F } = this, g = -(F.S.leg * .52) + .004, b = 'shin' + n, s = n === 'L' ? 1 : -1, W = (F.f ? .036 : .044) * wide, L0 = -.052, L1 = F.f ? .165 : .19, R = this.n(12, 7), C = this.n(12, 8)
    this.cut(color, bare ? null : 'leather', 1, 1); const at = (t, lift, grow) => (i, j) => { const u = i / (R - 1), A = j / C * TAU, z = L0 + (L1 - L0) * u, w = (W * (.74 + .5 * sin(min(1, u * 1.18 + .1) * PI) ** .7 * (1 - .1 * point)) + grow) * (u > .8 ? sqrt(max(.03, 1 - ((u - .8) / .2) ** 2 * .93)) : u < .08 ? .72 + u * 3.5 : 1), top = (u < .34 ? .096 : .096 - (.096 - .038) * ease(.34, .86, u)) * (u > .9 ? 1 - (u - .9) * 5 : 1), lo = lift * (1 - ease(.3, .66, u)), y = t ? (sin(A) > 0 ? lo + sin(A) * top : lo) : lo - .013 * (sin(A) < 0 ? 1 : 0); const end = i === 0 || i === R - 1; return [cos(A) * w * (end ? .04 : 1) + s * .008 * sin(u * PI), g + (end ? lo + (t ? .018 : .008) : y) + .012, z, { [b]: 1 }] }
    k.cloth(b, R, C, at(1, heel, 0), color, true); k.cloak(null); if (!bare) { k.cloth(b, R, C, at(0, heel, .005), sole, true); if (heel > .02) k.add(b, 'box', sole, [0, g + heel * .5, L0 + .026], [W * 1.25, heel + .01, .04]) } return this
  }
}
