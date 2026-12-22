/** Menyer och samtal. Spelet pausar medan ett blad är öppet. */
import { G } from '../core/game.js'
import { s, save, wipe, level, power, rank } from '../core/state.js'
import { classes, order } from '../combat/classes.js'
import { icon, itemIcon } from './icons.js'
import { drawAtlas, gateAt } from './atlas.js'
import { items, have, give, eat, cook, recipes } from '../systems/larder.js'
import { jobs, count, ready, advance, npcJob } from '../systems/quests.js'
import { roster, syncTeam, toggleBuddy } from '../systems/party.js'
import { shrines } from '../world/map.js'
import { portrait } from './portrait.js'
import { dist } from '../core/math.js'
import mira from '../assets/mira.jpg'
import leon from '../assets/leon.jpg'
import vesper from '../assets/vesper.jpg'

const $ = q => document.querySelector(q), veil = $('#veil'), sheet = $('#sheet'), pics = { mira, leon, vesper }
export let locked = false
const esc = t => String(t)
/** opts: [[text, funktion]], första är huvudvalet */
export function open(title, body, opts = [], { pic, wide, must } = {}) {
  G.paused = true; G.input.suspend(); veil.hidden = false; locked = !!must; sheet.className = wide ? 'wide' : ''
  sheet.innerHTML = `${pic ? `<div class="pic" style="background-image:url(${pics[pic]})"></div>` : ''}<h2>${esc(title)}</h2>${body}<div class="opts"></div>`; sheet.scrollTop = 0
  const o = sheet.querySelector('.opts'); for (const [t, fn, off] of opts) { const b = document.createElement('button'); b.textContent = t; b.disabled = !!off; b.onclick = () => { G.audio.play('ui'); (fn ?? close)() }; o.append(b) }
  return sheet
}
export function close() { if (veil.hidden) return; locked = false; veil.hidden = true; G.paused = false; save(); G.input.resume() }
export const isOpen = () => !veil.hidden
const list = (box, rows) => { for (const [html, fn, cls, off] of rows) { const b = document.createElement('button'); b.innerHTML = html; b.className = cls ?? ''; b.disabled = !!off; b.onclick = () => { G.audio.play('ui'); fn() }; box.append(b) } }
const poor = c => { G.audio.play('deny'); G.hud.tell(`You are ${c - s.gold} gold short.`) }

// ---------- Klassval ----------
export function chooseClass(first) {
  let pick = s.cls ?? 'swordsman'
  const el = open(first ? 'Who are you, Kai?' : 'Change class', `<p>${first ? 'The Guild’s crystal says zero. That only means nobody has decided yet. Every class plays by its own rules, and you can retrain with Mira at any time.' : 'Mira slides a stack of forms across the counter. “Again? Sign here.” Your level and gear carry over.'}</p><div class="classes"></div><div class="info"></div>`, [[first ? 'Begin' : 'Retrain', () => { s.cls = pick; G.player.setClass(pick); G.player.life = G.player.max; G.hud.refreshSkills(); close(); G.audio.play('level'); G.fx.rune(G.player.pos, 2, G.player.cls.res.color, 1.2); if (first) G.hud.tell('Follow the yellow marker to Mira at the Guild.') }], ...(first ? [] : [['Cancel', close]])], { wide: true, must: first })
  const row = el.querySelector('.classes'), info = el.querySelector('.info')
  const show = () => { const c = classes[pick]; row.querySelectorAll('button').forEach(b => b.classList.toggle('sel', b.dataset.id === pick)); info.innerHTML = `<h3>${c.name}: ${c.tagline.toLowerCase()}</h3><p>${c.about}</p><div class="two">${skillRows(c)}</div>` }
  for (const id of order) { const c = classes[id], b = document.createElement('button'); b.dataset.id = id; b.innerHTML = `<img alt="" src="${portrait(id)}"><div><b>${c.name}</b><small>${c.role} · ${['', 'Forgiving', 'Moderate', 'Demanding'][c.difficulty]}</small></div>`; b.onclick = () => { pick = id; G.audio.play('ui'); show() }; b.ondblclick = () => el.querySelector('.opts button').click(); row.append(b) } show()
}
const names = { lmb: 'LMB / F', rmb: 'RMB / R', z: 'Z', x: 'X', c: 'C', q: 'Q', shift: 'Shift' }
const skillRows = c => ['lmb', 'rmb', 'z', 'x', 'c', 'q', 'shift'].map(k => { const q = c.skills[k]; return `<div class="sk">${icon(q.icon)}<div><b><kbd>${names[k]}</kbd>${q.name}</b><p>${q.desc}${q.cost ? ` <b>${q.cost} ${c.res.name}.</b>` : ''}</p></div></div>` }).join('')
export function character() {
  const p = G.player, c = p.cls; open(`${c.name}, level ${level()}`, `<p>${c.about}</p><p class="soft">Rank ${rank()} · ${p.max} life · ${Math.round(power() * 100)} % power · weapon +${s.blade}${s.vigor ? ` · +${s.vigor} life from dragon meals` : ''}</p><div class="two">${skillRows(c)}</div>`, [['Close', close], ['Bag', bag], ['Change class', () => nearGuild() ? chooseClass() : guild()]], { wide: true })
}

