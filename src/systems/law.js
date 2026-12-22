/** Brott och straff. Våld innanför murarna gör dig efterlyst. */
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { inCity, ARENA } from '../world/map.js'
import { spots } from '../world/town.js'
import { dist } from '../core/math.js'

const wanted = new Map(); let calm = 0, scene = null
export const law = G.law = {
  wanted,
  /** Rädda folk springer när något händer nära dem. */
  panic: p => scene && scene.t > 0 && dist(scene, p) < 15,
  crime(src, victim, kind = 'assault') {
    if (!src || src.ai && !src.rogue || !inCity(victim.pos.x, victim.pos.z, 6) || dist(victim.pos, ARENA) < ARENA.r + 1) return
    if (victim.role === 'guard' && kind === 'assault' && wanted.has(src)) { wanted.set(src, 40); return }
    const fine = kind === 'kill' ? (victim.role === 'guard' ? 120 : 200) : victim.role === 'guard' ? 45 : 25, first = !wanted.size; s.bounty += fine; wanted.set(src, 40); scene = { x: victim.pos.x, z: victim.pos.z, t: 6 }
    if (first) { G.audio.play('whistle', victim.pos); G.hud.shout('City Guard', '“Violence inside the walls! Seize them!”') } else if (kind === 'kill') G.hud.tell(`Bounty: ${s.bounty} gold`)
  },
  pay() { if (s.gold < s.bounty) return false; s.gold -= s.bounty; s.bounty = 0; wanted.clear(); save(); return true },
  update(dt) {
    if (scene) scene.t -= dt
    for (const [f, t] of wanted) {
      const seen = f.alive && !(f.hidden > 0) && inCity(f.pos.x, f.pos.z, 18) && G.folk.some(g => g.role === 'guard' && !g.dead && dist(g.pos, f.pos) < 34); wanted.set(f, seen ? Math.max(t, 22) : t - dt); if (t - dt <= 0 || !f.alive && f.downT < .3) { wanted.delete(f); if (!wanted.size) G.hud.tell(s.bounty ? `The guards have lost you. You still owe the city ${s.bounty} gold.` : 'The guards stand down.') }
    }
    // stor skuld: vakterna känner igen dig
    if (s.bounty >= 250 && !wanted.size && (calm -= dt) < 0) { calm = 2; const p = G.player; if (p.alive && !(p.hidden > 0) && G.folk.some(g => g.role === 'guard' && !g.dead && dist(g.pos, p.pos) < 11)) { wanted.set(p, 30); G.hud.shout('City Guard', '“That is the one on the poster!”') } }
  },
}
/** Någon slog en annan person: vän, stadsbo eller vakt. */
G.onAssault = (src, victim, n) => {
  if (!src || src === victim || src.kind !== 'fighter') return; if (victim.friendly?.(src) || victim.role === 'guard') law.crime(src, victim)
  // följeslagare tål en del, men inte vad som helst
  if (victim.kind === 'fighter' && victim.ai && !victim.rogue && !src.ai) { victim.anger += n / victim.max; victim.foe = null; if (victim.anger > .22 && !victim.warned) { victim.warned = true; G.hud.shout(victim.name, { Yuna: '“That was my good arm!”', Iris: '“I can stop healing you, you know.”', Bryn: '“Do that again. I dare you.”' }[victim.name] ?? '“Hey!”') } if (victim.anger > .6) { victim.rogue = src; G.hud.shout(victim.name, '“That is it. We are DONE.”') } }
}
G.jail = f => { const p = spots.gaol; f.place(p.x, p.z); wanted.delete(f) }
export const outlaw = () => wanted.has(G.player)
