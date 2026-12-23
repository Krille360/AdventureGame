/**
 * Menyer och samtal. Varje sida läggs i en historik, så att man alltid kan
 * backa ett steg. Esc stänger allt på en gång.
 */
import { G } from '../core/game.js'
import { s, save, wipe, level, rank, mastery, gearOf } from '../core/state.js'
import { weapons, armours, weaponPower, COST, LEVEL, DR, HP, SCALES, LOOK } from '../core/gear.js'
import { classes, order } from '../combat/classes.js'
import { library, knows, meets, learn, assign, basicId } from '../combat/book.js'
import { icon, itemIcon } from './icons.js'
import { drawAtlas, gateAt, view, look, zoomAt } from './atlas.js'
import { items, have, give, eat, cook, drink, recipes } from '../systems/larder.js'
import { board as notes, accepted, accept, abandon, claim, count, ready, advance, jobs } from '../systems/quests.js'
import { roster, syncTeam, sendHome, toggleBuddy, champions, duel, horseCoats } from '../systems/party.js'
import { law, outlaw } from '../systems/law.js'
import { shrines, realms, SIZE } from '../world/map.js'
import { portrait } from './portrait.js'
import { dist } from '../core/math.js'
import mira from '../assets/mira.jpg'
import leon from '../assets/leon.jpg'
import vesper from '../assets/vesper.jpg'

const $ = q => document.querySelector(q), veil = $('#veil'), sheet = $('#sheet'), pics = { mira, leon, vesper }, stack = []
export let locked = false
export const isOpen = () => !veil.hidden

/** Gör en funktion till en sida i historiken. Samma sida igen ritar om i stället för att staplas. */
const page = fn => function self(...a) { const i = stack.findIndex(e => e.self === self); if (i >= 0) stack.length = i; stack.push({ self, a }); fn(...a) }
export function back() { if (locked) return; stack.pop(); const p = stack.pop(); G.audio.play('page'); p ? p.self(...p.a) : close() }
export function close(viaEsc) { if (veil.hidden || locked) return; stack.length = 0; veil.hidden = true; sheet.className = ''; G.paused = false; save(); G.input.resume(viaEsc === true) }

/** opts: [[text, funktion, avstängd]], första är huvudvalet */
function open(title, body, opts = [], { pic, wide, must, skin = '' } = {}) {
  const keep = !veil.hidden && sheet.dataset.t === title ? sheet.scrollTop : 0
  G.paused = true; if (veil.hidden) { G.input.suspend(); G.audio.play('page') } veil.hidden = false; locked = !!must; sheet.className = `${wide ? 'wide' : ''} ${skin}`; sheet.dataset.t = title
  sheet.innerHTML = `<nav>${stack.length > 1 ? '<button class="back">← Back</button>' : '<span></span>'}${must ? '' : '<button class="x" aria-label="Close">Close <kbd>Esc</kbd></button>'}</nav>${pic ? `<div class="pic" style="background-image:url(${pics[pic]})"></div>` : ''}<h2>${title}</h2>${body}<div class="opts"></div>`
  sheet.querySelector('.back')?.addEventListener('click', back); sheet.querySelector('.x')?.addEventListener('click', () => close()); const o = sheet.querySelector('.opts')
  for (const [t, fn, off] of opts) { const b = document.createElement('button'); b.textContent = t; b.disabled = !!off; b.onclick = () => { G.audio.play('ui'); (fn ?? close)() }; o.append(b) } sheet.scrollTop = keep; return sheet
}
const list = (box, rows) => { for (const [html, fn, cls, off] of rows) { const b = document.createElement('button'); b.innerHTML = html; b.className = cls ?? ''; b.disabled = !!off; b.onclick = () => { G.audio.play('ui'); fn() }; box.append(b) } }
const poor = c => { G.audio.play('deny'); G.hud.tell(`You are ${c - s.gold} gold short.`) }
const row = (a, small, right) => `<span>${a}<br><small>${small}</small></span><small class="r">${right}</small>`
/** Den man handlar hos. Butikerna i de andra länderna har samma varor men andra namn och annat humör. */
let host = null
const local = {
  elf: { tomes: ['Starlit Scrolls', '“These are copies. The originals are still being written.”'], weapons: ['Silverleaf Arms', '“We only made one sword this century. It is a very good one.”'], armour: ['The Woven Moon', '“It weighs nothing. That is how you know it was expensive.”'], potions: ['Dewdrop Remedies', '“Sip. Do not gulp. The last one who gulped is a birch now.”'] },
  beast: { tomes: ['Spirit Stones', '“Stones remember better than paper. And goats do not eat them.”'], weapons: ['Claw & Edge', '“You have no claws? Poor thing. Here, buy some.”'], armour: ['Thick Hides', '“Everything here died of old age. Mostly.”'], potions: ['Old Roots', '“Tastes like dirt. Works like thunder.”'] },
  human: { tomes: ['Driftwood Books', '“They wash ashore. I dry them. Some pages are more of a suggestion.”'], weapons: ['The Last Anvil', '“Last smithy before the end of the world. I put that on the sign. Too long.”'], armour: ['Oilskin & Mail', '“Keeps out swords, rain and small talk.”'], potions: ['Salt & Tonic', '“If it burns, it is working. If it sings, put it back.”'] },
}
const abroad = kind => host && local[host.realm]?.[kind]
const keeperName = home => host?.realm && host.realm !== 'empire' ? host.name : home
const refused = who => open(who, '<p>“I do not serve people who are being chased by the guards. Come back when you are boring again.”</p>', [['Leave', () => close()]])