// ---------- Väska, mat och bryggning ----------
export function bag() {
  const ids = Object.keys(s.bag), alch = G.player.clsId === 'alchemist', el = open('Bag', `<p class="soft">${s.gold} gold · ${s.pots} elixirs. Raw meat can make you ill. Cook it at any fire, or make camp with T.</p>${ids.length ? '<div class="bag"></div>' : '<p>Empty. Kill something, then press E beside it to carve it.</p>'}${alch ? '<h3>Field alchemy</h3><div class="list brew"></div>' : ''}`, [['Close', close], ['Class', character]], { wide: true })
  const box = el.querySelector('.bag'); for (const id of ids) { const it = items[id], d = document.createElement('div'); d.innerHTML = `${itemIcon(it)}<div><b>${it.name} × ${have(id)}</b><small>${it.desc ?? (it.raw ? `Heals ${Math.round(it.heal * 100)} %. Raw.` : 'Sell or brew.')}</small></div>`; if (it.heal) { const b = document.createElement('button'); b.textContent = 'Eat'; b.onclick = () => { close(); eat(id) }; d.append(b) } box.append(d) }
  if (alch) list(el.querySelector('.brew'), recipes.map(r => { const ok = Object.entries(r.need).every(([k, n]) => have(k) >= n); return [`<span>${r.name}<br><small>${r.desc}</small></span><small>${Object.entries(r.need).map(([k, n]) => `${n} ${items[k].name}`).join(' + ')}</small>`, () => { for (const k in r.need) give(k, -r.need[k]); r.make(); G.audio.play('bubble'); save(); bag() }, '', !ok] }))
}
export function kitchen() {
  const raw = Object.keys(s.bag).filter(k => items[k].cook), el = open('Campfire', raw.length ? '<p>The fire spits. What goes on it?</p><div class="list"></div>' : '<p>You have nothing to cook. Animals, wolves, goblins, orcs and even dragons can be carved with E.</p>', [...(raw.length > 1 ? [['Cook everything', () => { raw.forEach(cook); kitchen() }]] : []), ['Rest until healed', () => { G.player.heal(G.player.max); G.day = (G.day + .08) % 1; close(); G.hud.tell('You doze by the fire for a while.') }], ['Leave', close]])
  if (raw.length) list(el.querySelector('.list'), raw.map(k => [`<span>${items[k].name} × ${have(k)}<br><small>${items[items[k].cook].desc}</small></span><small>${items[items[k].cook].name}</small>`, () => { cook(k); kitchen() }]))
}

