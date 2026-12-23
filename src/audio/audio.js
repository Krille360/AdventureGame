/**
 * Allt ljud skapas i webbläsaren, inga ljudfiler behövs. Varje läte byggs av
 * brus och toner genom filter och får plats i rummet efter avstånd och riktning.
 */
import { G } from '../core/game.js'
import { clamp, range, random, sin, cos, hypot } from '../core/math.js'

export class Audio {
  ctx = null; volume = .8; music = .55; last = {}
  start() {
    if (this.ctx) { if (this.ctx.state === 'suspended') this.ctx.resume(); return }
    const C = window.AudioContext || window.webkitAudioContext; if (!C) return
    const c = this.ctx = new C(), comp = c.createDynamicsCompressor(); comp.threshold.value = -16; comp.ratio.value = 5; comp.connect(c.destination)
    this.out = c.createGain(); this.out.connect(comp); this.bus = c.createGain(); this.bus.connect(comp)
    // rumsklang
    const len = c.sampleRate * 2.6, ir = c.createBuffer(2, len, c.sampleRate); for (let ch = 0; ch < 2; ch++) { const d = ir.getChannelData(ch); let lp = 0; for (let i = 0; i < len; i++) { lp += (random() * 2 - 1 - lp) * .35; d[i] = lp * (1 - i / len) ** 3.2 } }
    this.verb = c.createConvolver(); this.verb.buffer = ir; const vg = c.createGain(); vg.gain.value = .5; this.verb.connect(vg); vg.connect(this.out)
    this.mverb = c.createConvolver(); this.mverb.buffer = ir; const mg = c.createGain(); mg.gain.value = 1.1; this.mverb.connect(mg); mg.connect(this.bus)
    const n = this.noiseBuf = c.createBuffer(1, c.sampleRate * 2, c.sampleRate), d = n.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = random() * 2 - 1
    this.levels()
  }
  levels() { if (!this.ctx) return; this.out.gain.setTargetAtTime(this.volume, this.ctx.currentTime, .05); this.bus.gain.setTargetAtTime(this.music, this.ctx.currentTime, .1) }

