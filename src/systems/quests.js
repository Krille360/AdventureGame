/** Berättelsen, anslagstavlans uppdrag och belöningar. */
import { G } from '../core/game.js'
import { s, save, rank, level } from '../core/state.js'
import { shrines, chests, camps, seats } from '../world/map.js'
import { lairs } from '../actors/enemies.js'
import { herds } from '../actors/wildlife.js'
import { spots } from '../world/town.js'
import { nearest, min, rng } from '../core/math.js'

/** key: monstertyp, eller ett särskilt mål. lv = från vilken nivå lappen hänger uppe */
export const jobs = [
  ['Yuna’s Trial', 'Yuna', '“A wolf ate my quiver. It left a review, too. Two stars. Too woody.”', 'Hunt rime wolves', 'wolf', 4, 80, 'E', 1],
  ['Tax on Treasure', 'Gorm', '“The goblins are selling maps of my own pockets. Stop the gang before they find my lunch.”', 'Defeat goblins', 'goblin', 5, 95, 'D', 2],
  ['The Polite Invasion', 'Nell', '“The orcs asked permission to attack on Friday. I said I would check the calendar. It is Friday.”', 'Slay orcs', 'orc', 6, 180, 'C', 5],
  ['Light in the Dark', 'Aya', '“My little brother wants a lantern. I may have promised him one in every village.”', 'Discover waystones', 'gates', 10, 260, 'D', 1],
  ['Three Kinds of Tails', 'Tova', '“My picture book is missing animals. Sketch a hare, a fox and a deer. Get close without scaring them.”', 'Study animals with E', 'animals', 3, 90, 'F', 1],
  ['A Cold Order', 'Iris', '“The apothecary needs an ice cube. Isryn on Frostcrest took pity and made two tons. Someone has to turn her off.”', 'Defeat Isryn', 'd0', 1, 5200, 'SSS', 16],
  ['Knights on the Grill', 'Bryn', '“Rauk has lit a bonfire on Ember Mountain. Somebody should explain that we are guests, not dinner.”', 'Defeat Rauk', 'd1', 1, 6400, 'SSS', 18],
  ['The Last Alarm Clock', 'Rin', '“Lumi on Moon Mountain wakes us at four every morning. Our rooster has resigned.”', 'Defeat Lumi', 'd2', 1, 4800, 'SSS', 15],
  ['A Rare Find', 'Mira', '“The Guild’s receipts are in chests all over the continent. Fetch ten and we will pretend the rest was dragon feed.”', 'Open chests', 'chests', 10, 320, 'E', 1],
  ['The General’s Tooth', 'Nell', '“Bloodtusk has thirty orcs and one toothbrush. The camp down the south road is getting louder. And worse.”', 'Defeat General Bloodtusk', 'krigslager', 1, 1500, 'A', 9],
  ['Second Helping', 'Gorm', '“I used to be a chef, before the incident. Eat three proper meals in the wild and tell me what you learned.”', 'Eat anything', 'eaten', 3, 110, 'F', 1],
  ['Pest Control', 'Rin', '“The Goblin Warren has a chief now. He wears a crown. It is my colander.”', 'Defeat Chief Snagrat', 'goblinbo', 1, 620, 'B', 6],
  ['Red Flags', 'Amberlyn', '“The Redscarves robbed my caravan, my cousin and my cousin’s caravan. Their queen has lovely handwriting. She left a receipt.”', 'Defeat Redscarf Rosalind', 'banditer', 1, 980, 'B', 8],
  ['Stone Cold', 'Fern', '“The wardens keep stepping on my mushrooms. They are very old. The mushrooms.”', 'Break rune wardens', 'golem', 3, 260, 'C', 4],
  ['Skull and Crossbones', 'Skipper Jo', '“There is a hold in the west with twenty-six orcs in it. I counted while running.”', 'Defeat General Skullbreaker', 'skallhuggare', 1, 2100, 'A', 13],
  ['Best of the Best', 'Magnus', '“Three fights in the ring. The crowd is getting bored of watching me sweep.”', 'Win arena duels', 'arena', 3, 700, 'C', 5],
  ['The Other Crowns', 'Mira', '“The Empire has three neighbours and has written to none of them. Go and say hello. To the elves, the beastfolk and that tiny king with the lighthouse.”', 'Meet foreign rulers', 'rulers', 3, 1800, 'B', 4],
  ['The Felled Grove', 'Queen Aelith', '“They cut a tree that was older than your language. I have been calm about it for nine days. I am finished being calm.”', 'Defeat General Treeburner', 'the-felled-grove', 1, 2400, 'A', 10],
  ['Break the Chains', 'Chieftain Rhaka', '“There is a pit, and there are cages in it. I want the cages open and the general inside one.”', 'Defeat General Karkus', 'chainbreaker-pit', 1, 2600, 'A', 11],
  ['Lights Out', 'King Osbert the Small', '“Wreckers keep dousing my lighthouse. I relight it myself, you know. There are four hundred steps.”', 'Defeat Captain Saltblood', 'wreckers-cove', 1, 1500, 'B', 7],
  ['Stolen Moonlight', 'Lirael', '“Goblins are stealing our lanterns. We can still see them. They glow.”', 'Defeat Chief Moonsnatch', 'lantern-thieves', 1, 1300, 'B', 7],
  ['No Fur Coats', 'Tuck', '“The poachers sell hats. I recognised one of the hats.”', 'Defeat Trapper Queen Vale', 'poachers-rest', 1, 1700, 'B', 8],
  ['The Grand Tour', 'Skipper Jo', '“Four countries, sixty waystones, one pair of boots. I had a bet with a gull.”', 'Discover waystones', 'gates', 40, 3200, 'A', 6],
  ['Snow Removal', 'Hedda', '“The orcs in the north do not feel the cold. We would like them to feel something.”', 'Defeat General Frostmaul', 'frostmaul-hold', 1, 2300, 'A', 12],
].map(([title, npc, text, action, key, n, gold, rank, lv], id) => ({ id, title, npc, text, action, key, n, gold, rank, lv }))

