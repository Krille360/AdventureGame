/** Följeslagare, bybor och Sora (spelare två). */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { Fighter } from '../combat/fighter.js'
import { person } from '../actors/humanoid.js'
import { Animator } from '../actors/animator.js'
import { height, stops } from '../world/map.js'
import { foes } from '../combat/combat.js'
import { dist, heading, sin, cos, turn, nearest, random, abs, angle, hypot } from '../core/math.js'

export const roster = [
  { name: 'Yuna', cls: 'hunter', role: 'Hunter', desc: 'Keeps her distance and never misses twice.', look: { hair: 'tail', hairColor: '#ecd2a4', soft: true, eyes: '#4c8a7a', kit: { coat: '#3f6270', cape: '#34525e', scarf: undefined } } },
  { name: 'Iris', cls: 'mage', role: 'Healer', desc: 'Mends the party and throws a little lightning when bored.', look: { hair: 'long', hairColor: '#b9b3d9', soft: true, eyes: '#8a62b0', kit: { coat: '#cfc3dd', trim: '#8b6fae', hat: false } } },
  { name: 'Bryn', cls: 'knight', role: 'Guardian', desc: 'Draws the enemy’s anger. You take a quarter less damage.', look: { hair: 'short', hairColor: '#b5553c', eyes: '#557a9c', kit: { helm: false, coat: '#3d5a52', cape: undefined, shieldColor: '#3d5a52' } } },
]

class NPC {
  constructor(o) { Object.assign(this, o); this.rig = person(o.look); this.anim = new Animator(this.rig, o.stance ?? 'none'); this.pos = this.rig.root.position; this.pos.set(o.x, height(o.x, o.z), o.z); this.yaw = o.yaw ?? 0; this.home = this.yaw; G.scene.add(this.rig.root) }
  update(dt) { const d = dist(this.pos, G.player.pos); this.rig.root.visible = d < 65; if (d > 65) return; this.yaw = turn(this.yaw, d < 9 ? heading(this.pos, G.player.pos) : this.home, dt * 4); this.rig.root.rotation.y = this.yaw; if (d < 7 && !this.met) { this.met = true; this.anim.play('raise', { speed: .8 }) } if (d > 16) this.met = false; this.anim.update(dt) }
}

export const villagers = [], resting = []
export function gather() {
  G.npcs.mira = new NPC({ name: 'Mira', x: -3.7, z: 23, yaw: .7, look: { hair: 'long', hairColor: '#b0403d', coat: '#3d6b52', outfit: 'guild', glasses: true, elf: true, soft: true, eyes: '#a9683a' } })
  G.npcs.leon = new NPC({ name: 'Sir Leon', x: 0, z: -51, stance: 'sword', look: { hair: 'short', hairColor: '#e0bb5c', coat: '#e4dccb', outfit: 'swordsman', weapon: 'sword', cape: '#35507f' } })
  const V = [['Nell', '#7d3844', '#a95a48', 'guild'], ['Tova', '#d37039', '#3d6c60', 'hunter'], ['Gorm', '#4e3549', '#8a6f49', 'alchemist'], ['Aya', '#e2dcd2', '#55598a', 'mage'], ['Rin', '#4c8f89', '#4a7d76', 'guild']]
  stops.forEach(([x, z], i) => { const [name, hairColor, coat, outfit] = V[i]; villagers.push(new NPC({ name, x: x + 3.2, z: z + 3.4, yaw: 3.9, look: { hair: ['long', 'tail', 'messy', 'long', 'short'][i], hairColor, coat, outfit, soft: i !== 2, hat: false } })) })
  roster.forEach((r, i) => resting.push(new NPC({ name: r.name, i, x: 3.9, z: 20.5 + i * 4.1, yaw: -1.5, stance: ['bow', 'staff', 'hammer'][i], look: preview(r) })))
  syncTeam()
}
const kit = { hunter: { outfit: 'hunter', weapon: 'bow', sleeve: '#e6dcc8' }, mage: { outfit: 'mage', weapon: 'staff' }, knight: { outfit: 'knight', weapon: 'hammer', shield: 'tower' } }
const preview = r => { const { kit: k, ...l } = r.look; return { ...l, ...kit[r.cls], ...k } }

