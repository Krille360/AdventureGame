/**
 * Tyg på riktigt: kjolar, mantlar och halsdukar är nät av punkter med tyngd,
 * tröghet och luftmotstånd. De hänger i sina fästen, trycks ut ur kropp och ben,
 * håller ihop i sidled och fångar vinden. Varje kolumn i nätet är en kedja av ben,
 * så att figuren fortfarande är ett enda skinn.
 */
import * as T from 'three'
import { inside, push } from './tangle.js'
import { sin, cos, TAU, max, min, floor, hypot, abs } from '../core/math.js'

/**
 * Lägger in ett nät i skelettet. grid[kolumn][rad] = viloläget i meter från benet parent.
 * o: loop, stiff (per rad), drag, gap = avstånd till huden, stops = vilka kroppsdelar som stoppar.
 */
export function weave(k, name, parent, grid, o = {}) {
  grid.forEach((L, c) => { let up = parent; for (let r = 0; r < L.length - 1; r++) { const a = L[r], b = r ? L[r - 1] : [0, 0, 0]; k.bone(`${name}${c}_${r}`, up, a[0] - b[0], a[1] - b[1], a[2] - b[2]); up = `${name}${c}_${r}` } })
  const C = grid.length, R = grid[0].length
  /** Vikter för en punkt i nätet: u = kolumn, v = rad, räknat med decimaler. */
  const bind = (u, v) => {
    const c0 = floor(u), f = u - c0, W = {}, add = (b, w) => { if (w > .001) W[b] = (W[b] ?? 0) + w }
    for (const [c, w] of [[c0, 1 - f], [c0 + 1, f]]) { if (w < .001) continue; const i = o.loop ? (c % C + C) % C : max(0, min(C - 1, c)); if (v <= -.16) { add(parent, w); continue } const q = max(0, min(R - 2, floor(v))), t = max(-.5, min(1, v - q)); if (t < .5) { const a = v < 0 ? .5 - v / .32 : .5 - t; add(`${name}${i}_${q}`, w * (1 - a)); add(q ? `${name}${i}_${q - 1}` : parent, w * a) } else { const a = q < R - 2 ? t - .5 : 0; add(`${name}${i}_${q}`, w * (1 - a)); if (a) add(`${name}${i}_${q + 1}`, w * a) } }
    return W
  }
  return { name, parent, grid, C, R, bind, ...o }
}

const V = () => new T.Vector3(), Q = () => new T.Quaternion(), v = V(), w = V(), d = V(), t1 = V(), q = Q(), aq = Q(), iq = Q(), sum = Q(), m = new T.Matrix4()
/** Kopplar näten till en levande figur. */
export function hang(rig, nets) {
  rig.nets = nets.filter(n => rig.bones[n.name + '0_0']).map(n => {
    const flat = n.grid.flat(), N = { ...n, at: rig.bones[n.parent], rest: flat.map(p => new T.Vector3(...p)), p: flat.map(V), o: flat.map(V), goal: flat.map(V), live: false, b: [], dir: [], len: [], wide: [] }
    for (let c = 0; c < n.C; c++) for (let r = 0; r < n.R; r++) { const i = c * n.R + r; if (r < n.R - 1) { N.b[i] = rig.bones[`${n.name}${c}_${r}`]; const e = N.rest[i + 1].clone().sub(N.rest[i]); N.len[i] = e.length(); N.dir[i] = e.normalize() } const c2 = c + 1 < n.C ? c + 1 : n.loop ? 0 : -1; N.wide[i] = c2 < 0 ? 0 : N.rest[c2 * n.R + r].distanceTo(N.rest[i]) }
    // kjolens tyg vill följa låren när benen lyfts
    if (n.legs) N.leg = N.rest.map(p => { const s = p.x > 0 ? 'L' : 'R', B = rig.bones['leg' + s], L = B.position; return { s, w: min(.62, max(0, (.02 - p.y) * 4)) * (abs(p.x) < .03 ? .55 : 1), f: p.z > .05 ? 1 : p.z < -.05 ? -1 : 0, p: p.clone().sub(L) } })
    return N
  }); return rig.nets
}
const net = (rig, name) => rig.nets?.find(n => n.name === name)