/** Löpande uppdrag som fylls på när man tar ner en lapp. */
const hunts = [['slime', 'crowned slimes', 6, 40, 'F', 1, 'Miller', '“They are in the flour again.”'], ['wolf', 'rime wolves', 6, 75, 'E', 2, 'Shepherd', '“I had forty sheep. I have a very fat wolf.”'], ['goblin', 'goblins', 7, 120, 'D', 3, 'Merchant', '“They pay in buttons. My buttons.”'], ['bandit', 'Redscarf bandits', 6, 190, 'D', 5, 'Courier', '“Letters should arrive with their envelopes.”'], ['golem', 'rune wardens', 3, 260, 'C', 5, 'Scholar', '“Bring notes. Or bruises. Both are data.”'], ['orc', 'orcs', 8, 330, 'C', 7, 'Captain of the Guard', '“Fewer orcs. Any number, as long as it is fewer.”']]
export function refill() {
  const R = rng(((s.exp | 0) * 31 + s.done * 977 + 7) % 2147483 + 5); s.serial ??= 100
  while (s.bounties.length < 4) { const L = hunts.filter(h => h[5] <= level() + 2 && !s.bounties.some(b => b.key === h[0])); if (!L.length) break; const [key, what, n, gold, rk, , npc, text] = R.pick(L), k = 1 + level() * .06; s.bounties.push({ id: s.serial++, title: `Bounty: ${what}`, npc, text, action: `Hunt ${what}`, key, n, gold: Math.round(gold * k / 5) * 5, rank: rk, bounty: true }) }
}
const all = () => [...jobs, ...s.bounties]
export const find = id => all().find(j => j.id === id)
export const accepted = () => s.accepted.map(find).filter(Boolean)
/** Lapparna som hänger på tavlan just nu. */
export const board = () => { refill(); return all().filter(j => !s.accepted.includes(j.id) && !s.contracts[j.id] && (j.bounty || j.lv <= level() + 4)) }

const raw = c => c.key === 'gates' ? s.found.length : c.key === 'chests' ? s.loot.length : c.key === 'animals' ? s.observed.length : c.key === 'eaten' ? s.eaten : c.key === 'arena' ? s.arena : c.key === 'rulers' ? s.met.filter(id => ['elf', 'beast', 'human'].includes(id)).length : /^d\d$/.test(c.key) ? s.slain[c.key[1]] ?? 0 : camps.some(k => k.id === c.key) ? s.camps[c.key] ?? 0 : (s.totals[c.key] ?? 0) + ({ orc: s.totals.orcspear, goblin: s.totals.goblinthrower, bandit: s.totals.banditarcher }[c.key] ?? 0)
const lasting = ['gates', 'chests', 'animals', 'arena', 'rulers']
export const count = c => min(c.n, Math.max(0, raw(c) - (lasting.includes(c.key) ? 0 : s.base[c.id] ?? 0)))
export const ready = c => count(c) >= c.n
export function accept(c) { if (s.accepted.length >= 5) return false; s.accepted.push(c.id); s.base[c.id] = raw(c); s.track = c.id; save(); redraw(); return true }
export function abandon(c) { s.accepted = s.accepted.filter(i => i !== c.id); delete s.base[c.id]; if (s.track === c.id) s.track = null; save(); redraw() }
export function claim(c) { s.accepted = s.accepted.filter(i => i !== c.id); delete s.base[c.id]; if (c.bounty) s.bounties = s.bounties.filter(b => b.id !== c.id); else s.contracts[c.id] = true; s.done++; s.gold += c.gold; const xp = 80 + Math.round(c.gold * .5); G.earn(xp); if (s.track === c.id) s.track = accepted()[0]?.id ?? null; G.audio.play('quest'); save(); redraw(); return xp }
export const active = () => s.track == null ? null : accepted().find(c => c.id === s.track) ?? null
export const dragonAt = i => G.enemies.find(e => e.dragon && e.index === i)

