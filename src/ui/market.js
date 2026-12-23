/** Handel, hantverk, läger, kristallen och hjältens gravskrift. */
import { G } from '../core/game.js'
import { s, save, level, xpFor, rank, gearOf, craft } from '../core/state.js'
import { page, open, list, row, wallet, money, buy, poor, refused, close, unlock } from './sheet.js'
import { icon, itemIcon } from './icons.js'
import { items, isPotion } from '../systems/goods.js'
import { have, eat, drink } from '../systems/larder.js'
import { store, stockOf, buyPrice, sellPrice, takes, sellTo, buyFrom, purse } from '../systems/trade.js'
import { BREWS, brew, forge, forgeNeed, forgeLevel, enough, skillFor, wear, tiers } from '../systems/craft.js'
import { TOOLS, RODS, NEEDS, can, buildFire, buildTent, feedFire, strike, sleep, skinMax } from '../systems/wilds.js'
import { classes, order } from '../combat/classes.js'
import { weapons, armours, LEVEL } from '../core/gear.js'
import { RANKS, HUE, POWER, giftOf } from '../systems/gifts.js'
import { library } from '../combat/book.js'
import { outlaw } from '../systems/law.js'
import { figure } from './portrait.js'
import { FURNITURE, mine, rent, leave, roomIn, shelved, charm, priceOf, shelve, unshelve, carry, sellBack } from '../systems/premises.js'
import { UMBRELLAS, art } from '../systems/umbrella.js'
import { seatOf } from '../world/map.js'
import { depths } from '../world/depths.js'

const button = (t, fn, off, cls = '') => { const b = document.createElement('button'); b.textContent = t; b.disabled = !!off; b.className = cls; b.onclick = fn; return b }
const card = (box, id, text, acts, note = '') => { const d = document.createElement('div'), it = items[id]; d.innerHTML = `${itemIcon(it)}<div><b>${it.name}${note}</b><small>${text}</small></div><div class="acts"></div>`; d.querySelector('.acts').append(...acts); box.append(d); return d }

// ---------- Köp och sälj ----------
/** En disk med eget lager och egen kassa. intro = vad personen säger. */
export const trade = page((kind, title, intro, side = 'buy') => {
  if (outlaw()) return refused(title); const S = store(kind), again = v => trade(kind, title, intro, v), stock = kind === 'guild' ? [] : stockOf(kind), mine = Object.keys(s.bag).filter(k => items[k]?.sell && takes(kind, k)).sort((a, b) => items[b].sell - items[a].sell); if (kind === 'guild') side = 'sell'
  const el = open(title, `<p>${intro}</p><p class="soft">You have ${money(s.gold)} gold. The till holds <b>${money(purse(kind))}</b> gold${kind === 'guild' ? ', and the Guild earns it back by selling on to the shops in town' : ''}.</p>${kind === 'guild' ? '' : '<div class="tabs small"></div>'}<div class="bag shop"></div>`, [], { wide: true }), box = el.querySelector('.bag'), T = el.querySelector('.tabs')
  T?.append(button('Buy', () => again('buy'), false, side === 'buy' ? 'on' : ''), button('Sell', () => again('sell'), false, side === 'sell' ? 'on' : ''))
  if (side === 'buy') { if (!stock.length) box.innerHTML = '<p>The shelves are empty. The suppliers are slow. Perhaps you know somebody faster.</p>'
    for (const [id, n] of stock) { const it = items[id], c = buyPrice(kind, id), low = (it.lv ?? 1) > level(); const got = k => () => { if (s.gold < c) return poor(c); const q = buyFrom(kind, id, k); if (q && it.use && !s.quick.includes(id) && s.quick.includes(null)) s.quick[s.quick.indexOf(null)] = id; again('buy') }; card(box, id, `${low ? `From level ${it.lv}.` : it.desc ?? ''}${have(id) ? ` You carry ${have(id)}.` : ''}`, [button(`${money(c)} gold`, got(1), low), ...n > 4 ? [button('Buy 5', got(5), low)] : []], ` <i class="qty">${n} left</i>`) } }
  else { if (!mine.length) box.innerHTML = '<p>Your bag holds nothing they would pay for.</p>'
    for (const id of mine) { const n = have(id), c = sellPrice(kind, id), sell = k => () => { const r = sellTo(kind, id, k); if (!r.sold) G.hud.tell('They cannot afford it right now. Come back when the till has filled up.'); else if (r.sold < k) G.hud.tell(`They could only pay for ${r.sold}.`); again('sell') }; card(box, id, `${n} in your bag. They have ${S.stock[id] ?? 0} already.`, [button(`Sell 1 · ${money(c)}`, sell(1), S.gold < c), ...n > 1 ? [button(`Sell ${n}`, sell(n), S.gold < c)] : []]) } }
})
export const tools = page((rods = false) => {
  const el = open('Tools', `<p>“Steel for people who work. An axe never asked anybody how they feel.”</p>${wallet()}<div class="list"></div>${rods ? '<h3>Fishing rods</h3><div class="list r"></div>' : ''}`, [], { wide: true })
  list(el.querySelector('.list'), Object.entries(TOOLS).map(([id, t]) => { const own = id === 'waterskin' ? s.skins >= 4 : s.tools[id]; return [row(t.name, t.desc, own ? 'You have it' : `${t.price} gold`), buy(t.price, () => { if (id === 'waterskin') { s.skins++; s.skin = Math.min(s.skin + 3, skinMax()) } else s.tools[id] = true; G.audio.play('equip'); G.hud.tell(`${t.name} bought.`) }, () => tools(rods)), own ? 'now' : '', own] })); if (rods) rack(el.querySelector('.r'), () => tools(true))
})
const rack = (box, again) => list(box, RODS.map((r, i) => { const own = s.rod === i, old = s.rod != null && i < s.rod; return [`<i class="sw" style="background:${r.color}"></i>${row(r.name, r.desc, own ? 'In your pack' : old ? 'Outgrown' : `${money(r.price)} gold`)}`, buy(r.price, () => { s.rod = i; G.audio.play('equip'); G.hud.tell(`${r.name} is yours. Stand by the water and press O.`) }, again), own ? 'now' : '', own || old] }))
export const angler = page(() => { if (outlaw()) return refused('Fishmonger'); const el = open('The Wet Wager', `<p>“People laugh at the price. Then they see what lives down there. Then they pay.”</p>${wallet()}<p class="soft">Stand at the water’s edge and press O to cast. When the float dives, press E or attack at once. Then hold the button to reel in, and let go before the line snaps. Better rods reach rarer fish.</p><div class="list"></div>`, [['Sell fish and food', () => trade('kitchen', 'The Wet Wager', '“Fresh? I will be the judge of fresh.”', 'sell')]], { wide: true }); rack(el.querySelector('.list'), angler) })