  /** Kanal med avstånd och panorering. pos utelämnas för ljud vid spelaren. */
  #chan(pos, gain, wet = .25, reach = 13) {
    const c = this.ctx, g = c.createGain(), p = c.createStereoPanner(); let k = 1, pan = 0
    if (pos && G.player) { const dx = pos.x - G.player.pos.x, dz = pos.z - G.player.pos.z, d = hypot(dx, dz), y = G.input?.yaw ?? 0; k = 1 / (1 + (d / reach) ** 2); if (k < .03) return null; pan = clamp((dx * cos(y) - dz * sin(y)) / (d + 6), -1, 1) }
    g.gain.value = gain * k; p.pan.value = pan * .8; g.connect(p); p.connect(this.out); const w = c.createGain(); w.gain.value = wet; p.connect(w); w.connect(this.verb); return g
  }
  #env(g, t, a, peak, d) { g.gain.setValueAtTime(.0001, t); g.gain.linearRampToValueAtTime(peak, t + a); g.gain.exponentialRampToValueAtTime(.0001, t + a + d) }
  noise(to, t, { a = .003, d = .1, f = 1200, f1 = f, q = 1, type = 'bandpass', gain = 1 }) {
    const c = this.ctx, s = c.createBufferSource(), b = c.createBiquadFilter(), g = c.createGain(); s.buffer = this.noiseBuf; s.loop = true; b.type = type; b.Q.value = q; b.frequency.setValueAtTime(f, t); b.frequency.exponentialRampToValueAtTime(Math.max(20, f1), t + a + d)
    this.#env(g, t, a, gain, d); s.connect(b); b.connect(g); g.connect(to); s.start(t, random()); s.stop(t + a + d + .05)
  }
  tone(to, t, { a = .003, d = .15, f = 300, f1 = f, type = 'sine', gain = 1, vib = 0, vr = 20 }) {
    const c = this.ctx, o = c.createOscillator(), g = c.createGain(); o.type = type; o.frequency.setValueAtTime(f, t); o.frequency.exponentialRampToValueAtTime(Math.max(12, f1), t + a + d)
    if (vib) { const l = c.createOscillator(), lg = c.createGain(); l.frequency.value = vr; lg.gain.value = vib; l.connect(lg); lg.connect(o.frequency); l.start(t); l.stop(t + a + d + .05) }
    this.#env(g, t, a, gain, d); o.connect(g); g.connect(to); o.start(t); o.stop(t + a + d + .05)
  }
  /** Strupljud: skrovlig ton genom två formanter. */
  throat(to, t, { f = 100, f1 = 80, mid, d = .5, a = .04, F = [600, 1100], F1, rough = .3, rr = 32, gain = 1, breath = .3, type = 'sawtooth' }) {
    const c = this.ctx, o = c.createOscillator(), o2 = c.createOscillator(), mix = c.createGain(), g = c.createGain(), am = c.createGain(), l = c.createOscillator(), lg = c.createGain(), end = t + a + d
    for (const [x, det] of [[o, 1], [o2, 1.012]]) { x.type = type; x.frequency.setValueAtTime(f * det, t); if (mid) x.frequency.exponentialRampToValueAtTime(mid * det, t + (a + d) * .35); x.frequency.exponentialRampToValueAtTime(f1 * det, end); x.connect(mix) }
    am.gain.value = 1 - rough / 2; l.type = 'triangle'; l.frequency.value = rr; lg.gain.value = rough; l.connect(lg); lg.connect(am.gain); mix.gain.value = .5
    const n = c.createBufferSource(), ng = c.createGain(); n.buffer = this.noiseBuf; n.loop = true; ng.gain.value = breath; n.connect(ng); ng.connect(am); mix.connect(am)
    F.forEach((x, i) => { const b = c.createBiquadFilter(); b.type = 'bandpass'; b.Q.value = 4 - i; b.frequency.setValueAtTime(x, t); b.frequency.exponentialRampToValueAtTime((F1 ?? F)[i], end); const bg = c.createGain(); bg.gain.value = i ? .7 : 1.5; am.connect(b); b.connect(bg); bg.connect(g) })
    this.#env(g, t, a, gain, d); g.connect(to); for (const x of [o, o2, l, n]) { x.start(t); x.stop(end + .06) }
  }

  /** Fotsteg efter underlag. */
  step(heavy, surf) { this.play({ stone: 'stepStone', wood: 'stepWood', water: 'splash', grass: 'step' }[surf], null, heavy ? .8 : .6); if (heavy) this.play('stomp', null, .16) }
  crowd(k) { this.play('cheer', G.player.pos, k * .6) }
  /** Bardens luta, i takt med den musik som spelas. */
  strum(pos) { if (!this.ctx) return; const c = this.#chan(pos, .5, .4); if (!c) return; const t = this.ctx.currentTime, L = [57, 60, 64, 67, 69, 72]; this.strums = (this.strums ?? 0) + 1; for (let i = 0; i < (this.strums % 4 === 1 ? 4 : 1); i++) { const n = L[(this.strums * 2 + i * 2 + (this.strums >> 2)) % 6]; this.tone(c, t + i * .025, { d: .7, f: 440 * 2 ** ((n - 69) / 12), type: 'triangle', gain: .3 }) } }
  play(name, pos, k = 1) {
    if (!this.ctx || this.volume <= 0) return
    const now = this.ctx.currentTime, gap = name.startsWith('step') ? .12 : .035; if (now - (this.last[name] ?? -1) < gap) return; this.last[name] = now
    const fn = sounds[name]; if (!fn) return; const c = this.#chan(pos, .5 * k, fn.wet ?? .22); if (c) fn(this, c, now, range(.92, 1.08))
  }
  /** mood: alert, attack, hurt, die */
  voice(type, mood, pos, size = 1) {
    if (!this.ctx || this.volume <= 0) return
    const now = this.ctx.currentTime, key = type + mood; if (now - (this.last[key] ?? -1) < .09) return; this.last[key] = now
    const c = this.#chan(pos, type === 'dragon' ? { snore: .5, growl: .8, chuff: .7, yawn: .8 }[mood] ?? 1.15 : .55, type === 'dragon' ? .75 : .25, type === 'dragon' ? 34 : 13); if (c) (voices[type] ?? voices.orc)(this, c, now, mood, range(.9, 1.12) / size)
  }
}

