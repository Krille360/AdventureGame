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
  guild: { bpm: 104, scale: [62, 64, 65, 67, 69, 71, 72, 74, 76, 77], chords: [[38, 57, 62, 65], [43, 55, 59, 62], [36, 55, 60, 64], [45, 57, 60, 64], [38, 57, 62, 65], [41, 57, 60, 65], [43, 55, 59, 62], [38, 57, 62, 66]] },
  peak: { bpm: 48, scale: [56, 58, 61, 63, 65, 68, 70, 73], chords: [[37, 53, 56, 61], [34, 53, 58, 61], [42, 54, 58, 61], [39, 54, 58, 63]] },
  dragon: { bpm: 112, scale: [56, 58, 59, 61, 63, 64, 68], chords: [[37, 52, 56, 61], [33, 52, 57, 61], [35, 51, 54, 59], [32, 51, 56, 60]] },
  // de andra länderna: alvernas svävande harpa, djurfolkets trummor och havets vaggvisa
  elf: { bpm: 63, scale: [62, 64, 66, 68, 69, 71, 73, 74, 76, 78], chords: [[38, 57, 62, 66, 73], [40, 59, 64, 68, 71], [35, 57, 62, 66, 71], [42, 57, 61, 66, 69], [43, 59, 62, 66, 73], [38, 57, 61, 64, 69], [40, 56, 59, 64, 71], [45, 57, 61, 64, 69]] },
  beast: { bpm: 94, scale: [57, 60, 62, 64, 67, 69, 72, 74, 76, 79], chords: [[45, 57, 60, 64, 69], [43, 55, 59, 62, 67], [45, 57, 60, 64, 69], [41, 57, 60, 65, 69], [38, 57, 62, 65, 69], [43, 55, 59, 62, 67], [40, 55, 59, 64, 67], [45, 57, 60, 64, 69]] },
  coast: { bpm: 52, scale: [64, 66, 67, 69, 71, 73, 74, 76, 78, 79], chords: [[40, 55, 59, 64, 67], [38, 57, 62, 66, 69], [43, 55, 59, 62, 67], [45, 57, 61, 64, 69], [40, 55, 59, 64, 71], [36, 55, 60, 64, 67], [38, 57, 62, 66, 69], [40, 55, 59, 64, 67]] },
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
    if (this.mode === 'guild') { this.#jig(t, beat, bar, ch, S); return }
    if (this.mode === 'dragon') { this.#dragon(t, beat, bar, ch, S); return }
    if (this.mode === 'battle') { this.#battle(t, beat, ch, S); return }
    if (beat === 0) { this.#pad(ch.slice(1), t, 60 / S.bpm * 4.4); this.#pluck(ch[0], t, .2, 2.6); this.#cello(ch[0] + (this.mode === 'peak' ? 0 : 12), t, 60 / S.bpm * 3.6, .05) }
    if (this.mode === 'beast') { if ([0, 3, 4, 6].includes(beat)) this.#drum(t, beat ? .1 : .19, beat === 4 ? 105 : beat ? 150 : 78); if (beat % 2) this.#hat(t, .018) }
    if (['town', 'elf'].includes(this.mode) && beat === 4 && (bar % 2 || this.mode === 'elf')) this.#bell(ch[4] + 12, t, .035)
    if (beat === 4) this.#pluck(ch[0] + 12, t, .09, 2)
    // brutna ackord på harpan, med pauser
    const pat = [1, 2, 3, 4, 3, 2, 4, 3], note = k => ch[k] ?? ch[k - 3] + 12; if (beat !== 0 && random() < (this.mode === 'night' ? .42 : .7)) this.#pluck(note(pat[(beat + bar) % 8]) + (random() < .16 ? 12 : 0), t + late, range(.07, .12), 1.8)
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
  /** Varm stråkton som bär harmonin. */
  #cello(n, t, d, v) { const c = this.A.ctx, g = c.createGain(), f = c.createBiquadFilter(), l = c.createOscillator(), lg = c.createGain(); f.type = 'lowpass'; f.frequency.value = 760; l.frequency.value = 4.9; lg.gain.setValueAtTime(0, t); lg.gain.linearRampToValueAtTime(hz(n) * .008, t + d * .5); l.connect(lg); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + .35); g.gain.setTargetAtTime(v * .75, t + .4, .8); g.gain.setTargetAtTime(0, t + d, .35); for (const x of [-3, 4]) { const o = c.createOscillator(); o.type = 'sawtooth'; o.frequency.value = hz(n); o.detune.value = x; lg.connect(o.frequency); o.connect(f); o.start(t); o.stop(t + d + 1.5) } l.start(t); l.stop(t + d + 1.5); f.connect(g); this.#out(g, .8) }
  #bell(n, t, v) { const c = this.A.ctx, g = c.createGain(); g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0001, t + 2.6); for (const [m, a] of [[1, 1], [2.76, .4], [5.4, .15]]) { const o = c.createOscillator(), k = c.createGain(); o.frequency.value = hz(n) * m; k.gain.value = a; o.connect(k); k.connect(g); o.start(t); o.stop(t + 2.7) } this.#out(g, 1) }
  #choir(notes, t, d, v) { const c = this.A.ctx, g = c.createGain(), a = c.createBiquadFilter(), b = c.createBiquadFilter(); a.type = b.type = 'bandpass'; a.frequency.value = 620; a.Q.value = 3; b.frequency.value = 1080; b.Q.value = 5; g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + .3); g.gain.setTargetAtTime(0, t + d * .8, .25); for (const n of notes) for (const x of [-9, 0, 8]) { const o = c.createOscillator(); o.type = 'sawtooth'; o.frequency.value = hz(n); o.detune.value = x; o.connect(a); o.connect(b); o.start(t); o.stop(t + d + 1) } a.connect(g); b.connect(g); this.#out(g, 1) }
  #hat(t, v) { const c = this.A.ctx, s = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain(); s.buffer = this.A.noiseBuf; f.type = 'highpass'; f.frequency.value = 6500; g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0001, t + .06); s.connect(f); f.connect(g); this.#out(g, .15); s.start(t, random()); s.stop(t + .08) }
  /** Gillets visa: luta, handtrumma och en flöjt som inte kan sitta still. */
  #jig(t, beat, bar, ch, S) {
    if (beat % 4 === 0) { this.#pluck(ch[0] + 12, t, .16, .8); this.#drum(t, .16, 120) } if (beat % 4 === 2) { for (const n of ch.slice(1)) this.#pluck(n, t + random() * .015, .06, .5); this.#hat(t, .05) } if (beat % 2) this.#hat(t, .022)
    if (beat === 0 && bar % 4 === 0) { this.motif = []; let i = floor(range(2, 6)); for (let k = 0; k < 16; k++) { i = Math.max(0, Math.min(S.scale.length - 1, i + pick([-1, 1, -1, 1, 2, -2]))); this.motif.push(random() < .72 ? i : null) } }
    if (bar % 8 > 1) { const i = this.motif[(bar % 2) * 8 + beat]; if (i != null) this.#flute(S.scale[i], t, 60 / S.bpm * .42) } if (beat === 0 && bar % 2 === 0) this.#cello(ch[0] + 12, t, 60 / S.bpm * 3, .03)
  }
  #dragon(t, beat, bar, ch, S) {
    if ([0, 3, 4, 6].includes(beat)) this.#drum(t, beat === 0 ? .6 : .34, beat === 4 ? 66 : 80); if (bar % 2 && beat > 5) this.#drum(t + 30 / S.bpm / 2, .24, 140); this.#hat(t, beat % 2 ? .02 : .04)
    if (beat === 0) { this.#choir(ch.slice(1), t, 60 / S.bpm * 3.8, .085); this.#cello(ch[0], t, 60 / S.bpm * 3.4, .13) } this.#pluck(ch[1 + (beat * 2 + bar) % 3] + (beat % 4 === 3 ? 12 : 0), t, .075, .3)
    if (bar % 4 === 3 && beat % 2 === 0) this.#cello(S.scale[(beat / 2 + bar) % S.scale.length], t, 60 / S.bpm * .8, .07)
  }
  #drum(t, v, f = 84) { const c = this.A.ctx, o = c.createOscillator(), g = c.createGain(); o.frequency.setValueAtTime(f, t); o.frequency.exponentialRampToValueAtTime(f * .45, t + .3); g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0001, t + .5); o.connect(g); this.#out(g, .5); o.start(t); o.stop(t + .55) }
  #battle(t, beat, ch, S) { if ([0, 3, 6].includes(beat)) this.#drum(t, beat ? .3 : .5); if (beat === 4) this.#drum(t, .24, 130); if (beat === 0) this.#pad(ch.slice(1), t, 60 / S.bpm * 4.2); this.#pluck(ch[1 + beat % 3] - (beat % 2 ? 0 : 12), t, .09, .5); if (beat % 4 === 0) this.#pluck(ch[0], t, .24, 1) }
}