// ---------- Klassval ----------
export const chooseClass = page(first => {
  let pick = s.cls ?? 'swordsman'
  const el = open(first ? 'Who are you, Kai?' : 'Change class', `<p>${first ? 'The Guild’s crystal says zero. That only means nobody has decided yet. You begin with one honest attack. Everything else is learned, bought or practised.' : 'Elsie slides a stack of forms across the desk. “Again? Sign here.” Each class keeps its own gear, skills and practice.'}</p><div class="classes"></div><div class="info"></div>`, [[first ? 'Begin' : 'Retrain', () => { s.cls = pick; locked = false; G.player.setClass(pick); G.player.life = G.player.max; G.hud.refreshSkills(); close(); G.audio.play('learn'); G.fx.rune(G.player.pos, 2, G.player.cls.res.color, 1.2); if (first) G.hud.tell('Follow the yellow marker to the Adventure Guild. The door is open.') }]], { wide: true, must: first })
  const rowEl = el.querySelector('.classes'), info = el.querySelector('.info')
  const show = () => { const c = classes[pick]; rowEl.querySelectorAll('button').forEach(b => b.classList.toggle('sel', b.dataset.id === pick)); info.innerHTML = `<h3>${c.name}: ${c.tagline.toLowerCase()}</h3><p>${c.about}</p><p class="soft">${{ swordsman: 'Grows through better swords and armour, and through practice. Captain Hild teaches techniques.', knight: 'Grows through heavier plate and heavier hammers. Captain Hild teaches techniques.', hunter: 'Grows through better bows and steady practice. Captain Hild teaches techniques.', mage: 'Starts with one small Fireball. Magic tomes from The Inkwell Arcanum do the rest.', alchemist: 'Starts with a single acid flask. Recipes from The Inkwell Arcanum open everything else.' }[pick]}</p><div class="two">${[c.skills.lmb, ...library[pick].slice(0, 7).map(e => e.skill)].map((q, i) => `<div class="sk ${i ? 'later' : ''}">${icon(q.icon)}<div><b>${q.name}</b><p>${q.desc}</p></div></div>`).join('')}</div>` }
  for (const id of order) { const c = classes[id], b = document.createElement('button'); b.dataset.id = id; b.innerHTML = `<img alt="" src="${portrait(id)}"><div><b>${c.name}</b><small>${c.role} · ${['', 'Forgiving', 'Moderate', 'Demanding'][c.difficulty]}</small></div>`; b.onclick = () => { pick = id; G.audio.play('ui'); show() }; b.ondblclick = () => el.querySelector('.opts button').click(); rowEl.append(b) } show()
})

// ---------- Figuren: utrustning, förmågor, knappar ----------
const names = { lmb: 'LMB', rmb: 'RMB', z: 'Z', x: 'X', c: 'C', r: 'R', g: 'G', v: 'V', t: 'T', q: 'Q', dodge: 'F' }
const pips = id => { const m = mastery(id); return `<span class="pips" title="Practice ${m.l} of 10">${'<i class="on"></i>'.repeat(m.l)}${m.l < 10 ? `<i class="now" style="--k:${Math.round(m.k * 100)}%"></i>` : ''}${'<i></i>'.repeat(Math.max(0, 9 - m.l))}</span>` }
const cost = (q, c) => q.cost ? ` <b>${q.cost} ${c.res.name}.</b>` : ''
export const character = page(() => {
  const p = G.player, c = p.cls, g = gearOf(p.clsId), L = library[p.clsId], S = s.slots[p.clsId] ?? {}
  const el = open(`${c.name}, level ${level()}`, `<div class="stats"><div><small>Life</small><b>${p.max}</b></div><div><small>Power</small><b>${Math.round(p.power * 100)} %</b></div><div><small>Armour</small><b>${Math.round((1 - (1 - (c.armor ?? 0)) * (1 - DR[g.a])) * 100)} %</b></div><div><small>${weapons[p.clsId][g.w]}</small><b>Weapon ${g.w + 1}</b></div><div><small>${armours[p.clsId][g.a]}</small><b>Armour ${g.a + 1}</b></div></div>
    <h3>Skills you know</h3><p class="soft">Every hit is practice. Each level makes the skill 7 % stronger. Choose which key a skill sits on. Click the lit key again to clear it. T also holds a second ultimate.</p><div class="known"></div><h3>Still to learn</h3><div class="two later">${L.filter(e => !knows(e)).map(e => `<div class="sk">${icon(e.skill.icon)}<div><b>${e.skill.name}</b><p>${e.skill.desc} <i>${where(e)}</i></p></div></div>`).join('') || '<p>You know everything your class can teach. Now practise.</p>'}</div>`, [['Bag', bag], ['Journal', journal]], { wide: true })
  const box = el.querySelector('.known'), known = [{ id: basicId(p.clsId), skill: c.skills.lmb, fixed: 'lmb' }, ...L.filter(knows), { id: p.clsId + '.dodge', skill: p.slots.dodge, fixed: 'dodge' }]
  for (const e of known) { const d = document.createElement('div'); d.className = 'sk'; d.innerHTML = `${icon(e.skill.icon)}<div><b>${e.skill.name}</b> ${pips(e.id)}<p>${e.skill.desc}${cost(e.skill, c)}</p></div><div class="keys">${e.fixed ? `<kbd>${names[e.fixed]}</kbd>` : ''}</div>`; if (!e.fixed && e.slots.length) for (const k of e.slots) { const b = document.createElement('button'); b.textContent = names[k]; b.className = S[k] === e.id ? 'on' : ''; b.onclick = () => { G.audio.play('ui'); assign(e, k); refit(); character() }; d.querySelector('.keys').append(b) } box.append(d) }
})
const refit = () => G.refit()
const where = e => `${e.master ? e.master === 'elf' ? 'Taught by Master Erendil in Sylvanor. ' : 'Taught by Stormpaw in Thornfang. ' : ''}Level ${e.need.lv}${e.need.prac ? `, ${classes[e.cls].skills.lmb.name} practice ${e.need.prac}` : ''}, ${e.need.gold} gold.`