/** Draperiståndet: paraplyer av papper och bambu. */
export const draper = page(() => {
  if (outlaw()) return refused('Draper'); const el = open('The Dry Side', `<p>“Oiled paper, split bamboo and a great deal of patience. The rain hates me.”</p>${wallet()}<p class="soft">An umbrella keeps the rain off, so you stay warm for longer. Press 9 to open it or fold it. It folds by itself when a fight starts.</p><div class="list brollies"></div>`, [], { wide: true })
  list(el.querySelector('.list'), Object.entries(UMBRELLAS).map(([id, u]) => { const own = s.umbrellas?.[id], on = s.umbrella === id; return [`<i class="brolly" style="background-image:url(${art(id).image.toDataURL()})"></i>${row(u.name, u.desc, on ? 'In your hand' : own ? 'Yours' : `${money(u.price)} gold`)}`, own ? () => { s.umbrella = id; G.audio.play('equip'); draper() } : buy(u.price, () => { (s.umbrellas ??= {})[id] = true; s.umbrella = id; s.brolly = G.weather.rain > .2; G.audio.play('equip'); G.hud.tell(`${u.name} is yours. Press 9 to open it.`) }, draper), on ? 'now' : '', on] }))
})

// ---------- Hantverk ----------
const needs = N => Object.entries(N).map(([k, n]) => `<span class="${have(k) >= n ? 'ok' : 'no'}">${n} ${items[k].name}</span>`).join(', ')
export const brewing = page((bench = 0) => {
  const k = skillFor('brew'), el = open(bench ? 'Your alembic' : 'Field alchemy', k < 0 ? '<p>You look at the glassware. The glassware looks at you. Only alchemists know what goes in first.</p>' : `<p>Skill ${k} of 20 in alchemy. ${bench ? 'A proper bench gives finer brews.' : 'Brewing on your knee works, but a proper bench gives finer brews.'} Practice raises the quality from Watery to Masterwork.</p><div class="bag shop"></div>`, [], { wide: true }); if (k < 0) return
  for (const b of BREWS) card(el.querySelector('.bag'), b.id, k < b.lv ? `Needs alchemy skill ${b.lv}` : `${items[b.id].desc}<br>${needs(b.need)}`, [button(`Brew ${b.n}`, () => { const id = brew(b, bench); if (id) { G.hud.tell(`${b.n} × ${items[id].name}`); brewing(bench) } }, k < b.lv || !enough(b.need))])
})
let bench = 'swordsman', part = 'w'
export const forging = page(() => {
  const k = skillFor('forge'), el = open('The forge', k < 0 ? '<p>The anvil is warm. You are not a smith, and the anvil can tell.</p>' : `<p>Skill ${k} of 20 at the forge. Dig ore in the dungeons, bring coal, logs and hides, and make anything the shops sell. Sell it on, or wear it if it is made for your class.</p><div class="tabs small cls"></div><div class="tabs small prt"></div><div class="bag shop"></div>`, [], { wide: true }); if (k < 0) return
  for (const id of order) el.querySelector('.cls').append(button(classes[id].name, () => { bench = id; forging() }, false, id === bench ? 'on' : '')); for (const [q, n] of [['w', 'Weapons'], ['a', 'Armour']]) el.querySelector('.prt').append(button(n, () => { part = q; forging() }, false, q === part ? 'on' : ''))
  for (const t of tiers()) { const id = `${part}.${bench}.${t}`, N = forgeNeed(t, part), lv = forgeLevel(t); card(el.querySelector('.bag'), id, k < lv ? `Needs forging skill ${lv}` : `Worth about ${money(items[id].sell)} gold.<br>${needs(N)}`, [button('Forge', () => { close(); hammer(() => { const q = forge(bench, t, part); if (q) { G.hud.system('Forged', [`<b>${items[q].name}</b>`, items[q].desc]) } }) }, k < lv || !enough(N))]) }
})
/** Tre slag på städet innan plåten är klar. */
function hammer(done) { const p = G.player, hit = () => { G.audio.play('anvil', p.pos); G.fx.spark({ x: p.pos.x + Math.sin(p.yaw) * .9, y: p.pos.y + 1, z: p.pos.z + Math.cos(p.yaw) * .9 }, '#ffd27a', { n: 12, speed: 5, size: .04 }) }; p.act('smith', { face: p.yaw, walk: 0, still: true, lock: 1.6, at: { .4: hit, .95: hit, 1.5: () => { hit(); done() } } }) }

