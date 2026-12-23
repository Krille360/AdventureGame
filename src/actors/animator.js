/**
 * Rörelser. Varje rigg har en grundrörelse (stå, gå, spring, hoppa) och ovanpå
 * den spelas ett klipp: några få nyckelposer med tydlig uppladdning, snabb
 * träff och tung efterrörelse, som i tecknad film.
 */
import { G } from '../core/game.js'
import { flex } from './hands.js'
import { props, serve, follow } from './props.js'
import { holdClear, hangClear, shieldClear } from './tangle.js'
import { sway, still as settle } from './hair.js'
import { sin, cos, clamp, smooth, damp, abs, PI, lerp } from '../core/math.js'

const snap = t => 1 - (1 - t) ** 4      // fart direkt, sedan bromsa in
const pull = t => t * t                 // långsam uppladdning

/** [tid, pose, kurva]. hit = när slaget träffar, trail = när bladet lämnar spår. */
export const clips = {
  // --- svärd ---
  slash1: { dur: .44, hit: .15, trail: [.09, .26], keys: [[0, {}], [.09, { chest: [.05, -.75, 0], armR: [.1, -.7, -1.35], foreR: [-.5, 0, 0], wpn: [2.7, 0, 0], armL: [-.5, 0, .5], hips: [0, -.3, 0], legR: [.35, 0, 0], legL: [-.3, 0, 0] }], [.21, { chest: [.12, .75, 0], armR: [-.15, 2.2, -1.4], foreR: [-.15, 0, 0], wpn: [2.95, 0, 0], armL: [.5, 0, .7], hips: [.05, .3, 0], legR: [-.35, 0, 0], legL: [.45, 0, 0], shinL: [.2, 0, 0] }, snap], [.44, { chest: [.08, .5, 0], armR: [-.2, 1.7, -1.1], wpn: [2.6, 0, 0] }]] },
  slash2: { dur: .42, hit: .13, trail: [.07, .24], keys: [[0, { armR: [-.15, 2, -1.3], chest: [.05, .6, 0] }], [.07, { chest: [.05, .85, 0], armR: [-.3, 2.5, -1.2], foreR: [-.6, 0, 0], wpn: [2.7, 0, 0], legL: [.3, 0, 0], legR: [-.3, 0, 0] }], [.19, { chest: [.05, -.7, 0], armR: [.05, -.5, -1.6], foreR: [-.1, 0, 0], wpn: [2.95, 0, 0], armL: [-.7, 0, .35], hips: [0, -.25, 0], legL: [-.45, 0, 0], legR: [.45, 0, 0] }, snap], [.42, { chest: [.05, -.4, 0], armR: [0, -.2, -1.2], wpn: [2.5, 0, 0] }]] },
  slash3: { dur: .66, hit: .27, trail: [.2, .42], keys: [[0, {}], [.19, { chest: [-.32, -.3, 0], armR: [-2.75, 0, -.2], foreR: [-.7, 0, 0], wpn: [2.3, 0, 0], armL: [-2.4, 0, .35], foreL: [-.8, 0, 0], _y: .22, legL: [-.7, 0, 0], shinL: [1, 0, 0], legR: [.25, 0, 0] }], [.31, { chest: [.6, .2, 0], armR: [-.75, .1, -.05], foreR: [-.1, 0, 0], wpn: [2.7, 0, 0], armL: [-.8, 0, .1], foreL: [-.4, 0, 0], _y: -.2, legL: [-.85, 0, 0], shinL: [.95, 0, 0], legR: [.65, 0, 0], shinR: [.5, 0, 0] }, snap], [.46, { chest: [.55, .15, 0], armR: [-.7, .1, 0], wpn: [2.65, 0, 0], _y: -.18, legL: [-.8, 0, 0], shinL: [.9, 0, 0], legR: [.6, 0, 0] }], [.66, {}]] },
  lunge: { dur: .5, hit: .1, trail: [0, .3], keys: [[0, {}], [.07, { chest: [.4, -.9, 0], armR: [.7, -.4, -.4], foreR: [-1.2, 0, 0], wpn: [2.2, 0, 0], _y: -.2 }], [.17, { chest: [.35, .8, 0], armR: [-1.5, .1, 0], foreR: [0, 0, 0], wpn: [3.1, 0, 0], armL: [.8, 0, .5], _y: -.28, legL: [-1.1, 0, 0], shinL: [.7, 0, 0], legR: [.95, 0, 0] }, snap], [.36, { chest: [.3, .7, 0], armR: [-1.5, .1, 0], wpn: [3.1, 0, 0], _y: -.25, legL: [-1, 0, 0], shinL: [.7, 0, 0], legR: [.9, 0, 0] }], [.5, {}]] },
  spin: { dur: .95, trail: [.08, .88], spin: [.08, .85, 3], keys: [[0, {}], [.1, { chest: [.15, -.4, 0], armR: [0, .4, -1.5], wpn: [3, 0, 0], armL: [0, 0, 1.3], _y: -.12, legL: [-.4, 0, .15], shinL: [.5, 0, 0], legR: [.35, 0, -.15] }], [.82, { chest: [.15, -.2, 0], armR: [0, .5, -1.5], wpn: [3, 0, 0], armL: [0, 0, 1.3], _y: -.12, legL: [-.4, 0, .15], shinL: [.5, 0, 0], legR: [.35, 0, -.15] }], [.95, {}]] },
  parry: { dur: .5, keys: [[0, {}], [.05, { chest: [-.05, .35, 0], armR: [-1.55, .75, -.2], foreR: [-.9, 0, 0], wpn: [1.3, 0, 1.1], armL: [-1.1, -.3, .2], foreL: [-1.1, 0, 0], legL: [-.35, 0, 0], legR: [.35, 0, 0], _y: -.08 }, snap], [.4, { chest: [-.05, .35, 0], armR: [-1.5, .7, -.2], foreR: [-.9, 0, 0], wpn: [1.3, 0, 1.1], armL: [-1.1, -.3, .2], foreL: [-1.1, 0, 0], legL: [-.35, 0, 0], legR: [.35, 0, 0], _y: -.08 }], [.5, {}]] },
  skyfall: { dur: 1.25, hit: .74, trail: [.55, .95], keys: [[0, { _y: -.3, legL: [-.7, 0, 0], shinL: [1.2, 0, 0], legR: [-.4, 0, 0], shinR: [1.1, 0, 0], chest: [.4, 0, 0] }], [.18, { chest: [-.45, 0, 0], armR: [-2.9, 0, .1], foreR: [-.5, 0, 0], wpn: [2.6, 0, 0], armL: [-2.9, 0, -.1], foreL: [-.5, 0, 0], legL: [-.9, 0, 0], shinL: [1.5, 0, 0], legR: [.3, 0, 0], shinR: [.8, 0, 0] }, snap], [.62, { chest: [-.55, 0, 0], armR: [-3.1, 0, .1], foreR: [-.6, 0, 0], wpn: [2.5, 0, 0], armL: [-3.1, 0, -.1], legL: [-1.1, 0, 0], shinL: [1.6, 0, 0], shinR: [1, 0, 0] }], [.75, { chest: [.75, 0, 0], armR: [-.8, .1, 0], foreR: [0, 0, 0], wpn: [2.8, 0, 0], armL: [-.8, 0, 0], _y: -.38, legL: [-1.25, 0, 0], shinL: [1.5, 0, 0], legR: [.7, 0, 0], shinR: [1.1, 0, 0] }, snap], [1.02, { chest: [.7, 0, 0], armR: [-.8, .1, 0], wpn: [2.8, 0, 0], _y: -.36, legL: [-1.2, 0, 0], shinL: [1.5, 0, 0], legR: [.7, 0, 0], shinR: [1.1, 0, 0] }], [1.25, {}]] },
  // --- hammare och sköld ---
  heavy1: { dur: .95, hit: .46, trail: [.36, .6], keys: [[0, {}], [.34, { chest: [-.1, -1, 0], armR: [.2, -.9, -1.2], foreR: [-.8, 0, 0], wpn: [2.5, 0, 0], armL: [-1.1, 0, .2], foreL: [-1.2, 0, 0], legR: [.45, 0, 0], legL: [-.35, 0, 0], _y: -.05 }, pull], [.52, { chest: [.3, .9, 0], armR: [-.1, 2.3, -1.25], foreR: [-.1, 0, 0], wpn: [2.9, 0, 0], armL: [.1, 0, .8], foreL: [-1, 0, 0], legR: [-.5, 0, 0], legL: [.4, 0, 0], _y: -.12 }, snap], [.72, { chest: [.25, .9, 0], armR: [-.1, 2.2, -1.1], wpn: [2.8, 0, 0], _y: -.1 }], [.95, {}]] },
  heavy2: { dur: 1.1, hit: .58, trail: [.48, .72], keys: [[0, { chest: [.2, .7, 0] }], [.44, { chest: [-.45, -.1, 0], armR: [-3, 0, -.1], foreR: [-.6, 0, 0], wpn: [2.2, 0, 0], armL: [-1.5, 0, .4], foreL: [-1, 0, 0], _y: .12, legL: [-.6, 0, 0], shinL: [.8, 0, 0] }, pull], [.61, { chest: [.75, .1, 0], armR: [-.75, .1, 0], foreR: [-.05, 0, 0], wpn: [2.75, 0, 0], armL: [-.7, 0, .5], foreL: [-1, 0, 0], _y: -.3, legL: [-1, 0, 0], shinL: [1.1, 0, 0], legR: [.6, 0, 0], shinR: [.8, 0, 0] }, snap], [.84, { chest: [.7, .1, 0], armR: [-.75, .1, 0], wpn: [2.7, 0, 0], _y: -.28, legL: [-1, 0, 0], shinL: [1.1, 0, 0], legR: [.6, 0, 0], shinR: [.8, 0, 0] }], [1.1, {}]] },
  bash: { dur: .6, hit: .2, keys: [[0, {}], [.13, { chest: [.1, -.5, 0], armL: [-.4, 0, .3], foreL: [-1.7, 0, 0] }], [.22, { chest: [.25, .9, 0], armL: [-1.6, 0, -.1], foreL: [-.5, 0, 0], hips: [0, .3, 0], legL: [-.7, 0, 0], shinL: [.5, 0, 0], legR: [.6, 0, 0], _y: -.12 }, snap], [.4, { chest: [.2, .8, 0], armL: [-1.5, 0, -.1], foreL: [-.6, 0, 0] }], [.6, {}]] },
  charge: { dur: .8, keys: [[0, {}], [.08, { chest: [.5, .5, 0], armL: [-1.5, 0, 0], foreL: [-.9, 0, 0], armR: [.8, 0, -.4], _y: -.15 }, snap], [.68, { chest: [.5, .5, 0], armL: [-1.5, 0, 0], foreL: [-.9, 0, 0], armR: [.8, 0, -.4], _y: -.15 }], [.8, {}]] },
  roar: { dur: 1.1, hit: .35, keys: [[0, {}], [.25, { chest: [.45, 0, 0], head: [.35, 0, 0], armR: [-.4, 0, -.2], armL: [-.4, 0, .2], _y: -.18 }, pull], [.42, { chest: [-.38, 0, 0], head: [-.5, 0, 0], armR: [-.1, 0, -1.35], foreR: [-.9, 0, 0], armL: [-.1, 0, 1.35], foreL: [-.9, 0, 0], _y: .02, legL: [0, 0, .25], legR: [0, 0, -.25] }, snap], [.9, { chest: [-.34, 0, 0], head: [-.45, 0, 0], armR: [-.1, 0, -1.3], foreR: [-.9, 0, 0], armL: [-.1, 0, 1.3], foreL: [-.9, 0, 0], legL: [0, 0, .25], legR: [0, 0, -.25] }], [1.1, {}]] },
  // --- båge ---
  draw: { dur: 9, hold: true, keys: [[0, {}], [.12, { chest: [0, -1.15, 0], head: [0, 1.0, 0], armL: [-.05, 0, 1.5], foreL: [0, 0, 0], wpn: [1.57, 0, -1.57], armR: [-.2, .9, -1.45], foreR: [-1.3, 0, 0], legL: [-.25, 0, .1], legR: [.3, 0, -.1] }, snap], [.55, { chest: [0, -1.3, 0], head: [0, 1.15, 0], armL: [-.05, 0, 1.52], wpn: [1.57, 0, -1.57], armR: [0, -.1, -1.5], foreR: [-2.3, 0, 0], string: 1, legL: [-.25, 0, .1], legR: [.35, 0, -.1] }]] },
  loose: { dur: .4, keys: [[0, { chest: [0, -1.3, 0], head: [0, 1.15, 0], armL: [-.05, 0, 1.52], wpn: [1.57, 0, -1.57], armR: [0, -.1, -1.5], foreR: [-2.3, 0, 0] }], [.08, { chest: [-.06, -1.45, 0], head: [0, 1.25, 0], armL: [-.05, 0, 1.6], wpn: [1.75, 0, -1.57], armR: [.1, -.7, -1.4], foreR: [-1.3, 0, 0] }, snap], [.4, {}]] },
  // --- magi ---
  bolt1: { dur: .4, hit: .12, keys: [[0, {}], [.08, { chest: [0, -.5, 0], armR: [-1.2, 0, -.5], foreR: [-1.4, 0, 0], wpn: [2.1, 0, 0] }], [.15, { chest: [.12, .35, 0], armR: [-1.6, 0, 0], foreR: [-.1, 0, 0], wpn: [2.5, 0, 0], armL: [.4, 0, .5], legL: [-.3, 0, 0], legR: [.3, 0, 0] }, snap], [.4, {}]] },
  bolt2: { dur: .4, hit: .12, keys: [[0, {}], [.08, { chest: [0, .5, 0], armL: [-1.1, 0, .4], foreL: [-1.6, 0, 0] }], [.15, { chest: [.1, -.45, 0], armL: [-1.65, 0, 0], foreL: [0, 0, 0], legR: [-.3, 0, 0], legL: [.3, 0, 0] }, snap], [.4, {}]] },
  raise: { dur: .9, hit: .42, keys: [[0, {}], [.3, { chest: [-.25, 0, 0], head: [-.3, 0, 0], armR: [-2.7, 0, -.15], foreR: [-.2, 0, 0], wpn: [2.9, 0, 0], armL: [-1, 0, .9], foreL: [-.6, 0, 0], _y: .08 }], [.46, { chest: [.3, 0, 0], armR: [-1.5, 0, -.1], foreR: [0, 0, 0], wpn: [2.2, 0, 0], armL: [-1.4, 0, .5], _y: -.06 }, snap], [.7, { chest: [.25, 0, 0], armR: [-1.5, 0, -.1], wpn: [2.2, 0, 0], armL: [-1.3, 0, .5] }], [.9, {}]] },
  slam: { dur: .85, hit: .36, keys: [[0, {}], [.24, { chest: [-.2, 0, 0], armR: [-2.5, 0, .15], foreR: [-.7, 0, 0], wpn: [3.0, 0, 0], armL: [-2.3, 0, -.15], foreL: [-.7, 0, 0], _y: .16 }], [.37, { chest: [.35, 0, 0], armR: [-1.1, 0, .1], foreR: [-.6, 0, 0], wpn: [1.5, 0, 0], armL: [-1, 0, -.1], foreL: [-.6, 0, 0], _y: -.22, legL: [-.7, 0, 0], shinL: [.9, 0, 0], legR: [-.1, 0, 0], shinR: [.7, 0, 0] }, snap], [.65, { chest: [.3, 0, 0], armR: [-1.1, 0, .1], foreR: [-.6, 0, 0], wpn: [1.5, 0, 0], armL: [-1, 0, -.1], foreL: [-.6, 0, 0], _y: -.2, legL: [-.7, 0, 0], shinL: [.9, 0, 0], shinR: [.6, 0, 0] }], [.85, {}]] },
  channel: { dur: 2.4, hit: .7, keys: [[0, {}], [.3, { chest: [-.2, 0, 0], head: [-.45, 0, 0], armR: [-2.9, 0, -.2], foreR: [-.1, 0, 0], wpn: [3, 0, 0], armL: [-2.6, 0, .5], foreL: [-.2, 0, 0], _y: .35 }], [2.1, { chest: [-.25, 0, 0], head: [-.5, 0, 0], armR: [-3, 0, -.25], foreR: [-.1, 0, 0], wpn: [3, 0, 0], armL: [-2.7, 0, .55], foreL: [-.2, 0, 0], _y: .42 }], [2.4, {}]] },
  // --- alkemi ---
  throw: { dur: .46, hit: .17, keys: [[0, {}], [.11, { chest: [-.2, -.7, 0], armR: [-2.4, -.3, -.5], foreR: [-1.3, 0, 0], armL: [-1.2, 0, .3], legL: [-.4, 0, 0] }], [.2, { chest: [.35, .6, 0], armR: [-1.1, .3, 0], foreR: [-.1, 0, 0], armL: [.5, 0, .4], legR: [-.3, 0, 0], legL: [.2, 0, 0] }, snap], [.46, {}]] },
  drop: { dur: .6, hit: .25, keys: [[0, {}], [.22, { chest: [.7, 0, 0], armR: [-1, 0, 0], armL: [-1, 0, 0], _y: -.3, legL: [-1.1, 0, 0], shinL: [1.4, 0, 0], legR: [.2, 0, 0], shinR: [1.1, 0, 0] }], [.4, { chest: [.6, 0, 0], armR: [-.9, 0, 0], armL: [-.9, 0, 0], _y: -.28, legL: [-1.1, 0, 0], shinL: [1.4, 0, 0], legR: [.2, 0, 0], shinR: [1.1, 0, 0] }], [.6, {}]] },
  clap: { dur: 1.1, hit: .5, keys: [[0, {}], [.35, { chest: [-.15, 0, 0], armR: [-1.4, 0, -1.2], armL: [-1.4, 0, 1.2] }], [.46, { chest: [.1, 0, 0], armR: [-1.45, .5, .1], foreR: [-.5, 0, 0], armL: [-1.45, -.5, -.1], foreL: [-.5, 0, 0] }, snap], [.62, { armR: [-1.4, .5, .1], foreR: [-.5, 0, 0], armL: [-1.4, -.5, -.1], foreL: [-.5, 0, 0] }], [.72, { chest: [.6, 0, 0], armR: [-.9, 0, 0], armL: [-.9, 0, 0], _y: -.3, legL: [-1.1, 0, 0], shinL: [1.4, 0, 0], shinR: [1.1, 0, 0] }, snap], [1.1, {}]] },
  // --- övrigt ---
  eat: { dur: 1.3, hit: .8, keys: [[0, {}], [.25, { head: [.12, 0, 0], armL: [-1.5, 0, -.35], foreL: [-1.75, 0, 0] }], [.45, { head: [.25, 0, 0], armL: [-1.6, 0, -.35], foreL: [-1.95, 0, 0] }], [.62, { head: [.05, 0, 0], armL: [-1.45, 0, -.35], foreL: [-1.75, 0, 0] }], [.8, { head: [.25, 0, 0], armL: [-1.6, 0, -.35], foreL: [-1.95, 0, 0] }], [1.05, { head: [-.1, 0, 0], armL: [-1.2, 0, -.2], foreL: [-1.5, 0, 0] }], [1.3, {}]] },
  drink: { dur: 1.5, hit: .9, keys: [[0, {}], [.35, { chest: [-.04, 0, 0], head: [-.06, 0, 0] }], [.6, { chest: [-.1, 0, 0], head: [-.3, 0, 0] }], [1.15, { chest: [-.12, 0, 0], head: [-.36, 0, 0] }], [1.5, {}]] },
  // --- arbete i det fria ---
  chopwood: { dur: 1.05, loop: true, hit: .52, keys: [[0, { chest: [.1, -.3, 0], armR: [-1, -.3, -.4], foreR: [-.9, 0, 0], wpn: [1.7, 0, 0] }], [.34, { chest: [-.05, -.95, 0], armR: [-1.5, -1.1, -.5], foreR: [-1, 0, 0], wpn: [2.1, 0, 0], armL: [-1.1, .3, .2], foreL: [-1, 0, 0], legR: [.3, 0, 0], legL: [-.3, 0, 0] }, pull], [.52, { chest: [.2, .55, 0], armR: [-1.35, .9, -.2], foreR: [-.2, 0, 0], wpn: [2.5, 0, 0], armL: [-1, .2, .2], foreL: [-.8, 0, 0], legR: [-.2, 0, 0], legL: [.3, 0, 0], _y: -.08 }, snap], [.7, { chest: [.18, .5, 0], armR: [-1.3, .85, -.2], foreR: [-.25, 0, 0], wpn: [2.45, 0, 0], _y: -.07 }], [1.05, { chest: [.1, -.3, 0], armR: [-1, -.3, -.4], foreR: [-.9, 0, 0], wpn: [1.7, 0, 0] }]] },
  sawing: { dur: .7, loop: true, hit: .35, keys: [0, .35, .7].map((t, i) => [t, { chest: [.45, i % 2 ? .2 : -.2, 0], head: [.1, 0, 0], armR: [i % 2 ? -1.35 : -.7, .1, 0], foreR: [i % 2 ? -.3 : -1.3, 0, 0], wpn: [2.7, 0, 0], armL: [-1.2, 0, 0], foreL: [-.5, 0, 0], _y: -.18, legL: [-.7, 0, 0], shinL: [.9, 0, 0], legR: [.3, 0, 0], shinR: [.5, 0, 0] }]) },
  mine: { dur: 1.1, loop: true, hit: .55, keys: [[0, { chest: [.2, 0, 0], armR: [-1, 0, 0], foreR: [-.8, 0, 0], wpn: [1.6, 0, 0], armL: [-1, 0, -.1], foreL: [-.8, 0, 0] }], [.36, { chest: [-.3, -.1, 0], armR: [-2.7, 0, -.1], foreR: [-.9, 0, 0], wpn: [2, 0, 0], armL: [-2.5, 0, -.1], foreL: [-1, 0, 0] }, pull], [.55, { chest: [.6, .1, 0], armR: [-1, 0, 0], foreR: [-.2, 0, 0], wpn: [2.4, 0, 0], armL: [-1, 0, -.1], foreL: [-.4, 0, 0], _y: -.16, legL: [-.5, 0, 0], shinL: [.7, 0, 0], legR: [.3, 0, 0], shinR: [.4, 0, 0] }, snap], [1.1, { chest: [.2, 0, 0], armR: [-1, 0, 0], foreR: [-.8, 0, 0], wpn: [1.6, 0, 0], armL: [-1, 0, -.1], foreL: [-.8, 0, 0] }]] },
  pick: { dur: 1.3, hit: .7, keys: [[0, {}], [.4, { chest: [-.05, .3, 0], head: [-.3, .2, 0], armL: [-2.6, 0, .15], foreL: [-.3, 0, 0] }], [.7, { chest: [.1, .1, 0], head: [-.1, .2, 0], armL: [-1.7, 0, .1], foreL: [-1.2, 0, 0] }], [1.3, {}]] },
  gather: { dur: 1.1, hit: .6, keys: [[0, {}], [.4, { chest: [.8, 0, 0], head: [.2, 0, 0], armL: [-1.2, 0, 0], foreL: [-.2, 0, 0], armR: [.2, 0, -.3], _y: -.42, legL: [-1.4, 0, 0], shinL: [1.7, 0, 0], legR: [.1, 0, 0], shinR: [1.6, 0, 0] }], [.65, { chest: [.8, .1, 0], head: [.2, 0, 0], armL: [-1.3, .2, 0], foreL: [-.3, 0, 0], armR: [.2, 0, -.3], _y: -.42, legL: [-1.4, 0, 0], shinL: [1.7, 0, 0], legR: [.1, 0, 0], shinR: [1.6, 0, 0] }], [1.1, {}]] },
  cast: { dur: 1, hit: .5, keys: [[0, {}], [.35, { chest: [-.12, -.3, 0], armR: [-2.5, 0, -.2], foreR: [-1.2, 0, 0], wpn: [1.2, 0, 0] }, pull], [.55, { chest: [.2, .15, 0], armR: [-1.3, 0, 0], foreR: [-.2, 0, 0], wpn: [2.35, 0, 0] }, snap], [1, { armR: [-.95, 0, 0], foreR: [-.75, 0, 0], wpn: [2.35, 0, 0], armL: [-.8, 0, -.25], foreL: [-1, 0, 0] }]] },
  angle: { dur: 3, loop: true, keys: [0, 1.5, 3].map((t, i) => [t, { chest: [.05, 0, 0], head: [.12, 0, 0], armR: [-.95 - (i % 2) * .04, 0, 0], foreR: [-.75, 0, 0], wpn: [2.35, 0, 0], armL: [-.8, 0, -.25], foreL: [-1, 0, 0] }]) },
  reel: { dur: .5, loop: true, keys: [0, .25, .5].map((t, i) => [t, { chest: [-.22, i % 2 ? .1 : -.05, 0], head: [.05, 0, 0], armR: [-1.45, 0, 0], foreR: [-1, 0, 0], wpn: [1.75, 0, 0], armL: [-1.05, 0, -.25], foreL: [-1.15 - (i % 2) * .3, 0, 0], _y: -.1, legL: [-.4, 0, 0], shinL: [.5, 0, 0], legR: [.3, 0, 0], shinR: [.3, 0, 0] }]) },
  butcher: { dur: 1.5, hit: 1.2, keys: [[0, {}], ...[0, 1, 2].flatMap(i => [[.25 + i * .36, { chest: [.75, -.25, 0], head: [.2, 0, 0], armR: [-1.5, 0, -.1], foreR: [-1.1, 0, 0], wpn: [2.6, 0, 0], armL: [-.9, 0, 0], _y: -.42, legL: [-1.5, 0, 0], shinL: [1.7, 0, 0], legR: [.1, 0, 0], shinR: [1.7, 0, 0] }], [.4 + i * .36, { chest: [.85, .25, 0], head: [.2, 0, 0], armR: [-.8, .2, 0], foreR: [-.3, 0, 0], wpn: [2.6, 0, 0], armL: [-.9, 0, 0], _y: -.42, legL: [-1.5, 0, 0], shinL: [1.7, 0, 0], legR: [.1, 0, 0], shinR: [1.7, 0, 0] }, snap]]), [1.5, {}]] },
  roll: { dur: .5, flip: 1, keys: [[0, {}], [.08, { chest: [.9, 0, 0], head: [.6, 0, 0], armR: [-1.3, 0, .3], foreR: [-1.5, 0, 0], armL: [-1.3, 0, -.3], foreL: [-1.5, 0, 0], legL: [-1.7, 0, 0], shinL: [2, 0, 0], legR: [-1.7, 0, 0], shinR: [2, 0, 0], _y: -.45 }, snap], [.4, { chest: [.9, 0, 0], head: [.6, 0, 0], armR: [-1.3, 0, .3], foreR: [-1.5, 0, 0], armL: [-1.3, 0, -.3], foreL: [-1.5, 0, 0], legL: [-1.7, 0, 0], shinL: [2, 0, 0], legR: [-1.7, 0, 0], shinR: [2, 0, 0], _y: -.45 }], [.5, {}]] },
  hurt: { dur: .32, keys: [[0, {}], [.06, { chest: [-.4, .35, 0], head: [-.35, .2, .2], armR: [-.5, 0, -.7], armL: [-.4, 0, .8], legL: [-.3, 0, 0], shinL: [.4, 0, 0], _y: -.06 }, snap], [.32, {}]] },
  stun: { dur: 1, loop: true, keys: [[0, { chest: [.35, .15, .1], head: [.35, 0, .3], armR: [.1, 0, -.15], armL: [.1, 0, .15], _y: -.1, legL: [-.3, 0, 0], shinL: [.5, 0, 0] }], [.5, { chest: [.35, -.15, -.1], head: [.35, 0, -.3], armR: [.1, 0, -.15], armL: [.1, 0, .15], _y: -.1, legL: [-.3, 0, 0], shinL: [.5, 0, 0] }], [1, { chest: [.35, .15, .1], head: [.35, 0, .3], armR: [.1, 0, -.15], armL: [.1, 0, .15], _y: -.1, legL: [-.3, 0, 0], shinL: [.5, 0, 0] }]] },
  die: { dur: 1, hold: true, fall: 1, keys: [[0, {}], [.3, { chest: [-.35, .3, 0], head: [-.4, 0, 0], armR: [-1.2, 0, -.9], armL: [-1, 0, 1], legL: [-.5, 0, 0], shinL: [.9, 0, 0], legR: [-.2, 0, 0], shinR: [.7, 0, 0] }], [.75, { chest: [-.12, 0, 0], head: [-.2, .3, 0], armR: [-.4, 0, -1.3], armL: [-.2, 0, 1.2], legL: [-.25, 0, .15], shinL: [.35, 0, 0], legR: [.05, 0, -.2], wpn: [2.2, 0, .8] }]] },
  // --- fiender ---
  chop: { dur: 1.05, hit: .56, trail: [.47, .7], keys: [[0, {}], [.4, { chest: [-.45, -.35, 0], head: [.2, 0, 0], armR: [-2.9, 0, -.25], foreR: [-.8, 0, 0], wpn: [2.1, 0, 0], armL: [-1.3, 0, .5], foreL: [-.8, 0, 0], legL: [-.55, 0, 0], shinL: [.7, 0, 0], _y: .08 }, pull], [.47, { chest: [-.5, -.4, 0], armR: [-3, 0, -.25], foreR: [-.9, 0, 0], wpn: [2.1, 0, 0], armL: [-1.4, 0, .5], foreL: [-.8, 0, 0], legL: [-.6, 0, 0], shinL: [.7, 0, 0], _y: .1 }], [.59, { chest: [.75, .3, 0], armR: [-.6, .2, 0], foreR: [-.05, 0, 0], wpn: [2.75, 0, 0], armL: [.5, 0, .5], legL: [-.7, 0, 0], shinL: [.8, 0, 0], legR: [.6, 0, 0], shinR: [.4, 0, 0], _y: -.24 }, snap], [.82, { chest: [.7, .3, 0], armR: [-.55, .2, 0], wpn: [2.7, 0, 0], legL: [-.7, 0, 0], shinL: [.8, 0, 0], legR: [.6, 0, 0], _y: -.22 }], [1.05, {}]] },
  sweep: { dur: 1.05, hit: .54, trail: [.44, .72], keys: [[0, {}], [.42, { chest: [.1, -1.15, 0], head: [0, .8, 0], armR: [.1, -1, -1.25], foreR: [-.6, 0, 0], wpn: [2.8, 0, 0], armL: [-1.2, 0, .1], legR: [.5, 0, 0], legL: [-.3, 0, 0], _y: -.1 }, pull], [.62, { chest: [.25, 1.1, 0], armR: [-.1, 2.4, -1.3], foreR: [-.05, 0, 0], wpn: [3, 0, 0], armL: [.4, 0, .9], legR: [-.5, 0, 0], legL: [.5, 0, 0], _y: -.16 }, snap], [.82, { chest: [.2, 1, 0], armR: [-.1, 2.3, -1.2], wpn: [2.9, 0, 0], armL: [.3, 0, .8], _y: -.12 }], [1.05, {}]] },
  stab: { dur: .62, hit: .3, trail: [.24, .4], keys: [[0, {}], [.22, { chest: [.3, -.8, 0], armR: [.7, 0, -.4], foreR: [-1.7, 0, 0], wpn: [2.4, 0, 0], _y: -.2, legL: [-.6, 0, 0], shinL: [.9, 0, 0], legR: [.1, 0, 0], shinR: [.7, 0, 0] }], [.32, { chest: [.45, .7, 0], armR: [-1.5, 0, 0], foreR: [0, 0, 0], wpn: [3, 0, 0], armL: [.8, 0, .6], legL: [-.9, 0, 0], shinL: [.5, 0, 0], legR: [.8, 0, 0], _y: -.18 }, snap], [.45, { chest: [.4, .6, 0], armR: [-1.4, 0, 0], wpn: [3, 0, 0], _y: -.15 }], [.62, {}]] },
  hurl: { dur: 1, hit: .56, keys: [[0, {}], [.42, { chest: [-.25, -1, 0], head: [0, .9, 0], armR: [-1.9, -.4, -.9], foreR: [-1.4, 0, 0], wpn: [3.4, 0, 0], armL: [-1.4, 0, .4], legR: [.4, 0, 0], legL: [-.6, 0, 0], shinL: [.4, 0, 0] }, pull], [.58, { chest: [.5, .8, 0], armR: [-1.1, .3, 0], foreR: [0, 0, 0], wpn: [2.9, 0, 0], armL: [.6, 0, .5], legR: [-.3, 0, 0], legL: [.4, 0, 0], _y: -.1 }, snap], [1, {}]] },
  leapslam: { dur: 1.6, hit: 1.02, trail: [.85, 1.2], keys: [[0, {}], [.35, { chest: [.6, 0, 0], armR: [.5, 0, -.5], armL: [.5, 0, .5], _y: -.4, legL: [-1.1, 0, 0], shinL: [1.6, 0, 0], legR: [-.9, 0, 0], shinR: [1.6, 0, 0] }], [.55, { chest: [-.5, 0, 0], armR: [-3, 0, .1], foreR: [-.5, 0, 0], wpn: [2.3, 0, 0], armL: [-3, 0, -.1], foreL: [-.5, 0, 0], legL: [-.8, 0, 0], shinL: [1.5, 0, 0], legR: [.2, 0, 0], shinR: [1.2, 0, 0] }, snap], [.92, { chest: [-.55, 0, 0], armR: [-3.1, 0, .1], foreR: [-.6, 0, 0], wpn: [2.3, 0, 0], armL: [-3.1, 0, -.1], foreL: [-.6, 0, 0], legL: [-1, 0, 0], shinL: [1.5, 0, 0], shinR: [1, 0, 0] }], [1.03, { chest: [.8, 0, 0], armR: [-.7, 0, 0], wpn: [2.8, 0, 0], armL: [-.7, 0, 0], _y: -.35, legL: [-1.1, 0, 0], shinL: [1.3, 0, 0], legR: [.6, 0, 0], shinR: [1, 0, 0] }, snap], [1.35, { chest: [.75, 0, 0], armR: [-.7, 0, 0], wpn: [2.8, 0, 0], armL: [-.7, 0, 0], _y: -.32, legL: [-1.1, 0, 0], shinL: [1.3, 0, 0], legR: [.6, 0, 0], shinR: [1, 0, 0] }], [1.6, {}]] },
  rising: { dur: .62, hit: .14, trail: [.06, .3], keys: [[0, { _y: -.3, legL: [-.8, 0, 0], shinL: [1.2, 0, 0], chest: [.5, -.5, 0], armR: [.6, -.3, -.5], wpn: [2.6, 0, 0] }], [.2, { chest: [-.4, .5, 0], armR: [-3, .2, -.2], foreR: [0, 0, 0], wpn: [3, 0, 0], armL: [.4, 0, .8], _y: .15, legL: [-.9, 0, 0], shinL: [1.2, 0, 0], legR: [.4, 0, 0] }, snap], [.4, { chest: [-.35, .4, 0], armR: [-2.9, .2, -.2], wpn: [2.9, 0, 0], legL: [-.8, 0, 0], shinL: [1.1, 0, 0] }], [.62, {}]] },
  shootbow: { dur: 1.3, hit: .85, keys: [[0, {}], [.3, { chest: [0, -1.15, 0], head: [0, 1, 0], armL: [-.05, 0, 1.5], foreL: [0, 0, 0], wpn: [1.57, 0, -1.57], armR: [-.2, .9, -1.45], foreR: [-1.3, 0, 0] }], [.8, { chest: [0, -1.3, 0], head: [0, 1.15, 0], armL: [-.05, 0, 1.52], wpn: [1.57, 0, -1.57], armR: [0, -.1, -1.5], foreR: [-2.3, 0, 0], string: 1 }], [.9, { chest: [-.06, -1.4, 0], head: [0, 1.2, 0], armL: [-.05, 0, 1.6], wpn: [1.7, 0, -1.57], armR: [.1, -.7, -1.4], foreR: [-1.3, 0, 0] }, snap], [1.3, {}]] },
  flip: { dur: .52, flip: 1, keys: [[0, {}], [.12, { chest: [.6, 0, 0], armR: [-1, 0, -.6], armL: [-1, 0, .6], legL: [-1.6, 0, .1], shinL: [1.9, 0, 0], legR: [-1.4, 0, -.1], shinR: [1.8, 0, 0] }, snap], [.4, { chest: [.4, 0, 0], armR: [-.6, 0, -1], armL: [-.6, 0, 1], legL: [-1.1, 0, .1], shinL: [1.3, 0, 0], legR: [-.9, 0, -.1], shinR: [1.2, 0, 0] }], [.52, {}]] },
  land: { dur: .42, keys: [[0, {}], [.09, { _y: -.42, chest: [.6, 0, 0], head: [-.3, 0, 0], armR: [.4, 0, -.9], armL: [-.7, 0, .5], foreL: [-.4, 0, 0], legL: [-1.4, 0, .15], shinL: [1.7, 0, 0], legR: [-.5, 0, -.15], shinR: [1.6, 0, 0] }, snap], [.42, {}]] },
  ride: { dur: 9, hold: true, keys: [[0, { armR: [-.9, 0, .1], armL: [-.9, 0, -.1], foreR: [-.6, 0, 0], foreL: [-.6, 0, 0], legL: [-1.1, 0, .62], shinL: [1.15, 0, 0], legR: [-1.1, 0, -.62], shinR: [1.15, 0, 0], chest: [.1, 0, 0] }], [.3, { armR: [-.9, 0, .1], armL: [-.9, 0, -.1], foreR: [-.6, 0, 0], foreL: [-.6, 0, 0], legL: [-1.1, 0, .62], shinL: [1.15, 0, 0], legR: [-1.1, 0, -.62], shinR: [1.15, 0, 0], chest: [.1, 0, 0] }]] },
  // --- vardag ---
  wave: { dur: 1.5, keys: [[0, {}], [.25, { armL: [-.2, 0, 2.5], foreL: [0, 0, .3], head: [0, 0, -.12] }], ...[0, 1, 2].flatMap(i => [[.42 + i * .3, { armL: [-.2, 0, 2.5], foreL: [0, 0, -.5], head: [0, 0, -.12] }], [.57 + i * .3, { armL: [-.2, 0, 2.5], foreL: [0, 0, .5], head: [0, 0, -.12] }]]), [1.5, {}]] },
  nod: { dur: .9, keys: [[0, {}], [.2, { head: [.35, 0, 0], chest: [.06, 0, 0] }], [.4, { head: [-.05, 0, 0] }], [.6, { head: [.28, 0, 0] }], [.9, {}]] },
  talk1: { dur: 2.6, keys: [[0, {}], [.4, { armR: [-.8, 0, -.4], foreR: [-1.1, 0, -.4], armL: [-.8, 0, .4], foreL: [-1.1, 0, .4], head: [-.08, .15, 0] }], [.9, { armR: [-.6, 0, -.3], foreR: [-1.4, 0, 0], armL: [-.9, 0, .7], foreL: [-.8, 0, .4], head: [.05, -.2, .08] }], [1.5, { armR: [-1, 0, -.6], foreR: [-.8, 0, -.4], armL: [-.4, 0, .2], head: [-.1, .1, -.08] }], [2.1, { armR: [-.7, 0, -.2], foreR: [-1.3, 0, 0], armL: [-.7, 0, .3], foreL: [-1.2, 0, 0], head: [.12, 0, 0] }], [2.6, {}]] },
  talk2: { dur: 2.2, keys: [[0, {}], [.35, { armL: [-1.3, 0, .1], foreL: [-1.2, 0, 0], chest: [.04, .15, 0], head: [.1, -.1, 0] }], [.9, { armL: [-1.5, 0, .3], foreL: [-.5, 0, 0], head: [-.1, .1, 0] }], [1.4, { armL: [-1.2, 0, 0], foreL: [-1.4, 0, 0], head: [0, 0, .15] }], [2.2, {}]] },
  salute: { dur: 1.3, keys: [[0, {}], [.18, { armL: [-1.9, 0, .75], foreL: [-2.1, 0, -.2], chest: [-.06, 0, 0] }, snap], [1, { armL: [-1.9, 0, .75], foreL: [-2.1, 0, -.2], chest: [-.06, 0, 0] }], [1.3, {}]] },
  look: { dur: 2.8, keys: [[0, {}], [.5, { head: [-.05, .75, 0], chest: [0, .2, 0] }], [1.2, { head: [.05, .8, 0], chest: [0, .2, 0] }], [1.8, { head: [-.05, -.7, 0], chest: [0, -.2, 0] }], [2.4, { head: [.05, -.7, 0], chest: [0, -.2, 0] }], [2.8, {}]] },
  stretch: { dur: 2.2, keys: [[0, {}], [.6, { armR: [-2.9, 0, -.3], armL: [-2.9, 0, .3], foreR: [-.4, 0, .5], foreL: [-.4, 0, -.5], chest: [-.3, 0, 0], head: [-.35, 0, 0], _y: .05 }], [1.3, { armR: [-3, 0, -.4], armL: [-3, 0, .4], chest: [-.35, 0, .15], head: [-.35, 0, 0], _y: .06 }], [2.2, {}]] },
  twirl: { dur: 1.1, trail: [.15, .8], keys: [[0, {}], [.2, { armR: [-1.2, 0, -.85], foreR: [-.4, 0, 0], wpn: [1.2, 0, 0] }], [.4, { armR: [-1.2, 0, -.85], foreR: [-.4, 0, 0], wpn: [4.3, 0, 0] }], [.65, { armR: [-1.2, 0, -.85], foreR: [-.4, 0, 0], wpn: [7.48, 0, 0] }], [.85, { armR: [-.6, 0, -.6], wpn: [8.2, 0, 0] }], [.86, { armR: [-.6, 0, -.6], wpn: [1.92, 0, 0] }], [1.1, {}]] },
  inspect: { dur: 2.2, keys: [[0, {}], [.4, { armR: [-1.4, .4, 0], foreR: [-.9, 0, 0], wpn: [1.4, 0, .3], head: [.25, -.25, 0] }], [1.6, { armR: [-1.4, .3, 0], foreR: [-1, 0, 0], wpn: [1.7, 0, .1], head: [.3, -.2, 0] }], [2.2, {}]] },
  cower: { dur: 9, hold: true, keys: [[0, {}], [.3, { chest: [.6, 0, 0], head: [.5, 0, 0], armR: [-2.4, 0, .4], foreR: [-1.9, 0, 0], armL: [-2.4, 0, -.4], foreL: [-1.9, 0, 0], _y: -.4, legL: [-1.4, 0, 0], shinL: [1.9, 0, 0], legR: [-1.1, 0, 0], shinR: [1.9, 0, 0] }, snap]] },
  smith: { dur: 1.1, loop: true, hit: .55, keys: [[0, { chest: [.25, 0, 0], armR: [-1.1, 0, 0], foreR: [-.4, 0, 0], armL: [-.9, 0, -.1], foreL: [-.6, 0, 0], head: [.3, 0, 0] }], [.4, { chest: [-.08, -.25, 0], armR: [-2.5, 0, -.2], foreR: [-.8, 0, 0], armL: [-.9, 0, -.1], foreL: [-.6, 0, 0], head: [.2, 0, 0] }], [.55, { chest: [.4, .15, 0], armR: [-.95, 0, 0], foreR: [-.15, 0, 0], armL: [-.9, 0, -.1], foreL: [-.6, 0, 0], head: [.35, 0, 0] }, snap], [1.1, { chest: [.25, 0, 0], armR: [-1.1, 0, 0], foreR: [-.4, 0, 0], armL: [-.9, 0, -.1], foreL: [-.6, 0, 0], head: [.3, 0, 0] }]] },
  stir: { dur: 1.8, loop: true, hit: .9, keys: [0, .45, .9, 1.35, 1.8].map((t, i) => [t, { chest: [.25, [0, .2, 0, -.2, 0][i], 0], head: [.3, 0, 0], armR: [-1.15 + [0, .15, .3, .15, 0][i], [.2, 0, -.2, 0, .2][i], 0], foreR: [-.6, 0, 0], armL: [-.4, 0, .3] }]) },
  write: { dur: 2.4, loop: true, hit: 1, keys: [0, .4, .8, 1.2, 1.6, 2.4].map((t, i) => [t, { chest: [.2, 0, 0], head: [.38, [0, .06, -.04, .08, 0, 0][i], 0], armR: [-1.05, [0, .12, .02, .15, .05, 0][i], .05], foreR: [-.75 + (i % 2) * .08, 0, 0], armL: [-.95, 0, -.15], foreL: [-.6, 0, 0] }]) },
  wipe: { dur: 1.6, loop: true, hit: .8, keys: [0, .4, .8, 1.2, 1.6].map((t, i) => [t, { chest: [.2, [0, .15, 0, -.15, 0][i], 0], armR: [-1.1, [-.4, 0, .4, 0, -.4][i], 0], foreR: [-.4, 0, 0], armL: [-.3, 0, .3], head: [.2, 0, 0] }]) },
  cheer: { dur: 1.3, loop: true, hit: .3, keys: [0, .32, .65, .98, 1.3].map((t, i) => [t, { armR: [i % 2 ? -3 : -2.2, 0, -.35], foreR: [i % 2 ? -.1 : -1.2, 0, 0], armL: [i % 2 ? -3 : -2.2, 0, .35], foreL: [i % 2 ? -.1 : -1.2, 0, 0], _y: i % 2 ? .14 : -.06, head: [-.2, 0, 0] }]) },
  clapping: { dur: .6, loop: true, hit: .15, keys: [0, .15, .3, .6].map((t, i) => [t, { armR: [-1.2, [0, .35, 0, 0][i], -.1], foreR: [-1, 0, [.1, .5, .1, .1][i]], armL: [-1.2, [0, -.35, 0, 0][i], .1], foreL: [-1, 0, [-.1, -.5, -.1, -.1][i]] }]) },
  laugh: { dur: 1.4, keys: [[0, {}], ...[0, 1, 2].flatMap(i => [[.2 + i * .35, { chest: [-.3, 0, 0], head: [-.35, 0, 0], armR: [-.6, 0, -.3], foreR: [-1.4, 0, 0], armL: [-.6, 0, .3], foreL: [-1.4, 0, 0], _y: .03 }], [.36 + i * .35, { chest: [-.12, 0, 0], head: [-.2, 0, 0], armR: [-.6, 0, -.3], foreR: [-1.4, 0, 0], armL: [-.6, 0, .3], foreL: [-1.4, 0, 0], _y: -.04 }]]), [1.4, {}]] },
  sitchair: { dur: 9, hold: true, keys: [[0, {}], [.3, { chest: [.05, 0, 0], armR: [-.9, 0, -.05], foreR: [-.7, 0, 0], armL: [-.7, 0, .1], foreL: [-.8, 0, 0], legL: [-1.5, 0, .1], shinL: [1.5, 0, 0], legR: [-1.5, 0, -.1], shinR: [1.5, 0, 0], _y: -.38 }]] },
  toast: { dur: 2.4, keys: [[0, { legL: [-1.5, 0, .1], shinL: [1.5, 0, 0], legR: [-1.5, 0, -.1], shinR: [1.5, 0, 0], _y: -.38 }], [.5, { armR: [-1.9, 0, -.1], foreR: [-.5, 0, 0], legL: [-1.5, 0, .1], shinL: [1.5, 0, 0], legR: [-1.5, 0, -.1], shinR: [1.5, 0, 0], _y: -.38 }], [1.1, { armR: [-1.5, 0, .3], foreR: [-1.9, 0, 0], head: [-.35, 0, 0], legL: [-1.5, 0, .1], shinL: [1.5, 0, 0], legR: [-1.5, 0, -.1], shinR: [1.5, 0, 0], _y: -.38 }], [1.8, { armR: [-1.5, 0, .3], foreR: [-1.9, 0, 0], head: [-.4, 0, 0], legL: [-1.5, 0, .1], shinL: [1.5, 0, 0], legR: [-1.5, 0, -.1], shinR: [1.5, 0, 0], _y: -.38 }], [2.4, { legL: [-1.5, 0, .1], shinL: [1.5, 0, 0], legR: [-1.5, 0, -.1], shinR: [1.5, 0, 0], _y: -.38 }]] },
  lute: { dur: 1, loop: true, hit: .25, keys: [0, .25, .5, .75, 1].map((t, i) => [t, { chest: [.05, .2, i % 2 ? .05 : -.05], head: [.1, .2, i % 2 ? .12 : -.12], armR: [-.75, .5, i % 2 ? .1 : .3], foreR: [-1.45, 0, 0], armL: [-.9, 0, .7], foreL: [-1.3, 0, 0], _y: i % 2 ? .02 : 0 }]) },
  die2: { dur: 1, hold: true, fall: -1, keys: [[0, {}], [.25, { chest: [.5, -.2, 0], head: [.4, 0, 0], armR: [-.7, 0, -.4], armL: [-.8, 0, .3], legL: [-.8, 0, 0], shinL: [1.4, 0, 0], legR: [-.4, 0, 0], shinR: [1.3, 0, 0], _y: -.35 }], [.8, { chest: [.1, 0, 0], head: [.1, .5, 0], armR: [-1.9, 0, -.6], armL: [-2.2, 0, .5], legL: [.05, 0, .1], shinL: [.2, 0, 0], legR: [.1, 0, -.15], wpn: [2.2, 0, .8] }]] },
  sit: { dur: 9, hold: true, keys: [[0, {}], [.4, { chest: [.25, 0, 0], armR: [-.8, 0, -.1], foreR: [-.7, 0, 0], armL: [-.8, 0, .1], foreL: [-.7, 0, 0], legL: [-1.6, 0, .2], shinL: [1.5, 0, 0], legR: [-1.6, 0, -.2], shinR: [1.5, 0, 0], _y: -.55 }]] },
}

