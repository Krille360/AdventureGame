/** Berättelsen, gillets uppdrag och belöningar. */
import { G } from '../core/game.js'
import { s, save, rank } from '../core/state.js'
import { shrines, chests, camps } from '../world/map.js'
import { nearest, min } from '../core/math.js'

/** key: monstertyp, eller ett särskilt mål */
export const jobs = [
  ['Yuna’s Trial', 'Yuna', '“A wolf ate my quiver. It left a review, too. Two stars. Too woody.”', 'Hunt rime wolves', 'wolf', 4, 80],
  ['Tax on Treasure', 'Gorm', '“The goblins are selling maps of my own pockets. Stop the gang before they find my lunch.”', 'Defeat goblins', 'goblin', 5, 95],
  ['The Polite Invasion', 'Nell', '“The orcs asked permission to attack on Friday. I said I would check the calendar. It is Friday.”', 'Slay orcs', 'orc', 6, 180],
  ['Light in the Dark', 'Aya', '“My little brother wants a lantern. I may have promised him one in every village.”', 'Discover waystones', 'gates', 10, 130],
  ['Three Kinds of Tails', 'Tova', '“My picture book is missing animals. Sketch a hare, a fox and a deer. Get close without scaring them.”', 'Study animals with E', 'animals', 3, 90],
  ['A Cold Order', 'Iris', '“The apothecary needs an ice cube. Isryn on Frostcrest took pity and made two tons. Someone has to turn her off.”', 'Defeat Isryn · SSS', 'd0', 1, 2350],
  ['Knights on the Grill', 'Bryn', '“Rauk has lit a bonfire on Ember Mountain. Somebody should explain that we are guests, not dinner.”', 'Defeat Rauk · SSS', 'd1', 1, 3200],
  ['The Last Alarm Clock', 'Rin', '“Lumi on Moon Mountain wakes us at four every morning. Our rooster has resigned.”', 'Defeat Lumi · SSS', 'd2', 1, 2200],
  ['A Rare Find', 'Mira', '“The Guild’s receipts are in twenty chests. Fetch half and we will pretend the rest was dragon feed.”', 'Open chests', 'chests', 10, 180],
  ['The General’s Tooth', 'Nell', '“Bloodtusk has thirty orcs and one toothbrush. The camp east of here is getting louder. And worse.”', 'Defeat General Bloodtusk · A', 'krigslager', 1, 900],
  ['Second Helping', 'Gorm', '“I used to be a chef, before the incident. Eat three proper meals in the wild and tell me what you learned.”', 'Eat anything', 'eaten', 3, 110],
  ['Pest Control', 'Rin', '“The Goblin Warren has a chief now. He wears a crown. It is my colander.”', 'Defeat Chief Snagrat · B', 'goblinbo', 1, 400],
].map(([title, npc, text, action, key, n, gold], id) => ({ id, title, npc, text, action, key, n, gold }))

export const active = () => jobs[s.track] ?? null
export const count = c => min(c.n, c.key === 'gates' ? s.found.length : c.key === 'chests' ? s.loot.length : c.key === 'animals' ? s.observed.length : c.key === 'eaten' ? s.eaten : c.key[0] === 'd' && c.key.length === 2 ? s.slain[c.key[1]] ?? 0 : camps.some(k => k.id === c.key) ? s.camps[c.key] ?? 0 : (s.totals[c.key] ?? 0) + (c.key === 'orc' ? s.totals.orcspear ?? 0 : c.key === 'goblin' ? s.totals.goblinthrower ?? 0 : 0))
export const ready = c => count(c) >= c.n
export const dragonAt = i => G.enemies.find(e => e.dragon && e.index === i)

const P = a => a && (a.pos ?? { x: a.x, z: a.z })
/** Dit målpilen pekar. */
export function goal() {
  const c = active(), me = G.player.pos, mira = G.npcs.mira.pos
  if (c) {
    if (ready(c)) return mira; if (c.key === 'gates') return P(nearest(shrines.filter((_, i) => !s.found.includes(i)).map(([, x, z]) => ({ x: x + 3, z })), me)); if (c.key === 'chests') return P(nearest(chests.filter((_, i) => !s.loot.includes(i)).map(([x, z]) => ({ x, z })), me))
    if (c.key === 'animals') return P(nearest(G.animals.filter(a => !a.dead && ['Hare', 'Fox', 'Deer'].includes(a.name) && !s.observed.includes(a.name)), me)); if (c.key === 'eaten') return P(nearest(G.animals.filter(a => !a.dead), me)); if (c.key.length === 2 && c.key[0] === 'd') return P(dragonAt(+c.key[1])); const k = camps.find(q => q.id === c.key); if (k) return k
    return P(nearest(G.enemies.filter(a => a.type === c.key && !a.dead && !a.camp), me))
  }
  const q = s.quest; if (q === 1 && s.kills < 3) return P(nearest(G.enemies.filter(a => a.type === 'slime' && !a.dead), me)); if (q === 2 && !s.run) return P(nearest(G.enemies.filter(a => a.type === 'golem' && !a.dead), me)); if (q === 3 && !s.win) return P(dragonAt(3)); if (q === 4) return P(nearest(chests.filter((_, i) => !s.loot.includes(i)).map(([x, z]) => ({ x, z })), me)); return q < 2 ? mira : G.npcs.leon.pos
}
export function tracker() {
  const c = active(); if (c) return [c.title, ready(c) ? 'Collect your reward at the Guild' : `${c.action}  ${count(c)} / ${c.n}`]
  const q = s.quest; return [['A Zero at the Guild', 'Three Stolen Crowns', 'The Knight’s Secret', 'Wrath of the Dragon', 'Hero of Eldoria'][q], ['Talk to Mira at the Guild', s.kills < 3 ? `Defeat crowned slimes  ${s.kills} / 3` : 'Report back to Mira', s.run ? 'Bring the rune to Sir Leon' : 'Defeat a Rune Warden', s.win ? 'Return to Sir Leon' : 'Face Vesper on Ash Mountain · SSS', s.loot.length === chests.length ? 'Every chest found' : `Find chests  ${s.loot.length} / ${chests.length}`][q]]
}
export function advance(q, gold) { s.quest = q; s.gold += gold; save(); G.audio.play('quest'); G.hud.tell(`Rank ${rank()} · +${gold} gold`) }
export const npcJob = n => jobs.filter(j => j.npc === n)
