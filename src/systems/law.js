/** Brott och straff. Våld innanför murarna gör dig efterlyst. */
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { cityAt, realmAt, realms, seatOf, ARENA } from '../world/map.js'
import { spots } from '../world/town.js'
import { dist } from '../core/math.js'

const wanted = new Map(); let calm = 0, scene = null
export const law = G.law = {
  wanted,
  /** Landet där den som är efterlyst just nu jagas. */
  where: 'empire',
  /** Landet spelaren befinner sig i, och vad den är skyldig där. */
  get here() { return realmAt(G.player.pos.x, G.player.pos.z) },
  owed: (id = law.here) => s.debts[id] ?? 0,
  /** Rädda folk springer när något händer nära dem. */
  panic: p => scene && scene.t > 0 && dist(scene, p) < 15,
  crime(src, victim, kind = 'assault') {
    const id = victim.role === 'guard' ? victim.realm : cityAt(victim.pos.x, victim.pos.z, 6); if (!src || src.ai && !src.rogue || !id || dist(victim.pos, ARENA) < ARENA.r + 1) return
    if (victim.role === 'guard' && kind === 'assault' && wanted.has(src) && law.where === id) { wanted.set(src, 40); return }
    const fine = kind === 'kill' ? (victim.role === 'guard' ? 120 : 200) : victim.role === 'guard' ? 45 : 25, first = !wanted.size || law.where !== id; law.where = id; s.debts[id] = law.owed(id) + fine; wanted.set(src, 40); scene = { x: victim.pos.x, z: victim.pos.z, t: 6 }
    if (first) { G.audio.play('whistle', victim.pos); G.hud.shout(realms[id].guard, { empire: '“Violence inside the walls! Seize them!”', elf: '“Blood under the World Tree! Take them!”', beast: '“You bite our own? Then we bite back!”', human: '“Trouble! We have never had trouble! GET THEM!”' }[id]) } else if (kind === 'kill') G.hud.tell(`Bounty: ${law.owed(id)} gold in ${realms[id].short}`)
  },
  pay() { const id = law.here, n = law.owed(id); if (s.gold < n) return false; s.gold -= n; delete s.debts[id]; wanted.clear(); save(); return true },
  update(dt) {
    if (scene) scene.t -= dt
    for (const [f, t] of wanted) {
      const seen = f.alive && !(f.hidden > 0) && G.folk.some(g => g.role === 'guard' && g.realm === law.where && !g.dead && dist(g.pos, f.pos) < 34) && cityAt(f.pos.x, f.pos.z, 18) === law.where; wanted.set(f, seen ? Math.max(t, 22) : t - dt); if (t - dt <= 0 || !f.alive && f.downT < .3) { wanted.delete(f); if (!wanted.size) G.hud.tell(law.owed(law.where) ? `The guards have lost you. You still owe ${realms[law.where].short} ${law.owed(law.where)} gold.` : 'The guards stand down.') }
    }
    // stor skuld: vakterna känner igen dig
    if (!wanted.size && (calm -= dt) < 0) { calm = 2; const p = G.player, id = law.here; if (law.owed(id) >= 250 && p.alive && !(p.hidden > 0) && G.folk.some(g => g.role === 'guard' && g.realm === id && !g.dead && dist(g.pos, p.pos) < 11)) { law.where = id; wanted.set(p, 30); G.hud.shout(realms[id].guard, '“That is the one on the poster!”') } }
  },
}
/** Någon slog en annan person: vän, stadsbo eller vakt. */
G.onAssault = (src, victim, n) => {
  if (!src || src === victim || src.kind !== 'fighter') return; if (victim.friendly?.(src) || victim.role === 'guard') law.crime(src, victim)
  // följeslagare tål en del, men inte vad som helst
  if (victim.kind === 'fighter' && victim.ai && !victim.rogue && !src.ai) { victim.anger += n / victim.max; victim.foe = null; if (victim.anger > .22 && !victim.warned) { victim.warned = true; G.hud.shout(victim.name, { Yuna: '“That was my good arm!”', Iris: '“I can stop healing you, you know.”', Bryn: '“Do that again. I dare you.”' }[victim.name] ?? '“Hey!”') } if (victim.anger > .6) { victim.rogue = src; G.hud.shout(victim.name, '“That is it. We are DONE.”') } }
}
/** I Lightholm vaknar man i fängelset, i de andra länderna blir man utkastad genom porten. */
G.jail = f => { const c = seatOf(law.where), p = law.where === 'empire' ? spots.gaol : { x: c.x, z: c.z + c.r + 12 }; f.place(p.x, p.z); wanted.delete(f) }
export const outlaw = () => wanted.has(G.player)
