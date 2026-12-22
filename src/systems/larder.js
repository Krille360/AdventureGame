/** Slakt, matlagning, mat och alkemi. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { height, hallAt } from '../world/map.js'
import { fires, lamps } from '../world/town.js'
import { flame } from '../gfx/fx.js'
import { toon } from '../gfx/toon.js'
import { dist, floor, random, sin, cos, max } from '../core/math.js'

/** raw = kan ätas rå. heal i andel av max, buff = [namn, sekunder] */
export const items = {
  game: { name: 'Raw Venison', kind: 'meat', color: '#a8483f', heal: .12, raw: true, cook: 'game_c', sell: 4 },
  small: { name: 'Raw Small Game', kind: 'meat', color: '#c07a66', heal: .08, raw: true, cook: 'small_c', sell: 3 },
  wolf: { name: 'Wolf Haunch', kind: 'meat', color: '#7d3a3f', heal: .1, raw: true, cook: 'wolf_c', sell: 5 },
  goblin: { name: 'Questionable Goblin Cut', kind: 'meat', color: '#7f8f3a', heal: .06, raw: true, cook: 'goblin_c', sell: 2 },
  orc: { name: 'Orc Shank', kind: 'meat', color: '#8a4a3a', heal: .12, raw: true, cook: 'orc_c', sell: 9 },
  dragon: { name: 'Raw Dragon Sirloin', kind: 'meat', color: '#c23c4a', heal: .4, raw: true, cook: 'dragon_c', sell: 350 },
  jelly: { name: 'Slime Jelly', kind: 'jelly', color: '#5b9ec4', heal: .14, buff: ['bounce', 45], desc: 'Wobbles on the way down. Higher jumps for 45 s.', sell: 3 },
  game_c: { name: 'Roast Venison', kind: 'roast', color: '#9a5a34', heal: .5, buff: ['fed', 60], desc: 'Slow healing for a minute.', sell: 9 },
  small_c: { name: 'Hunter’s Skewer', kind: 'skewer', color: '#b06a38', heal: .28, buff: ['swift', 75], desc: '15 % faster for 75 s.', sell: 7 },
  wolf_c: { name: 'Charred Wolf Haunch', kind: 'roast', color: '#6d4030', heal: .32, buff: ['wolf', 90], desc: '15 % more damage for 90 s.', sell: 11 },
  goblin_c: { name: 'Goblin Surprise', kind: 'skewer', color: '#75803a', heal: .2, desc: 'Either a stroke of genius or a stroke.', sell: 4 },
  orc_c: { name: 'Glazed Orc Shank', kind: 'roast', color: '#8a4b2c', heal: .45, buff: ['hide', 100], desc: 'Take 20 % less damage for 100 s.', sell: 20 },
  dragon_c: { name: 'Dragon Sirloin, rare', kind: 'roast', color: '#b0373c', heal: 1, buff: ['dragon', 240], desc: 'Permanently +15 life. 25 % more damage for 4 min.', sell: 700 },
  hide: { name: 'Hide', kind: 'hide', color: '#8c6a4c', sell: 8 },
  rune: { name: 'Rune Core', kind: 'gem', color: '#79c9c4', sell: 30 },
  scale: { name: 'Dragon Scale', kind: 'scale', color: '#8e3a35', sell: 400 },
  potion: { name: 'Healing Potion', kind: 'potion', color: '#c8504a', use: p => p.heal(p.max * .35), desc: 'Restores 35 % life.', price: 14, sell: 5 },
  potion2: { name: 'Greater Healing Potion', kind: 'potion', color: '#a32f3f', big: true, use: p => p.heal(p.max * .7), desc: 'Restores 70 % life.', price: 48, sell: 16, lv: 5 },
  mana: { name: 'Clearwater Draught', kind: 'potion', color: '#5b8fc4', use: p => p.gain(p.cls.res.max * .5), desc: 'Restores half your Mana, Focus, Spirit, Resolve or Reagents.', price: 16, sell: 6 },
  mana2: { name: 'Moonwell Draught', kind: 'potion', color: '#3f5fa8', big: true, use: p => { p.gain(p.cls.res.max); p.buffs.flow = 12 }, desc: 'Restores your resource completely, then keeps it flowing for 12 s.', price: 55, sell: 18, lv: 6 },
  might: { name: 'Bear’s Brew', kind: 'potion', color: '#d9803a', use: p => { p.buffs.might = 30 }, desc: '30 % more damage for 30 s.', price: 45, sell: 15, lv: 3 },
  iron: { name: 'Ironbark Tonic', kind: 'potion', color: '#8a7a5a', use: p => { p.buffs.hide = 45 }, desc: 'Take 20 % less damage for 45 s.', price: 40, sell: 13, lv: 3 },
  swift: { name: 'Quicksilver Sip', kind: 'potion', color: '#b8c4cc', use: p => { p.buffs.haste2 = 40 }, desc: 'Run 25 % faster for 40 s.', price: 32, sell: 10 },
  antidote: { name: 'Antidote', kind: 'potion', color: '#7fae58', use: p => { p.sick = p.burn = p.slow = 0; p.heal(p.max * .1) }, desc: 'Cures poison, burns and chills.', price: 12, sell: 4 },
  shade: { name: 'Bottled Dusk', kind: 'potion', color: '#5b4a86', use: p => { p.hidden = 9 }, desc: 'Invisible for 9 s. Guards hate this one.', price: 85, sell: 28, lv: 8 },
  phoenix: { name: 'Phoenix Tear', kind: 'potion', color: '#f0a04b', big: true, desc: 'Carried, not drunk. Brings you back once with half your life.', price: 420, sell: 140, lv: 10 },
  warhorn: { name: 'General’s Warhorn', kind: 'horn', color: '#ddd2bd', sell: 250 },
}
const buffText = { fed: 'Well Fed', swift: 'Light Feet', wolf: 'Wolf’s Bite', hide: 'Thick Skin', dragon: 'Dragon’s Heart', bounce: 'Springy', haste: 'Blade Dance', oath: 'Iron Oath', might: 'Strong', haste2: 'Quick', giant: 'Enormous', flow: 'Flowing', crit: 'Sharp Senses' }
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