/** Samma rörelse med andra handen, för den som håller en båge i vänstern. */
const flipped = {}; for (const n of ['eat', 'drink', 'pick']) flipped[n] = { ...clips[n], keys: clips[n].keys.map(([t, p, e]) => [t, Object.fromEntries(Object.entries(p).map(([b, r]) => [/^(arm|fore|leg|shin)[LR]$/.test(b) ? b.slice(0, -1) + (b.at(-1) === 'L' ? 'R' : 'L') : b, Array.isArray(r) ? [r[0], -r[1], -r[2]] : r])), e]) }

/** Hur vapnet vilar i handen. */
const stances = {
  sword: { armR: [-.2, 0, -.2], foreR: [-.45, 0, 0], wpn: [1.95, 0, .15], armL: [.05, 0, .16], foreL: [-.3, 0, 0] },
  hammer: { armR: [-.35, 0, -.42], foreR: [-1.35, 0, 0], wpn: [1.5, 0, .22], armL: [-.2, 0, .3], foreL: [-.85, 0, 0] },
  staff: { armR: [-.5, 0, -.55], foreR: [-.75, 0, 0], wpn: [1.25, 0, .5], armL: [.05, 0, .16], foreL: [-.3, 0, 0] },
  bow: { armR: [0, 0, -.16], foreR: [-.3, 0, 0], armL: [-.2, 0, .3], foreL: [-.6, 0, 0], wpn: [1.1, 0, -.35] },
  flask: { armR: [-.35, 0, -.2], foreR: [-1, 0, 0], wpn: [1.3, 0, 0], armL: [.05, 0, .16], foreL: [-.35, 0, 0] },
  axe: { armR: [-.25, 0, -.32], foreR: [-.6, 0, 0], wpn: [1.7, 0, 0], armL: [-.1, 0, .38], foreL: [-.5, 0, 0] },
  spear: { armR: [-.35, 0, -.3], foreR: [-.8, 0, 0], wpn: [1.2, 0, 0], armL: [-.1, 0, .38], foreL: [-.5, 0, 0] },
  none: { armR: [.05, 0, -.14], foreR: [-.25, 0, 0], armL: [.05, 0, .14], foreL: [-.25, 0, 0] },
}

