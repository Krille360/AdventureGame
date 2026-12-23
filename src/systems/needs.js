/** Hunger, törst och kyla. Allt tre går att dö av, men inte utan rejäl förvarning. */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { gearOf } from '../core/state.js'
import { biome, inCity, seats, hallAt, below, WATER } from '../world/map.js'
import { fires } from '../world/build.js'
import { exposure } from '../world/weather.js'
import { sheltered } from './umbrella.js'
import { clamp, dist, hypot, max, min, random } from '../core/math.js'

/** Sekunder från mätt till svulten, och från otörstig till uttorkad. */
const FOOD = 1700, WATER_T = 1250
export function nourish(it) { s.food = clamp(s.food + (it.food ?? 0), 0, 100); s.water = clamp(s.water + (it.drink ?? 0), 0, 100) }
export const slake = n => { s.water = clamp(s.water + n, 0, 100) }
/** Hur bra lä och värme det är här. 1 = ingen risk alls. */
export function shelter(p) { if (G.camp?.tent && dist(G.camp.tent, p) < 1.7) return 1; const H = hallAt(p.x, p.z); if (H && !below(p)) return 1; let k = below(p) ? .35 : inCity(p.x, p.z) || seats.some(c => hypot(p.x - c.x, p.z - c.z) < c.r) ? .45 : 0; for (const f of fires) { const d = dist(f.pos, p) - f.size; if (d < 7) k = max(k, 1.25 - d * .13) } return min(1, k) }
/** Kylan ute just nu, 0 ljummet till 1.4 bitande. */
export function chill(p) {
  const b = below(p) ? 'cave' : p.y > 34 ? 'snow' : biome(p.x, p.z), night = G.night ?? 0
  let c = night * .72 + ({ snow: .55, cave: .1, coast: .12, savanna: -.12, deep: .06 }[b] ?? 0) + (p.y > 24 && b !== 'cave' ? .2 : 0); if (p.y < WATER + .1) c += .3
  if (b !== 'cave') c += exposure(p) * (sheltered(G.player) ? .3 : 1)
  return clamp(c - gearOf(G.player.clsId).a * .018 - (G.player.look?.kit?.cape ? .05 : 0) - (G.player.buffs.fed ? .08 : 0) - (G.player.buffs.warm ? 1.4 : 0), 0, 1.4)
}
let warn = {}, t = 0, gnaw = 0
const once = (k, every, text) => { if ((warn[k] ?? -1e9) + every < G.time) { warn[k] = G.time; G.hud.tell(text); G.audio.play('deny', null, .6) } }
export function updateNeeds(dt) {
  const p = G.player; if (!p.alive || G.god) return; const work = p.mount ? .8 : p.sprint && p.speed > 6 ? 1.7 : p.speed > 1 ? 1.1 : .8
  s.food = max(0, s.food - dt * 100 / FOOD * work); s.water = max(0, s.water - dt * 100 / WATER_T * work * (biome(p.pos.x, p.pos.z) === 'savanna' && (G.night ?? 0) < .4 ? 1.35 : 1))
  if ((t -= dt) < 0) { t = .5; const c = chill(p.pos), h = shelter(p.pos); needs.cold = c * (1 - h); needs.shelter = h }
  const bite = needs.cold ?? 0; s.warmth = clamp(s.warmth + (bite > .18 ? -(bite - .18) * dt * .95 : (needs.shelter > .5 ? 9 : 2.2) * dt), 0, 100)
  if (s.food < 25) once('food', 90, s.food < 1 ? 'You are starving. Eat something, now.' : 'You are getting hungry. Press 5 to eat.')
  if (s.water < 25) once('water', 90, s.water < 1 ? 'You are dying of thirst. Find water.' : 'You are thirsty. Press 7 to drink from your waterskin.')
  if (s.warmth < 45 && bite > .18) once('cold', 80, s.warmth < 1 ? 'You are freezing to death. Find a fire.' : 'You are getting cold. Build a fire with 6, or find a roof.')
  // tomma mätare nöter på livet, långsamt men utan pardon
  const empty = (s.food <= 0) + (s.water <= 0) + (s.warmth <= 0); if (empty && !p.safeMode && (gnaw += dt) > 4) { gnaw = 0; const n = Math.ceil(p.max * .018 * empty); p.life -= n; G.hud.popup(p.pos, '-' + n, 'pain'); G.hud.pain(.4); if (p.life <= 0) { p.lastFoe = { name: s.water <= 0 ? 'thirst' : s.food <= 0 ? 'hunger' : 'the cold' }; p.down() } }
  if (s.warmth <= 0 || s.water <= 0) p.slow = max(p.slow, .2)
  if (bite > .3 && random() < dt * .1 && p.speed < .3 && !p.busy) p.anim.play('stretch')
}
export const needs = { cold: 0, shelter: 1 }