export function syncTeam() {
  for (const f of [...G.fighters]) if (f.mate != null && !s.team.includes(f.mate)) { G.scene.remove(f.rig.root); f.trail.remove(); G.fighters.splice(G.fighters.indexOf(f), 1) }
  for (const i of s.team) if (!G.fighters.some(f => f.mate === i)) { const r = roster[i], f = new Fighter({ name: r.name, cls: r.cls, look: r.look, ai: true, max: 130 }); f.mate = i; f.place(G.player.pos.x + 1.5, G.player.pos.z + 1.5); G.fighters.push(f) }
  resting.forEach(n => { n.away = s.team.includes(n.i); if (n.away) n.rig.root.visible = false })
}

const step = 0.4
function think(f, dt) {
  const P = G.player, slot = s.team.indexOf(f.mate), foe = f.foe && !f.foe.dead && f.foe.active && dist(f.foe.pos, P.pos) < 26 ? f.foe : (f.foe = nearest(foes().filter(a => a.state === 'fight' && dist(a.pos, P.pos) < 22 || a === P.aim.target && P.calm < 3), f.pos)), d = dist(f.pos, P.pos)
  if (d > 34) { f.place(P.pos.x - sin(P.yaw) * 2, P.pos.z - cos(P.yaw) * 2) }
  let tx = P.pos.x - sin(P.yaw + (slot ? .7 : -.7)) * 2.6, tz = P.pos.z - cos(P.yaw + (slot ? .7 : -.7)) * 2.6, stop = .9
  if (foe) {
    const y = heading(f.pos, foe.pos), l = dist(f.pos, foe.pos) - foe.r; f.aim.yaw = y; f.aim.target = foe; f.aim.point.copy(foe.pos)
    if (f.clsId === 'knight') { tx = foe.pos.x; tz = foe.pos.z; stop = foe.r + 1.5 } else { const keep = foe.dragon ? 15 : 9; if (l < keep * .55) { tx = f.pos.x - sin(y) * 4; tz = f.pos.z - cos(y) * 4 } else if (l < keep * 1.5) { tx = f.pos.x + cos(y) * (slot ? 1 : -1) * 2; tz = f.pos.z - sin(y) * (slot ? 1 : -1) * 2; stop = random() < .5 ? 3 : .5 } else { tx = foe.pos.x; tz = foe.pos.z } }
    // undvik drakens varningar: håll dig ur nosens riktning
    if (foe.dragon && abs(angle(heading(foe.pos, f.pos) - foe.yaw)) < .5 && f.clsId !== 'knight') { tx = f.pos.x + cos(y) * 6; tz = f.pos.z - sin(y) * 6; stop = .1 }
    f.brain = (f.brain ?? 0) - dt
    if (f.brain <= 0) {
      f.brain = step; const cd = k => (f.cd[k] ?? 0) <= 0 && f.res >= (f.cls.skills[k].cost ?? 0)
      if (f.clsId === 'hunter' && l < 28) { if (f.held.draw != null) f.release('lmb'); else if (cd('c') && foe.max > 500) tap(f, 'c'); else if (cd('rmb') && random() < .3) tap(f, 'rmb'); else { f.press('lmb'); f.brain = .8 } }
      if (f.clsId === 'mage' && l < 22) { const hurt = G.fighters.filter(q => q.alive && q.heal && q.life < q.max * .72).sort((a, b) => a.life / a.max - b.life / b.max)[0]; if (hurt && (f.mend ?? 0) < G.time) { f.mend = G.time + 5.5; f.act('raise', { lock: .6, speed: 1.4, at: { .42: () => { hurt.heal(hurt.max * .2); G.audio.play('heal', hurt.pos); G.fx.rune(hurt.pos, 1.6, '#a6d98f', 1); for (let i = 0; i < 6; i++) G.fx.icon({ x: hurt.pos.x, y: hurt.pos.y + 1, z: hurt.pos.z }, 'cross', '#a6d98f', { size: .4, spread: .7, life: .9 }) } } }) } else if (cd('rmb') && random() < .4) tap(f, 'rmb'); else tap(f, 'lmb'); f.brain = .7 }
      if (f.clsId === 'knight') { const group = foes().filter(a => dist(a.pos, f.pos) < 14).length; if (cd('c') && (group > 2 || foe.boss)) tap(f, 'c'); else if (l < 3) { if (cd('x') && group > 2) tap(f, 'x'); else tap(f, 'lmb') } else if (cd('z') && l < 9 && l > 4) tap(f, 'z'); if (foe.atk?.f === f && random() < .6) f.held.rmb = 0; else delete f.held.rmb }
    }
  } else { f.aim.target = null; delete f.held.rmb; if (f.held.draw != null) { delete f.held.draw; delete f.held.lmb; f.anim.stop() } }
  const dx = tx - f.pos.x, dz = tz - f.pos.z, l = hypot(dx, dz); return l > stop ? { x: dx / l * Math.min(1, l / 2.5), z: dz / l * Math.min(1, l / 2.5) } : null
}
const tap = (f, k) => { f.press(k); f.release(k) }