// ---------- Väska ----------
export const bag = page(() => {
  const ids = Object.keys(s.bag).sort((a, b) => (items[a].use ? 0 : 1) - (items[b].use ? 0 : 1)), alch = G.player.clsId === 'alchemist', el = open('Bag', `<p class="soft">${s.gold} gold. Raw meat can make you ill. Cook it at any fire, or make camp with 6.</p>${ids.length ? '<div class="bag"></div>' : '<p>Empty. Kill something, then press E beside it to carve it.</p>'}${alch ? '<h3>Field alchemy</h3><div class="list brew"></div>' : ''}`, [['Class and skills', character]], { wide: true })
  const box = el.querySelector('.bag'); for (const id of ids) { const it = items[id], d = document.createElement('div'); d.innerHTML = `${itemIcon(it)}<div><b>${it.name} × ${have(id)}</b><small>${it.desc ?? (it.raw ? `Heals ${Math.round(it.heal * 100)} %. Raw.` : 'Sell or brew.')}</small></div><div class="acts"></div>`; const A = d.querySelector('.acts'); if (it.use || it.heal) { const b = document.createElement('button'); b.textContent = it.use ? 'Drink' : 'Eat'; b.onclick = () => { close(); it.use ? drink(id) : eat(id) }; A.append(b); const q = document.createElement('div'); q.className = 'q'; for (let i = 0; i < 4; i++) { const k = document.createElement('button'); k.textContent = i + 1; k.title = `Put on key ${i + 1}`; k.className = s.quick[i] === id ? 'on' : ''; k.onclick = () => { G.audio.play('ui'); s.quick = s.quick.map((v, j) => j === i ? id : v === id ? null : v); save(); bag() }; q.append(k) } A.append(q) } box.append(d) }
  if (alch) list(el.querySelector('.brew'), recipes.map(r => { const ok = Object.entries(r.need).every(([k, n]) => have(k) >= n); return [row(r.name, r.desc, Object.entries(r.need).map(([k, n]) => `${n} ${items[k].name}`).join(' + ')), () => { for (const k in r.need) give(k, -r.need[k]); r.make(); G.audio.play('bubble'); save(); bag() }, '', !ok] }))
})
export const kitchen = page(() => {
  const raw = Object.keys(s.bag).filter(k => items[k].cook), el = open('Campfire', raw.length ? '<p>The fire spits. What goes on it?</p><div class="list"></div>' : '<p>You have nothing to cook. Animals, wolves, goblins, orcs and even dragons can be carved with E.</p>', [...(raw.length > 1 ? [['Cook everything', () => { raw.forEach(cook); kitchen() }]] : []), ['Rest until healed', () => { G.player.heal(G.player.max); G.day = (G.day + .08) % 1; close(); G.hud.tell('You doze by the fire for a while.') }]])
  if (raw.length) list(el.querySelector('.list'), raw.map(k => [row(`${items[k].name} × ${have(k)}`, items[items[k].cook].desc, items[items[k].cook].name), () => { cook(k); kitchen() }]))
})