const sounds = {
  swing: (A, o, t, r) => { A.noise(o, t, { a: .03, d: .13, f: 900 * r, f1: 3200, q: 1.2, gain: .5 }) },
  swingHeavy: (A, o, t, r) => { A.noise(o, t, { a: .09, d: .2, f: 260 * r, f1: 1100, q: 1, gain: .9 }); A.tone(o, t, { a: .08, d: .18, f: 90, f1: 60, gain: .3 }) },
  hit: (A, o, t, r) => { A.noise(o, t, { d: .07, f: 2600 * r, f1: 700, q: .7, gain: .9 }); A.tone(o, t, { d: .12, f: 190 * r, f1: 62, gain: .9 }) },
  hitHeavy: (A, o, t, r) => { A.noise(o, t, { d: .16, f: 1500 * r, f1: 200, q: .5, gain: 1.2 }); A.tone(o, t, { d: .3, f: 130 * r, f1: 36, gain: 1.4 }); A.noise(o, t + .02, { d: .3, f: 300, f1: 90, type: 'lowpass', gain: .8 }) },
  stone: (A, o, t, r) => { A.noise(o, t, { d: .12, f: 900 * r, f1: 300, q: 2, gain: 1.1 }); for (let i = 0; i < 4; i++) A.noise(o, t + .04 + i * .05, { d: .04, f: 1700 * range(.7, 1.3), q: 5, gain: .5 }) },
  squish: (A, o, t, r) => { A.tone(o, t, { d: .16, f: 180 * r, f1: 460, gain: .5 }); A.noise(o, t, { d: .14, f: 500 * r, f1: 1500, q: 3, gain: .7 }) },
  clang: (A, o, t, r) => { for (const f of [820, 1370, 2210, 3130]) A.tone(o, t, { d: .28, f: f * r, f1: f * r * .985, type: 'triangle', gain: .22 }); A.noise(o, t, { d: .05, f: 5000, q: .8, gain: .6 }) },
  parry: (A, o, t) => { for (const f of [1244, 1865, 2489, 3730]) A.tone(o, t, { d: .75, f, f1: f * .995, type: 'sine', gain: .22 }); A.noise(o, t, { d: .07, f: 6500, q: .7, gain: .8 }) },
  hurt: (A, o, t, r) => { A.noise(o, t, { d: .1, f: 900, f1: 260, q: .6, gain: 1.2 }); A.tone(o, t, { d: .2, f: 150, f1: 44, gain: 1.3 }); A.throat(o, t + .02, { f: 190 * r, mid: 235 * r, f1: 130 * r, d: .2, a: .015, F: [720, 1250], F1: [520, 1050], rough: .15, gain: 1.1, breath: .35 }) },
  arrow: (A, o, t, r) => { A.tone(o, t, { d: .12, f: 340 * r, f1: 150, type: 'triangle', gain: .7 }); A.noise(o, t + .01, { a: .01, d: .2, f: 3800, f1: 1200, q: 2, gain: .45 }) },
  draw: (A, o, t, r) => { for (let i = 0; i < 5; i++) A.noise(o, t + i * .06, { d: .03, f: 500 + i * 90 * r, q: 7, gain: .3 }) },
  thunk: (A, o, t, r) => { A.noise(o, t, { d: .05, f: 1800 * r, q: 1.5, gain: .8 }); A.tone(o, t, { d: .08, f: 240 * r, f1: 110, gain: .8 }) },
  fire: (A, o, t, r) => { A.noise(o, t, { a: .02, d: .32, f: 500 * r, f1: 1900, q: .7, gain: .8 }); A.tone(o, t, { d: .2, f: 240, f1: 90, gain: .3 }) },
  ice: (A, o, t, r) => { for (let i = 0; i < 6; i++) A.tone(o, t + i * .035, { d: .3, f: range(1500, 4200) * r, type: 'triangle', gain: .16 }); A.noise(o, t, { d: .35, f: 5200, f1: 2200, q: 1, gain: .5 }) },
  zap: (A, o, t, r) => { for (let i = 0; i < 5; i++) A.noise(o, t + i * .035, { d: .03, f: range(1800, 5200), q: .8, gain: .8 }); A.tone(o, t, { d: .2, f: 90 * r, f1: 50, type: 'sawtooth', gain: .35 }) },
  thunder: (A, o, t, r) => { A.noise(o, t, { d: .12, f: 2400 * r, f1: 500, type: 'lowpass', q: .5, gain: .7 }); A.noise(o, t + .06, { d: 3.4, f: 420 * r, f1: 45, type: 'lowpass', q: .7, gain: 1.5 }); A.noise(o, t + .7, { d: 2.4, f: 210 * r, f1: 38, type: 'lowpass', q: .6, gain: 1.1 }); A.tone(o, t, { d: 1.6, f: 58 * r, f1: 24, gain: .9 }) },
  boom: (A, o, t, r) => { A.noise(o, t, { d: .8, f: 900 * r, f1: 60, type: 'lowpass', q: .6, gain: 1.6 }); A.tone(o, t, { d: .7, f: 92 * r, f1: 26, gain: 1.6 }); A.noise(o, t, { d: .05, f: 3000, q: .5, gain: 1 }) },
  glass: (A, o, t, r) => { for (let i = 0; i < 7; i++) A.tone(o, t + range(0, .07), { d: range(.06, .22), f: range(2300, 6200) * r, type: 'triangle', gain: .13 }); A.noise(o, t, { d: .08, f: 5200, q: .8, gain: .7 }) },
  bubble: (A, o, t, r) => { for (let i = 0; i < 5; i++) A.tone(o, t + i * .07 + range(0, .03), { d: .06, f: range(260, 480) * r, f1: range(700, 1100), gain: .35 }) },
  heal: (A, o, t) => [523, 659, 784, 1047].forEach((f, i) => A.tone(o, t + i * .08, { a: .02, d: .6, f, gain: .22 })),
  cast: (A, o, t, r) => { A.tone(o, t, { a: .15, d: .5, f: 220 * r, f1: 660, type: 'triangle', gain: .25 }); A.noise(o, t, { a: .2, d: .4, f: 800, f1: 3000, q: 3, gain: .3 }) },
  dash: (A, o, t, r) => A.noise(o, t, { a: .03, d: .2, f: 500 * r, f1: 2200, q: .8, gain: .6 }),
  blink: (A, o, t) => { A.tone(o, t, { d: .16, f: 1400, f1: 200, gain: .4 }); A.tone(o, t + .1, { d: .18, f: 300, f1: 1600, gain: .4 }) },
  jump: (A, o, t, r) => A.noise(o, t, { a: .01, d: .12, f: 420 * r, f1: 900, q: 1, gain: .35 }),
  land: (A, o, t, r) => { A.noise(o, t, { d: .09, f: 260 * r, type: 'lowpass', gain: .9 }) },
  stepStone: (A, o, t, r) => { A.noise(o, t, { d: .035, f: 1500 * r, f1: 700, q: 1.2, gain: .3 }); A.tone(o, t, { d: .04, f: 170 * r, f1: 90, gain: .25 }) },
  stepWood: (A, o, t, r) => { A.tone(o, t, { d: .07, f: 140 * r, f1: 75, gain: .55 }); A.noise(o, t, { d: .03, f: 700 * r, q: 1, gain: .25 }) },
  step: (A, o, t, r) => A.noise(o, t, { d: .05, f: 420 * r, f1: 200, q: .9, gain: .22 }),
  stomp: (A, o, t, r) => { A.tone(o, t, { d: .22, f: 78 * r, f1: 32, gain: 1 }); A.noise(o, t, { d: .16, f: 240, type: 'lowpass', gain: .8 }) },
  butcher: (A, o, t, r) => { A.noise(o, t, { a: .02, d: .1, f: 2400 * r, f1: 900, q: 1.5, gain: .6 }); A.noise(o, t + .05, { d: .12, f: 420, f1: 240, q: 2, gain: .9 }) },
  munch: (A, o, t, r) => { for (let i = 0; i < 3; i++) A.noise(o, t + i * .045, { d: .035, f: range(800, 1900) * r, q: 1.6, gain: .6 }) },
  sizzle: (A, o, t) => { A.noise(o, t, { a: .1, d: 1.1, f: 5200, f1: 3800, q: .7, gain: .35 }) },
  coin: (A, o, t) => { A.tone(o, t, { d: .09, f: 988, type: 'triangle', gain: .3 }); A.tone(o, t + .07, { d: .3, f: 1319, type: 'triangle', gain: .3 }) },
  pickup: (A, o, t) => { A.tone(o, t, { d: .1, f: 520, f1: 780, type: 'triangle', gain: .35 }) },
  level: (A, o, t) => [392, 494, 587, 784, 988].forEach((f, i) => A.tone(o, t + i * .1, { a: .01, d: .8, f, type: 'triangle', gain: .25 })),
  quest: (A, o, t) => [587, 740, 880].forEach((f, i) => A.tone(o, t + i * .12, { a: .01, d: .6, f, type: 'triangle', gain: .25 })),
  ui: (A, o, t) => A.tone(o, t, { d: .07, f: 620, f1: 820, type: 'triangle', gain: .22 }),
  deny: (A, o, t) => { A.tone(o, t, { d: .1, f: 220, f1: 170, type: 'triangle', gain: .35 }) },
  horn: (A, o, t) => { for (const [d, f] of [[0, 110], [.5, 146.8]]) for (const h of [1, 2, 3]) A.tone(o, t + d, { a: .09, d: d ? 1.5 : .5, f: f * h, type: 'sawtooth', gain: .28 / h, vib: 1.4, vr: 5 }) },
  breath: (A, o, t, r) => A.noise(o, t, { a: .1, d: .5, f: 420 * r, f1: 800, q: .5, gain: 1.1 }),
  flap: (A, o, t, r) => A.noise(o, t, { a: .07, d: .22, f: 170 * r, f1: 340, q: .7, gain: 1.4 }),
  splash: (A, o, t, r) => { A.noise(o, t, { a: .01, d: .16, f: 1100 * r, f1: 500, q: .8, gain: .7 }); A.noise(o, t + .04, { d: .1, f: 3200 * r, q: 1.2, gain: .25 }) },
  hoof: (A, o, t, r) => { A.tone(o, t, { d: .05, f: 210 * r, f1: 90, gain: .9 }); A.noise(o, t, { d: .035, f: 900 * r, q: 1.4, gain: .7 }); A.tone(o, t + .09, { d: .05, f: 180 * r, f1: 80, gain: .6 }) },
  neigh: (A, o, t, r) => A.throat(o, t, { f: 520 * r, mid: 900 * r, f1: 330 * r, d: 1, a: .05, F: [900, 2000], F1: [700, 1500], rough: .7, rr: 13, breath: .3, type: 'triangle', gain: 1.4 }),
  snort: (A, o, t, r) => A.noise(o, t, { a: .03, d: .25, f: 420 * r, f1: 260, q: 1, gain: .9 }),
  whistle: (A, o, t) => { for (const q of [0, .22]) A.tone(o, t + q, { a: .01, d: q ? .55 : .14, f: 2300, f1: 2380, type: 'square', gain: .12, vib: 90, vr: 26 }) },
  chop: (A, o, t, r) => { A.noise(o, t, { d: .05, f: 1500 * r, f1: 500, q: 1, gain: 1.2 }); A.tone(o, t, { d: .09, f: 240 * r, f1: 110, gain: .8 }) },
  timber: (A, o, t, r) => { A.throat(o, t, { f: 50 * r, mid: 120 * r, f1: 45 * r, d: 1.1, a: .1, F: [700, 1500], rough: 1, rr: 17, breath: .2, gain: .6 }) },
  anvil: (A, o, t, r) => { for (const f of [1180, 1890, 2960, 4100]) A.tone(o, t, { d: .5, f: f * r, f1: f * r * .99, gain: .14 }); A.noise(o, t, { d: .03, f: 4200, q: .7, gain: .4 }) },
  door: (A, o, t, r) => { A.throat(o, t, { f: 60 * r, mid: 95 * r, f1: 70 * r, d: .4, a: .06, F: [900, 1700], rough: 1, rr: 22, breath: .05, gain: .3 }); A.noise(o, t + .35, { d: .07, f: 260, type: 'lowpass', gain: .7 }) },
  page: (A, o, t, r) => { A.noise(o, t, { a: .05, d: .13, f: 2600 * r, f1: 5200, q: .8, gain: .5 }); A.noise(o, t + .13, { d: .05, f: 1800, q: .8, gain: .35 }) },
  learn: (A, o, t) => [440, 554, 659, 880, 1109, 1319].forEach((f, i) => A.tone(o, t + i * .07, { a: .01, d: 1, f, type: 'triangle', gain: .2 })),
  equip: (A, o, t, r) => { A.noise(o, t, { a: .02, d: .16, f: 3400 * r, f1: 5400, q: 2, gain: .5 }); for (const f of [1560, 2340]) A.tone(o, t + .1, { d: .5, f, gain: .13 }) },
  bird: (A, o, t, r) => { const n = 2 + Math.floor(random() * 4); for (let i = 0; i < n; i++) A.tone(o, t + i * range(.09, .16), { a: .01, d: range(.04, .1), f: range(2400, 4200) * r, f1: range(2600, 5200), gain: .12 }) },
  owl: (A, o, t, r) => { for (const q of [0, .42, .62]) A.tone(o, t + q, { a: .05, d: q === .42 ? .1 : .34, f: 390 * r, f1: 350 * r, gain: .22, vib: 6, vr: 7 }) },
  gull: (A, o, t, r) => { for (let i = 0; i < 3; i++) A.throat(o, t + i * .32, { f: 900 * r, mid: 1250 * r, f1: 780 * r, d: .22, a: .03, F: [1500, 2900], rough: .3, breath: .1, type: 'triangle', gain: .5 }) },
  crackle: (A, o, t) => { for (let i = 0; i < 4; i++) A.noise(o, t + random() * .5, { d: .02, f: range(1500, 5200), q: 2, gain: range(.1, .5) }) },
  cheer: (A, o, t) => { for (let i = 0; i < 9; i++) A.throat(o, t + random() * .5, { f: range(140, 330), mid: range(220, 460), f1: range(160, 300), d: range(.6, 1.5), a: .12, F: [range(600, 900), range(1100, 1700)], rough: .2, breath: .25, gain: .22 }); A.noise(o, t, { a: .3, d: 1.6, f: 1400, q: .5, gain: .35 }) },
  death: (A, o, t) => [330, 262, 220, 165].forEach((f, i) => A.tone(o, t + i * .22, { a: .02, d: .9, f, type: 'triangle', gain: .25 })),
}
sounds.boom.wet = sounds.horn.wet = .7; sounds.heal.wet = sounds.level.wet = .5

