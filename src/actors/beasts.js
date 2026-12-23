/** Slemmisar, fyrfotadjur och drakar. */
import * as T from 'three'
import { G } from '../core/game.js'
import { Kit, limb, lock, lathe, spawn } from '../gfx/kit.js'
import { sin, cos, PI, TAU, damp, clamp, lerp, abs, max, angle } from '../core/math.js'

const INK = '#2a2434', GOLD = '#d2a23f', cache = {}

// ---------- Slemmis ----------
export function slime(color = '#5b9ec4') {
  const model = cache['slime' + color] ??= (() => {
    const k = new Kit(), dark = new T.Color(color).multiplyScalar(.72).getStyle(), light = new T.Color(color).lerp(new T.Color('#fff'), .45).getStyle()
    k.bone('body', null, 0, 0, 0).bone('crown', 'body', 0, 1.0, 0)
    k.add('body', lathe([[.0, .02], [.74, .02], [.88, .14], [.84, .42], [.66, .74], [.4, .97], [.12, 1.07], [0, 1.09]], 18), color)
    k.add('body', lathe([[0, .01], [.98, .01], [.9, .1], [.7, .12]], 18), dark)
    k.add('body', 'orb', light, [-.36, .72, .42], [.24, .14, .1], [-.5, -.6, .5]).add('body', 'orb', light, [-.18, .86, .42], [.09, .07, .05])
    for (const s of [-1, 1]) k.add('body', 'orb', INK, [s * .25, .52, .735], [.13, .24, .07], [-.25, s * .3, 0]).add('body', 'orb', '#fff', [s * .25 - .02, .58, .765], [.045, .06, .03])
    k.add('body', 'box', INK, [0, .36, .82], [.16, .035, .03]).add('body', 'orb', '#d98790', [-.42, .4, .7], [.14, .07, .04], [0, -.5, 0]).add('body', 'orb', '#d98790', [.42, .4, .7], [.14, .07, .04], [0, .5, 0])
    k.add('crown', 'cyl', GOLD, [0, .06, 0], [.46, .13, .46]); for (let i = 0; i < 6; i++) k.add('crown', 'cone', GOLD, [sin(i * PI / 3) * .19, .19, cos(i * PI / 3) * .19], [.14, .2, .14])
    return k.bake(1.4)
  })()
  const rig = spawn(model); rig.kind = 'slime'; rig.height = 1.35
  let sq = 1, v = 0, ph = Math.random() * 6
  /** speed ger skutt, squash är målformen (1 = vila) */
  rig.animate = (dt, { speed = 0, squash = 1, dead = 0 } = {}) => {
    ph += dt * (speed > .3 ? 7.5 : 2.4)
    const hop = speed > .3 ? max(0, sin(ph)) : 0, want = dead ? .22 : squash !== 1 ? squash : speed > .3 ? .86 + hop * .4 : 1 + sin(ph) * .035
    v += (want - sq) * 210 * dt; v *= Math.exp(-11 * dt); sq = clamp(sq + v * dt, .15, 1.8)
    const w = 1 / Math.sqrt(max(.2, sq)), B = rig.bones
    B.body.scale.set(w, sq, w); B.body.position.y = hop * .55; B.crown.scale.set(1 / w, 1 / sq, 1 / w); B.crown.rotation.z = v * .03 + (dead ? 1.2 : 0)
  }
  return rig
}