// ---------- Gillet ----------
export const nearGuild = () => dist(G.npcs.mira.pos, G.player.pos) < 16
/** Anslagstavlan: lappar på en vägg, inte ett samtal. */
export const questBoard = page(() => {
  const L = notes(), el = open('Quest Board', `<p class="soft">Take down a note to accept it. You carry ${s.accepted.length} of 5. Hand in finished quests to Elsie at the desk.</p><div class="cork"></div>`, [], { wide: true, skin: 'board' }), box = el.querySelector('.cork')
  L.forEach((c, i) => { const b = document.createElement('button'); b.className = c.bounty ? 'note hunt' : 'note'; b.style.setProperty('--r', ((i * 37) % 7 - 3) * .55 + 'deg'); b.innerHTML = `<b>${c.title}</b><span>${c.action}, ${c.n}</span><em class="${c.rank.length > 1 ? 'sss' : ''}">${c.rank}</em><i>${c.gold} gold</i>`; b.onclick = () => { G.audio.play('page'); quest(c) }; box.append(b) }); if (!L.length) box.innerHTML = '<p>The board is empty. Eldoria is, briefly, at peace.</p>'
})
const quest = page(c => {
  const on = s.accepted.includes(c.id), r = ready(c); open(c.title, `<p class="rankline"><em class="${c.rank.length > 1 ? 'sss' : ''}">${c.rank}</em> ${c.action}, ${on ? `${count(c)} of ` : ''}${c.n}</p><p><b>${c.npc}:</b> ${c.text}</p><p class="soft">Reward: ${c.gold} gold and ${80 + Math.round(c.gold * .5)} XP${on && r ? '. Finished! Hand it in to Elsie at the Guild.' : ''}</p>`,
    on ? [['Track on the map', () => { s.track = c.id; close() }], ['Abandon', () => { abandon(c); back() }]] : [['Take the note', () => { if (!accept(c)) return G.hud.tell('You can carry five quests. Finish or abandon one first.'); G.audio.play('quest'); G.hud.tell(`Accepted: ${c.title}`); back() }]])
})
export const journal = page(() => {
  const el = open('Journal', `<p class="soft">Quests are taken from the board inside the Adventure Guild in Lightholm.</p><div class="list"></div>`, [['Class and skills', character], ['Map', map]])
  list(el.querySelector('.list'), [[row('Main story', 'Follow Mira and Sir Leon', `Rank ${rank()}`), () => { s.track = null; close() }, s.track == null ? 'now' : ''], ...accepted().map(c => [row(c.title, c.action, ready(c) ? 'Finished' : `${count(c)} / ${c.n}`), () => quest(c), s.track === c.id ? 'now' : ''])])
})
export const reception = page(() => {
  if (outlaw()) return refused('Elsie'); const R = accepted().filter(ready), el = open('Elsie, Receptionist', `<p>${R.length ? '“You are back! And finished! Let me find the good stamp.”' : s.done ? '“Welcome back, Kai. Quests are on the board, on your left. The soup is hot. I would not call it good.”' : '“Welcome to the Adventure Guild! You must be the zero. Quests hang on the board to your left. Bring them to me when they are done.”'}</p><p class="soft">${s.gold} gold · ${s.done} quests completed · rank ${rank()}</p><div class="list"></div>`, [['Party', party], ['Change class', () => chooseClass()], ['How does this work?', help]])
  list(el.querySelector('.list'), R.map(c => [row(c.title, `${c.npc} is pleased`, `Collect ${c.gold} gold`), () => { const xp = claim(c); G.hud.tell(`+${c.gold} gold, +${xp} XP`); reception() }]))
})
const help = page(() => open('How the Guild works', '<p>“The short version? Take a note from the board. Do the thing. Come back alive.”</p><p>“You will want <b>better gear</b> from Ironheart Arms and Plate & Thread, <b>potions</b> from The Bubbling Cauldron, and <b>skills</b>: mages and alchemists buy tomes at The Inkwell Arcanum, everyone who swings or shoots learns from Captain Hild at the Training Yard.”</p><p>“Practice counts. Use a skill and it improves. The dummies are free, but they only teach you the basics.”</p><p>“And please do not hit people inside the walls. The guards have no sense of humour. If you must, there is an arena.”</p>'))
export const story = page(() => {
  if (outlaw()) return refused('Mira'); const soup = ['Eat soup', () => { G.player.heal(G.player.max); close(); G.hud.tell('Warm, brown, mostly turnip. Full health.') }]
  if (!s.quest) return open('Mira, Guildmaster', '<p>“Kai, the gauge reads 0. You get rank F and a spoon.”</p><p>The crystal cracks. On the back it says 999 999 999.</p><p>“Hide that. Three slimes have stolen a crown each from the King’s self-portrait. Can you sort it out?”</p>', [['Take the quest', () => { s.quest = 1; s.kills = 0; s.track = null; save(); close(); G.hud.tell('Crowned slimes roam outside the city gates.') }], ['Later', () => close()]], { pic: 'mira' })
  if (s.quest === 1 && s.kills >= 3) return open('Mira: Three crowns', '<p>“The King only has one head, so we are selling the other two. You are rank C now! Leon at the castle is looking for a warden rune. The Rune Wardens in Crystal Grove, east of the walls, wear them on their chests.”</p><p>“If you see his dragon egg, say nothing to the mother.”</p>', [['Collect 50 gold', () => { close(); advance(2, 50) }]], { pic: 'mira' })
  open('Mira, Guildmaster', `<p>${s.quest === 1 ? '“Three slimes. And wash your hands afterwards.”' : s.quest === 4 ? '“A letter came from a dragon. She wants to enrol her child in the beginners’ course.”' : s.quest === 3 ? '“An SSS dragon? Bring food. Bring friends. Bring a will.”' : '“Leon guards the gate by the castle. His armour is brighter than his future.”'}</p>`, [soup], { pic: 'mira' })
})
export const knight = page(() => {
  const say = (t, o = [], pic = 'leon', title = 'Sir Leon') => open(title, t, o, { pic }); if (outlaw()) return say('<p>“You? A wanted criminal? I am not even angry. I am loud. GUARDS!”</p>')
  if (s.quest < 2) return say('<p>“Rank F? I only speak to C and above. Or people who sell hair balm.”</p>')
  if (s.quest === 2 && s.run) return say('<p>“My hero’s shield will not open without a rune.”</p><p>You press the rune in. Out of the shield tumbles a dragon whelp with a note. <i>On loan as mascot. Due back yesterday.</i></p><p>“Vesper is furious. Calm her down on Ash Mountain. You may have my A rank if you never speak of this.”</p>', [['Borrow his rank · 70 gold', () => { close(); advance(3, 70) }]])
  if (s.quest === 3 && s.win) return say('<p>Vesper lands in front of the castle. The whelp squeaks “Mama!” and chews on Leon’s helmet.</p><p>To save his reputation the King names you an S-rank hero. Your first royal duty is babysitting on Thursday.</p><p>Three more dragons still sleep on their mountains. They do not have children to calm them down.</p>', [['Accept 2 500 gold', () => { close(); advance(4, 2500) }]], 'vesper', 'Vesper: the reunion')
  say(`<p>${s.quest === 2 ? '“I need a rune from a Rune Warden. Try Crystal Grove, east of the city.”' : s.quest === 3 ? '“She sleeps on Ash Mountain, out past the west gate. Rank SSS. She watches how you dodge and she remembers. Train first. Eat well. And never, ever stand behind her.”' : '“Nobody is to know what happened to the helmet.”'}</p>`)
})
const small = { Nell: 'The orcs here are very punctual. It is almost flattering.', Tova: 'If you crouch and hum, the deer come closer. The boars do too. Do not hum at boars.', Gorm: 'Venison wants salt. Goblin wants forgiveness.', Aya: 'The waystones hum at night. In harmony, if you wait.', Rin: 'Four in the morning. Every morning. That dragon has lungs.', 'Skipper Jo': 'I had a boat. The lake ate it. We are still on speaking terms.', Fern: 'Do not step on the mushrooms. They are listening.', Amberlyn: 'Best cider on the coast. Only cider on the coast.' }
const elders = { empire: ['We pay our taxes. We would like something for them one day.', 'The road is safe until the big stone. After the big stone it is a road.', 'You are the first new face since the goat.', 'Capital folk! Is it true they have doors that open by themselves?'], elf: ['Sit. The tea will be ready in the autumn.', 'The forest noticed you before you noticed the forest.', 'My granddaughter is only ninety. Do not let her drive the swan.'], beast: ['You may sleep by the fire. Do not sleep in the fire. We have had to explain this.', 'Bring meat, get stories.', 'The plain is wide and the orcs are few. We are working on fewer.'], human: ['Mind the edge.', 'On a clear night you can see nothing at all. It is lovely.'] }
const court = {
  elf: ['“A human. On foot. And you walked all this way to say hello? How disarming. Sit. No, not on that. It is a poem.”', '“You may tell your King that Elowyn has received his greeting, and will reply within the century.”'],
  beast: ['“HA! The Empire sends a cub! Good. A cub bites when it is scared. An envoy only talks.”', '“Eat with us, small one. Then we are friends. Then you may ask for things.”'],
  human: ['“A visitor! An actual visitor! Fetch the good chair! We have a chair!”', '“Welcome to Lastlight. That is the lighthouse, this is the well, and I am the King. That concludes the tour.”'],
}
const quests = j => { const on = s.accepted.includes(j.id); return on ? ready(j) ? [[`Collect ${j.gold} gold`, () => { const xp = claim(j); close(); G.hud.tell(`+${j.gold} gold, +${xp} XP`) }]] : [['Look at the quest', () => quest(j)]] : level() + 4 >= j.lv ? [[`Take the quest: ${j.title}`, () => { if (!accept(j)) return G.hud.tell('You can carry five quests. Finish or abandon one first.'); G.audio.play('quest'); close(); G.hud.tell(`Accepted: ${j.title}`) }]] : [] }
/** Audiens hos en främmande härskare. Första mötet belönas. */
const audience = n => {
  const id = n.ruler, first = !s.met.includes(id), j = jobs.find(c => c.npc === n.name && !s.contracts[c.id]); if (outlaw()) return refused(n.name)
  if (first) { s.met.push(id); s.gold += 250; G.earn(300); G.audio.play('quest'); save() }
  open(`${n.name}, ${n.title}`, `${court[id].map(t => `<p>${t}</p>`).join('')}${first ? '<p class="soft">You are now known at court. A purse of 250 gold is pressed into your hand.</p>' : ''}${j ? `<p>${j.text}</p>` : '<p>“You have done enough for one legend. Rest.”</p>'}`, j ? quests(j) : [])
}
export const talk = page(n => { if (n.ruler) return audience(n); if (n.elder) return elder(n); const j = jobs.find(c => c.npc === n.name && !s.contracts[c.id]), on = j && s.accepted.includes(j.id); open(n.name, `<p>“${small[n.name] ?? 'Hello, traveller.'}”</p>${j ? `<p class="soft">${on ? `You carry a note from ${n.name}: ${j.title}, ${count(j)} of ${j.n}.` : `${n.name} has a note up on the Guild’s quest board: ${j.title}.`}</p>` : ''}`, on ? [['Look at the quest', () => quest(j)]] : []) })
const elder = n => { const j = jobs.find(c => c.npc === n.name && !s.contracts[c.id]), L = elders[n.elder]; open(`${n.name}, ${n.title}`, `<p>“${L[n.name.length % L.length]}”</p>${j ? `<p>${j.text}</p>` : ''}`, [...j ? quests(j) : [], ['Rest by the fire', () => { G.player.heal(G.player.max); close(); G.hud.tell('You sit down for a while. Full health.') }]]) }