export function eat(id) {
  const p = G.player, it = items[id]; if (!it?.heal || !have(id) || !p.alive || p.busy) return false
  p.act('eat', { face: null, walk: .55, lock: 1.05, at: { .45: () => G.audio.play('munch', p.pos), .8: () => {
    if (!have(id)) return; give(id, -1); G.audio.play('munch', p.pos); p.heal(p.max * it.heal * (p.clsId === 'alchemist' ? 1.25 : 1)); s.eaten++; G.fx.icon({ x: p.pos.x, y: p.pos.y + 2.2, z: p.pos.z }, 'heart', '#d9737c', { size: .6, life: .8 })
    if (it.raw && random() < (id === 'goblin' ? .7 : .4)) { p.sick = 7; G.hud.tell(id === 'dragon' ? 'It is still warm. Your stomach disagrees with a legend.' : 'Raw meat. Your stomach files a complaint.') }
    if (id === 'goblin_c') random() < .55 ? (p.buffs.crit = 75, G.hud.tell('Genius! Critical hits come easily for 75 s.')) : (p.sick = 5, G.hud.tell('That was the other kind of surprise.'))
    if (id === 'dragon_c') { s.vigor += 15; G.hud.tell('Your heart beats like a forge. Permanently +15 life!'); G.fx.pillar(p.pos, 1, 6, '#f2a03d') }
    if (it.buff) p.buffs[it.buff[0]] = it.buff[1]; save()
  } } }); return true
}
/** Snabbknapp: den lagade mat som passar bäst just nu. */
export function eatBest() { const L = Object.keys(s.bag).filter(k => items[k].heal && !items[k].raw).sort((a, b) => items[a].heal - items[b].heal); const id = L.filter(k => k !== 'dragon_c').pop(); if (!id) return G.hud.tell(Object.keys(s.bag).some(k => items[k].raw) ? 'Only raw meat. Cook it at a fire, or make camp with T.' : 'Nothing to eat. Hunt something and carve it.'); eat(id) }
export function drink(id) {
  const p = G.player, it = items[id]; if (!it?.use) return; if (!have(id)) return G.hud.tell(`You have no ${it.name}. Juniper sells it at The Bubbling Cauldron.`); if (id.startsWith('potion') && p.life >= p.max) return G.hud.tell('You are already at full health.'); if (p.busy || !p.alive) return
  p.act('eat', { face: null, walk: .7, lock: .5, speed: 1.6, at: { .5: () => { if (!have(id)) return; give(id, -1); it.use(p); G.audio.play('bubble'); G.fx.puff({ x: p.pos.x, y: p.pos.y + 1, z: p.pos.z }, it.color, { n: 12, size: .22, rise: 2 }); save() } } })
}
/** Snabbknapparna 1–4. */
export const quick = i => { const id = s.quick[i]; if (!id) return G.hud.tell('Nothing on that key. Put a potion there from your bag.'); items[id].use ? drink(id) : eat(id) }
export function cook(id) { const n = have(id); if (!n) return; give(id, -n); give(items[id].cook, n); G.audio.play('sizzle'); save() }

