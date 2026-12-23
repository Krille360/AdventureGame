/** Slakt, matlagning, mat och alkemi. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { hallAt } from '../world/map.js'
import { fires, lamps } from '../world/town.js'
import { flame } from '../gfx/fx.js'
import { items } from './goods.js'
import { nourish } from './needs.js'
import { dist, floor, random, sin, max } from '../core/math.js'

const buffText = { fed: 'Well Fed', swift: 'Light Feet', wolf: 'Wolf’s Bite', hide: 'Thick Skin', dragon: 'Dragon’s Heart', bounce: 'Springy', haste: 'Blade Dance', oath: 'Iron Oath', might: 'Strong', haste2: 'Quick', giant: 'Enormous', flow: 'Flowing', crit: 'Sharp Senses', renew: 'Mending', ward: 'Warded', rested: 'Well Rested', kindled: 'Burning Edge', rimed: 'Frozen Edge', charged: 'Storm Edge', feather: 'Featherlight', stone: 'Stoneskin', overload: 'Overloaded', warm: 'Warm', tiny: 'Tiny', float: 'Pondskipper', midas: 'Golden Touch', luck: 'Lucky' }
export { items }
export const buffName = k => buffText[k]
export const have = id => s.bag[id] ?? 0
export function give(id, n = 1) { s.bag[id] = have(id) + n; if (s.bag[id] <= 0) delete s.bag[id]; if (n > 0) G.hud.loot(items[id], n) }

export function butcher(a) {
  const p = G.player; if (p.busy) return; p.yaw = Math.atan2(a.pos.x - p.pos.x, a.pos.z - p.pos.z); const big = a.dragon || a.boss
  const cut = () => { G.audio.play('butcher', p.pos); G.fx.chunk({ x: a.pos.x, y: a.pos.y + .5, z: a.pos.z }, a.blood, { n: 5, size: .07, speed: 3, life: .6 }); if (big) G.shake = max(G.shake, .06) }
  p.act('butcher', { face: p.yaw, walk: 0, still: true, speed: big ? .55 : 1, lock: 1.45, at: { .4: cut, .76: cut, 1.12: cut, 1.3: () => {
    if (a.carved || !a.dead) return; a.carved = true; a.corpseT = 1.2; const m = p.clsId === 'hunter' ? 2 : 1
    for (const [id, lo, hi] of a.yields) give(id, (lo + floor(random() * (hi - lo + 1))) * (['meat', 'jelly'].includes(items[id].kind) ? m : 1)); G.audio.play('pickup'); G.fx.puff(a.pos, '#d8cfbf', { n: 8, size: .35 }); save()
  } } })
}

/** Hur olika sorters mat hålls. */
const hand = { meat: 'meat', roast: 'meat', skewer: 'skewer', jelly: 'apple', bread: 'bread', fish: 'fish', apple: 'apple', drink: 'mug', herb: 'leaf', mushroom: 'apple', carrot: 'skewer', cheese: 'bread', jar: 'mug', bowl: 'mug', plate_f: 'bread', pie: 'bread', dumpling: 'apple', noodles: 'mug', riceball: 'apple', pancake: 'bread', ice: 'mug', feast: 'meat' }
export function eat(id) {
  const p = G.player, it = items[id]; if (!it?.heal || !have(id) || !p.alive || p.busy) return false
  p.anim.what = { id: hand[it.kind] ?? 'meat', color: it.color }; p.act(['drink', 'jar'].includes(it.kind) ? 'drink' : 'eat', { face: null, walk: .55, lock: 1.05, at: { .45: () => G.audio.play('munch', p.pos), .8: () => {
    if (!have(id)) return; give(id, -1); G.audio.play('munch', p.pos); p.heal(p.max * it.heal * (p.clsId === 'alchemist' ? 1.25 : 1)); s.eaten++; nourish(it); G.fx.icon({ x: p.pos.x, y: p.pos.y + 2.2, z: p.pos.z }, 'heart', '#d9737c', { size: .6, life: .8 })
    if (it.raw && random() < (id === 'goblin' ? .7 : .4)) { p.sick = 7; G.hud.tell(id === 'dragon' ? 'It is still warm. Your stomach disagrees with a legend.' : 'Raw meat. Your stomach files a complaint.') }
    if (id === 'goblin_c') random() < .55 ? (p.buffs.crit = 75, G.hud.tell('Genius! Critical hits come easily for 75 s.')) : (p.sick = 5, G.hud.tell('That was the other kind of surprise.'))
    if (id === 'dragon_c') { s.vigor += 15; G.hud.tell('Your heart beats like a forge. Permanently +15 life!'); G.fx.pillar(p.pos, 1, 6, '#f2a03d') }
    if (it.buff) p.buffs[it.buff[0]] = Math.max(it.buff[1], p.buffs[it.buff[0]] ?? 0); if (it.also) p.buffs[it.also[0]] = Math.max(it.also[1], p.buffs[it.also[0]] ?? 0); save()
  } } }); return true
}
/** Snabbknapp: den lagade mat som passar bäst just nu. */
export function eatBest() { const L = Object.keys(s.bag).filter(k => items[k].heal && !items[k].raw).sort((a, b) => items[a].heal - items[b].heal); const id = s.food > 80 ? L.filter(k => k !== 'dragon_c').pop() : L.filter(k => k !== 'dragon_c').sort((a, b) => (items[a].food ?? 0) - (items[b].food ?? 0)).pop(); if (!id) return G.hud.tell(Object.keys(s.bag).some(k => items[k].raw) ? 'Only raw meat. Cook it at a fire, or make camp with 6.' : 'Nothing to eat. Hunt something and carve it.'); eat(id) }
export function drink(id) {
  const p = G.player, it = items[id]; if (!it?.use) return; if (!have(id)) return G.hud.tell(`You have no ${it.name}. Juniper sells it at The Bubbling Cauldron.`); if (it.heals && p.life >= p.max) return G.hud.tell('You are already at full health.'); if (p.busy || !p.alive) return
  p.anim.what = { id: 'bottle', color: it.color }; p.act('drink', { face: null, walk: .7, lock: .7, speed: 1.35, at: { .85: () => { if (!have(id)) return; give(id, -1); it.use(p); nourish(it); G.audio.play('bubble'); G.fx.puff({ x: p.pos.x, y: p.pos.y + 1, z: p.pos.z }, it.color, { n: 12, size: .22, rise: 2 }); save() } } })
}
/** Snabbknapparna 1–4. */
export const quick = i => { const id = s.quick[i]; if (!id) return G.hud.tell('Nothing on that key. Put a potion there from your bag.'); items[id].use ? drink(id) : eat(id) }
export function cook(id) { const n = have(id); if (!n) return; give(id, -n); give(items[id].cook, n); G.audio.play('sizzle'); save() }

