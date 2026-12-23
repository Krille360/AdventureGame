/** Vad fienderna lär sig om dig: hur ofta du undviker, åt vilket håll, och om du gömmer dig bakom skölden. */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { angle, clamp, dist, heading, random } from '../core/math.js'

const fresh = { dodge: 0, side: 0, guard: 0, far: .5 }
export const habits = () => (s.habits ??= { ...fresh })
const ease = (k, v, a) => { const H = habits(); H[k] = +(H[k] + (v - H[k]) * a).toFixed(3) }
let rolled = false
export function study(dt) {
  const p = G.player, foe = p.lastFoe && !p.lastFoe.dead && p.lastFoe.pos && dist(p.lastFoe.pos, p.pos) < 20 ? p.lastFoe : p.aim.target; if (!foe || foe.dead || foe.dummy || p.calm > 6) return
  const roll = p.dash && p.anim.name === 'roll' || p.immune > .2 && p.anim.name === 'roll'
  if (roll && !rolled) { ease('dodge', 1, .16); ease('side', Math.sign(angle(Math.atan2(p.dash?.x ?? p.vx ?? 0, p.dash?.z ?? p.vz ?? 0) - heading(p.pos, foe.pos))) || 0, .22) } rolled = roll
  ease('guard', p.guard > .5 ? 1 : 0, dt * .12); ease('far', clamp((dist(p.pos, foe.pos) - 3) / 12), dt * .1)
}
/** En träff utan undanmanöver sänker bilden av hur kvick du är. */
export const landed = () => ease('dodge', 0, .1)

/** Varje sorts fiende minns vilka anfall som brukar träffa. Delas av hela arten och sparas. */
export const lore = (type, id) => s.lore?.[type]?.[id] ?? 1
export function teach(type, id, hit) { const L = (s.lore ??= {})[type] ??= {}; L[id] = +clamp((L[id] ?? 1) * (hit ? 1.12 : .93), .4, 2.5).toFixed(2) }
export function choose(type, L) { let sum = 0; for (const a of L) sum += lore(type, a.clip ?? a.id); let r = random() * sum; for (const a of L) if ((r -= lore(type, a.clip ?? a.id)) <= 0) return a; return L[0] }