// ---------- Butiker ----------
const wallet = () => `<p class="soft">You have ${s.gold} gold.</p>`
const buy = (c, fn, again) => () => { if (s.gold < c) return poor(c); s.gold -= c; G.audio.play('coin'); fn(); save(); again() }
const potions = page(() => {
  if (outlaw()) return refused(keeperName('Juniper')); const L = Object.entries(items).filter(([, it]) => it.price), el = open(abroad('potions')?.[0] ?? 'The Bubbling Cauldron', `<p>${abroad('potions')?.[1] ?? '“Red is for bleeding, blue is for thinking. If it is moving, that is normal.”'}</p>${wallet()}<div class="bag shop"></div>`, [['Sell things', sell]], { wide: true }), box = el.querySelector('.bag')
  for (const [id, it] of L) { const off = (it.lv ?? 1) > level(), d = document.createElement('div'); d.innerHTML = `${itemIcon(it)}<div><b>${it.name}</b><small>${off ? `From level ${it.lv}` : it.desc}${have(id) ? ` You carry ${have(id)}.` : ''}</small></div><div class="acts"></div>`; for (const n of off ? [] : [1, 5]) { const b = document.createElement('button'); b.textContent = n > 1 ? `5 for ${it.price * 5}` : `${it.price} gold`; b.onclick = buy(it.price * n, () => { give(id, n); if (!s.quick.includes(id) && it.use && s.quick.includes(null)) s.quick[s.quick.indexOf(null)] = id }, potions); d.querySelector('.acts').append(b) } box.append(d) }
})
const sell = page(() => { const ids = Object.keys(s.bag).filter(k => items[k].sell), el = open('Sell', `${wallet()}<div class="list"></div>`); list(el.querySelector('.list'), ids.map(k => [row(`${items[k].name} × ${have(k)}`, 'Sell one', `${items[k].sell} gold`), () => { s.gold += items[k].sell; give(k, -1); G.audio.play('coin'); sell() }])); if (!ids.length) el.querySelector('.list').innerHTML = '<p>Your bag holds nothing anyone would pay for.</p>' })