const ZERO = [0, 0, 0]
const OPEN = { bolt1: .1, bolt2: .05, raise: .08, slam: .1, channel: 0, wave: 0, clap: 0, clapping: 0, stretch: .1, cower: .15, roar: .9, hurt: .1, die: .15, die2: .2, cheer: 1.3, charge: 1.2, throw: .2, salute: 0, sitchair: .3, sit: .3, spin: .3, land: .15, flip: .8 }, HOLD = { draw: 1, shootbow: 1, pick: .9, gather: .7, chopwood: 1.1, mine: 1.1, sawing: .8, reel: 1.2, angle: 1.1, butcher: 1, smith: 1.2, stir: 1.25, write: 1.15, wipe: .35, toast: 1.2, lute: .7, ride: 1.25, look: .35 }
const close0 = rig => rig.root.visible && (!G.camera || !rig.root.parent || G.camera.position.distanceToSquared(rig.root.position) < 900)
/** Hur knutna händerna är, 0 öppen till 1.4 knuten. */
function fingers(a, run) { const n = a.clip && a.name, talk = n === 'talk1' || n === 'talk2', k = talk ? .3 + sin(a.t * 5) * .22 : HOLD[n] ?? OPEN[n] ?? .42 + run * .65 + sin(G.time * .9 + a.phase0()) * .06; const g = a.rig.grab; return { R: g?.R?.curl ?? (a.rig.tool && !a.rig.tool.inFist ? 1.3 : k), L: g?.L?.curl ?? (a.rig.bones.shield ? 1.2 : k) } }
export class Animator {
  constructor(rig, stance = 'none') { this.rig = rig; this.stance = stance; this.cur = {}; this.phase = Math.random() * 6; this.clip = null; this.y = 0; this.w = 0; this.blink = 2; this.mood = 0; this.moodT = 0; this.lean = 0 }

