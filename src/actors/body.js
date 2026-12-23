/**
 * Kroppen som en matematisk yta. Bål, armar och ben beskrivs av radier längs
 * kroppen, och allt som ligger utanpå (skjortor, korsetter, strumpor, plåt) är
 * samma yta lite längre ut. Därför kan kläder aldrig skära igenom kroppen, och
 * halsringning, bar midja och bara axlar är bara andra kanter på samma tyg.
 */
import { sin, cos, PI, TAU, abs, max, min, sqrt, hypot } from '../core/math.js'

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
  const f = sex === 'f', m = min(1.3, muscle + (orc ? .22 : 0)), h = hips - .5
  const S = f ? { leg: 1.03, torso: .7, shoulder: .182 + m * .022, arm: .7, hipW: .092 + h * .012 } : { leg: 1.04, torso: .77, shoulder: .222 + m * .055, arm: .77, hipW: .086 + m * .008 }
  const chestY = S.torso * .45, armY = S.torso * .87, neckY = S.torso * 1.07
  // [höjd, halv bredd, djup fram, djup bak]
  const T = f
    ? curve([[-.1, .06, .045, .05], [-.035, .178 + h * .036, .09, .122 + h * .03], [.045, .178 + h * .045, .094, .13 + h * .035], [.13, .147 + h * .025, .088, .094 + h * .012], [.225, .108 + m * .012, .074, .068], [.31, .114 + m * .012, .08, .072], [.4, .136 + m * .014, .09, .086 + m * .008], [.5, .152 + m * .018, .092, .094 + m * .01], [.575, .163 + m * .02, .078, .088 + m * .01], [.615, .171 + m * .02, .062, .072 + m * .006], [.638, .148 + m * .018, .052, .062], [.66, .1 + m * .012, .048, .055], [.682, .062 + m * .006, .045, .049], [.705, .047 + m * .004, .044, .047], [.8, .042 + m * .004, .043, .042]])
    : curve([[-.1, .06, .05, .05], [-.035, .148 + m * .014, .092, .106], [.05, .146 + m * .012, .093, .11], [.15, .134 + m * .01, .09, .092], [.25, .126 + m * .01, .088 + m * .004, .082 + m * .004], [.36, .143 + m * .024, .096 + m * .01, .092 + m * .012], [.47, .166 + m * .042, .102 + m * .018, .1 + m * .024], [.565, .18 + m * .044, .098 + m * .018, .1 + m * .024], [.645, .196 + m * .048, .076 + m * .012, .088 + m * .018], [.682, .194 + m * .046, .064, .076 + m * .012], [.712, .15 + m * .034, .056, .064 + m * .006], [.74, .096 + m * .02, .052, .057], [.772, .058 + m * .012, .05, .052], [.88, .05 + m * .01, .049, .049]])
  // byst eller bröstmuskler: två former som smälter ihop med bålen
  const B = f ? { x: .067 + bust * .017, y: .474 - bust * .02, z: .05 + bust * .028, r: .048 + bust * .054, up: 1.5, down: 1.0 - bust * .03, deep: 1.04 + bust * .17 } : { x: .08 + m * .012, y: .535, z: .046 + m * .012, r: .078 + m * .012, up: .72, down: .62, deep: .62 + m * .2 }
  // rumpan: två former baktill, på samma sätt
  const bt = f ? butt : butt * .55 + m * .12, G = { x: .066 + bt * .013 + h * .01, y: -.004 - bt * .006, z: -.05 - bt * .024, r: (f ? .072 : .06) + bt * .034, up: 1.2, down: .84, deep: 1.0 + bt * .12 }
  const swell = (y, a, B) => { // var strålen från ryggraden lämnar formen
    let best = 0; const sx = sin(a), cz = cos(a), v = (y - B.y) / (B.r * (y > B.y ? B.up : B.down)); if (abs(v) >= 1) return 0; const rr = sqrt(1 - v * v)
    for (const s of [-1, 1]) { const A = B.r * rr, D = B.r * B.deep * rr, ox = -s * B.x / A, oz = -B.z / D, dx = sx / A, dz = cz / D, a2 = dx * dx + dz * dz, b2 = ox * dx + oz * dz, c2 = ox * ox + oz * oz - 1, d = b2 * b2 - a2 * c2; if (d > 0) best = max(best, (-b2 + sqrt(d)) / a2) } return best
  }
  /** Avståndet från ryggraden till huden på höjd y åt håll a (0 = rakt fram). snug: tyg spänner över dalen mellan brösten. */
  const rad = (y, a, snug = .014) => {
    const [w, df, db] = T(y), p = 2.25, s = abs(sin(a)), c = abs(cos(a)), r = 1 / ((s / w) ** p + (c / (cos(a) > 0 ? df : db)) ** p) ** (1 / p); if (cos(a) < -.1) { const e = y < .12 ? swell(y, a, G) : 0; return e ? blend(r, e, .012 + (snug - .014) * .8) : r }
    const e = swell(y, a, B); let q = e ? blend(r, e, snug) : r
    if (!f && m > .3 && cos(a) > .6) q -= .0045 * m * (Math.exp(-((sin(a) * r / .012) ** 2)) * ease(.08, .16, y) * (1 - ease(.44, .5, y)) + [.2, .275, .35].reduce((t, k) => t + Math.exp(-(((y - k) / .009) ** 2)) * (abs(sin(a) * r) < .075 ? 1 : 0), 0) * .8)
    return q
  }
  const torso = (y, a, out = 0, snug) => { const r = rad(y, a, snug) + out; return [sin(a) * r, y, cos(a) * r] }
  const spine = y => { const t = ease(chestY - .16, chestY + .06, y), n = ease(neckY - .03, neckY + .09, y) * .55; return { hips: 1 - t, chest: t * (1 - n), head: t * n } }
  // armar och ben: radie längs lemmen, tyngdpunkt framåt eller bakåt, bredd mot djup
  const aL = S.arm * .97, half = S.arm * .5, lL = S.leg * .965, knee = S.leg * .48
  const armR = f ? curve([[-.05, .02, 0, 1], [-.03, .041 + m * .008, 0, 1], [.02, .05 + m * .01, 0, 1], [.12, .044 + m * .013, .003, 1], [half - .06, .035 + m * .007, 0, 1], [half, .0335 + m * .004, 0, 1], [half + .09, .037 + m * .008, 0, .96], [aL - .1, .026 + m * .003, 0, .9], [aL, .0225, 0, .8]])
    : curve([[-.05, .018, 0, 1], [-.034, .038 + m * .014, 0, 1], [-.004, .054 + m * .02, 0, 1], [.05, .062 + m * .026, 0, 1], [.14, .056 + m * .026, .006, 1], [half - .06, .045 + m * .012, .002, 1], [half, .043 + m * .009, 0, 1], [half + .09, .049 + m * .016, 0, .96], [aL - .1, .034 + m * .006, 0, .88], [aL, .03 + m * .003, 0, .78]])
  const legR = f ? curve([[-.05, .07 + h * .012, -.004, 1], [.02, .1 + h * .02 + bt * .004, -.006 - bt * .014, 1], [.07, .102 + h * .022 + bt * .004, -.003 - bt * .009, 1], [.14, .099 + h * .022 + m * .006, .003, 1], [.25, .085 + h * .016 + m * .008, .007, 1], [knee - .07, .061 + h * .004 + m * .004, .006, 1], [knee - .01, .0545 + m * .003, .007, 1], [knee + .05, .0495 + m * .003, -.002, 1], [knee + .14, .0565 + m * .009, -.013, 1], [knee + .3, .041 + m * .003, -.007, 1], [lL - .04, .03, 0, 1], [lL, .031, .002, 1.05]])
    : curve([[-.05, .07, 0, 1], [.02, .086 + m * .012, 0, 1], [.1, .088 + m * .02, .002, 1], [.25, .082 + m * .02, .006, 1], [knee - .06, .067 + m * .008, .006, 1], [knee, .062 + m * .006, .004, 1], [knee + .06, .058 + m * .006, -.004, 1], [knee + .15, .064 + m * .016, -.012, 1], [knee + .3, .05 + m * .006, -.006, 1], [lL - .04, .037, 0, 1], [lL, .037, .002, 1.05]])
  const limb = (R, d, a, out) => { const [r, z, k] = R(d); return [sin(a) * (r * k + out), d < 0 ? -d * (S.arm < .75 ? .66 : .72) : -d, cos(a) * (r + out) + z] }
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
      d += (f ? .78 : .5) * g_(x, .012 + bt * .003) * (1 - ease(.035, .1, y)) + .34 * ease(-.035, -.085, y) * ease(.13, .06, X); b += (f ? .32 : .12) * g_(X - G.x, .05) * g_(y - G.y + .01, .045)
    }
    d += .16 * ease(.035, .0, y) * g_(X - .15, .03); b += .3 * ease(top - .06, top + .0, y) * ease(.1, .17, X); return [near(d), b]
  }
  /** Samma sak för en lem. d = längs lemmen, a = riktning, s = sida. */
  const limbHue = (leg, d, a, s) => {
    const front = cos(a), inner = -sin(a) * s; if (!leg) return [.12 * ease(.2, 1, inner) + .2 * g_(d - half, .02) * ease(.3, 1, front), .34 * g_(d + .01, .05) + .42 * g_(d - half, .03) * ease(.1, 1, -front) + .3 * ease(aL - .05, aL, d)]
    return [.30 * ease(.1, 1, inner) * (1 - ease(.02, .24, d)) + (f ? .42 : .25) * g_(d - .088 - bt * .006, .013) * ease(.15, .8, -front) + .2 * g_(d - knee - .035, .014) * ease(.3, .9, front) + .12 * g_(d - knee, .05) * ease(.4, 1, -front) + .08 * ease(.2, 1, -front) * ease(knee + .1, knee + .2, d), .46 * g_(d - knee + .005, .032) * ease(.2, 1, front) + .14 * g_(d - .12, .09) * ease(.2, 1, -front) + .34 * ease(lL - .06, lL, d)]
  }
  return {
    hue, limbHue, S, f, m, bust, armY, chestY, neckY, aL, lL, half, knee, B, rad, torso, spine, soft: f,
    arm: (d, a, out = 0) => limb(armR, d, a, out), leg: (d, a, out = 0) => limb(legR, d, a, out), armAt: d => armR(d)[0], legAt: d => legR(d)[0],
    elbow: d => { const w = ease(half - .06, half + .06, d); return [1 - w, w] }, G, butt: bt, bend: d => { const w = ease(knee - .07, knee + .07, d); return [1 - w, w] },
    /** Hur mycket höften syns utanför linjen, för kjolar. */
    hip: a => rad(.03, a), waistY: f ? .19 : .16,
  }
}