/** Tomes för magiker och alkemister, tekniker för övriga. Samma krav, olika lärare. */
const school = (who, title, intro, mine, teaches = e => !e.master || knows(e)) => {
  const cls = G.player.clsId, c = classes[cls], L = library[cls].filter(teaches), m = mastery(basicId(cls)).l, el = open(title, `<p>${intro}</p>${wallet()}${mine ? `<p class="soft">Your ${c.skills.lmb.name} is at practice level ${m} of 10.</p><div class="two learn"></div>` : ''}`, mine ? [['Class and skills', character]] : [], { wide: mine }); if (!mine) return
  const box = el.querySelector('.learn'); for (const e of L) { const k = knows(e), ok = meets(e), d = document.createElement('div'); d.className = `sk ${k ? 'have' : ok ? '' : 'later'}`; d.innerHTML = `${icon(e.skill.icon)}<div><b>${e.skill.name}</b>${e.skill.ult ? ' <i>Ultimate</i>' : ''}<p>${e.skill.desc}${cost(e.skill, c)}</p><p class="soft">${k ? 'Learned' : ok ? '' : where(e)}</p></div>`; if (!k && ok) { const b = document.createElement('button'); b.textContent = `${who === 'tomes' ? 'Buy tome' : 'Train'} · ${e.need.gold}`; b.onclick = () => { if (s.gold < e.need.gold) return poor(e.need.gold); s.gold -= e.need.gold; const key = learn(e); refit(); G.audio.play('learn'); close(); const p = G.player; p.act(who === 'tomes' ? 'inspect' : 'roar', { lock: .8, walk: 0 }); G.fx.rune(p.pos, 2.2, c.res.color, 1.6, cls === 'alchemist' ? 'alchemy' : 'magic'); G.fx.pillar(p.pos, 1, 5, c.res.color, .9); G.hud.tell(`You learned ${e.skill.name}${key ? `, on ${names[key]}` : ''}.`) }; d.append(b) } box.append(d) }
}
const tomes = page(() => { if (outlaw()) return refused(keeperName('Professor Quill')); const mine = ['mage', 'alchemist'].includes(G.player.clsId); school('tomes', abroad('tomes')?.[0] ?? 'The Inkwell Arcanum', abroad('tomes') ? mine ? abroad('tomes')[1] : '“Nothing here for people who swing things. Captain Hild in Lightholm teaches your kind.”' : mine ? '“Every tome teaches one thing, once. Read it aloud, away from curtains.”' : '“For you? These are books, dear. The people who hit things learn from Captain Hild, in the Training Yard by the south gate.”', mine) })
const trainer = page(() => { if (outlaw()) return refused('Captain Hild'); const mine = !['mage', 'alchemist'].includes(G.player.clsId); school('trainer', 'Captain Hild', mine ? '“Talent is what lazy people call practice. Show me you can do the basics, and I will show you something better.”' : '“You hold that like a book. Go and see Quill at The Inkwell Arcanum. But you may hit the dummies.”', mine) })