// ---------- Läger ----------
export const camp = page(() => {
  const C = G.camp, W = (k, t, d, fn) => [row(t, d, needs(NEEDS[k]) + (k === 'fire' && G.player.clsId !== 'mage' ? `, <span class="${have('leaf') + have('bark') >= 2 ? 'ok' : 'no'}">2 leaves or bark</span>` : '')), () => { close(); fn() }, '', !can(k)], el = open('Make camp', `<p>Nights in the wild are cold, and the things that hunt in the dark dislike fire. Pick up stones by the rocks, sticks and leaves from the trees, and take hides from what you hunt.</p><div class="list"></div>`)
  list(el.querySelector('.list'), [W('fire', 'Campfire', 'Warms, cooks and keeps the night away', buildFire), W('tent', 'Tent', 'Shelter from the cold, and somewhere to sleep', buildTent), ...C.fire ? [[row('Feed the fire', 'A log lasts longer than a stick', `${Math.ceil(C.fire.fuel / 60)} min left`), () => { close(); feedFire() }, '', !have('log') && !have('stick')]] : [], ...C.tent ? [[row('Pack up your tent', 'You get the hides back', ''), () => { close(); strike() }]] : []])
})
export const rest = page(where => open('Sleep', '<p>Until morning? You wake up hungry, but rested.</p>', [['Sleep until morning', () => { close(); sleep(where) }], ['Stay awake', () => close()]]))