// ---------- Fyrfotadjur ----------
const species = {
  Wolf: { coat: '#5b6277', belly: '#c3c8d2', H: .95, L: 1.15, r: [.27, .29, .33], neck: [0, .3, .28], head: .36, snout: .36, ear: .26, tail: .8, leg: .072, scale: 1.15, eyes: '#e0683c' },
  Deer: { coat: '#a5714a', belly: '#ead9bb', H: 1.12, L: 1.1, r: [.25, .26, .28], neck: [0, .44, .2], head: .27, snout: .27, ear: .24, tail: .2, leg: .052, scale: 1.12, antlers: true },
  Fox: { coat: '#c8683a', belly: '#f0e4cc', H: .62, L: .82, r: [.17, .18, .2], neck: [0, .22, .2], head: .28, snout: .28, ear: .24, tail: .85, leg: .045, scale: .92, bushy: true },
  Hare: { coat: '#b59c82', belly: '#f0e7d8', H: .34, L: .4, r: [.17, .17, .14], neck: [0, .16, .12], head: .22, snout: .13, ear: .42, tail: .1, leg: .04, scale: .9 },
  Horse: { coat: '#8a5234', belly: '#8a5234', H: 1.36, L: 1.3, r: [.31, .33, .34], neck: [0, .6, .44], head: .33, snout: .42, ear: .2, tail: .75, leg: .078, scale: 1.15, horse: true },
  Boar: { coat: '#5e4a42', belly: '#7b6153', H: .74, L: 1.05, r: [.3, .36, .37], neck: [0, .04, .32], head: .42, snout: .4, ear: .18, tail: .25, leg: .07, scale: 1.15, tusks: true, mane: true },
}
export function quadruped(name, coat) {
  const o = coat ? { ...species[name], coat, belly: coat } : species[name], model = cache[name + (coat ?? '')] ??= (() => {
    const k = new Kit(), { H, L } = o
    k.bone('body', null, 0, H, 0).bone('rear', 'body', 0, 0, -L * .45).bone('front', 'body', 0, .02, L * .4).bone('neck', 'front', 0, .1, .12).bone('head', 'neck', ...o.neck)
    k.bone('rump', 'rear', 0, -.02, -.16).bone('breast', 'front', 0, 0, .16).bone('t0', 'rear', 0, .1, o.horse ? -.15 : -.2).bone('t1', 't0', 0, o.horse ? -.05 : -.02, o.horse ? -.12 : -o.tail * .35).bone('t2', 't1', 0, o.horse ? -.28 : 0, o.horse ? -.08 : -o.tail * .35)
    k.tube(['rump', 'rear', 'body', 'front', 'breast'], [o.r[0] * .45, o.r[0], o.r[1] * .93, o.r[2], o.r[2] * .55], o.coat, { flat: .88 })
    k.add('front', 'orb', o.belly, [0, -o.r[2] * .3, .06], [o.r[2] * 1.5, o.r[2] * 1.5, L * .6]).add('body', 'orb', o.belly, [0, -o.r[1] * .45, 0], [o.r[1] * 1.35, o.r[1] * 1.15, L * .9])
    k.tube(['front', 'neck', 'head'], [o.r[2] * .8, o.r[2] * .7, o.head * .42], o.coat); k.add('neck', 'orb', o.belly, [0, o.neck[1] * .25, .1], [o.head * .8, o.neck[1] + .2, o.head * .8], [-.4, 0, 0])
    const h = o.head
    k.add('head', 'orb', o.coat, [0, .04, .05], [h, h * .92, h * 1.1]).add('head', lathe([[0, 0], [h * .33, .02], [h * .27, o.snout * .5], [h * .16, o.snout], [0, o.snout + .02]], 10), o.belly, [0, -.02, h * .3], 1, [PI / 2 + .1, 0, 0]).add('head', 'orb', INK, [0, .0, h * .3 + o.snout + .0], [h * .22, h * .18, h * .16])
    k.bone('jaw', 'head', 0, -.07, h * .32); k.add('jaw', lock(o.snout * .85, h * .42, -.05, .5, 3), o.belly, [0, 0, 0], 1, [PI / 2 + .12, 0, 0])
    if (name === 'Wolf' || name === 'Fox') for (const s of [-1, 1]) k.add('head', 'cone', '#f4ecd9', [s * h * .13, -.09, h * .3 + o.snout * .75], [.035, .1, .035], [PI, 0, 0])
    for (const s of [-1, 1]) {
      k.add('head', lock(o.ear, h * .42, name === 'Hare' ? -.12 : .05, .35), o.coat, [s * h * .3, h * .28, -.02], 1, [-.25, 0, -s * (name === 'Deer' || name === 'Boar' ? 1.1 : .28)])
      k.add('head', 'orb', o.eyes ?? INK, [s * h * .39, h * .14, h * .32], [.05, h * .24, h * .2], [0, 0, 0], o.eyes ? 1 : 0); if (o.eyes) k.add('head', 'box', INK, [s * h * .37, h * .27, h * .36], [.09, .025, h * .32], [.15, 0, s * .3])
      if (o.antlers) { k.add('head', lock(.62, .06, -.5, 1), '#d8c6a4', [s * .07, .14, 0], 1, [-.35, 0, -s * .5]).add('head', lock(.3, .045, .6, 1), '#d8c6a4', [s * .21, .36, -.15], 1, [.5, 0, -s * .1]).add('head', lock(.28, .045, .3, 1), '#d8c6a4', [s * .3, .52, -.27], 1, [.2, 0, -s * 1.0]) }
      if (o.tusks) k.add('head', lock(.22, .07, .8, 1), '#efe4cb', [s * .1, -.04, h * .3 + o.snout * .7], 1, [.2, 0, -s * .5])
      for (const [n, b, z] of [['F', 'front', .04], ['B', 'rear', -.02]]) {
        const id = n + (s < 0 ? 'R' : 'L'); k.bone(id, b, s * o.r[2] * .55, -.06, z).bone(id + 2, id, 0, -H * .46, 0)
        k.add(id, limb(o.leg * (n === 'B' ? 2 : 1.6), o.leg, H * .5), o.coat).add(id + 2, limb(o.leg, o.leg * .72, H * .36), o.coat).add(id + 2, 'orb', name === 'Deer' || name === 'Boar' || o.horse ? INK : o.belly, [0, -H * .4, .03], [o.leg * 2.3, H * .13, o.leg * 3.4])
      }
    }
    if (o.mane) for (let i = 0; i < 7; i++) k.add(i < 3 ? 'front' : i < 6 ? 'body' : 'rear', lock(.28, .14, -.7), INK, [0, o.r[1] * .7, .18 - (i % 3) * .2], 1, [-.5, 0, 0])
    if (o.horse) {
      const M = ['#3a3540', '#e6dfd0'].includes(o.coat) ? (o.coat === '#3a3540' ? '#1f1b26' : '#c9bfae') : '#2f2427'
      for (let i = 0; i < 18; i++) { const t = i / 17; k.add('neck', lock(.36 - t * .06, .13, .12, .35, 7), M, [0, .1 + t * .62, -.2 + t * .4 + .03], 1, [PI + .3 - t * .2, 0, (i % 2 ? 1 : -1) * (.5 + (i % 3) * .08)]) } k.add('head', lock(.28, .14, .3, .4), M, [0, .16, .02], 1, [1.5, 0, 0]); { // svansen är ett enda tagel som följer sin kedja
        const N = 14, at = t => { const u = t * 3, i = Math.min(2, Math.floor(u)), f = u - i, P = [[0, 0, 0], [0, -.05, -.12], [0, -.33, -.2], [0, -.72, -.22]], c = j => P[Math.max(0, Math.min(3, j))]; return [0, 1, 2].map(k3 => { const a = c(i - 1)[k3], b = c(i)[k3], d = c(i + 1)[k3], e = c(i + 2)[k3]; return .5 * (2 * b + (d - a) * f + (2 * a - 5 * b + 4 * d - e) * f * f + (3 * b - a - 3 * d + e) * f ** 3) }) }
        const w = t => { const u = t * 3; return { t0: Math.max(0, 1 - Math.max(0, u - .7)), t1: Math.max(0, 1 - abs(u - 1.6) / .9), t2: Math.max(0, Math.min(1, (u - 1.7))) } }
        k.band = .3; k.cloak('hair', 2, 1); k.cloth('t0', N, 12, (i, j) => { const t = i / (N - 1), p = at(t), a = j / 12 * TAU, r = (.035 + .085 * sin(Math.min(1, t * 1.25 + .06) * PI) ** .8) * (1 - .25 * t) * (j % 2 ? 1 : .86) + .004; return [p[0] + sin(a) * r * .9, p[1] - (t > .9 ? (j % 3) * .05 : 0), p[2] + cos(a) * r * .75, w(t)] }, M, true); k.cloak(null); k.band = 0
      }
      k.add('body', 'orb', '#7a3f3a', [0, .3, .02], [.62, .16, .78]).add('body', 'orb', '#6b4538', [0, .39, .02], [.42, .18, .62]).add('body', 'orb', '#6b4538', [0, .47, -.24], [.36, .2, .12]).add('body', 'cyl', '#5b3a30', [0, -.02, .02], [.66, .1, .7]); for (const s of [-1, 1]) k.add('body', 'box', '#5b3a30', [s * .335, .05, .06], [.03, .6, .06]).add('body', 'cyl', '#c99a45', [s * .37, -.28, .06], [.14, .05, .14], [PI / 2, 0, 0]).add('head', 'box', '#5b3a30', [s * .12, -.03, .28], [.02, .05, .4]); k.add('head', 'cyl', '#5b3a30', [0, 0, .32], [.27, .04, .25], [PI / 2, 0, 0])
    }
    if (name === 'Wolf') for (let i = 0; i < 9; i++) { const a = i / 9 * TAU; k.add('neck', lock(.32, .2, .2), i % 2 ? '#6b7288' : o.coat, [sin(a) * .16, .06 + cos(a) * .15, .02], 1, [-1.9 * 1 + cos(a) * .3, 0, -sin(a) * .5]) }
    if (!o.horse) k.tube(['t0', 't1', 't2'], o.bushy ? [.05, .16, .1] : [.07, name === 'Wolf' ? .11 : .06, .03], o.coat); if (!o.horse) k.add('t2', 'orb', o.bushy ? o.belly : o.coat, [0, 0, -o.tail * .15], [o.bushy ? .2 : .08, o.bushy ? .2 : .08, o.tail * .45])
    return k.bake(1.8)
  })()
  const rig = spawn(model); rig.kind = 'beast'; rig.species = name; rig.root.scale.setScalar(o.scale); rig.scale = o.scale; rig.height = (o.H + o.neck[1] + o.head) * o.scale + .3
  let ph = Math.random() * 6; const st = { howl: 0, crouch: 0, bite: 0, graze: 0, side: 0, up: 0 }
  /** crouch 0–1 inför språng, bite 0–1 öppen käft, graze 0–1, up kroppens höjning i språng */
  rig.animate = (dt, { speed = 0, crouch = 0, bite = 0, graze = 0, dead = false, up = 0, hurt = 0, howl = 0 } = {}) => {
    const B = rig.bones, run = clamp((speed - 3.2) / 3), m = clamp(speed / 2.2); ph += dt * (speed / o.scale * (name === 'Hare' ? 2.3 : o.horse ? .72 : 1.35) + (m ? 3 : 0))
    for (const [k2, v] of Object.entries({ crouch, bite, graze, up, howl, side: dead ? 1 : 0 })) st[k2] = damp(st[k2], v, k2 === 'side' ? 7 : 16, dt)
    const s = sin(ph), c = cos(ph), leg = (id, p, dir) => { const a = sin(ph + p) * lerp(.5, .95, run) * m, l = max(0, cos(ph + p)) * lerp(.55, 1.1, run) * m; B[id].rotation.x = a - st.crouch * .7 * dir - st.up * .9 * dir + st.side * .25 * dir; B[id + 2].rotation.x = (dir > 0 ? -1 : 1) * (l * (dir > 0 ? -.9 : 1)) + st.crouch * 1.1 * dir + (dir > 0 ? l * 0 : -.12) }
    leg('FR', 0, 1); leg('FL', lerp(PI, .5, run), 1); leg('BR', lerp(PI, 2.8, run), -1); leg('BL', lerp(0, 3.3, run), -1)
    B.body.position.y = rig.rest.body[1] * (1 - st.crouch * .33) * (1 - st.side) + st.side * .24 + abs(s) * .05 * m + run * max(0, s) * .1; B.body.rotation.set(run * m * c * .12 + st.crouch * .18 - st.up * .35 - hurt * .3, 0, st.side * 1.5)
    B.front.rotation.x = -run * c * .16; B.rear.rotation.x = run * c * .2
    B.neck.rotation.x = -st.howl * .75 + st.graze * (name === 'Hare' ? .4 : 1.1) + st.crouch * .3 - st.up * .1 + sin(ph * .5) * .03 + run * .25 - hurt * .5; B.head.rotation.x = -st.howl * .7 + st.graze * .5 - st.bite * .45 - run * .2; B.jaw.rotation.x = st.bite * .85 + (st.graze > .5 ? abs(sin(G.time * 7)) * .15 : 0)
    B.t0.rotation.set((o.horse ? .12 : o.bushy ? -.1 : .55) - run * .55 + st.crouch * .4, sin(G.time * 3 + ph * .3) * .25, 0); B.t1.rotation.set(-.1, sin(G.time * 3 - .8) * .3, 0); B.t2.rotation.set(-.15, sin(G.time * 3 - 1.6) * .3, 0)
  }
  return rig
}