  play(name, { speed = 1 } = {}) { this.clip = this.stance === 'bow' && flipped[name] || clips[name]; this.name = name; this.t = 0; this.speed = speed; this.out = 0; return this.clip }
  stop() { if (this.clip) { this.fade = this.pose; this.clip = null } }
  get trailing() { const c = this.clip; return !!c?.trail && this.t > c.trail[0] && this.t < c.trail[1] }
  express(i, time = .5) { this.mood = i; this.moodT = time }

  /** speed = fart i m/s, stride = steglängd, air = i luften, run = framåtlutning */
  update(dt, { speed = 0, air = false, stride = 1, guard = 0, still = false, idle = false, eyes = false } = {}) {
    // små egenheter när inget händer
    if (idle && !this.clip && speed < .2 && !air && !guard) { this.bored = (this.bored ?? 4 + Math.random() * 6) - dt; if (this.bored < 0) { this.bored = 7 + Math.random() * 10; const L = { sword: ['twirl', 'inspect', 'look', 'stretch'], hammer: ['look', 'stretch', 'nod'], bow: ['look', 'stretch'], staff: ['look', 'inspect', 'stretch'], flask: ['look', 'inspect', 'talk2'], axe: ['look', 'laugh', 'twirl'], spear: ['look', 'nod'], none: ['look', 'stretch'] }[this.stance]; this.play(L[Math.floor(Math.random() * L.length)]) } } else if (this.clip && speed > .8 && ['twirl', 'inspect', 'look', 'stretch', 'nod', 'talk1', 'talk2', 'wave', 'laugh'].includes(this.name)) this.stop()
    const { rig, cur } = this, m = clamp(speed / (5 * stride)), run = clamp((speed / stride - 4) / 4)
    if (speed > .2 && !air) this.phase += dt * (4.2 + speed / stride * 1.12)
    const p = this.phase, s = sin(p), c = cos(p), br = sin(G.time * 2.1 + this.phase0()), T = { ...stances[this.stance] }
    const add = (b, x, y = 0, z = 0) => { const o = T[b] ?? ZERO; T[b] = [o[0] + x, o[1] + y, o[2] + z] }
    add('legR', s * (.55 + run * .45) * m - run * .12); add('legL', -s * (.55 + run * .45) * m - run * .12)
    add('shinR', max0(c) * (.7 + run * .95) * m + .04); add('shinL', max0(-c) * (.7 + run * .95) * m + .04)
    add('armR', -s * (.35 + run * .3) * m); add('armL', s * (.4 + run * .55) * m); add('foreL', -run * .75 * m); add('foreR', -run * .25 * m)
    add('hips', 0, s * .12 * m); add('chest', .03 + m * .06 + run * .2 + br * .018, -s * .2 * m); add('head', -run * .13 - br * .012, s * .1 * m)
    if (this.stance === 'staff' || this.stance === 'spear') { add('armR', s * .25 * m, 0, -.12 * m); add('wpn', .25 * run, 0, .1 * m) } // långa skaft bärs lugnt en bit från benen
    let y = m ? abs(c) * (.05 + run * .05) - .03 * run : br * .008
    if (air) { T.legR = [-.75, 0, 0]; T.shinR = [1.1, 0, 0]; T.legL = [.25, 0, 0]; T.shinL = [.75, 0, 0]; add('armL', -.4, 0, .9); add('armR', .1, 0, -.6) }
    if (guard) { add('armL', -.95 * guard, 0, -.28 * guard); add('foreL', -.35 * guard); add('chest', .16 * guard, .55 * guard); y -= .1 * guard; add('legL', -.4 * guard); add('shinL', .45 * guard); add('legR', .35 * guard) }

    if (eyes && this.stance !== 'none') { add('armR', -.42, 0, .05); add('foreR', -.35); if (this.stance === 'bow') { add('armL', -.5); add('foreL', -.2) } } // i förstaperson hålls vapnet där man ser det
    let rate = 16, spin = 0, flip = 0, fall = 0, string = 0
    const k = this.clip
    if (k) {
      this.t += dt * this.speed
      if (this.t >= k.dur && k.loop) { this.t %= k.dur; this.loops = (this.loops ?? 0) + 1 }
      if (this.t >= k.dur && !k.hold) { this.clip = null; this.name = null }
      else {
        const t = Math.min(this.t, k.keys[k.keys.length - 1][0]), i = Math.max(1, k.keys.findIndex(q => q[0] >= t)), a = k.keys[i - 1], b = k.keys[i], u = (b[2] ?? smooth)(clamp((t - a[0]) / (b[0] - a[0] || 1)))
        const names = new Set([...Object.keys(a[1]), ...Object.keys(b[1])])
        const legs = still ? 1 : 1 - m * .75
        for (const n of names) {
          if (n === 'string') { string = lerp(a[1].string ?? 0, b[1].string ?? 0, u); continue }
          if (n === '_y') { y += lerp(a[1]._y ?? 0, b[1]._y ?? 0, u); continue }
          const base = T[n] ?? ZERO, A = a[1][n] ?? base, B = b[1][n] ?? base, w = n[0] === 'l' && n[1] === 'e' || n[0] === 's' && n[1] === 'h' ? legs : 1
          T[n] = [0, 1, 2].map(j => lerp(base[j], lerp(A[j], B[j], u), w))
        }
        rate = 38
        if (k.spin) spin = smooth((this.t - k.spin[0]) / (k.spin[1] - k.spin[0])) * PI * 2 * k.spin[2]
        if (k.flip) flip = smooth(this.t / k.dur) * PI * 2
        if (k.fall) fall = smooth((this.t - .15) / .6) ** 2 * k.fall
      }
    }
    for (const n in rig.bones) {
      const b = rig.bones[n]
      if (n.startsWith('scarf') || n.startsWith('cape') || n.startsWith('tail') || n.startsWith('pad') || n.startsWith('hem') || n.startsWith('fing') || n.startsWith('tip') || n.startsWith('grip') || n === 'shield' || /^h[sbpt]([RL]?\d)/.test(n)) continue
      const to = T[n] ?? ZERO, o = cur[n] ??= [...to], r = n === 'wpn' || n.startsWith('arm') ? rate * 1.2 : rate
      for (let j = 0; j < 3; j++) o[j] = damp(o[j], to[j], r, dt)
      b.rotation.set(o[0], o[1], o[2])
    }
    if (rig.bones.string) { rig.bones.string.position.z = rig.rest.string[2] - .12 - string * .34; const P = rig.cord.geometry.attributes.position; P.setZ(1, rig.bones.string.position.z); P.needsUpdate = true }
    this.y = damp(this.y, y, rate, dt)
    const h = rig.bones.hips
    h.position.y = rig.rest.hips[1] + this.y - abs(fall) * (rig.rest.hips[1] - .2); h.rotation.y += spin; h.rotation.x += flip - fall * 1.45
    if (flip) h.position.y += sin(clamp(this.t / .5) * PI) * .1
    // fingrarna: slappna, knyts när man springer, öppnas i trollformler och gester
    if (rig.bones.handR && close0(rig)) { if (rig.kind === 'human') { props(rig, this.clip ? this.name : null, this.what); serve(rig, this.clip && this.name, this.t, k?.dur) } flex(rig, fingers(this, run), dt) }
    // axelplåtarna följer med en bit, skölden hålls upprätt
    const { padR, padL, armR, armL, foreL, shield } = rig.bones; if (padR) padR.rotation.set(armR.rotation.x * .3, armR.rotation.y * .3, armR.rotation.z * .45); if (padL) padL.rotation.set(armL.rotation.x * .3, armL.rotation.y * .3, armL.rotation.z * .45)
    // rockens framsida faller över knäna när låret lyfts
    if (rig.bones.hemL) for (const n of 'LR') rig.bones['hem' + n].rotation.x = Math.min(max0(rig.bones['shin' + n].rotation.x), max0(-rig.bones['leg' + n].rotation.x - .15))
    if (shield) shield.rotation.set(-(armL.rotation.x + foreL.rotation.x) * .85, 0, 0)
    const close = rig.root.visible && (!G.camera || !rig.root.parent || G.camera.position.distanceToSquared(rig.root.position) < 1000)
    // på håll räcker kanterna från bildens tuschfilter: hälften så många trianglar
    if (rig.line && rig.root.parent && G.camera) { const far = G.camera.position.distanceToSquared(rig.root.position) > 1000; if (far !== this.far) { this.far = far; rig.line.visible = !far; rig.mesh.castShadow = !far } }
    if (close) { shieldClear(rig, dt); if (!rig.tool && (string < .05 || this.stance !== 'bow')) holdClear(rig, dt) } follow(rig)
    this.cloth(dt, m, run, spin, close)
    // håret svänger på riktigt för dem man ser på nära håll
    if (rig.hair && !eyes) { const near = rig.root.visible && (!G.camera || !rig.root.parent || rig.fresh || G.camera.position.distanceToSquared(rig.root.position) < 260); if (near) sway(rig, dt, G.time, G.wind ?? [.8, .5]); else settle(rig) }
    // ansikte
    if (rig.face) { this.moodT -= dt; this.blink -= dt; if (this.blink < -.12) this.blink = 1.5 + Math.random() * 4; const n = this.clip && this.name, chat = n === 'talk1' || n === 'talk2' || this.speaking > G.time, merry = n === 'cheer' || n === 'laugh' || n === 'wave' || n === 'toast' || n === 'clapping'; rig.face(fall ? 1 : this.moodT > 0 ? this.mood : this.blink < 0 ? 1 : chat && sin(G.time * 13 + this.phase0() * 3) > .1 ? 5 : merry ? 4 : n === 'cower' ? 6 : this.humour ?? 0) }
  }
  phase0() { return this._p ??= Math.random() * 6 }