/** Skjuter ut en punkt som hamnat innanför kjolen. */
function clearSkirt(S, p, gap) {
  t1.copy(p).applyMatrix4(S.inv); if (t1.y > S.top + .02) return false; const A = Math.atan2(t1.x, t1.z), u = ((A / TAU * S.C) % S.C + S.C) % S.C, c0 = floor(u) % S.C, c1 = (c0 + 1) % S.C, f = u - floor(u); let R = 0
  for (const [c, k] of [[c0, 1 - f], [c1, f]]) { let r = 0; while (r < S.R - 2 && S.loc[c * S.R + r + 1].y > t1.y) r++; const a = S.loc[c * S.R + r], b = S.loc[c * S.R + r + 1], h = a.y - b.y, e = h > .01 ? max(0, min(1, (a.y - t1.y) / h)) : 1; if (t1.y < b.y - .05 && r === S.R - 2) { R += k * 0; continue } R += k * (hypot(a.x, a.z) * (1 - e) + hypot(b.x, b.z) * e) }
  const l = hypot(t1.x, t1.z); if (l >= R + gap || l < .02) return false; const g = (R + gap) / l; t1.x *= g; t1.z *= g; p.copy(t1.applyMatrix4(S.at.matrixWorld)); return true
}
/** Håller en punkt bakom manteln eller halsdukens ände. back = kroppens bakåtriktning i världen. */
export function behind(N, p, back, side, gap) {
  const M = floor(N.C / 2) * N.R; let r = 0; if (p.y > N.p[M].y + .04 || p.y < N.p[M + N.R - 1].y) return; while (r < N.R - 2 && N.p[M + r + 1].y > p.y) r++
  const a = N.p[M + r], b = N.p[M + r + 1], h = a.y - b.y, e = h > .01 ? max(0, min(1, (a.y - p.y) / h)) : 0, half = (N.half ?? .2) * 1.15; v.subVectors(p, a); const x = v.dot(side); if (abs(x) > half) return
  let z = (a.dot(back) * (1 - e) + b.dot(back) * e); if (N.C > 1) { const c = x > 0 === N.flip ? 0 : N.C - 1, k = min(1, abs(x) / half), i = c * N.R + r; z = z * (1 - k) + k * (N.p[i].dot(back) * (1 - e) + N.p[i + 1].dot(back) * e) } const s = z + gap - p.dot(back); if (s > 0) p.addScaledVector(back, s)
}

/**
 * En kjol är alltid hel runt benen. Varje våd hör till en riktning från höften, och ska på varje höjd
 * ligga utanför det ben som når längst ut åt det hållet, väven mellan punkterna inräknad.
 * Då kan ett knä aldrig sticka igenom tyget och våderna aldrig trassla ihop sig.
 */