const smithy = (kind, title, line, who) => () => {
  if (outlaw()) return refused(keeperName(who)); const cls = G.player.clsId, g = gearOf(cls), k = kind === 'w' ? 'w' : 'a', N = (kind === 'w' ? weapons : armours)[cls], trade = abroad(kind === 'w' ? 'weapons' : 'armour'), el = open(trade?.[0] ?? title, `<p>${trade?.[1] ?? line}</p>${wallet()}<div class="list gear"></div>`, [['Sell things', sell]], { wide: true })
  list(el.querySelector('.gear'), N.map((n, i) => { const own = i === g[k], old = i < g[k], next = i > g[k], lv = LEVEL[i] > level(), sc = SCALES[i] && have('scale') < SCALES[i], stat = kind === 'w' ? `${Math.round(weaponPower(cls, i) * 100)} % damage` : `${Math.round(DR[i] * 100)} % less damage taken, +${HP[i]} life`; return [`<i class="sw" style="background:${LOOK[i].metal};border-color:${LOOK[i].gem}"></i>${row(n, stat, own ? 'Equipped' : old ? 'Outgrown' : lv ? `Level ${LEVEL[i]}` : `${COST[i]} gold${SCALES[i] ? `, ${SCALES[i]} Dragon Scales` : ''}`)}`, buy(COST[i], () => { if (SCALES[i]) give('scale', -SCALES[i]); g[k] = i; const p = G.player, f = p.life / p.max; p.setClass(cls); p.life = Math.round(p.max * f); G.hud.refreshSkills(); G.audio.play('equip'); G.hud.tell(`${n} equipped.`) }, page_[kind]), own ? 'now' : '', !next || lv || sc] }))
}
const page_ = { w: page(smithy('w', 'Ironheart Arms', '“A sword is a promise. This one is mostly a promise to come back and buy a better one.”', 'Hakon')), a: page(smithy('a', 'Plate & Thread', '“Darling, you are dressed for a funeral. Let us make sure it is not yours.”', 'Madame Plume')) }
const inn = page(() => { if (outlaw()) return refused('Old Tam'); open('The Sleeping Griffin', `<p>“Bed, stew or gossip? The stew is the risky one.”</p>${wallet()}`, [['Sleep till morning · 10 gold', () => { if (s.gold < 10) return poor(10); s.gold -= 10; G.day = .02; G.player.heal(G.player.max); G.player.buffs.fed = 120; close(); G.hud.nap(); G.hud.tell('You slept like a griffin. Full health, and well fed.') }], ['Griffin stew · 25 gold', buy(25, () => { G.player.heal(G.player.max); G.player.buffs.fed = 180; G.player.buffs.wolf = 180; G.hud.tell('Hearty. Slow healing and 15 % more damage for three minutes.') }, () => close())], ['Gossip', gossip]]) })
const gossip = page(() => { const L = ['Dragons watch your feet. If you always roll left, they breathe left.', 'Fire on acid goes boom. Ask any alchemist with eyebrows. If you find one.', 'Lights in the ruins off the old roads. Somebody ought to look. Not me.', 'Hild once parried a cart.', 'The Undefeated is not a title. It is her name. Her parents were confident.', 'An orc general blows his horn when he is scared. Do not tell him I said so.', 'A Phoenix Tear in your pocket is worth ten in your will.']; open('Gossip', `<p>Old Tam leans in. “${L[Math.floor(Math.random() * L.length)]}”</p>`, [['Another one', () => gossip()]]) })
const stable = page(() => {
  if (outlaw()) return refused('Fenna'); const el = open('Hoof & Halter', `<p>“They are all good horses. Some of them are also good people.”</p>${wallet()}<p class="soft">Call your horse with Y anywhere outdoors.</p><div class="list"></div>`)
  list(el.querySelector('.list'), horseCoats.map(h => { const own = s.horses.includes(h.id); return [`<i class="sw" style="background:${h.coat}"></i>${row(h.name, h.desc, own ? s.horse === h.id ? 'Your horse' : 'Ride this one' : `${h.price} gold`)}`, () => { if (own) { s.horse = h.id; save(); return stable() } if (s.gold < h.price) return poor(h.price); s.gold -= h.price; s.horses.push(h.id); s.horse = h.id; G.audio.play('coin'); G.audio.play('neigh'); save(); stable() }, s.horse === h.id ? 'now' : ''] }))
})
const arena = page(() => {
  const el = open('The Arena', '<p>“No killing, no biting, no refunds. Beat them in order. The crowd likes a story.”</p><p class="soft">Losing here costs nothing. Hits inside the ring are not a crime, so it is also the place to settle things with a friend.</p><div class="list"></div>')
  list(el.querySelector('.list'), champions.map((c, i) => [row(c.name, `${classes[c.cls].name}, level ${c.lv}`, i < s.arena ? `Beaten · rematch for ${Math.round(c.prize * .3)}` : i === s.arena ? `Prize ${c.prize} gold` : 'Beat the others first'), () => { close(); duel(i) }, i === s.arena ? 'now' : '', i > s.arena || !!G.duel]))
})
/** Mästarna i andra länder lär ut var sin konst per klass. */
const master = page(() => {
  const elf = host?.realm === 'elf', who = host?.name ?? 'Master', cls = G.player.clsId, mine = library[cls].some(e => e.master === host?.realm); if (outlaw()) return refused(who)
  school('trainer', who, elf ? mine ? '“You have come a long way to stand very still. Good. That is the first lesson. There is only one more.”' : '“Our arts are of the bow, the staff and the root. Yours is a louder road. Stormpaw in Thornfang walks it.”' : mine ? '“You fight like a house cat. I can make you fight like a cat.”' : '“You are a thinking one. Go to Master Erendil in Sylvanor. Tell him he still owes me a fish.”', mine, e => e.master === host?.realm)
})
export const shop = (id, k) => { host = k ?? null; ({ reception, tomes, potions, weapons: page_.w, armour: page_.a, inn, stable, trainer, arena, master })[id]() }
export const guard = page(() => open(realms[law.here].guard, law.owed() ? `<p>“You owe ${law.here === 'empire' ? 'the city' : realms[law.here].short} ${law.owed()} gold for disturbing the peace. Pay, or we settle it the loud way.”</p>${wallet()}` : '<p>“All quiet. Keep it that way.”</p>', law.owed() ? [[`Pay ${law.owed()} gold`, () => { if (law.pay()) { G.audio.play('coin'); close(); G.hud.tell('Your name is clean again.') } else poor(law.owed()) }]] : []))