// ---------- Kristallen ----------
const nameOfRank = { F: 'barely a spark', E: 'a modest gift', D: 'as good as a trained hand', C: 'a true talent', B: 'one in a thousand', A: 'one in a hundred thousand', S: 'one in ten million' }
export const crystal = page(() => {
  const L = (s.gifts ?? []).map(g => [g, library[s.cls].find(e => e.id === g.id)]).filter(([, e]) => e), n = L.length
  open('The crystal reads you', `<p>${['“Nothing. Not a flicker. I have seen bricks with more. It happens, and it is no shame: everything can be learned.”', '“One gift, sleeping in you since you were born. That is what most heroes get.”', '“Two. TWO. Hold still, I need to write this down.”', '“Three. I have read this crystal for sixty years. I have never seen three. Please do not tell the priests.”'][n]}</p><div class="gifts">${L.map(([g, e]) => `<div class="gift" style="--c:${HUE[g.rank]}"><em>${g.rank}</em>${icon(e.skill.icon)}<b>${e.skill.name}</b><p>${e.skill.desc}</p><small>${nameOfRank[g.rank]}. ${Math.round(POWER[g.rank] * 100)} % power.</small></div>`).join('')}</div><p class="soft">An inborn skill is yours from the first day and sits on your keys already. Its rank says how strong it is, from F to S, compared with rank D, which is what teachers and tomes give you.</p>`, [['Begin', () => { unlock(); close(); G.hud.tell('Follow the yellow marker to the Adventure Guild. The door is open.') }]], { wide: n > 1, must: true })
})
/** Rangmärket som visas bredvid en medfödd förmåga. */
export const badge = id => { const g = giftOf(id); return g ? ` <em class="grade" style="--c:${HUE[g.rank]}" title="Inborn, rank ${g.rank}">${g.rank}</em>` : '' }

// ---------- Slutet ----------
export const legend = page((by, done) => {
  const g = gearOf(s.cls), top = Object.entries(s.totals ?? {}).sort((a, b) => b[1] - a[1])[0], days = s.day + 1, lines = [`Fell on day ${days} to <b>${by}</b>, at level ${level()}, rank ${rank()}.`, `${money(s.exp)} experience, ${s.done} quests, ${s.found.length} waystones, ${money(s.gold)} gold nobody will spend.`, top ? `${top[1]} ${top[0]}${top[1] > 1 ? 's' : ''} did not live to see it.` : 'Hurt nobody. Rare, in this line of work.', s.srank ? 'One of the very few who ever wore the S.' : Object.keys(s.slain).length ? 'Slayer of a dragon.' : 'Remembered at the Guild, over soup.']
  open('Here lies ' + s.hero.name.replace(/</g, '&lt;'), `<div class="legend"><img alt="" src="${figure(s.hero.look, s.cls, g)}"><div>${lines.map(t => `<p>${t}</p>`).join('')}<p class="soft">The dead stay dead in Eldoria. ${s.hero.name.replace(/</g, '&lt;')} is laid to rest behind the Guild, and somebody new will have to pick up where ${s.hero.look?.sex === 'm' ? 'he' : 'she'} left off.</p></div></div>`, [['Create a new hero', done]], { must: true, wide: true, skin: 'grave' })
})
void RANKS; void xpFor; void isPotion; void eat; void drink; void craft; void weapons; void armours; void LEVEL; void wear

// ---------- Porten till en dungeon ----------
const ROMAN = ['I', 'II', 'III', 'IV', 'V']
export const gateway = page(id => { const D = depths.DUNGEONS[id], M = depths.note(id), el = open(D.name, `<p>“${D.line}”</p><p class="soft">${D.floors.length} floors, each with its own guardian. Best from level ${D.lv}. ${s.tools.pickaxe ? '' : 'Bring a pickaxe if you want the ore. Hakon sells them. '}Death down there is as final as it is up here.</p><div class="list"></div>`); list(el.querySelector('.list'), D.floors.slice(0, M.max + 1).map((F, i) => [row(`Floor ${ROMAN[i]}`, `Ore: ${F.ore.map(o => items[o[0]].name.replace(' Ore', '').toLowerCase()).join(', ')}`, M.kills[i] != null ? s.day < M.kills[i] + 3 ? 'Guardian defeated' : 'Guardian has returned' : 'Guardian waiting'), () => { close(); depths.enter(id, i) }])) })