// ---------- Sora: piltangenter, K hugg, L special, O stort anfall, I undvik ----------
export function toggleBuddy(cls) {
  if (G.buddy) { G.scene.remove(G.buddy.rig.root); G.buddy.trail.remove(); G.fighters.splice(G.fighters.indexOf(G.buddy), 1); G.buddy = null; return }
  const b = G.buddy = new Fighter({ name: 'Sora', cls, look: { hair: 'messy', hairColor: '#8fb9c8', eyes: '#a9683a', kit: cls === 'knight' ? {} : { coat: '#8a3f38', cape: cls === 'mage' || cls === 'alchemist' ? undefined : '#6d3430', scarf: '#d9a441' } } }); b.place(G.player.pos.x + 1.5, G.player.pos.z); G.fighters.push(b)
}
function buddyMove(b) {
  const K = G.input.keys, x = K.has('ArrowRight') - K.has('ArrowLeft'), z = K.has('ArrowDown') - K.has('ArrowUp'), y = G.input.yaw, l = hypot(x, z) || 1, foe = nearest(foes().filter(a => dist(a.pos, b.pos) < 20 && a.state !== 'sleep'), b.pos); b.aim.target = foe; b.aim.yaw = foe ? heading(b.pos, foe.pos) : b.yaw; b.aim.point.set(b.pos.x + sin(b.aim.yaw) * 10, 0, b.pos.z + cos(b.aim.yaw) * 10); b.aim.point.y = height(b.aim.point.x, b.aim.point.z) + 1
  if (dist(b.pos, G.player.pos) > 30) b.place(G.player.pos.x + 1, G.player.pos.z + 1); b.wish = x || z ? { x: (x * cos(y) + z * sin(y)) / l, z: (z * cos(y) - x * sin(y)) / l } : null; return b.wish
}

export function updateParty(dt) {
  for (const n of [G.npcs.mira, G.npcs.leon, ...villagers, ...resting]) if (!n.away) n.update(dt)
  if (s.team.includes(2) && G.fighters.some(f => f.mate === 2 && f.alive)) G.player.buffs.bryn = .3
  for (const f of [...G.fighters]) { if (f === G.player) continue; if (f.minion) f.update(dt, f.foe && !f.foe.dead && f.foe.active && dist(f.foe.pos, f.owner.pos) < 20 ? f.foe : (f.foe = nearest(foes().filter(a => dist(a.pos, f.owner.pos) < 15 && a.state !== 'sleep'), f.pos))); else if (f === G.buddy) f.update(dt, buddyMove(f)); else f.update(dt, f.alive ? think(f, dt) : null) }
}
