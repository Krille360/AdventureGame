/** Träffar, projektiler och zoner. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, power, practise, mastery, perk, craft, crafts, hone, SCHOOL } from '../core/state.js'
import { height, blocked } from '../world/map.js'
import { hypot, abs, angle, heading, dist, random, range, clamp, max } from '../core/math.js'

export const V = (x, y, z) => new T.Vector3(x, y, z)
export const mid = a => V(a.pos.x, a.pos.y + (a.height ?? 2) * .5, a.pos.z)
const human = f => f && (f === G.player || f === G.buddy)
/** Pågår en strid med monster nära kämpen? */
export const inFight = (f, r = 17) => G.enemies.some(a => !a.dead && a.active && (a.state === 'fight' || a.state === 'wake') && dist(a.pos, f.pos) < r + a.r)
/**
 * Får f träffa vännen a? Med PvP på räknas slaget om man siktar på vännen,
 * eller om inga monster är i närheten. Annars skulle varje svep i en strid
 * träffa de egna.
 */
function fair(f, a, busy) {
  if (a === f || a.owner === f) return false
  if (!a.friendly?.(f)) return true
  if (!human(f) || !s.pvp) return false
  return f.aim.target === a || !busy()
}
const others = f => [...G.folk, ...G.fighters.filter(a => (!a.minion || a.owner !== f) && !(G.show && a.rogue && a.rogue !== f))]
/** Allt som f kan slå på. */
export function prey(f) {
  if (f?.rogue) return G.fighters.filter(a => a !== f && a.alive && (a === f.rogue || a.owner === f.rogue || !a.rogue && !a.rival && a.kind === 'fighter' && f.rogue === G.player && !G.duel))
  const L = [...G.enemies, ...G.animals].filter(a => !a.dead && a.active); if (f) { let b; const busy = () => b ??= inFight(f); for (const a of others(f)) if (!a.dead && a.active && fair(f, a, busy)) L.push(a) } return L
}
/** Fientliga mål: monster, och folk som redan är ute efter f. */
export function foes(f) {
  if (f?.rogue) return prey(f)
  const L = G.enemies.filter(a => !a.dead && a.active); if (f) for (const a of others(f)) if (!a.dead && a.active && a !== f && !a.friendly?.(f)) L.push(a); return L
}

const projectiles = [], zones = []

export function amount(f, base) {
  let n = base * (f.m ?? 1) * (f.power ?? power()) * (f.buffs?.might ? 1.3 : 1) * (f.buffs?.wolf ? 1.15 : 1) * (f.buffs?.dragon ? 1.25 : 1), crit = random() < .08 + (f.critNext ? 1 : 0) + (f.buffs?.crit ? .25 : 0) + (f === G.player ? perk.crit() : 0)
  return { n: Math.round(n * range(.93, 1.07) * (crit ? 1.8 + (f === G.player ? perk.critPower() : 0) : 1)), crit }
}
/** Elementen från förstärkningsmagi och drycker: eld bränner, frost bromsar, storm hoppar vidare. */
export const EDGES = { kindled: ['fire', '#ffb04a', ['#fff0b0', '#f2a03d', '#d2553a']], rimed: ['ice', '#bfe8f5', ['#ffffff', '#cfeaf0', '#8fc4dc']], charged: ['shock', '#a8c8ff', ['#ffffff', '#a8c8ff', '#7a8ff0']] }
export function strike(f, a, base, o = {}) {
  const E = f.buffs && !o.dot && Object.keys(EDGES).find(k => f.buffs[k]); if (E) { base *= 1.15; o = { ...o, elem: o.elem ?? EDGES[E][0] } }
  const { n, crit } = amount(f, base); const dealt = a.take(n, { src: f, crit, dir: V(a.pos.x - f.pos.x, 0, a.pos.z - f.pos.z).normalize(), ...o })
  if (dealt !== false) {
    f.critNext = false; f.onDealt?.(a, n, o)
    if (E === 'kindled') a.apply?.('burn', 3); if (E === 'rimed') a.apply?.('slow', 2.5); if (E === 'charged' && random() < .4) { const b = foes(f).find(q => q !== a && dist(q.pos, a.pos) < 8); if (b) { G.fx.bolt(mid(a), mid(b), '#a8c8ff', { life: .18 }); G.audio.play('zap', b.pos, .5); strike(f, b, base * .4, { elem: 'shock', dot: true }) } }
    // övning ger färdighet: varje träff räknas, men dockor lär en bara grunderna
    if (f === G.player && f.using && !o.dot && f.practised !== f.casts) { f.practised = f.casts; lesson(f, a, a.spar ? 'spar' : a.dummy && a.target === true ? 'target' : a.dummy ? 'dummy' : a.boss ? 'boss' : 'wild') }
  }
  return dealt
}
/** En träff är en lektion. Målet avgör hur mycket den lär ut. */
export function lesson(f, a, where, k = 1) {
  const [n, cap, c, top] = SCHOOL[where], l = practise(f.using, n * k, cap), h = hone(f.clsId, c * k, top); if (l) { G.audio.play('level', null, .6); G.hud.tell(`${f.usingName}: practice level ${l}`); f.m = 1 + mastery(f.using).l * .07 } if (h) { G.audio.play('level', null, .8); G.hud.tell(`${crafts[f.clsId]} is now ${h}. All your damage goes up.`) }
  if (!l && where !== 'wild' && where !== 'boss' && mastery(f.using).l >= cap && craft(f.clsId).l >= top) G.hud.hint(where, where === 'dummy' ? 'The dummies have taught you all they know. Try the targets, or spar with someone.' : 'You have outgrown the targets. Spar with someone who hits back.')
}
/** Båge framför kämpen. half är halva öppningsvinkeln. */
export function arc(f, reach, half, base, o = {}) {
  let n = 0
  for (const a of prey(f)) {
    const d = dist(a.pos, f.pos); if (d > reach + a.r || a.pos.y - f.pos.y > 2.6 || a.pos.y + a.height < f.pos.y - 1) continue
    if (d > a.r + .5 && abs(angle(heading(f.pos, a.pos) - f.yaw)) > half) continue
    if (strike(f, a, base, o) !== false) n++
  }
  if (n) { G.shake = max(G.shake, o.heavy ? .3 : .1); G.slowmo = max(G.slowmo, o.heavy ? .09 : .045) }
  return n
}
export function area(f, pos, r, base, o = {}) {
  let n = 0
  for (const a of prey(f)) { const d = hypot(a.pos.x - pos.x, a.pos.z - pos.z); if (d < r + a.r && abs(a.pos.y - pos.y) < (o.tall ?? 5) + a.height) { strike(f, a, base * (o.falloff ? 1 - .4 * d / (r + a.r) : 1), { dir: V(a.pos.x - pos.x, 0, a.pos.z - pos.z).normalize(), ...o }); n++ } }
  return n
}