/** Målar lapparna på den riktiga tavlan i gillet. */
export function redraw() {
  const b = G.questBoard; if (!b) return; const c = b.canvas, g = c.getContext('2d'), W = c.width, H = c.height, R = rng(99); g.fillStyle = '#9a7048'; g.fillRect(0, 0, W, H); for (let i = 0; i < 1500; i++) { g.fillStyle = ['#8a6240', '#a97d53', '#7d5838'][i % 3]; g.fillRect(R() * W, R() * H, 3 + R() * 7, 2 + R() * 4) }
  const L = board().slice(0, 12), cw = W / 6, ch = H / 2; L.forEach((q, i) => {
    g.save(); g.translate((i % 6 + .5) * cw, (Math.floor(i / 6) + .5) * ch); g.rotate((R() - .5) * .12); const w = cw * .86, h = ch * .86; g.fillStyle = '#0004'; g.fillRect(-w / 2 + 6, -h / 2 + 8, w, h); g.fillStyle = q.bounty ? '#e9dcb8' : '#f2e8d2'; g.fillRect(-w / 2, -h / 2, w, h); g.strokeStyle = '#241d2e'; g.lineWidth = 3; g.strokeRect(-w / 2, -h / 2, w, h); g.fillStyle = '#241d2e'; g.textAlign = 'center'; g.font = '25px "RocknRoll One", sans-serif'
    const words = q.title.split(' '); let line = '', y = -h / 2 + 62; for (const t of words) { if (g.measureText(line + t).width > w * .86) { g.fillText(line, 0, y); y += 30; line = '' } line += t + ' ' } g.fillText(line, 0, y); g.fillStyle = '#6b5d63'; for (let k = 0; k < 5; k++) g.fillRect(-w * .38, y + 26 + k * 17, w * (.5 + R() * .26), 4); g.fillStyle = q.rank.length > 1 ? '#a93a3f' : '#35507f'; g.font = '46px "RocknRoll One", sans-serif'; g.fillText(q.rank, -w * .24, h / 2 - 26); g.fillStyle = '#8a6a2c'; g.font = '800 27px "M PLUS Rounded 1c", sans-serif'; g.fillText(`${q.gold} g`, w * .2, h / 2 - 32); g.fillStyle = '#a93a3f'; g.beginPath(); g.arc(0, -h / 2 + 14, 11, 0, 7); g.fill(); g.strokeStyle = '#241d2e'; g.stroke(); g.restore()
  }); b.tex.needsUpdate = true
}

const P = a => a && (a.pos ?? { x: a.x, z: a.z }), wild = t => lairs.nearest(r => r.type === t && !r.extra?.camp, G.player.pos)
/** Dit målpilen pekar. */
export function goal() {
  const c = active(), me = G.player.pos, desk = spots.guild.desk, mira = G.npcs.mira.pos, chest = () => P(nearest(chests.filter((_, i) => !s.loot.includes(i)).map(([x, z]) => ({ x, z })), me))
  if (c) {
    if (ready(c)) return desk; if (c.key === 'gates') return P(nearest(shrines.filter((_, i) => !s.found.includes(i)).map(([, x, z]) => ({ x: x + 3, z })), me)); if (c.key === 'chests') return chest(); if (c.key === 'arena') return spots.arenaKeeper
    if (c.key === 'animals') return herds.nearest(a => ['Hare', 'Fox', 'Deer'].includes(a.name) && !s.observed.includes(a.name), me); if (c.key === 'eaten') return herds.nearest(() => true, me); if (c.key === 'rulers') return P(nearest(seats.filter(q => q.capital && !s.met.includes(q.id)).map(q => spots.courts[q.id][s.passes[q.id] ? 'ruler' : 'steward']), me)); if (/^d\d$/.test(c.key)) return P(dragonAt(+c.key[1])); const k = camps.find(q => q.id === c.key); if (k) return k
    return wild(c.key)
  }
  const q = s.quest; if (q === 1 && s.kills < 3) return wild('slime'); if (q === 2 && !s.run) return wild('golem'); if (q === 3 && !s.win) return P(dragonAt(3)); if (q === 4) return chest(); return q < 2 ? mira : G.npcs.leon.pos
}
export function tracker() {
  const c = active(); if (c) return [c.title, ready(c) ? 'Collect your reward from Elsie at the Guild' : `${c.action}  ${count(c)} / ${c.n}`]
  const q = s.quest; return [['A Zero at the Guild', 'Three Stolen Crowns', 'The Knight’s Secret', 'Wrath of the Dragon', 'Hero of Eldoria'][q], ['Find Mira inside the Adventure Guild', s.kills < 3 ? `Defeat crowned slimes  ${s.kills} / 3` : 'Report back to Mira', s.run ? 'Bring the rune to Sir Leon at the castle' : 'Defeat a Rune Warden', s.win ? 'Return to Sir Leon' : 'Face Vesper on Ash Mountain · SSS', s.loot.length >= chests.length ? 'Every chest found' : `Find chests  ${s.loot.length} / ${chests.length}`][q]]
}
export function advance(q, gold) { s.quest = q; s.gold += gold; save(); G.audio.play('quest'); G.hud.tell(`Rank ${rank()} · +${gold} gold`) }