/** Verktyg för att klä en figur. Varje plagg är en bit av kroppsytan, flyttad utåt. */
export class Tailor {
  constructor(k, F, fine = 1, bare) { this.k = k; this.F = F; this.q = fine; this.bare = bare }
  /** Väljer tyg för ett plagg. Hud får aldrig något mönster. */
  cut(color, f, u, v = 1) { if (color === this.bare || !f) this.k.cloak(null); else Array.isArray(f) ? this.k.cloak(f[0], f[1] ?? u, f[2] ?? v) : this.k.cloak(f, u, v) }
  n(v, lo = 3) { return max(lo, Math.round(v * this.q)) }
  /**
   * Plagg runt bålen. lo och hi är kanternas höjd som funktion av riktningen.
   * arc = [från, till] öppnar plagget, annars går det hela varvet.
   */
  wrap(color, lo, hi, { out = .008, arc, snug, rows, puff = 0, lift, f = 'bodice' } = {}) {
    this.cut(color, f, { bodice: 1, corset: 2, metal: 2, lace: 5, brocade: 3, scale: 4, knit: 3, leather: 2 }[f] ?? 2, { lace: 3, brocade: 2, scale: 4, silk: 1 }[f] ?? 1)
    const { k, F } = this, L = typeof lo === 'function' ? lo : () => lo, H = typeof hi === 'function' ? hi : () => hi, C = this.n(42), step = .023 / this.q, put = (y, A, t) => { const p = F.torso(y, A, out + (puff ? puff * sin(t * PI) : 0) + (lift ? lift(y, A) : 0), snug); p.push(F.spine(y)); if (color === this.bare) p[5] = F.hue(y, A); const v = (H(A) - y) / (H(A) - L(A) || 1); if (this.k.fabric) p.push([A / TAU, min(1, max(0, v))]); return p }
    // alla plagg delar samma rutnät, så att lager på lager aldrig skär genom varandra
    const g0 = arc ? Math.floor(arc[0] / TAU * C) : 0, n = arc ? Math.ceil(arc[1] / TAU * C) - g0 + 1 : C, a = j => arc ? min(arc[1], max(arc[0], (g0 + j) / C * TAU)) : j / C * TAU
    if (rows) k.cloth('hips', rows, n, (i, j) => { const A = a(j), t = i / (rows - 1), y = H(A) + (L(A) - H(A)) * t; return put(y, A, t) }, color, !arc)
    else { let top = -9, bot = 9; for (let j = 0; j < n; j++) { top = max(top, H(a(j))); bot = min(bot, L(a(j))) } const r0 = Math.ceil(top / step), R = r0 - Math.floor(bot / step) + 1; k.cloth('hips', R, n, (i, j) => { const A = a(j), h = H(A), l = min(h, L(A)); return put(min(h, max(l, (r0 - i) * step)), A, i / (R - 1)) }, color, !arc) } this.k.cloak(null); return this
  }
  /** Smal kant längs en linje på bålen. */
  trim(color, at, w = .012, { out = .012, arc, snug, f: m = 'metal' } = {}) { const f = typeof at === 'function' ? at : () => at; return this.wrap(color, a => f(a) - w / 2, a => f(a) + w / 2, { out, arc, snug, rows: 2, f: m === 'metal' ? ['metal', 6, 1] : m }) }
  /** Rem eller snöre längs punkter [höjd, riktning] på bålen. */
  strap(color, pts, w = .02, { out = .012, snug, steps = 12, f } = {}) {
    this.cut(color, f, 1, 1)
    const { k, F } = this, n = this.n(steps, 5), at = t => { const u = t * (pts.length - 1), i = min(pts.length - 2, Math.floor(u)), f = u - i, a = pts[i], b = pts[i + 1]; return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f] }
    k.cloth('hips', n, 2, (i, j) => { const t = i / (n - 1), [y, a] = at(t), [y2, a2] = at(min(1, t + .02)), [y1, a1] = at(max(0, t - .02)), r = F.rad(y, a), dy = y2 - y1, da = (a2 - a1) * r, l = hypot(dy, da) || 1, s = (j - .5) * w, Y = y + da / l * s, A = a - dy / l * s / r, p = F.torso(Y, A, out, snug); p.push(F.spine(Y)); if (f) p.push([t * pts.length, j]); return p }, color); this.k.cloak(null); return this
  }
  /** Tyg eller hud runt en arm eller ett ben, från d0 till d1 längs lemmen. */
  tube(kind, n, color, d0, d1, { out = 0, flare = 0, rows = 14, cols = 12, puff = 0, cap = false, edge, f } = {}) {
    this.cut(color, f ?? (rows <= 3 ? ['metal', 3, 1] : kind === 'arm' ? 'sleeve' : 'stocking'), kind === 'arm' ? 1 : 2, 1)
    const { k, F } = this, leg = kind === 'leg', A = kind + n, B = (leg ? 'shin' : 'fore') + n, R = this.n(rows, 3), C = this.n(cols, 7), lim = leg ? F.leg : F.arm, w = leg ? F.bend : F.elbow
    k.cloth(A, R + (cap ? 1 : 0), C, (i, j) => { const q = cap ? max(0, i - 1) : i, a = j / C * TAU, t = cap ? (q / (R - 1)) ** 1.5 : q / (R - 1), e = edge && i === R - 1 + (cap ? 1 : 0) ? edge(a) : 0, d = d0 + (d1 - d0) * t + e, o = out + flare * t * t + puff * sin(min(1, t * 1.15) * PI) ** .8, up = cap ? out * 1.5 * max(0, 1 - (d + .05) / .09) : 0, p = lim(d, a, cap && i === 0 ? -.8 * lim(d, 0, 0)[2] : o), [u, v] = w(d); p[1] += up; p.push({ [A]: u, [B]: v }); if (color === this.bare) p[5] = F.limbHue(leg, d, a, n === 'L' ? 1 : -1); return p }, color, true); this.k.cloak(null); return this
  }
  both(kind, color, d0, d1, o) { for (const n of 'RL') this.tube(kind, n, color, d0, d1, o); return this }
  /** Kant runt en lem. */
  cuff(kind, color, d, h = .016, o = {}) { return this.both(kind, color, d - h / 2, d + h / 2, { rows: 2, out: .008, ...o }) }
  /** Rock eller kjol som följer låren. arc 0 är rakt fram, slits blir en öppning i bågen. */
  skirt(color, len, { arc, top = .15, flare = .16, out = .012, pleat = 0, hem = 0, trim, fall = 1, short = 0, f } = {}) {
    const cloth_ = f ?? (pleat ? 'pleat' : trim && len > .28 ? 'hem' : 'drape'), full = arc ? (arc[1] - arc[0]) / TAU : 1; this.cut(color, cloth_, max(1, Math.round({ pleat: 3, plaid: 3, hem: 4, brocade: 5, silk: 3 }[cloth_] ?? 3) * full * 2) / 2, { brocade: max(1, Math.round(len * 5)) }[cloth_] ?? 1)
    const { k, F } = this, loop = !arc, C = this.n(arc ? 30 * (arc[1] - arc[0]) / TAU : 30, 5) * (pleat ? 2 : 1), R = max(4, this.n(len / .055, 4)), kn = F.knee, a = j => arc ? arc[0] + (arc[1] - arc[0]) * j / (C - 1) : j / C * TAU
    for (const n of 'LR') if (!k.index['hem' + n]) k.bone('hem' + n, 'leg' + n, ...k.bones[k.index['shin' + n]].l)
    /** Hur långt ut låren når åt det hållet, så att kjolen alltid ligger utanpå. */
    const thigh = (A, y) => { if (y > .06) return 0; const r = F.legAt(max(.02, min(.2, -y))) + .012, x = F.S.hipW * abs(sin(A)), q = r * r - (F.S.hipW * cos(A)) ** 2; return q > 0 ? (x + sqrt(q)) * ease(.06, -.03, y) : 0 }
    const spot = (d, A, j, more = 0) => {
      const y = top - d, body = max(F.rad(max(y, .0), A), thigh(A, y)), u = ease(0, .2, d), r = body + out + more + flare * max(0, d - .06) * (.75 + .25 * abs(sin(A))) + (pleat && j % 2 ? pleat * u : 0), x = sin(A) * r, z = cos(A) * r
      const t = ease(.1, .32, d) * .96 * fall, side = ease(-.09, .09, x), low = ease(top + kn - .1, top + kn + .06, d), calf = low * ease(.09, -.06, z), hm = low - calf, up = 1 - low
      return [x, y, z, { hips: 1 - t, legL: t * side * up, shinL: t * side * calf, hemL: t * side * hm, legR: t * (1 - side) * up, shinR: t * (1 - side) * calf, hemR: t * (1 - side) * hm }]
    }
    const L = (A, j) => len - (hem && j % 2 ? hem : 0) - short * max(0, cos(A)) ** 2
    k.cloth('hips', R, C, (i, j) => spot(L(a(j), j) * i / (R - 1), a(j), j), color, loop)
    this.k.cloak(null); if (trim) { k.cloak('metal', 8, 1); k.cloth('hips', 2, C, (i, j) => spot(L(a(j), j) - (i ? 0 : .022), a(j), j, .004), trim, loop); k.cloak(null) } return this
  }
  /** Sko i ett stycke, från häl till tå. h = klackens höjd. */
  shoe(n, color, { sole = '#2a2434', heel = .012, wide = 1, point = .5, bare } = {}) {
    const { k, F } = this, g = -(F.S.leg * .52) + .004, b = 'shin' + n, s = n === 'L' ? 1 : -1, W = (F.f ? .036 : .044) * wide, L0 = -.052, L1 = F.f ? .165 : .19, R = this.n(12, 7), C = this.n(12, 8)
    this.cut(color, bare ? null : 'leather', 1, 1); const at = (t, lift, grow) => (i, j) => { const u = i / (R - 1), A = j / C * TAU, z = L0 + (L1 - L0) * u, w = (W * (.74 + .5 * sin(min(1, u * 1.18 + .1) * PI) ** .7 * (1 - .1 * point)) + grow) * (u > .8 ? sqrt(max(.03, 1 - ((u - .8) / .2) ** 2 * .93)) : u < .08 ? .72 + u * 3.5 : 1), top = (u < .34 ? .096 : .096 - (.096 - .038) * ease(.34, .86, u)) * (u > .9 ? 1 - (u - .9) * 5 : 1), lo = lift * (1 - ease(.3, .66, u)), y = t ? (sin(A) > 0 ? lo + sin(A) * top : lo) : lo - .013 * (sin(A) < 0 ? 1 : 0); return [cos(A) * w + s * .008 * sin(u * PI), g + y + .012, z, { [b]: 1 }] }
    k.cloth(b, R, C, at(1, heel, 0), color, true); k.cloak(null); if (!bare) { k.cloth(b, R, C, at(0, heel, .005), sole, true); if (heel > .02) k.add(b, 'box', sole, [0, g + heel * .5, L0 + .026], [W * 1.25, heel + .01, .04]) } return this
  }
}