/** team 'f' träffar monster, 'e' träffar kämpar. */
export function shoot(p) { p.t = 0; p.hit = new Set(); p.life ??= 3; p.r ??= .3; if (p.mesh) { p.mesh.position.copy(p.pos); G.scene.add(p.mesh) } projectiles.push(p); return p }
export function zone(z) { z.t = 0; z.tick = z.every ?? .5; zones.push(z); return z }

const fwd = V(0, 0, 1), v = V(0, 0, 0)
export function updateCombat(dt) {
  for (let i = projectiles.length - 1; i >= 0; i--) {
    const p = projectiles[i]; p.t += dt; let gone = p.t > p.life
    if (p.homing && !p.homing.dead) { const l = p.vel.length(); v.copy(mid(p.homing)).sub(p.pos).setLength(l); p.vel.lerp(v, clamp(dt * (p.steer ?? 5))).setLength(l) }
    p.vel.y -= (p.g ?? 0) * dt
    const n = Math.min(12, Math.ceil(p.vel.length() * dt / .45)) || 1, targets = p.team === 'f' ? prey(p.src) : p.victims ?? G.fighters
    for (let k = 0; k < n && !gone; k++) {
      p.pos.addScaledVector(p.vel, dt / n)
      const ground = height(p.pos.x, p.pos.z)
      if (p.pos.y < ground + .05 || p.t > .06 && !p.ghost && p.pos.y < ground + 3.5 && blocked(p.pos.x, p.pos.z)) { p.pos.y = max(p.pos.y, ground + .05); p.onGround?.(p); gone = true; break }
      for (const a of targets) {
        G.shot = p; if (p.hit.has(a) || a.alive === false || a === p.src || hypot(a.pos.x - p.pos.x, a.pos.z - p.pos.z) > a.r + p.r || p.pos.y < a.pos.y - p.r || p.pos.y > a.pos.y + a.height + p.r) continue
        p.hit.add(a); if (p.onHit(a, p) === 'pass') continue
        if (!p.pierce) { gone = true; break }
      }
    }
    if (p.mesh) { p.mesh.position.copy(p.pos); if (p.spin) p.mesh.rotation.x += dt * p.spin; else if (p.vel.lengthSq() > .1) p.mesh.quaternion.setFromUnitVectors(fwd, v.copy(p.vel).normalize()) }
    p.fly?.(p, dt)
    if (gone) { p.end?.(p); if (p.mesh) { if (p.stick && p.t <= p.life) { const m = p.mesh; G.fx.mesh(m, 5, null, false) } else G.scene.remove(p.mesh) } projectiles.splice(i, 1) }
  }
  for (let i = zones.length - 1; i >= 0; i--) {
    const z = zones[i]; z.t += dt; z.tick -= dt
    if (z.tick <= 0) { z.tick += z.every ?? .5; z.fn?.(z) }
    z.each?.(z, dt)
    if (z.t > z.life || z.gone) { z.end?.(z); G.fx.kill(z.fx); zones.splice(i, 1) }
  }
}
/** Är en pil eller ett eldklot på väg mot a inom t sekunder? */
export const threat = (a, t) => projectiles.some(p => { if (p.team !== 'f') return false; const dx = a.pos.x - p.pos.x, dz = a.pos.z - p.pos.z, v = hypot(p.vel.x, p.vel.z) || 1, k = (dx * p.vel.x + dz * p.vel.z) / v; return k > 0 && k < v * t && abs(dx * p.vel.z - dz * p.vel.x) / v < a.r + .6 })
export const zonesOf = kind => zones.filter(z => z.kind === kind)
export function clearCombat() { projectiles.forEach(p => p.mesh && G.scene.remove(p.mesh)); projectiles.length = 0; zones.forEach(z => { G.fx.kill(z.fx) }); zones.length = 0 }

/** Kastbana som landar på en punkt efter t sekunder. */
export const lob = (from, to, t, g = 20) => V((to.x - from.x) / t, (to.y - from.y) / t + g * t / 2, (to.z - from.z) / t)

export function popup(pos, text, cls = '') { G.hud?.popup(pos, text, cls) }