// ---------- Drakar ----------
export const dragonKinds = {
  frost: { hide: '#5c7f9b', dark: '#3a536e', belly: '#d5e2e4', web: '#87b4c4', horn: '#e6ecec', glow: '#a5e6f2' },
  fire: { hide: '#8e3a35', dark: '#5b252b', belly: '#dcaf72', web: '#c4613b', horn: '#3a2c30', glow: '#ffb14a' },
  moon: { hide: '#686a88', dark: '#444563', belly: '#e0d8bf', web: '#b3a46c', horn: '#efe6c6', glow: '#ffe9a0' },
  ash: { hide: '#4d4159', dark: '#322a40', belly: '#8f7c93', web: '#79457f', horn: '#cbbfae', glow: '#d478e8' },
  gold: { hide: '#c9983a', dark: '#8a5f24', belly: '#fff0c4', web: '#e8c25a', horn: '#fff6de', glow: '#ffe27a' },
  sea: { hide: '#2f7f8a', dark: '#1f525e', belly: '#cfeae0', web: '#58b8b0', horn: '#e6e0c8', glow: '#8ff0e0' },
  mire: { hide: '#5f6b3a', dark: '#3f4628', belly: '#b8ad72', web: '#7f8a3a', horn: '#8a7a5a', glow: '#c6f05a' },
  storm: { hide: '#5a6aa8', dark: '#363f70', belly: '#dfe6f4', web: '#8f9ce0', horn: '#f4f6ff', glow: '#b8d4ff' },
}
const TAIL = 8
export function dragon(kind) {
  const c = dragonKinds[kind], k = new Kit()
  k.bone('body', null, 0, 2.35, 0).bone('chest', 'body', 0, .15, 1.35).bone('rear', 'body', 0, -.05, -1.25)
  k.bone('n1', 'chest', 0, .35, .85).bone('n2', 'n1', 0, .55, .62).bone('n3', 'n2', 0, .62, .5).bone('n4', 'n3', 0, .5, .5).bone('head', 'n4', 0, .25, .5).bone('jaw', 'head', 0, -.16, .18)
  for (let i = 0; i < TAIL; i++) k.bone('t' + i, i ? 't' + (i - 1) : 'rear', 0, i ? -.06 : 0, i ? -.95 : -.75)
  k.tube(['t0', 'rear', 'body', 'chest', 'n1'].slice(), [.62, .95, 1.12, 1.18, .7], c.hide, { sides: 14, squash: 1.08 })
  k.tube(['chest', 'n1', 'n2', 'n3', 'n4', 'head'], [.92, .7, .5, .4, .36, .32], c.hide, { sides: 12 })
  k.tube(['rear', ...Array.from({ length: TAIL }, (_, i) => 't' + i)], [.9, .7, .58, .48, .39, .3, .22, .15, .05], c.hide, { sides: 10 })
  // ljus buk som går från svansen till hakan
  k.tube(['t0', 'rear', 'body', 'chest', 'n1'], [.5, .8, .96, 1.0, .62], c.belly, { sides: 14, shift: -.33 })
  k.tube(['chest', 'n1', 'n2', 'n3', 'n4', 'head'], [.7, .6, .46, .385, .35, .3], c.belly, { sides: 12, shift: -.36 })
  k.tube(['t0', 't1', 't2', 't3', 't4', 't5'], [.44, .37, .3, .24, .18, .1], c.belly, { sides: 10, shift: -.38 })
  // ryggkam
  const spine = [['n4', .34, .3], ['n3', .4, .42], ['n2', .46, .52], ['n1', .62, .62], ['chest', 1.05, .8], ['body', 1.05, .9], ['rear', .85, .75], ...Array.from({ length: TAIL }, (_, i) => ['t' + i, .5 - i * .055, .62 - i * .055])]
  for (const [b, y, h] of spine) for (let i = 0; i < 2; i++) k.add(b, lock(h, h * .55, -.5, .3), i ? c.dark : c.horn, [0, y * .82, -i * .45], 1, [-.55, 0, 0])
  for (const s of [-1, 1]) for (const [b, y, z] of [['chest', .5, .4], ['chest', .45, -.3], ['body', .5, 0], ['rear', .4, .2], ['n1', .2, .1]]) k.add(b, lock(.5, .34, -.6, .4), c.dark, [s * .82, y, z], 1, [-1.2, 0, -s * .7])
  // huvud
  const H = (...a) => k.add('head', ...a)
  H('round', c.hide, [0, .1, .02], [.92, .74, 1.0]); H(lathe([[0, 0], [.4, .05], [.34, .5], [.25, 1.0], [.12, 1.2], [0, 1.23]], 10), c.hide, [0, .06, .22], [1, 1, .78], [PI / 2 + .1, 0, 0]); H('round', c.dark, [0, .27, .5], [.42, .24, 1.0], [.18, 0, 0])
  k.add('jaw', lathe([[0, 0], [.33, .04], [.27, .5], [.13, 1.02], [0, 1.06]], 9), c.dark, [0, -.02, .02], [1, 1, .5], [PI / 2 + .05, 0, 0]).add('jaw', lock(.8, .24, .15, .4), '#b0454f', [0, .08, .15], 1, [PI / 2 - .1, 0, 0])
  for (const s of [-1, 1]) {
    H(lock(1.35, .3, -.75, 1), c.horn, [s * .3, .34, -.18], 1, [-1.0, 0, -s * .42]); H(lock(.6, .18, -.5, 1), c.horn, [s * .42, .1, -.2], 1, [-1.35, 0, -s * .9]); H(lock(.4, .16, -.4, .5), c.dark, [s * .4, -.1, -.05], 1, [-1.7, 0, -s * 1.1])
    H('orb', INK, [s * .36, .2, .38], [.14, .23, .4], [.1, s * .15, 0]); H('orb', c.glow, [s * .4, .2, .43], [.09, .13, .25], [.15, s * .15, 0], 1); H(lock(.62, .2, .25, .55), c.dark, [s * .3, .27, .72], 1, [-PI / 2 + .35, 0, s * .12]); H('orb', INK, [s * .11, .16, 1.38], [.08, .07, .12])
    for (let i = 0; i < 5; i++) { H('cone', '#efe6d2', [s * (.3 - i * .042), -.1, .48 + i * .2], [.075, .22 + (i === 4 ? .12 : 0), .075], [PI, 0, 0]); k.add('jaw', 'cone', '#efe6d2', [s * (.24 - i * .035), .12, .32 + i * .16], [.06, .17, .06]) }
    // ben
    for (const [n, b, z, w] of [['F', 'chest', .15, 1], ['B', 'rear', .05, 1.18]]) {
      const id = n + (s < 0 ? 'R' : 'L'); k.bone(id, b, s * .92, -.2, z).bone(id + 2, id, s * .12, -1.05, n === 'F' ? -.15 : .3).bone(id + 3, id + 2, 0, n === 'F' ? -.95 : -.88, n === 'F' ? .1 : -.25)
      k.add(id, 'orb', c.hide, [0, -.25, 0], [.85 * w, 1.35 * w, 1.0 * w]).add(id, limb(.4 * w, .27 * w, 1.05), c.hide, [0, 0, 0], 1, [n === 'F' ? .12 : -.28, 0, s * .1]).add(id + 2, limb(.29 * w, .2, .9), c.hide, [0, 0, 0], 1, [n === 'F' ? -.1 : .28, 0, 0]).add(id + 2, lock(.4, .2, -.4, .5), c.horn, [0, 0, -.2], 1, [-1.6, 0, 0])
      k.add(id + 3, 'round', c.dark, [0, -.06, .14], [.6, .3, .8]); for (let i = -1; i < 2; i++) k.add(id + 3, lock(.42, .15, -.5, 1), c.horn, [i * .19, -.04, .45], 1, [PI / 2 - .1, i * .25, 0])
    }
    // vingar
    const w = s < 0 ? 'R' : 'L'
    k.bone('w1' + w, 'chest', s * .7, .78, -.1).bone('w2' + w, 'w1' + w, s * 2.1, .75, -.5).bone('w3' + w, 'w2' + w, s * 2.5, .1, .9)
    const F = [[3.9, -.1, -.5], [3.2, -.2, -2.6], [1.7, -.2, -3.9]]
    F.forEach((_, i) => k.bone('f' + i + w, 'w3' + w, 0, 0, 0).bone('g' + i + w, 'f' + i + w, s * F[i][0] * .55, F[i][1] * .5 + .12, F[i][2] * .55))
    const seg = (b, to, r) => { const v = new T.Vector3(...to), l = v.length(), q = new T.Euler().setFromQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0, -1, 0), v.normalize())); k.add(b, limb(r, r * .62, l, 7), c.hide, [0, 0, 0], 1, [q.x, q.y, q.z]) }
    seg('w1' + w, [s * 2.1, .75, -.5], .27); seg('w2' + w, [s * 2.5, .1, .9], .2); k.add('w3' + w, lock(.6, .18, -.5, 1), c.horn, [0, 0, 0], 1, [.7, 0, 0])
    F.forEach((f, i) => { const m = [s * f[0] * .55, f[1] * .5 + .12, f[2] * .55]; seg('f' + i + w, m, .11); seg('g' + i + w, [s * f[0] - m[0], f[1] - m[1], f[2] - m[2]], .07) })
    const tip = i => ['g' + i + w, [s * F[i][0] * .45, F[i][1] * .5 - .12, F[i][2] * .45]], mid = i => ['g' + i + w, [0, 0, 0]], root = ['w3' + w, [0, 0, 0]]
    k.web([root, mid(0), tip(0), mid(1), tip(1), mid(2), tip(2), ['w2' + w, [0, 0, 0]], ['w1' + w, [0, 0, 0]], ['w1' + w, [s * .2, -.5, -1.9]], ['w2' + w, [s * .2, -.5, -2.5]], ['g0' + w, [s * 1.1, -.25, -1.6]], ['g1' + w, [s * .2, -.25, -1.8]]],
      [[0, 1, 3], [1, 2, 11], [1, 11, 3], [3, 11, 4], [0, 3, 5], [3, 4, 12], [3, 12, 5], [5, 12, 6], [0, 5, 7], [5, 6, 10], [5, 10, 7], [7, 10, 9], [7, 9, 8]], c.web)
  }
  k.bone('gl', 'n2', 0, -.05, .42).add('gl', 'orb', c.glow, [0, 0, 0], [.62, .9, .5], [-.7, 0, 0], 1).bone('gl2', 'chest', 0, .1, .92).add('gl2', 'orb', c.glow, [0, 0, 0], [.8, .9, .5], [-.4, 0, 0], 1)
  const rig = spawn(k.bake(9)); rig.kind = 'dragon'; let heat = 0; rig.colors = c; rig.scale = 1.9; rig.root.scale.setScalar(rig.scale); rig.height = 9
  const cur = {}, set = (dt, n, x, y = 0, z = 0, r = 7) => { const o = cur[n] ??= [x, y, z]; o[0] = damp(o[0], x, r, dt); o[1] = damp(o[1], y, r, dt); o[2] = damp(o[2], z, r, dt); rig.bones[n].rotation.set(...o) }
  let ph = 0, flapPh = 0
  /**
   * fold 1 = vingarna infällda, flap = slagkraft, look = [gir, nick] mot målet,
   * jaw 0–1, rear 0–1 stegrar sig, crouch 0–1, tail = svep i radianer, sleep, dead
   */
  rig.animate = (dt, { speed = 0, fold = 1, flap = 0, look = [0, 0], jaw = 0, rear = 0, crouch = 0, tail = 0, sleep = 0, dead = 0, fly = 0, lunge = 0, claw = 0, dive = 0, rate = 7, shake = 0, yawn = 0, stretch = 0, scratch = 0, stalk = 0, wingslam = 0, throat = 0, twist = 0 } = {}) => {
    const B = rig.bones, t = G.time, br = sin(t * (sleep ? .9 : 1.7)), m = clamp(speed / 5); ph += dt * (speed ? 2 + speed * .55 : 0); flapPh += dt * (4 + flap * 3.2)
    crouch = max(crouch, stalk * .55); jaw = max(jaw, yawn); const sh = shake * sin(t * 26) * .5, yaw = sh * .4 + clamp(angle(look[0]), -1.5, 1.5) / 5, nod = clamp(look[1], -.8, .9) / 4, down = max(sleep, dead)
    B.body.position.y = damp(B.body.position.y, rig.rest.body[1] * (1 - crouch * .28) - down * 1.32 + rear * .7 + br * .035 + abs(sin(ph)) * .12 * m, 6, dt)
    set(dt, 'body', -rear * .75 + crouch * .12 + yawn * .06 + dive * .75 - fly * .08, twist, sin(ph) * .05 * m + dead * .35 + scratch * .14, rate); set(dt, 'chest', rear * .1 + br * .02 + lunge * .2, yaw * .8, -sin(ph) * .04 * m, rate); set(dt, 'rear', -crouch * .15, -yaw * .5 - tail * .2, 0, rate)
    const up = -.12 - yawn * .28 + stalk * .34 - rear * .15 + lunge * .55 + down * .62 + fly * .32 + crouch * .1
    set(dt, 'n1', up + nod, yaw * 1.1 + down * .35, 0, rate); set(dt, 'n2', up * .8 + nod + sin(t * 1.3) * .02 - lunge * .1, yaw * 1.2 + down * .45, 0, rate); set(dt, 'n3', .1 + nod + sin(t * 1.3 - .6) * .03 + lunge * .1 + down * .15, yaw * 1.2 + down * .5, 0, rate); set(dt, 'n4', .25 + nod - rear * .12 - lunge * .15 - down * .1, yaw * 1.1 + down * .5, 0, rate)
    set(dt, 'head', .45 + rear * .5 - lunge * .5 - jaw * .22 - down * .85 + nod * .5 - fly * .2, yaw * .6 + sh, dead * .3 + yawn * .2 * sin(t * 2) + scratch * .4, rate * 1.4); set(dt, 'jaw', .04 + jaw * .75, 0, 0, 14)
    for (let i = 0; i < TAIL; i++) set(dt, 't' + i, (i < 2 ? .12 : -.045) + fly * .03 + down * (i < 2 ? -.1 : .05), sin(t * (stalk ? 3.4 : 1.1) - i * .55) * (.06 + .02 * i) * (1 + stalk * .8) * (1 - down * .7) + tail * .32 + down * .26, 0, tail ? 11 : 5)
    for (const [id, p] of [['FR', 0], ['BL', .4], ['FL', PI], ['BR', PI + .4]]) {
      const f = id[0] === 'F', s = sin(ph + p) * .5 * m, l = max(0, cos(ph + p)) * .6 * m, side = id[1] === 'L' ? 1 : -1, cl = f && claw && (claw > 0) === (side > 0) ? abs(claw) : 0
      set(dt, id, s - l * .3 + (f ? rear * -.7 : rear * .7) + crouch * (f ? -.35 : -.55) + fly * (f ? .7 : 1.1) - down * .9 - cl * 1.5 - (!f && scratch && side > 0 ? scratch * (1.5 + sin(t * 19) * .35) : 0), 0, side * (down * .4 + cl * .5), 12)
      set(dt, id + 2, (f ? -l : l) * .9 + (f ? rear * -.5 : 0) + crouch * (f ? .7 : .8) + fly * (f ? -.6 : .5) + down * (f ? 1.5 : 1.7) + cl * .4 + (!f && scratch && side > 0 ? scratch * 1.3 : 0), 0, 0, 12); set(dt, id + 3, -s * .4 + rear * .3 - crouch * .3 + fly * .6 - down * .6, 0, 0, 12)
    }
    heat = damp(heat, throat, 6, dt); B.gl.scale.setScalar(max(.01, heat * (1 + sin(t * 30) * .08))); B.gl2.scale.setScalar(max(.01, heat * (.9 + sin(t * 23) * .08)))
    const beat = sin(flapPh), late = sin(flapPh - .9), late2 = sin(flapPh - 1.5)
    for (const [w, s] of [['L', 1], ['R', -1]]) {
      const o = 1 - fold, idle = sin(t * 1.2 + s) * .03
      set(dt, 'w1' + w, o * -.05, s * (fold * 1.12), s * (fold * .5 + o * (.18 + rear * .2) + flap * beat * .72 + idle - dead * .3 + stretch * (.55 + sin(t * 2.2) * .08) + (wingslam > 0 ? 1.05 : wingslam * 1.25)), flap ? 22 : 6)
      set(dt, 'w2' + w, 0, s * (fold * -2.35 + dive * .5), s * (fold * -.25 + flap * late * .4), flap ? 22 : 6)
      for (let i = 0; i < 3; i++) { set(dt, 'f' + i + w, 0, s * (fold * [2.55, 2.0, 1.45][i] + dive * [.8, .5, .2][i]), s * (fold * -.12 + flap * late2 * .24 + idle), flap ? 22 : 6); set(dt, 'g' + i + w, 0, s * fold * .15, s * (flap * late2 * .22 - .06), flap ? 22 : 6) }
    }
  }
  return rig
}