let light, lamp, spit = 0
/** Eldarna brinner bara nära spelaren, och en enda lampa följer den närmaste. */
export function updateFires(dt) {
  light ??= (() => { const l = new T.PointLight('#ff9b4a', 0, 16, 1.6); G.scene.add(l); return l })(); let best = null, d0 = 40
  lamp ??= (() => { const l = new T.PointLight('#ffd6a2', 0, 24, 1.2); G.scene.add(l); return l })(); { const P = G.player.pos, H = hallAt(P.x, P.z); let b = null, m = 30; for (const q of lamps) { if (H ? q.hall !== H : q.hall) continue; const d = dist(q.pos, P); if (d < m) { m = d; b = q } } const want = !b ? 0 : H ? 28 : 15 * (G.night ?? 0); if (b) lamp.position.copy(b.pos); lamp.intensity += (want - lamp.intensity) * Math.min(1, dt * 5) }
  for (const f of fires) { const d = dist(f.pos, G.player.pos); if (d < 75 && !f.flame) { f.flame = flame(f.size); f.flame.position.copy(f.pos); if (f.hearth) f.flame.scale.set(f.size * 1.3, f.size, f.size); G.scene.add(f.flame) } if (f.flame) { f.flame.visible = d < 75; if (d < 75) f.flame.tick(dt) } if (d < d0) { d0 = d; best = f } }
  if (best) { light.position.set(best.pos.x, best.pos.y + 1.6 * best.size, best.pos.z); light.intensity = (18 + sin(G.time * 13) * 2 + sin(G.time * 7.3) * 2) * best.size; if ((spit -= dt) < 0) { spit = .25; G.fx.spark({ x: best.pos.x, y: best.pos.y + best.size, z: best.pos.z }, '#f7b45c', { n: 1, speed: 2.4, size: .03, life: 1, g: -1.5 }) } } else light.intensity = 0
}
export const nearFire = (r = 2.6) => fires.find(f => dist(f.pos, G.player.pos) < r + f.size && !(f.camp && G.enemies.some(e => e.camp === f.camp && !e.dead && e.state === 'fight')))