const V = (A, o, t, r, list) => { for (const p of list) A.throat(o, t + (p.at ?? 0), { ...p, f: p.f * r, f1: p.f1 * r, mid: p.mid && p.mid * r }) }
const voices = {
  slime: (A, o, t, m, r) => { if (m === 'hurt') { A.tone(o, t, { d: .12, f: 420 * r, f1: 240, gain: .5 }) } else if (m === 'die') { A.tone(o, t, { d: .5, f: 520 * r, f1: 90, gain: .5, vib: 40, vr: 14 }) } else { A.tone(o, t, { a: .04, d: .14, f: 220 * r, f1: 560, gain: .5 }) } sounds.squish(A, o, t, r) },
  wolf: (A, o, t, m, r) => m === 'alert' ? V(A, o, t, r, [{ f: 260, mid: 520, f1: 380, d: 1.3, a: .2, F: [620, 1100], rough: .05, breath: .08, type: 'triangle', gain: 1.2 }]) : m === 'attack' ? V(A, o, t, r, [{ f: 105, f1: 90, d: .32, F: [420, 900], rough: .8, rr: 38 }, { at: .26, f: 240, f1: 120, d: .14, a: .01, F: [800, 1500], gain: 1.4 }]) : V(A, o, t, r, [{ f: 620, mid: 820, f1: 380, d: m === 'die' ? .55 : .17, a: .01, F: [1000, 2100], rough: .1, breath: .1, type: 'triangle', gain: 1.3 }]),
  goblin: (A, o, t, m, r) => m === 'attack' ? V(A, o, t, r, [0, .09, .18].map(at => ({ at, f: 330 + at * 500, f1: 260, d: .07, a: .01, F: [900, 2000], rough: .4, rr: 50 }))) : m === 'hurt' ? V(A, o, t, r, [{ f: 480, mid: 600, f1: 300, d: .16, a: .01, F: [1000, 2200] }]) : m === 'die' ? V(A, o, t, r, [{ f: 560, f1: 130, d: .6, a: .01, F: [1000, 2100], F1: [500, 1200], rough: .5 }]) : V(A, o, t, r, [{ f: 300, mid: 460, f1: 360, d: .28, F: [800, 1900], rough: .4 }]),
  orc: (A, o, t, m, r) => m === 'attack' ? V(A, o, t, r, [{ f: 88, mid: 130, f1: 80, d: .38, a: .06, F: [480, 950], F1: [650, 1100], rough: .6, rr: 30, gain: 1.5 }]) : m === 'hurt' ? V(A, o, t, r, [{ f: 150, f1: 85, d: .2, a: .01, F: [560, 1000], rough: .5, gain: 1.4 }]) : m === 'die' ? V(A, o, t, r, [{ f: 145, mid: 115, f1: 48, d: 1, a: .02, F: [600, 1000], F1: [300, 700], rough: .7, rr: 22, gain: 1.5 }]) : V(A, o, t, r, [{ f: 95, mid: 170, f1: 110, d: .75, a: .08, F: [520, 1000], F1: [720, 1250], rough: .55, gain: 1.6 }]),
  golem: (A, o, t, m, r) => { A.noise(o, t, { a: .05, d: m === 'die' ? 1.2 : .4, f: 160 * r, f1: 90, q: 2, gain: 1.6 }); A.tone(o, t, { a: .05, d: .4, f: 60 * r, f1: 42, type: 'sawtooth', gain: .4 }); sounds.stone(A, o, t + .05, r) },
  // Draken har flera lager: bröst, strupe, skri och en andning som får marken att skälva
  dragon: (A, o, t, m, r) => {
    const sub = (at, d, f, g = .9) => A.tone(o, t + at, { a: .12, d, f: f * r, f1: f * .55 * r, gain: g, vib: 5, vr: 11 }), air = (at, d, f, f1, g) => A.noise(o, t + at, { a: d * .25, d: d * .75, f, f1, q: .5, gain: g })
    if (m === 'alert') { air(0, .7, 260, 700, .8); sub(.35, 2.6, 58); V(A, o, t + .35, r, [{ f: 58, mid: 112, f1: 40, d: 2.7, a: .16, F: [310, 720], F1: [560, 1050], rough: .85, rr: 23, breath: 1, gain: 2 }, { f: 172, mid: 330, f1: 84, d: 2.2, a: .14, F: [880, 1900], F1: [620, 1300], rough: .7, rr: 39, breath: .5, gain: .9 }, { at: .1, f: 420, mid: 760, f1: 210, d: 1.5, a: .2, F: [1500, 2900], F1: [1100, 2200], rough: .5, rr: 57, breath: .3, gain: .32 }]); air(2.6, 1.3, 520, 160, .7) }
    else if (m === 'attack') { sub(0, .9, 64); V(A, o, t, r, [{ f: 78, mid: 140, f1: 52, d: .85, a: .05, F: [380, 860], F1: [600, 1100], rough: .8, rr: 28, breath: .8, gain: 1.9 }, { at: .02, f: 240, mid: 390, f1: 130, d: .6, a: .05, F: [1000, 2100], rough: .6, rr: 44, breath: .4, gain: .7 }]) }
    else if (m === 'shriek') V(A, o, t, r, [{ f: 330, mid: 720, f1: 240, d: .75, a: .04, F: [1300, 2600], F1: [900, 1900], rough: .55, rr: 52, breath: .4, gain: 1.3 }, { at: .03, f: 110, mid: 170, f1: 70, d: .7, a: .04, F: [500, 1000], rough: .8, rr: 30, breath: .6, gain: 1.2 }])
    else if (m === 'growl') { sub(0, 1.5, 44, .6); V(A, o, t, r, [{ f: 46, mid: 56, f1: 38, d: 1.7, a: .3, F: [240, 560], F1: [300, 640], rough: 1, rr: 17, breath: .7, gain: 1.7 }]) }
    else if (m === 'chuff') { for (const q of [0, .28]) { air(q, .24, 300, 170, 1.1); sub(q, .2, 60, .6) } }
    else if (m === 'hiss') { air(0, .75, 2600, 4200, .7); air(.05, .6, 900, 1500, .5); V(A, o, t, r, [{ f: 70, f1: 60, d: .6, a: .1, F: [400, 900], rough: 1, rr: 34, breath: .9, gain: .6 }]) }
    else if (m === 'inhale') { A.noise(o, t, { a: .85, d: .15, f: 240, f1: 1500, q: .6, gain: 1.5 }); A.tone(o, t, { a: .8, d: .2, f: 50, f1: 120, type: 'sawtooth', gain: .3 }) }
    else if (m === 'snore') { air(0, 1.5, 150, 260, .8); V(A, o, t + .1, r, [{ f: 34, mid: 40, f1: 30, d: 1.2, a: .3, F: [180, 420], rough: 1, rr: 13, breath: .6, gain: 1 }]); air(1.9, 1.3, 420, 180, .5) }
    else if (m === 'yawn') { air(0, 1.1, 200, 620, .8); V(A, o, t + .5, r, [{ f: 92, mid: 128, f1: 48, d: 1.7, a: .4, F: [340, 780], F1: [240, 600], rough: .35, rr: 15, breath: .8, gain: 1.1 }]) }
    else if (m === 'die') { sub(0, 3.6, 52, 1.1); V(A, o, t, r, [{ f: 130, mid: 210, f1: 24, d: 3.4, a: .06, F: [620, 1300], F1: [140, 420], rough: .9, rr: 20, breath: .9, gain: 1.8 }, { f: 360, mid: 520, f1: 60, d: 2.4, a: .05, F: [1300, 2500], F1: [400, 900], rough: .7, rr: 36, breath: .5, gain: .8 }]); air(3, 1.8, 400, 90, .9) }
    else V(A, o, t, r, [{ f: 96, mid: 150, f1: 60, d: .55, a: .02, F: [460, 980], rough: .8, rr: 30, breath: .7, gain: 1.6 }])
  },
  boar: (A, o, t, m, r) => V(A, o, t, r, m === 'hurt' || m === 'die' ? [{ f: 520, mid: 700, f1: 260, d: m === 'die' ? .7 : .25, a: .01, F: [900, 1900], rough: .6 }] : [0, .12].map(at => ({ at, f: 95, f1: 75, d: .09, F: [380, 800], rough: .8, rr: 45, gain: 1.3 }))),
  deer: (A, o, t, m, r) => V(A, o, t, r, [{ f: 330, mid: 390, f1: 210, d: m === 'die' ? .6 : .28, a: .03, F: [620, 1350], rough: .25, type: 'triangle', gain: 1.4 }]),
  fox: (A, o, t, m, r) => V(A, o, t, r, [{ f: 640, mid: 880, f1: 420, d: .18, a: .01, F: [1200, 2300], rough: .3, gain: .8 }]),
  hare: (A, o, t, m, r) => A.tone(o, t, { d: .16, f: 1500 * r, f1: 2300, type: 'triangle', gain: .25 }),
  human: (A, o, t, m, r) => V(A, o, t, r, m === 'die' ? [{ f: 230, mid: 190, f1: 90, d: .6, a: .02, F: [700, 1200], F1: [450, 900], rough: .25, gain: 1 }] : m === 'alert' ? [{ f: 210, mid: 300, f1: 250, d: .22, a: .02, F: [760, 1300], gain: .9 }] : m === 'attack' ? [{ f: 180, mid: 250, f1: 150, d: .13, a: .01, F: [720, 1250], rough: .1, gain: .8 }] : [{ f: 210, f1: 120, d: .22, a: .01, F: [700, 1200], rough: .15 }]),
}

/** Alla namn, för röktestet. */
export const catalogue = { sounds: Object.keys(sounds), voices: Object.keys(voices).flatMap(v => (v === 'dragon' ? ['alert', 'attack', 'shriek', 'growl', 'chuff', 'hiss', 'inhale', 'snore', 'yawn', 'hurt', 'die'] : ['alert', 'attack', 'hurt', 'die']).map(m => [v, m])) }
