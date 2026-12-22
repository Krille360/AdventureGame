/**
 * Lugn musik som komponeras medan du spelar: harpa, mjuka stråkar och en
 * flöjt som ibland tar en slinga. Nära en drake tar låga trummor över.
 */
import { random, range, pick, floor } from '../core/math.js'

const hz = n => 440 * 2 ** ((n - 69) / 12)
// ackord: [bas, toner …] i MIDI
const songs = {
  town: { bpm: 74, scale: [60, 62, 64, 67, 69, 72, 74, 76, 79, 81], chords: [[41, 57, 60, 64, 67], [43, 59, 62, 64, 67], [40, 55, 59, 62, 67], [45, 57, 60, 64, 67], [38, 57, 60, 65, 69], [43, 55, 59, 62, 65], [36, 55, 60, 62, 64], [36, 55, 59, 62, 64]] },
  wild: { bpm: 62, scale: [62, 64, 66, 69, 71, 74, 76, 78, 81, 83], chords: [[43, 59, 62, 66, 69], [45, 57, 61, 64, 69], [42, 57, 61, 64, 66], [47, 59, 62, 66, 69], [43, 55, 59, 62, 66], [42, 57, 61, 64, 69], [40, 55, 59, 62, 66], [45, 57, 62, 64, 69]] },
  night: { bpm: 54, scale: [57, 60, 62, 64, 67, 69, 72, 74, 76, 79], chords: [[41, 57, 60, 64, 67], [40, 55, 59, 62, 67], [38, 57, 60, 64, 65], [45, 57, 59, 64, 67]] },
  battle: { bpm: 96, scale: [57, 60, 62, 64, 67, 69, 72], chords: [[45, 57, 60, 64], [41, 57, 60, 65], [43, 55, 59, 62], [40, 56, 59, 64]] },
}
export class Music {
  constructor(audio) { this.A = audio; this.mode = 'town'; this.step = 0; this.next = 0; this.motif = []; this.idx = 4 }
  /** Kallas varje bild, schemalägger en bit framåt. */
  update(mode) {
    const c = this.A.ctx; if (!c || c.state !== 'running') return
    if (mode !== this.mode) { this.want = mode }
    if (this.next < c.currentTime) this.next = c.currentTime + .1
    while (this.next < c.currentTime + .35) { this.#tick(this.next); this.next += 60 / songs[this.mode].bpm / 2 }
  }
  #tick(t) {
    // byt stämning på taktslag, inte mitt i en fras
    if (this.want && this.step % 8 === 0) { this.mode = this.want; this.want = null; this.step = 0 }
    const S = songs[this.mode], bar = floor(this.step / 8), beat = this.step % 8, ch = S.chords[bar % S.chords.length], late = range(0, .018); this.step++
    if (this.mode === 'battle') { this.#battle(t, beat, ch, S); return }
    if (beat === 0) { this.#pad(ch.slice(1), t, 60 / S.bpm * 4.4); this.#pluck(ch[0], t, .2, 2.6) }
    if (beat === 4) this.#pluck(ch[0] + 12, t, .09, 2)
    // brutna ackord på harpan, med pauser
    const pat = [1, 2, 3, 4, 3, 2, 4, 3]; if (beat !== 0 && random() < (this.mode === 'night' ? .42 : .7)) this.#pluck(ch[pat[(beat + bar) % 8]] + (random() < .16 ? 12 : 0), t + late, range(.07, .12), 1.8)
    // flöjtens slinga kommer tillbaka, lite ändrad
    const phrase = bar % 8; if (beat === 0 && phrase === 0) { this.motif = []; let i = floor(range(3, 7)); for (let k = 0; k < 16; k++) { i = Math.max(0, Math.min(S.scale.length - 1, i + pick([-1, 1, 1, -1, 2, -2, 0]))); this.motif.push(random() < (k % 4 === 0 ? .85 : .34) ? i : null) } }
    if (phrase === 2 || phrase === 3 || (phrase === 6 || phrase === 7) && random() < .9) {
      let i = this.motif[(phrase % 2) * 8 + beat]; if (i != null) { if (phrase > 5 && beat > 4) i = Math.max(0, i - 1); const near = S.scale[i]; this.#flute(near, t + late, beat % 4 === 0 ? 60 / S.bpm * 1.7 : 60 / S.bpm * .8) }
    }
  }
  #out(g, wet = .6) { g.connect(this.A.bus); const w = this.A.ctx.createGain(); w.gain.value = wet; g.connect(w); w.connect(this.A.mverb) }
  #pluck(n, t, v, d) { const c = this.A.ctx, g = c.createGain(); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + .006); g.gain.exponentialRampToValueAtTime(.0001, t + d); for (const [m, a, type] of [[1, 1, 'triangle'], [2, .28, 'sine'], [3.01, .1, 'sine']]) { const o = c.createOscillator(), k = c.createGain(); o.type = type; o.frequency.value = hz(n) * m; k.gain.value = a; o.connect(k); k.connect(g); o.start(t); o.stop(t + d) } this.#out(g) }
  #pad(notes, t, d) { const c = this.A.ctx, g = c.createGain(), f = c.createBiquadFilter(); f.type = 'lowpass'; f.frequency.setValueAtTime(420, t); f.frequency.linearRampToValueAtTime(900, t + d * .5); f.frequency.linearRampToValueAtTime(400, t + d); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(.034, t + d * .3); g.gain.linearRampToValueAtTime(0, t + d); for (const n of notes) for (const x of [-4, 5]) { const o = c.createOscillator(); o.type = 'sawtooth'; o.frequency.value = hz(n); o.detune.value = x; o.connect(f); o.start(t); o.stop(t + d) } f.connect(g); this.#out(g, .9) }
  #flute(n, t, d) { const c = this.A.ctx, o = c.createOscillator(), o2 = c.createOscillator(), g = c.createGain(), k = c.createGain(), l = c.createOscillator(), lg = c.createGain(); o.frequency.value = hz(n); o2.frequency.value = hz(n) * 2; k.gain.value = .13; l.frequency.value = 4.7; lg.gain.setValueAtTime(0, t); lg.gain.linearRampToValueAtTime(hz(n) * .006, t + d * .6); l.connect(lg); lg.connect(o.frequency); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(.075, t + .07); g.gain.setTargetAtTime(.05, t + .1, .2); g.gain.setTargetAtTime(0, t + d, .12); o.connect(g); o2.connect(k); k.connect(g); for (const x of [o, o2, l]) { x.start(t); x.stop(t + d + .7) } this.#out(g, .95) }
  #drum(t, v, f = 84) { const c = this.A.ctx, o = c.createOscillator(), g = c.createGain(); o.frequency.setValueAtTime(f, t); o.frequency.exponentialRampToValueAtTime(f * .45, t + .3); g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0001, t + .5); o.connect(g); this.#out(g, .5); o.start(t); o.stop(t + .55) }
  #battle(t, beat, ch, S) { if ([0, 3, 6].includes(beat)) this.#drum(t, beat ? .3 : .5); if (beat === 4) this.#drum(t, .24, 130); if (beat === 0) this.#pad(ch.slice(1), t, 60 / S.bpm * 4.2); this.#pluck(ch[1 + beat % 3] - (beat % 2 ? 0 : 12), t, .09, .5); if (beat % 4 === 0) this.#pluck(ch[0], t, .24, 1) }
}