// ---------- Egen butik ----------
const lotName = L => mine(L.id)?.name ?? `${s.hero.name}’s shop`
const lot = page(L => {
  const M = mine(L.id), where = seatOf(L.city).name; if (outlaw()) return refused('The landlord')
  if (!M) return open('Shop to let', `<p>“Dry, sturdy, and nobody has died in it recently. In ${where}. Do what you like inside. Pay on time.”</p><p class="soft">Deposit ${money(L.deposit)} gold, then ${money(L.rent)} gold every day, taken from the till first. Furnish it, stock the shelves and customers will come by themselves. Smiths, alchemists and cooks can work here too.</p>${wallet()}`, [[`Rent it · ${money(L.deposit)} gold`, () => { if (!rent(L)) return poor(L.deposit); lot(L) }], ['Not today', () => close()]])
  const el = open(lotName(L), `<p class="soft">${where}. Rent ${money(L.rent)} gold a day. Shelves ${shelved(L.id)} of ${roomIn(L.id)}. Charm ${Math.round(charm(L.id))}${M.items.some(i => i.k === 'counter') ? '' : '. <b>You need a counter before anyone will buy.</b>'}</p><p>The till holds <b>${money(M.till)}</b> gold.</p><label class="set">Name<input type="text" class="nm" maxlength="28" spellcheck="false" value="${lotName(L).replace(/"/g, '')}"></label><label class="set">Prices<input type="range" min=".6" max="2" step=".05" value="${M.markup}"><span class="mk"></span></label>${M.log.length ? `<h3>Lately sold</h3><p class="soft">${M.log.map(([n, c]) => `${n}, ${money(c)}`).join(' · ')}</p>` : ''}`, [['Empty the till', () => { s.gold += M.till; M.till = 0; G.audio.play('coin'); save(); lot(L) }, !M.till], ['Stock the shelves', () => shelves(L)], ['Buy furniture', () => furnish(L)], ['Move or sell furniture', () => arrange(L)], ['End the lease', () => open('End the lease?', '<p>Your goods and the till come with you. The furniture stays.</p>', [['Keep the shop', () => lot(L)], ['End it', () => { leave(L.id); close() }]])]], { wide: true })
  const N = el.querySelector('.nm'); N.onchange = () => { M.name = N.value.trim().replace(/[<>&"]/g, '') || null; save() }; const i = el.querySelector('input[type=range]'), t = el.querySelector('.mk'), show = () => { t.textContent = `${Math.round(i.value * 100)} % ${i.value < .9 ? 'They will queue' : i.value < 1.3 ? 'Fair' : i.value < 1.6 ? 'Bold' : 'Daylight robbery'}` }; i.oninput = () => { M.markup = +i.value; show() }; i.onchange = save; show()
})
const shelves = page(L => {
  const M = mine(L.id), free = roomIn(L.id) - shelved(L.id), el = open('Shelves', `<p class="soft">${free} of ${roomIn(L.id)} places free. Customers pay more than the shops do.</p><h3>On the shelves</h3><div class="bag shop a"></div><h3>In your bag</h3><div class="bag shop b"></div>`, [], { wide: true })
  for (const k in M.stock) card(el.querySelector('.a'), k, `${M.stock[k]} for sale at ${money(priceOf(L.id, k))} each`, [button('Take back', () => { unshelve(L.id, k); shelves(L) })]); if (!Object.keys(M.stock).length) el.querySelector('.a').innerHTML = '<p>Empty.</p>'
  for (const k of Object.keys(s.bag).filter(q => items[q]?.sell).sort((a, b) => items[b].sell - items[a].sell)) card(el.querySelector('.b'), k, `${have(k)} in your bag. Would sell for ${money(priceOf(L.id, k))}.`, [button('Put 1', () => { shelve(L.id, k, 1); shelves(L) }, !free), ...have(k) > 1 ? [button(`Put ${Math.min(free, have(k))}`, () => { shelve(L.id, k, 999); shelves(L) }, !free)] : []])
})
const furnish = page(L => { const el = open('Furniture', `<p>“Delivered at once. Do not ask how.”</p>${wallet()}<p class="soft">Choose a piece, walk to where you want it, turn it with O and set it down with E.</p><div class="list two"></div>`, [], { wide: true }); list(el.querySelector('.list'), Object.entries(FURNITURE).map(([k, f]) => [row(f.name, f.desc, `${money(f.price)} gold`), () => { if (s.gold < f.price) return poor(f.price); close(); carry(L, k) }, '', s.gold < f.price])) })
const arrange = page(L => { const M = mine(L.id), el = open('Your furniture', `<div class="bag shop"></div>`, [], { wide: true }), box = el.querySelector('.bag'); if (!M.items.length) box.innerHTML = '<p>Bare boards.</p>'; for (const it of M.items) { const d = document.createElement('div'), f = FURNITURE[it.k]; d.innerHTML = `<span></span><div><b>${f.name}</b><small>${f.desc}</small></div><div class="acts"></div>`; d.querySelector('.acts').append(button('Move', () => { close(); carry(L, it.k, it) }), button(`Sell · ${money(f.price * .5)}`, () => { if (f.room && shelved(L.id) > roomIn(L.id) - f.room) return G.hud.tell('Empty the shelves first.'); sellBack(L, it); arrange(L) })); box.append(d) } })
export const shopUi = { lot, shelves, forge: forging, brew: () => brewing(1), cook: () => G.kitchen(), sleep: () => rest('inn') }