function around(N, solid, p, c, r, gap) {
  t1.copy(p).applyMatrix4(N.inv); const A = c / N.C * TAU, step = TAU / N.C, R0 = N.rest[c * N.R + r], dy = (N.len[0] ?? .15) * .55; let q = hypot(t1.x, t1.z), a = Math.atan2(t1.x, t1.z) - A; a = Math.atan2(Math.sin(a), Math.cos(a))
  const lim = step * .42; if (abs(a) > lim || q < .03) a = max(-lim, min(lim, a)); a += A; const x = Math.sin(a), z = Math.cos(a); let need = min(.1, hypot(R0.x, R0.z) * .5)
  for (const b of solid) { const { a: P, b: Q, r: g } = b.cap, hi = max(P.y, Q.y) + g, lo = min(P.y, Q.y) - g; if (t1.y - dy > hi || t1.y + dy < lo) continue
    for (let k = -1; k <= 1; k++) { const y = t1.y + dy * k; if (y > hi || y < lo) continue; const h = Q.y - P.y, t = max(0, min(1, abs(h) < .02 ? (k + 1) / 2 : (y - P.y) / h)), cx = P.x + (Q.x - P.x) * t, cz = P.z + (Q.z - P.z) * t, over = y - (P.y + h * t), rr = g * g - over * over; if (rr <= 0) continue
      const along = cx * x + cz * z, off = max(0, abs(cx * z - cz * x) - q * step * .5), s = rr - off * off; if (s > 0) need = max(need, along + Math.sqrt(s) + gap) } }
  need = min(need, .46); const w = max(q, need); if (w === q && x * t1.z === z * t1.x) return; t1.x = x * w; t1.z = z * w; p.copy(t1.applyMatrix4(N.at.matrixWorld))
}
const back = V(), side = V()
/** Ett steg för alla nät på figuren. wind = vindens fart [x, z] i meter per sekund. */
export function drape(rig, dt, time, wind) {
  const L = rig.nets; if (!L?.length || dt <= 0) return; dt = min(dt, .05); const n = dt > .034 ? 2 : 1, h = dt / n; rig.root.updateWorldMatrix(true, false); rig.bones.hips.updateWorldMatrix(false, true); const S = rig.root.scale.y;
  (rig.chestInv ??= new T.Matrix4()).copy(rig.bones.chest.matrixWorld).invert(); for (const c of rig.body ?? []) c.inv.copy(c.bone.matrixWorld).invert(); back.set(0, 0, -1).transformDirection(rig.bones.chest.matrixWorld); side.set(1, 0, 0).transformDirection(rig.bones.chest.matrixWorld)
  for (const N of L) {
    const M = N.at.matrixWorld, solid = rig.solidFor?.[N.stops] ?? ((rig.solidFor ??= {})[N.stops] = (rig.body ?? []).filter(c => c.stops.includes(N.stops))); N.inv ??= new T.Matrix4(); N.inv.copy(M).invert(); N.at.getWorldQuaternion(aq); N.was ??= aq.clone()
    for (let i = 0; i < N.rest.length; i++) { const g = N.goal[i].copy(N.rest[i]).applyMatrix4(M), k = N.leg?.[i]; if (k && k.w > 0) g.lerp(w.copy(k.p).applyMatrix4(rig.bones['leg' + k.s].matrixWorld), k.w) }
    if (!N.live || N.p[0].distanceToSquared(N.goal[0]) > 1.2 || abs(aq.dot(N.was)) < .86) { N.goal.forEach((g, i) => { N.p[i].copy(g); N.o[i].copy(g) }); N.live = true }
    if (N.legs) for (const c of solid) { const C = c.cap ??= { a: V(), b: V(), r: 0 }; C.a.set(...c.a).applyMatrix4(c.bone.matrixWorld).applyMatrix4(N.inv); C.b.set(...c.e).applyMatrix4(c.bone.matrixWorld).applyMatrix4(N.inv); C.r = c.r + (c.bone.name[0] === 's' || c.bone.name[0] === 'l' ? .012 + .01 * (N.C < 12) : 0) }
    N.was.copy(aq); const drag = N.drag ?? 1.1, W = hypot(...wind), gap = (N.gap ?? .012) * S
    for (let s = 1; s <= n; s++) {
      const keep = Math.exp(-drag * h)
      for (let c = 0; c < N.C; c++) {
        const i0 = c * N.R; if (s === n) N.p[i0].copy(N.goal[i0]); else N.p[i0].lerp(N.goal[i0], .5); N.o[i0].copy(N.p[i0])
        for (let r = 1; r < N.R; r++) {
          const i = i0 + r, p = N.p[i], o = N.o[i], a = time * 5.3 + p.x * 1.9 + p.z * 1.6 + r * .9 + c * .35; d.subVectors(p, o); const rel = hypot(wind[0] - d.x / h, wind[1] - d.z / h)
          o.copy(p); d.multiplyScalar(keep); if (d.lengthSq() > .09) d.setLength(.3); p.add(d); p.y -= 9.8 * h * h; const gust = .72 + .28 * sin(time * 1.7 + p.x * .3) + .2 * sin(time * 4.1 + p.z * .5), f = drag * gust * h * h
          p.x += wind[0] * f; p.z += wind[1] * f; const flap = rel * (N.flap ?? .55) * h * h * (r / N.R); p.x += sin(a) * flap; p.z += cos(a * 1.13) * flap; p.y += (sin(a * .87) * .5 + .32) * flap * (1 + W * .03)
          p.lerp(N.goal[i], 1 - Math.exp(-h * (N.stiff?.[r] ?? N.stiff?.at(-1) ?? 3)))
        }
      }
      if (N.bend) for (let c = 0; c < N.C; c++) for (let r = 1; r < N.R - 1; r++) { const i = c * N.R + r; N.p[i].lerp(d.addVectors(N.p[i - 1], N.p[i + 1]).multiplyScalar(.5), N.bend) }
      for (let it = 0; it < 2; it++) {
        // sidledes: tyget är ett stycke, det går varken att töja eller trycka ihop hur som helst
        if (N.C > 1) for (let c = 0; c < N.C - (N.loop ? 0 : 1); c++) for (let r = 1; r < N.R; r++) { const a = N.p[c * N.R + r], b = N.p[(c + 1) % N.C * N.R + r], l0 = N.wide[c * N.R + r] * S; d.subVectors(b, a); const l = d.length() || 1e-5, to = l > l0 * 1.18 ? l0 * 1.18 : l < l0 * .5 ? l0 * .5 : l; if (to !== l) { d.multiplyScalar((l - to) / l * .5); a.add(d); b.sub(d) } }
        for (let c = 0; c < N.C; c++) for (let r = 1; r < N.R; r++) {
          const i = c * N.R + r, p = N.p[i], u = N.p[i - 1], l0 = N.len[i - 1] * S; if (p.y > u.y - l0 * (N.lift ?? -.4)) p.y = u.y - l0 * (N.lift ?? -.4); 
          if (N.legs) { d.subVectors(p, u); p.copy(u).addScaledVector(d, l0 / (d.length() || 1e-5)); around(N, solid, p, c, r, gap / S); continue }
          for (const b of solid) {
            if (inside(b, p.x, p.y, p.z, gap)) p.add(push)
          }
          if (N.hug) rig.hug?.(p, N.hug)
          if (N.over) for (const q2 of N.over) { const K = net(rig, q2); if (K?.live) K.loop ? clearSkirt(K, p, gap) : behind(K, p, back, side, gap) }
          d.subVectors(p, u); p.copy(u).addScaledVector(d, l0 / (d.length() || 1e-5))
        }
      }
    }
    if (N.loop) { N.top = N.rest[0].y; N.loc ??= N.p.map(V); N.p.forEach((p, i) => N.loc[i].copy(p).applyMatrix4(N.inv)) }
    // vrid benen så att varje led pekar mot nästa punkt
    for (let c = 0; c < N.C; c++) { sum.copy(aq); for (let r = 0; r < N.R - 1; r++) { const i = c * N.R + r; v.subVectors(N.p[i + 1], N.p[i]).normalize().applyQuaternion(iq.copy(sum).invert()); q.setFromUnitVectors(N.dir[i], v); N.b[i].quaternion.copy(q); sum.multiply(q) } }
  }
  void m
}
/** På håll: ingen simulering, men kjolen följer ändå med låren så att benen inte går genom tyget. */
export function slack(rig, walk) {
  for (const N of rig.nets ?? []) { if (N.live) { N.live = false; for (const b of N.b) b?.quaternion.identity() } if (!N.legs || !walk) continue
    for (let c = 0; c < N.C; c++) { const i = c * N.R, x = N.rest[i].x, z = N.rest[i].z, B = rig.bones[x > 0 ? 'legL' : 'legR'], p = B.rotation.x, f = z > 0 ? -p : p; N.b[i].quaternion.setFromAxisAngle(v.set(1, 0, 0), (f > 0 ? p : p * .25) * min(1, abs(z) * 14)) } }
}
/** Hur djupt manteln ligger inne i kroppen just nu. Används av testet. */
export function netClash(rig, name) { let deep = 0, at = ''; const N = net(rig, name); if (N) for (let i = 0; i < N.p.length; i++) if (i % N.R) for (const c of rig.body) if (c.stops.includes(N.stops)) { const e = inside(c, N.p[i].x, N.p[i].y, N.p[i].z, 0); if (e > deep) { deep = e; at = name + '>' + c.name } } return { deep, at } }
