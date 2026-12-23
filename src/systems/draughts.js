/** Vad de udda dryckerna gör. Ligger för sig så att varulistan slipper känna till striden och stadens folk. */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { area, foes, zone, V } from '../combat/combat.js'
import { height } from '../world/map.js'
import { feel } from './minds.js'
import { dist, sin, cos, range, random, pick, max } from '../core/math.js'

const HUES = ['#d98a9b', '#7a5ac0', '#4f86b8', '#4c8f7a', '#b0403d', '#efe6c8', '#e0bb5c', '#8fdc9a', '#ff9ad0', '#6fd3e8', '#2a2434', '#f07a3a']
const puff = (p, cols, n = 18) => G.fx.puff(V(p.pos.x, p.pos.y + 1, p.pos.z), cols, { n, size: .35, speed: 3 })
const folk = (p, r) => G.folk.filter(f => f.active && !f.dead && f.role !== 'guard' && dist(f.pos, p.pos) < r)
export const quaff = {
  /** Eldsprutande hicka: en kon av eld framåt, åtta gånger. */
  hiccup(p) { G.audio.voice('dragon', 'chuff', p.pos, .7); zone({ pos: p.pos, life: 7, every: .8, fn() { const y = p.aim?.yaw ?? p.yaw; G.audio.play('fire', p.pos, 1.2); p.anim.express(5, .4); for (let i = 0; i < 26; i++) { const a = y + range(-.4, .4), v = range(7, 15); G.fx.puffs.add({ p: V(p.pos.x + sin(y) * .5, p.pos.y + 1.55, p.pos.z + cos(y) * .5), v: V(sin(a) * v, range(-1, 1.4), cos(a) * v), size: range(.16, .42), life: .5, ramp: ['#fffbe0', '#ffd27a', '#f2933d', '#a8402f'], grow: .8 }) } for (const d of [2, 4.4, 6.6]) { const q = V(p.pos.x + sin(y) * d, 0, p.pos.z + cos(y) * d); q.y = height(q.x, q.z); area(p, q, 1.3 + d * .28, 24, { elem: 'fire', kb: 2, stun: .15, dot: true }) } } }) },
  /** Ny hårfärg, på riktigt. */
  fizz(p) { const L = p.look, was = L.hairColor; L.hairColor = pick(HUES.filter(c => c !== was)); if (p === G.player) s.hero.look = { ...s.hero.look, hairColor: L.hairColor }; const f = p.life / p.max; p.setClass(p.clsId); p.life = Math.round(p.max * f); if (p === G.player) { G.hud.refreshSkills(); G.hud.wearFace() } puff(p, ['#ff9ad0', '#8fdc9a', '#6fd3e8', '#ffe27a'], 30); G.audio.play('learn', p.pos, .7); G.hud.tell('Your scalp tingles. Somebody nearby says “oh.”'); save() },
  /** Alla i närheten får för sig att man är trevlig. */
  charm(p) { const L = folk(p, 12); for (const f of L) { feel(f, 22); f.anim?.express(4, 4); G.fx.icon(V(f.pos.x, f.pos.y + 2.3, f.pos.z), 'heart', '#ff9ab8', { size: .7, life: 1.4 }); if (random() < .5) f.say(pick(['Have you always had such nice elbows?', 'I like your boots. I like ALL your boots.', 'You should come for dinner. Bring yourself.', 'Has anyone told you that you smell of roses?'])) } G.hud.tell(L.length ? `${L.length} ${L.length === 1 ? 'person thinks' : 'people think'} the world of you.` : 'You are very charming. Nobody is here to see it.') },
  /** Skrattgas. Fiender också. */
  giggle(p) { for (const f of folk(p, 14)) { feel(f, 5); f.anim?.express(4, 6); f.say(pick(['Ha! Hahaha! Why is that LAMP so funny?', 'Stop it! Stop! Oh, my ribs!', 'He he. Turnip.'])) } for (const a of foes(p)) if (dist(a.pos, p.pos) < 11) { a.apply?.('stun', a.boss ? .8 : 3.4); G.fx.icon(V(a.pos.x, a.pos.y + (a.height ?? 2) + .3, a.pos.z), 'star', '#ffe27a', { size: .6, spread: .6, life: 1.4 }) } G.audio.voice('goblin', 'laugh', p.pos, .8); puff(p, ['#ffe27a', '#ffd0a0']) },
  /** Närmaste fiende blir en hare en stund. */
  mischief(p) { const a = foes(p).filter(q => dist(q.pos, p.pos) < 16).sort((q, w) => dist(q.pos, p.pos) - dist(w.pos, p.pos))[0]; if (!a) return G.hud.tell('The jar rattles. There is nobody here to be mischievous to.'); a.transmute?.(p); G.hud.tell(`${a.name} is having a strange day.`) },
  /** Tiden runt en blir seg som honung. */
  honey(p) { G.fx.rune(p.pos, 6, '#f0b84a', 8, 'alchemy', .2); G.hud.dim(1); zone({ pos: p.pos.clone(), life: 9, every: .5, fn() { for (const a of foes(p)) if (dist(a.pos, p.pos) < 14) a.apply?.('slow', 1.4) } }) },
  /** Etiketten har ramlat av. */
  mystery(p) {
    const L = [() => { p.buffs.giant = 20; return 'You are enormous.' }, () => { p.buffs.tiny = 25; return 'Everything else got very big.' }, () => { p.buffs.feather = 40; return 'The ground lets go of you.' }, () => { p.heal(p.max); return 'All better. All of it.' }, () => { p.sick = 8; return 'That was soap.' }, () => { quaff.fizz(p); return 'It was hair dye.' }, () => { quaff.hiccup(p); return 'It is coming back UP.' }, () => { p.buffs.crit = 90; p.buffs.might = 60; return 'You feel like a poem about swords.' }, () => { p.buffs.midas = 90; return 'Your fingers are going gold.' }, () => { const n = Math.round(range(20, 400)); s.gold += n; G.audio.play('coin'); return `There were ${n} coins at the bottom.` }, () => { p.hidden = 12; return 'Where did you go?' }, () => { p.vy = 15; return 'UP!' }]
    G.hud.tell(pick(L)()); puff(p, ['#c9a8ff', '#8fe6e0', '#ffe27a'], 24)
  },
  gold(p) { puff(p, ['#fff2b8', '#f0c25a', '#c99a45'], 22); G.audio.play('coin', p.pos) },
  size(p, k) { delete p.buffs.giant; delete p.buffs.tiny; p.buffs[k] = k === 'giant' ? 25 : 45; if (k === 'giant') p.buffs.might = max(p.buffs.might ?? 0, 25); puff(p, k === 'giant' ? ['#f0b27a', '#b5763f'] : ['#dff6ff', '#c9a8ff']); G.audio.play('bubble', p.pos, 1.4) },
}
G.quaff = quaff; void T; void cos