// ---------- Grupp, karta, meny ----------
export const party = page(() => {
  const near = nearGuild(), el = open('Party', `<p class="soft">Bring up to two companions. They run, or ride, on their own legs, so do not leave them behind. Hit them often enough and they will hit back.</p><div class="list"></div><h3>Two players, one keyboard</h3><p class="soft">Sora joins with the arrow keys. K attacks, L and O use skills, U is the ultimate, I dodges. The screen splits when you walk apart. Friendly fire is ${s.pvp ? 'on' : 'off'}.</p><div class="list co"></div>`, [[`Friendly fire: ${s.pvp ? 'on' : 'off'}`, () => { s.pvp = !s.pvp; save(); party() }]])
  list(el.querySelector('.list'), roster.map((r, i) => { const inn = s.team.includes(i), angry = s.grudge?.[i]; return [row(`${r.name}, ${r.role}`, angry ? '“I am not talking to you.”' : r.desc, inn ? 'Dismiss' : angry ? 'Apologise · 120 gold' : near ? 'Recruit' : 'At the Guild'), () => { if (inn) { const f = G.fighters.find(f => f.mate === i); f ? sendHome(f) : (s.team = s.team.filter(v => v !== i)) } else if (angry) { if (s.gold < 120) return poor(120); s.gold -= 120; delete s.grudge[i]; G.hud.tell(`${r.name} accepts the apology. And the cake.`) } else if (s.team.length < 2) s.team.push(i); else return G.hud.tell('Your party is full.'); syncTeam(); save(); party() }, inn ? 'now' : '', !near && !inn] }))
  list(el.querySelector('.co'), G.buddy ? [['<span>Send Sora home</span>', () => { toggleBuddy(); party() }]] : order.map(id => [`<span>Sora as ${classes[id].name}</span><small class="r">${classes[id].role}</small>`, () => { toggleBuddy(id); close() }]))
})
export const map = page(() => {
  const me = G.player.pos, el = open('The Known World', '<div class="chart"><canvas id="atlas" width="1200" height="1200"></canvas><div class="zoom"><button data-z="1.5" aria-label="Zoom in">+</button><button data-z=".667" aria-label="Zoom out">−</button><button data-z="0" aria-label="Show my position">◎</button></div></div><p class="soft">Scroll to zoom, drag to move. Click a discovered waystone (blue) to travel, companions beside you come along. Thick lines are national borders, stars are capitals, red triangles are dragon peaks and dashed circles are enemy camps.</p>', [['Journal', journal]], { wide: true }), c = el.querySelector('canvas')
  look(view.x, view.z); drawAtlas(c); let drag = null, moved = 0
  const redrawSoon = () => { if (!c.wait) { c.wait = requestAnimationFrame(() => { c.wait = 0; drawAtlas(c) }) } }
  c.onwheel = e => { e.preventDefault(); zoomAt(c, e, e.deltaY < 0 ? 1.25 : .8); redrawSoon() }
  c.onpointerdown = e => { drag = [e.clientX, e.clientY]; moved = 0; c.setPointerCapture(e.pointerId) }
  c.onpointermove = e => { if (!drag) return; const k = SIZE / view.zoom / c.getBoundingClientRect().width, dx = e.clientX - drag[0], dz = e.clientY - drag[1]; moved += Math.abs(dx) + Math.abs(dz); drag = [e.clientX, e.clientY]; look(view.x - dx * k, view.z - dz * k); redrawSoon() }
  c.onpointerup = e => { drag = null; if (moved > 6) return; const i = gateAt(c, e); if (i < 0) return; if (G.player.calm < 4 || outlaw()) return G.hud.tell('You cannot travel in the middle of a fight.'); const [n, x, z] = shrines[i]; close(); G.travel(x + 1, z + 1.5); G.hud.tell(n) }
  el.querySelectorAll('.zoom button').forEach(b => { b.onclick = () => { const f = +b.dataset.z; f ? look(view.x, view.z, view.zoom * f) : look(me.x, me.z, Math.max(3.4, view.zoom)); drawAtlas(c) } })
})
export const menu = page(() => {
  const el = open('Paused', `<div class="two"><p><kbd>W A S D</kbd> Move<br><kbd>Space</kbd> Jump, twice for a flip<br><kbd>Shift</kbd> Sprint, or gallop<br><kbd>F</kbd> Dodge<br><kbd>LMB</kbd> Attack <kbd>RMB</kbd> Second skill<br><kbd>Z</kbd> <kbd>X</kbd> <kbd>C</kbd> <kbd>R</kbd> <kbd>G</kbd> <kbd>V</kbd> <kbd>T</kbd> Skills<br><kbd>Q</kbd> Ultimate</p><p><kbd>E</kbd> Talk, read, carve, open<br><kbd>Y</kbd> Call or leave your horse<br><kbd>1</kbd> – <kbd>4</kbd> Potions <kbd>5</kbd> Eat <kbd>6</kbd> Make camp<br><kbd>I</kbd> Class and skills <kbd>B</kbd> Bag<br><kbd>J</kbd> Journal <kbd>P</kbd> Party <kbd>M</kbd> Map<br><kbd>N</kbd> Friendly fire <kbd>L</kbd> Free mouse<br><kbd>Backspace</kbd> Back one page <kbd>Esc</kbd> Close</p></div>
    <label class="set">Sound<input type="range" min="0" max="1" step=".05" data-k="volume"></label><label class="set">Music<input type="range" min="0" max="1" step=".05" data-k="music"></label><label class="set">Mouse speed<input type="range" min=".001" max=".008" step=".0002" data-k="sens"></label>`,
    [['Continue', () => close()], ['Class and skills', character], ['Bag', bag], ['Journal', journal], ['Party', party], ['Map', map], [`Graphics: ${s.quality}`, () => { s.quality = { high: 'medium', medium: 'low', low: 'high' }[s.quality]; G.applyQuality(); menu() }], ['Start over', restart]])
  el.querySelectorAll('input').forEach(i => { const k = i.dataset.k; i.value = s[k]; i.oninput = () => { s[k] = +i.value; G.audio.volume = s.volume; G.audio.music = s.music; G.audio.levels() }; i.onchange = () => { save(); G.audio.play('hit') } })
})
const restart = page(() => open('Start over?', '<p>This erases your saved game on this device.</p>', [['Keep playing', back], ['Erase and restart', wipe]]))