const camp = { fire: null, t: 0 }
export function makeCamp() {
  const p = G.player; if (p.calm < 3 || p.busy) return G.hud.tell('Not in the middle of a fight.')
  const x = p.pos.x + sin(p.yaw) * 1.8, z = p.pos.z + cos(p.yaw) * 1.8, build = () => { if (camp.fire) removeCamp(); const g = new T.Group(); for (let i = 0; i < 4; i++) { const m = new T.Mesh(new T.CylinderGeometry(.07, .08, .95, 6), toon({ color: '#6b4538' })); m.position.y = .2; m.rotation.set(1.2, i * .8, 0); g.add(m) } for (let i = 0; i < 7; i++) { const m = new T.Mesh(new T.DodecahedronGeometry(.16), toon({ color: '#77707f' })); m.position.set(sin(i * .9) * .55, .05, cos(i * .9) * .55); g.add(m) } g.position.set(x, height(x, z), z); G.scene.add(g); camp.fire = { pos: g.position, size: .7, own: true, g }; fires.push(camp.fire); camp.t = 150; G.audio.play('fire', p.pos); G.fx.explode({ x, y: g.position.y + .3, z }, .7) }
  p.act(p.clsId === 'mage' ? 'bolt1' : 'drop', { speed: p.clsId === 'mage' ? 1 : .6, walk: 0, at: { [p.clsId === 'mage' ? .12 : .25]: build } })
}
function removeCamp() { G.scene.remove(camp.fire.g); if (camp.fire.flame) G.scene.remove(camp.fire.flame); fires.splice(fires.indexOf(camp.fire), 1); camp.fire = null }

let light, lamp, spit = 0
/** Eldarna brinner bara nära spelaren, och en enda lampa följer den närmaste. */
export function updateFires(dt) {
  light ??= (() => { const l = new T.PointLight('#ff9b4a', 0, 16, 1.6); G.scene.add(l); return l })(); let best = null, d0 = 40
  lamp ??= (() => { const l = new T.PointLight('#ffd6a2', 0, 24, 1.2); G.scene.add(l); return l })(); { const P = G.player.pos, H = hallAt(P.x, P.z); let b = null, m = 30; for (const q of lamps) { if (H ? q.hall !== H : q.hall) continue; const d = dist(q.pos, P); if (d < m) { m = d; b = q } } const want = !b ? 0 : H ? 28 : 15 * (G.night ?? 0); if (b) lamp.position.copy(b.pos); lamp.intensity += (want - lamp.intensity) * Math.min(1, dt * 5) }
  for (const f of fires) { const d = dist(f.pos, G.player.pos); if (d < 75 && !f.flame) { f.flame = flame(f.size); f.flame.position.copy(f.pos); if (f.hearth) f.flame.scale.set(f.size * 1.3, f.size, f.size); G.scene.add(f.flame) } if (f.flame) { f.flame.visible = d < 75; if (d < 75) f.flame.tick(dt) } if (d < d0) { d0 = d; best = f } }
  if (best) { light.position.set(best.pos.x, best.pos.y + 1.6 * best.size, best.pos.z); light.intensity = (18 + sin(G.time * 13) * 2 + sin(G.time * 7.3) * 2) * best.size; if ((spit -= dt) < 0) { spit = .25; G.fx.spark({ x: best.pos.x, y: best.pos.y + best.size, z: best.pos.z }, '#f7b45c', { n: 1, speed: 2.4, size: .03, life: 1, g: -1.5 }) } } else light.intensity = 0
  if (camp.fire && (camp.t -= dt) < 0) removeCamp()
}
export const nearFire = () => fires.find(f => dist(f.pos, G.player.pos) < 2.6 + f.size && !(f.camp && G.enemies.some(e => e.camp === f.camp && !e.dead && e.state === 'fight')))

/** Alkemisten brygger på fältet av det andra kastar bort. */
export const recipes = [
  { name: 'Healing Potions × 2', make: () => give('potion', 2), need: { jelly: 2 }, desc: 'Two Healing Potions.' },
  { name: 'Moonwell Draught × 2', make: () => give('mana2', 2), need: { jelly: 2, rune: 1 }, desc: 'Two full restorations from one rune core.' },
  { name: 'Predator’s Draught', make: () => { G.player.buffs.crit = 180 }, need: { wolf: 1, goblin: 1 }, desc: '25 % more critical hits for 3 min.' },
  { name: 'Draconic Tincture', make: () => { s.vigor += 25 }, need: { scale: 1, rune: 1 }, desc: 'Permanently +25 life.' },
]