// ---------- Gillet ----------
export const nearGuild = () => dist(G.npcs.mira.pos, G.player.pos) < 11
const toGuild = () => { G.travel(-1, 23.5); close() }
export function guild() {
  if (!nearGuild()) return open('Adventurers’ Guild', '<p>Travel back to Mira in Lightholm?</p>', [['Travel to the Guild', () => { toGuild(); guild() }], ['Stay here', close]])
  open('Adventurers’ Guild', `<p>“Welcome back, Kai. Quests are on the board, the stew is hot, and the crystal is still cracked. No, you cannot pay for it in slime.”</p><p class="soft">Rank ${rank()} · level ${level()} · ${s.gold} gold</p>`, [['Talk to Mira', story], ['Quest board', board], ['Smithy and trade', shop], ['Party', party], ['Change class', () => chooseClass()], ['Leave', close]], { pic: 'mira' })
}
function story() {
  const soup = ['Eat soup', () => { G.player.heal(G.player.max); close(); G.hud.tell('Warm, brown, mostly turnip. Full health.') }]
  if (!s.quest) return open('Mira', '<p>“Kai, the gauge reads 0. You get rank F and a spoon.”</p><p>The crystal cracks. On the back it says 999 999 999.</p><p>“Hide that. Three slimes have stolen a crown each from the King’s self-portrait. Can you sort it out?”</p>', [['Take the quest', () => { s.quest = 1; save(); close(); G.hud.tell('Crowned slimes roam west of town. Q unleashes your ultimate.') }], ['Later', close]], { pic: 'mira' })
  if (s.quest === 1 && s.kills >= 3) return open('Mira: Three crowns', '<p>“The King only has one head, so we are selling the other two. You are rank C now! Leon at the castle is looking for a warden rune. The Rune Wardens in Crystal Grove wear them on their chests.”</p><p>“If you see his dragon egg, say nothing to the mother.”</p>', [['Collect 50 gold', () => { close(); advance(2, 50) }]], { pic: 'mira' })
  open('Mira', `<p>${s.quest === 1 ? '“Three slimes. And wash your hands afterwards.”' : s.quest === 4 ? '“A letter came from a dragon. She wants to enrol her child in the beginners’ course.”' : s.quest === 3 ? '“An SSS dragon? Bring food. Bring friends. Bring a will.”' : '“Leon guards the gate by the castle. His armour is brighter than his future.”'}</p>`, [soup, ['Back', guild]], { pic: 'mira' })
}
export function knight() {
  const say = (t, o = [['Goodbye', close]], pic = 'leon', title = 'Sir Leon') => open(title, t, o, { pic })
  if (s.quest < 2) return say('<p>“Rank F? I only speak to C and above. Or people who sell hair balm.”</p>')
  if (s.quest === 2 && s.run) return say('<p>“My hero’s shield will not open without a rune.”</p><p>You press the rune in. Out of the shield tumbles a dragon whelp with a note. <i>On loan as mascot. Due back yesterday.</i></p><p>“Vesper is furious. Calm her down on Ash Mountain. You may have my A rank if you never speak of this.”</p>', [['Borrow his rank · 70 gold', () => { close(); advance(3, 70) }]])
  if (s.quest === 3 && s.win) return say('<p>Vesper lands in front of the castle. The whelp squeaks “Mama!” and chews on Leon’s helmet.</p><p>To save his reputation the King names you an S-rank hero. Your first royal duty is babysitting on Thursday.</p><p>Three more dragons still sleep on their mountains. They do not have children to calm them down.</p>', [['Accept 2 500 gold', () => { close(); advance(4, 2500) }]], 'vesper', 'Vesper: the reunion')
  say(`<p>${s.quest === 2 ? '“I need a rune from a Rune Warden. Try Crystal Grove, east of the castle.”' : s.quest === 3 ? '“She sleeps on Ash Mountain, to the west. Rank SSS. She watches how you dodge and she remembers. Train first. Eat well. And never, ever stand behind her.”' : '“Nobody is to know what happened to the helmet.”'}</p>`)
}
export function board() {
  const el = open('Quest board', '<p class="soft">Pick a quest to mark it on your map. Earlier deeds count. Collect rewards from Mira.</p><div class="list"></div>', [['Follow the main story', () => { s.track = null; close() }], ['Close', close]])
  list(el.querySelector('.list'), jobs.map(c => [`<span>${s.contracts[c.id] ? '✓ ' : ''}${c.title}<br><small>${c.action}</small></span><small>${s.contracts[c.id] ? 'Done' : ready(c) ? `Collect ${c.gold} gold` : `${count(c)} / ${c.n}`}</small>`, () => contract(c), s.track === c.id ? 'now' : '']))
}
export function contract(c) {
  const done = s.contracts[c.id], r = ready(c); open(c.title, `<p><b>${c.npc}:</b> ${c.text}</p><p>${c.action}, ${count(c)} of ${c.n}</p><p class="soft">${done ? 'Reward collected.' : `Reward: ${c.gold} gold and ${100 + Math.round(c.gold * .6)} XP`}</p>`, [...(done ? [] : [[r ? nearGuild() ? 'Collect reward' : 'Travel to Mira' : 'Track this quest', () => { if (r && !nearGuild()) { toGuild(); return contract(c) } if (r) { s.contracts[c.id] = true; s.gold += c.gold; G.earn(100 + Math.round(c.gold * .6)); s.track = null; G.audio.play('quest'); close(); G.hud.tell(`Quest complete · +${c.gold} gold`) } else { s.track = c.id; close() } }]]), ['Quest board', board], ['Close', close]])
}
export const talk = n => { const j = npcJob(n.name).find(c => !s.contracts[c.id]) ?? npcJob(n.name)[0]; contract(j) }
function shop() {
  const price = 60 + s.blade * 55, buy = (c, fn) => () => { if (s.gold < c) return poor(c); s.gold -= c; fn(); G.audio.play('coin'); save(); shop() }, sell = Object.keys(s.bag)
  const el = open('Smithy and trade', `<p class="soft">${s.gold} gold · ${s.pots} elixirs · weapon +${s.blade}</p><div class="list buy"></div>${sell.length ? '<h3>Sell</h3><div class="list sell"></div>' : ''}`, [['Back', guild], ['Close', close]])
  list(el.querySelector('.buy'), [['<span>Elixir<br><small>Heals 45 %. Drink with H.</small></span><small>15 gold</small>', buy(15, () => s.pots++)], [`<span>Improve your weapon<br><small>+9 % damage, whatever you fight with</small></span><small>${price} gold</small>`, buy(price, () => s.blade++), '', s.blade >= 15], ...(s.boots ? [] : [['<span>Wind Boots<br><small>Run 12 % faster</small></span><small>110 gold</small>', buy(110, () => { s.boots = true })]])])
  if (sell.length) list(el.querySelector('.sell'), sell.map(k => [`<span>${items[k].name} × ${have(k)}</span><small>${items[k].sell} gold each</small>`, () => { s.gold += items[k].sell; give(k, -1); G.audio.play('coin'); shop() }]))
}
export function party() {
  const near = nearGuild(), el = open('Party', '<p class="soft">Bring up to two companions, and a friend on the same keyboard.</p><div class="list"></div><h3>Two players, one keyboard</h3><p class="soft">Sora joins with the arrow keys. K attacks, L and O use skills, U unleashes the ultimate, I dodges.</p><div class="list co"></div>', [['Close', close], ...(near ? [] : [['Travel to the Guild', () => { toGuild(); party() }]])])
  list(el.querySelector('.list'), roster.map((r, i) => { const inn = s.team.includes(i); return [`<span>${r.name}, ${r.role}<br><small>${r.desc}</small></span><small>${inn ? 'Dismiss' : 'Recruit'}</small>`, () => { if (inn) s.team = s.team.filter(v => v !== i); else if (s.team.length < 2) s.team.push(i); else return G.hud.tell('Your party is full.'); syncTeam(); save(); party() }, inn ? 'now' : '', !near && !inn] }))
  list(el.querySelector('.co'), G.buddy ? [['<span>Send Sora home</span>', () => { toggleBuddy(); party() }]] : order.map(id => [`<span>Sora as ${classes[id].name}</span><small>${classes[id].role}</small>`, () => { toggleBuddy(id); close() }]))
}
export function map() {
  const el = open('Eldoria', '<canvas id="atlas" width="1000" height="1000"></canvas><p class="soft">Click a discovered waystone (blue) to travel. Red triangles are dragon peaks, dashed circles are enemy camps.</p>', [['Close', close]], { wide: true }), c = el.querySelector('canvas'); drawAtlas(c); document.fonts?.load('14px "RocknRoll One"').then(() => drawAtlas(c))
  c.onclick = e => { const i = gateAt(c, e); if (i < 0) return; if (G.player.calm < 4) return G.hud.tell('You cannot travel in the middle of a fight.'); const [n, x, z] = shrines[i]; G.travel(x + 1, z + 1.5); G.player.heal(G.player.max); close(); G.hud.tell(n) }
}
export function menu() {
  const el = open('Paused', `<div class="two"><p><kbd>W A S D</kbd> Move<br><kbd>Space</kbd> Jump, twice for double<br><kbd>LMB</kbd> or <kbd>F</kbd> Attack<br><kbd>RMB</kbd> or <kbd>R</kbd> Second skill<br><kbd>Z</kbd> <kbd>X</kbd> <kbd>C</kbd> Skills<br><kbd>Q</kbd> Ultimate<br><kbd>Shift</kbd> Dodge</p><p><kbd>E</kbd> Talk, carve, cook, open<br><kbd>H</kbd> Drink elixir <kbd>V</kbd> Eat<br><kbd>T</kbd> Make camp<br><kbd>I</kbd> Class <kbd>B</kbd> Bag<br><kbd>J</kbd> Quests <kbd>G</kbd> Guild<br><kbd>P</kbd> Party <kbd>M</kbd> Map<br><kbd>L</kbd> Free mouse mode</p></div>
    <label class="set">Sound<input type="range" min="0" max="1" step=".05" data-k="volume"></label><label class="set">Music<input type="range" min="0" max="1" step=".05" data-k="music"></label><label class="set">Mouse speed<input type="range" min=".001" max=".008" step=".0002" data-k="sens"></label>`,
    [['Continue', close], [`Graphics: ${s.quality}`, () => { s.quality = { high: 'medium', medium: 'low', low: 'high' }[s.quality]; G.applyQuality(); menu() }], ['Quests', board], ['Map', map], ['Start over', () => open('Start over?', '<p>This erases your saved game on this device.</p>', [['Keep playing', menu], ['Erase and restart', wipe]])]])
  el.querySelectorAll('input').forEach(i => { const k = i.dataset.k; i.value = s[k]; i.oninput = () => { s[k] = +i.value; G.audio.volume = s.volume; G.audio.music = s.music; G.audio.levels() }; i.onchange = () => { save(); G.audio.play('hit') } })
}