  cloth(dt, m, run, spin, close) {
    const B = this.rig.bones, t = G.time, wind = this.lean = damp(this.lean, .06 + m * .2 + run * .32 + (spin ? .6 : 0), 6, dt), F = this.folds ??= { cape: [], scarf: [] }
    if (B.cape3) {
      B.cape.rotation.set(wind + sin(t * 3.1) * .02, 0, sin(t * 1.7) * .02); B.cape2.rotation.set(wind * .35 + sin(t * 4.6 - 1) * (.03 + run * .1), 0, sin(t * 2.3) * .03); B.cape3.rotation.set(wind * .2 + sin(t * 4.6 - 2.3) * (.05 + run * .16), 0, 0)
      if (close) { const [w, L] = this.rig.cloak, spot = [-1, 0, 1].flatMap(x => [.5, 1].map(y => [x * w * 1.1, -L * y, 0])); hangClear(this.rig, ['cape', 'cape2', 'cape3'], [spot, spot, spot], F.cape, dt) }
    } else if (B.cape) { B.cape.rotation.set(wind + sin(t * 3.1) * .04, 0, sin(t * 1.7) * .03); B.cape2.rotation.set(wind * .5 + sin(t * 5 - 1) * (.05 + run * .1), 0, sin(t * 2.3) * .04) }
    if (B.scarf0) { // den långa änden ligger alltid utanpå manteln
      const base = B.cape3 ? B.cape.rotation.x + .1 : wind + .08, fall = B.cape3 ? [0, B.cape2.rotation.x * .7, B.cape2.rotation.x * .5, B.cape3.rotation.x * .7, .04] : [0, .03, .04, .04, .04]
      for (let i = 0; B['scarf' + i]; i++) B['scarf' + i].rotation.set((i ? fall[i] : base + run * .25) + sin(t * 5.2 - i * .9) * (.03 + run * .13) * (i ? 1 : .4), 0, sin(t * 3.7 - i * .7) * (.05 + run * .06) + (i ? 0 : .1))
      if (close && !B.cape3) hangClear(this.rig, ['scarf0', 'scarf1', 'scarf2'], [[[0, -.19, 0]], [[0, -.19, 0]], [[0, -.19, 0]]], F.scarf, dt)
      B.scarfF.rotation.set(-max0(.02 + run * .1 + sin(t * 2.6) * .03 - B.chest.rotation.x * .2), 0, sin(t * 2.1) * .04)
    }
    if (B.tail0) { const p = this.phase0(), wag = this.mood === 2 && this.moodT > 0 ? 9 : 2.1; for (let i = 0; B['tail' + i]; i++) B['tail' + i].rotation.set((i ? .16 : -.45 + run * .6 + m * .15) + sin(t * 1.6 + p - i * .8) * .1, sin(t * wag + p - i * .7) * (.16 + m * .12), 0) }
  }
}
const max0 = v => v > 0 ? v : 0
