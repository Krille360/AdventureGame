/**
 * Egna lokaler. Tomma butiker går att hyra. Man möblerar dem fritt, ställer
 * varor på hyllorna och har folk som handlar medan man är ute och gör annat.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { spots, fires, lamps } from '../world/build.js'
import { Kit } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { textiles } from '../gfx/textiles.js'
import { block, unblock } from '../world/map.js'
import { items } from './goods.js'
import { have, give } from './larder.js'
import { dist, sin, cos, PI, abs, random, clamp, max, min, round, pick } from '../core/math.js'

const wood = '#6b4538', oak = '#8a6349', pale = '#a97b55', ink = '#2f2a3d', gold = '#d9a441', cream = '#efdfc0', red = '#a93a3f', blue = '#35507f'
/** size = [halv bredd, halvt djup], room = hylplatser, charm = hur mycket det lockar, use = arbetsplats. */
export const FURNITURE = {
  counter: { name: 'Counter', price: 220, size: [1.3, .5], charm: 3, desc: 'Customers know where to stand.', make: k => k.add('b', 'box', oak, [0, .52, 0], [2.6, 1.04, .8]).add('b', 'box', pale, [0, 1.08, 0], [2.8, .1, 1]).add('b', 'box', gold, [0, .55, .41], [2.3, .5, .02]).add('b', 'box', oak, [0, .55, .42], [2.2, .42, .02]) },
  shelf: { name: 'Shelf', price: 160, size: [1.1, .3], room: 12, charm: 1, desc: 'Room for 12 goods.', make: k => { k.add('b', 'box', '#5e4033', [0, 1.2, -.2], [2.2, 2.4, .08]); for (const x of [-1.08, 1.08]) k.add('b', 'box', '#5e4033', [x, 1.2, 0], [.08, 2.4, .5]); for (let i = 0; i < 4; i++) k.add('b', 'box', pale, [0, .3 + i * .62, 0], [2.16, .07, .5]) } },
  display: { name: 'Glass Display', price: 900, size: [.9, .5], room: 8, charm: 6, desc: 'Room for 8 goods, and it makes them look expensive.', make: k => { k.add('b', 'box', '#5b2f33', [0, .4, 0], [1.7, .8, .9]).add('b', 'box', gold, [0, .82, 0], [1.78, .06, .96]).add('b', 'box', red, [0, .87, 0], [1.6, .05, .8]); for (const x of [-.84, .84]) for (const z of [-.44, .44]) k.add('b', 'box', gold, [x, 1.15, z], [.05, .6, .05]); k.add('b', 'box', gold, [0, 1.46, 0], [1.76, .05, .94]); for (const x of [-.4, 0, .4]) k.add('b', 'gem', ['#8fd0ea', '#d94a5a', '#7fae58'][Math.round(x / .4) + 1], [x, 1.05, 0], [.16, .24, .16], [0, 0, 0], .7) } },
  rack: { name: 'Weapon Rack', price: 340, size: [1.1, .3], room: 6, charm: 3, desc: 'Room for 6 goods. Looks dangerous.', make: k => { k.add('b', 'box', wood, [0, .5, 0], [2.2, .12, .4]).add('b', 'box', wood, [0, 1.5, -.1], [2.2, .12, .14]); for (const x of [-1, 1]) k.add('b', 'box', wood, [x, .85, -.05], [.12, 1.7, .3]); for (let i = 0; i < 5; i++) k.add('b', 'box', '#cfd6da', [-.76 + i * .38, 1.25, .02], [.09, 1.3, .03], [-.08, 0, 0]).add('b', 'box', gold, [-.76 + i * .38, .72, .06], [.28, .06, .08]) } },
  table: { name: 'Round Table', price: 90, size: [.7, .7], charm: 2, desc: 'For tea, or arguments.', make: k => { k.add('b', 'cyl', pale, [0, .95, 0], [1.4, .1, 1.4]).add('b', 'cyl', wood, [0, .48, 0], [.2, .95, .2]).add('b', 'cyl', wood, [0, .05, 0], [.8, .1, .8]).add('b', 'orb', '#a8643c', [.2, 1.1, 0], [.26, .22, .26]).add('b', 'cyl', cream, [-.3, 1.05, .1], [.18, .12, .18]) } },
  chair: { name: 'Chair', price: 40, size: [.32, .32], charm: 1, desc: 'Has four legs. Checked twice.', make: k => { k.add('b', 'box', oak, [0, .5, 0], [.6, .08, .6]).add('b', 'box', oak, [0, 1, -.27], [.6, .9, .07]).add('b', 'box', red, [0, .56, .02], [.5, .06, .48]); for (const x of [-.25, .25]) for (const z of [-.25, .25]) k.add('b', 'box', wood, [x, .24, z], [.08, .5, .08]) } },
  rug: { name: 'Rug', price: 180, size: [1.6, 1.1], flat: true, charm: 4, desc: 'Ties the room together.', make: k => { k.add('b', 'box', red, [0, .02, 0], [3.2, .03, 2.2]).add('b', 'box', gold, [0, .024, 0], [2.9, .03, 1.9]).add('b', 'box', blue, [0, .028, 0], [2.75, .03, 1.75]).add('b', 'gem', gold, [0, .03, 0], [1.2, .04, 1]) } },
  plant: { name: 'Potted Plant', price: 60, size: [.35, .35], charm: 3, desc: 'Listens. Never interrupts.', make: k => { k.add('b', 'bell', '#b06a42', [0, .28, 0], [.6, -.56, .6]); for (let i = 0; i < 11; i++) k.add('b', 'ball', ['#5e8a4a', '#6f9b46', '#4f7a44'][i % 3], [sin(i * 2.4) * .28, .7 + i * .08, cos(i * 2.4) * .28], [.42, .32, .42], [i, i, 0]) } },
  lamp: { name: 'Standing Lamp', price: 140, size: [.25, .25], charm: 4, lamp: true, desc: 'Warm light, day and night.', make: k => { k.add('b', 'cyl', ink, [0, .05, 0], [.5, .1, .5]).add('b', 'cyl', ink, [0, .95, 0], [.07, 1.8, .07]).add('b', 'bell', '#ffe2a0', [0, 2, 0], [.55, .44, .55], [0, 0, 0], 1) } },
  banner: { name: 'Banner', price: 220, size: [.5, .15], charm: 5, desc: 'Your colours, on a pole.', make: k => { k.add('b', 'cyl', wood, [0, 1.4, 0], [.08, 2.8, .08]).add('b', 'cyl', wood, [0, .05, 0], [.6, .1, .6]).add('b', 'box', blue, [0, 1.95, .05], [.9, 1.5, .03]).add('b', 'gem', gold, [0, 2, .08], [.4, .5, .05]).add('b', 'gem', gold, [0, 2.9, 0], [.18, .3, .18]) } },
  barrel: { name: 'Barrel', price: 35, size: [.4, .4], charm: 1, desc: 'Contents: more barrel.', make: k => k.add('b', 'cyl', '#7a5140', [0, .55, 0], [.8, 1.1, .8]).add('b', 'cyl', ink, [0, .3, 0], [.84, .07, .84]).add('b', 'cyl', ink, [0, .85, 0], [.84, .07, .84]) },
  forge: { name: 'Forge and Anvil', price: 9000, size: [1.5, .8], charm: 6, fire: true, use: 'forge', desc: 'Everything a blacksmith needs.', make: k => { k.add('b', 'box', '#8f8478', [-.7, .5, -.1], [1.5, 1, 1.3]).add('b', 'box', ink, [-.7, 1.02, -.1], [1.1, .1, .9]).add('b', 'bell', '#6b625c', [-.7, 2.3, -.2], [1.4, 1.6, 1.2]).add('b', 'box', '#6b4538', [1, .3, .1], [.6, .6, .6]).add('b', 'box', '#5b5d68', [1, .74, .1], [.9, .3, .42]).add('b', 'cone', '#5b5d68', [1.6, .77, .1], [.3, .5, .3], [0, 0, -PI / 2]).add('b', 'box', '#8b93a0', [1, .93, .1], [.3, .12, .16]) } },
  alembic: { name: 'Alchemy Bench', price: 6500, size: [1.3, .6], charm: 6, use: 'brew', desc: 'Finer potions than you can brew on your knee.', make: k => { k.add('b', 'box', oak, [0, .5, 0], [2.6, .9, 1.1]).add('b', 'box', pale, [0, 1, 0], [2.8, .1, 1.25]); for (let i = 0; i < 5; i++) { const c = ['#c8504a', '#5b8fc4', '#7fae58', '#d9a441', '#9a6fb5'][i]; k.add('b', 'orb', c, [-1 + i * .5, 1.2, .2 * sin(i * 2)], [.26, .3, .26], [0, 0, 0], .6).add('b', 'cyl', cream, [-1 + i * .5, 1.42, .2 * sin(i * 2)], [.08, .2, .08]) } k.add('b', 'orb', '#a6d25a', [0, 1.45, -.3], [.5, .5, .5], [0, 0, 0], .5).add('b', 'cyl', gold, [.4, 1.7, -.3], [.06, .8, .06], [0, 0, 1.2]) } },
  stove: { name: 'Kitchen Stove', price: 1800, size: [.8, .6], charm: 4, fire: true, use: 'cook', desc: 'Cook raw food for sale.', make: k => k.add('b', 'box', '#4a4652', [0, .5, 0], [1.6, 1, 1.1]).add('b', 'box', ink, [0, 1.03, 0], [1.7, .08, 1.2]).add('b', 'box', '#ff9a4a', [0, .4, .56], [.7, .3, .04], [0, 0, 0], 1).add('b', 'cyl', '#8a6a4c', [-.35, 1.22, 0], [.5, .34, .5]).add('b', 'cyl', '#4a4652', [.55, 2.1, -.3], [.24, 2.2, .24]) },
  bed: { name: 'Bed', price: 700, size: [.8, 1.2], charm: 0, use: 'sleep', desc: 'Sleep until morning, at home.', make: k => k.add('b', 'box', wood, [0, .3, 0], [1.6, .4, 2.4]).add('b', 'box', wood, [0, .7, -1.16], [1.7, 1.1, .12]).add('b', 'box', cream, [0, .56, 0], [1.45, .2, 2.2]).add('b', 'box', blue, [0, .66, .35], [1.52, .12, 1.5]).add('b', 'round', '#fff6e6', [0, .74, -.8], [.9, .24, .42]) },
}
const models = {}
const mesh = id => { const g = models[id] ??= (() => { const k = new Kit(); k.bone('b', null, 0, 0, 0); FURNITURE[id].make(k); return k.bake(2).geometry })(), m = new T.Mesh(g, toon({ vertexColors: true, side: T.DoubleSide }, { glow: true, fabric: textiles() })); m.castShadow = m.receiveShadow = true; return m }
export const lots = () => spots.lots ?? []
export const mine = id => s.premises[id]
const P = G.premises = { hour, day, live: new Map(), ghost: null }
const at = (L, x, z) => [L.x + x * cos(L.ry) + z * sin(L.ry), L.z - x * sin(L.ry) + z * cos(L.ry)], local = (L, x, z) => { const u = x - L.x, w = z - L.z; return [u * cos(L.ry) - w * sin(L.ry), u * sin(L.ry) + w * cos(L.ry)] }
/** I vilken lokal står man? */
export const lotAt = (p, m = .4) => lots().find(L => { if (abs(p.x - L.x) > 14 || abs(p.z - L.z) > 14) return false; const [u, w] = local(L, p.x, p.z); return abs(u) < L.a + m && abs(w) < L.b + m })
/** Lägger en möbel på sin plats. it = { k, x, z, r } i lokalens egna mått. */
function set(L, it) {
  const f = FURNITURE[it.k], m = mesh(it.k), [x, z] = at(L, it.x, it.z), r = L.ry + it.r; m.position.set(x, L.y + .1, z); m.rotation.y = r; G.scene.add(m); const odd = abs(Math.round(r / (PI / 2))) % 2, B = f.flat ? [] : [block(x, z, odd ? f.size[1] : f.size[0], odd ? f.size[0] : f.size[1], 2)], e = { m, B, it, L }
  if (f.lamp) { e.lamp = { pos: new T.Vector3(x, L.y + 2, z), hall: L.hall, street: !L.hall }; lamps.push(e.lamp) } if (f.fire) { const [fx, fz] = at(L, it.x + (it.k === 'forge' ? -.7 * cos(it.r) : 0), it.z + (it.k === 'forge' ? .7 * sin(it.r) : 0)); e.fire = { pos: new T.Vector3(fx, L.y + 1, fz), size: .34, village: true }; if (it.k === 'forge') fires.push(e.fire) } P.live.set(it, e)
}
function unset(it) { const e = P.live.get(it); if (!e) return; G.scene.remove(e.m); unblock(e.B); if (e.lamp) lamps.splice(lamps.indexOf(e.lamp), 1); if (e.fire && fires.includes(e.fire)) { fires.splice(fires.indexOf(e.fire), 1); if (e.fire.flame) G.scene.remove(e.fire.flame) } P.live.delete(it) }
export const roomIn = id => (mine(id)?.items ?? []).reduce((a, i) => a + (FURNITURE[i.k].room ?? 0), 0), charm = id => { const seen = {}; return (mine(id)?.items ?? []).reduce((a, i) => a + (FURNITURE[i.k].charm ?? 0) / (1 + (seen[i.k] = (seen[i.k] ?? 0) + 1) * .35), 0) }, shelved = id => Object.values(mine(id)?.stock ?? {}).reduce((a, b) => a + b, 0)
export function rent(L) { if (s.gold < L.deposit) return false; s.gold -= L.deposit; s.premises[L.id] = { name: null, items: [], stock: {}, markup: 1.2, till: 0, debt: 0, log: [] }; G.audio.play('coin'); G.audio.play('quest'); save(); return true }
export function leave(id) { const M = mine(id); for (const it of M.items) unset(it); for (const k in M.stock) give(k, M.stock[k]); s.gold += M.till; delete s.premises[id]; save() }

// ---------- Möblera ----------
/** Man bär runt på möbeln och ställer ned den med E. O vrider. */
export function carry(L, k, old) { const f = FURNITURE[k]; if (P.ghost) drop(); const m = mesh(k); m.material.transparent = true; m.material.opacity = .72; m.castShadow = false; G.scene.add(m); P.ghost = { L, k, m, r: old?.r ?? 0, f, old, ok: false }; if (old) unset(old) }
function drop() { const g = P.ghost; G.scene.remove(g.m); P.ghost = null; return g }
function aim() {
  const g = P.ghost, p = G.player, { L, f } = g, yaw = G.input.yaw + PI, d = 1.2 + max(...f.size), [u0, w0] = local(L, p.pos.x + sin(yaw) * d, p.pos.z + cos(yaw) * d), odd = abs(Math.round(g.r / (PI / 2))) % 2, a = odd ? f.size[1] : f.size[0], b = odd ? f.size[0] : f.size[1], u = clamp(round(u0 * 4) / 4, -L.a + a, L.a - a), w = clamp(round(w0 * 4) / 4, -L.b + b, L.b - b); g.x = u; g.z = w
  const near = abs(u) < 1.4 + a && w > L.b - 1.6 && !f.flat; g.ok = !near && (f.flat || !mine(L.id).items.some(i => { if (i === g.old || FURNITURE[i.k].flat) return false; const q = FURNITURE[i.k].size, o = abs(Math.round(i.r / (PI / 2))) % 2; return abs(i.x - u) < a + (o ? q[1] : q[0]) - .04 && abs(i.z - w) < b + (o ? q[0] : q[1]) - .04 })) && dist(p.pos, L) < 13
  const [x, z] = at(L, u, w); g.m.position.set(x, L.y + .1, z); g.m.rotation.y = L.ry + g.r; g.m.material.userData.u.tint.value.set(g.ok ? '#c8ffd0' : '#ff9a8a')
}
function put() { const g = P.ghost; if (!g.ok) { G.audio.play('deny'); return G.hud.tell('It does not fit there. Keep the doorway clear.') } const M = mine(g.L.id); if (g.old) { Object.assign(g.old, { x: g.x, z: g.z, r: g.r }); drop(); set(g.L, g.old) } else { if (s.gold < g.f.price) { drop(); return G.hud.tell('You cannot afford it any more.') } s.gold -= g.f.price; const it = { k: g.k, x: g.x, z: g.z, r: g.r }; M.items.push(it); drop(); set(g.L, it) } G.audio.play('land', G.player.pos, .6); save() }
export function sellBack(L, it) { unset(it); const M = mine(L.id); M.items.splice(M.items.indexOf(it), 1); s.gold += round(FURNITURE[it.k].price * .5); G.audio.play('coin'); save() }

// ---------- Handel ----------
export const priceOf = (id, k) => max(1, round((items[k].price ? items[k].price * .85 : items[k].sell * 1.3) * mine(id).markup))
export function shelve(id, k, n) { const M = mine(id), q = min(n, have(k), roomIn(id) - shelved(id)); if (q <= 0) return 0; give(k, -q); M.stock[k] = (M.stock[k] ?? 0) + q; save(); return q }
export function unshelve(id, k) { const M = mine(id), n = M.stock[k]; if (!n) return; delete M.stock[k]; give(k, n); save() }
/** En timme i spelet: några kunder tittar in. Lockelsen avgör hur många, priset hur många som köper. */
function hour() {
  for (const id in s.premises) { const M = s.premises[id], L = lots().find(q => q.id === id); if (!L || !M.items.some(i => i.k === 'counter')) continue; const K = Object.keys(M.stock); if (!K.length) continue; const guests = (L.city === 'empire' ? 1.6 : .9) + charm(id) * .07 + min(2, K.length * .22) + (G.night > .6 ? -1.2 : 0); let sum = 0, n = 0
    for (let i = 0; i < guests && Object.keys(M.stock).length; i++) { if (random() > guests - i) break; const k = pick(Object.keys(M.stock)), c = priceOf(id, k), rich = c > 20000 ? .12 : c > 2000 ? .35 : 1; if (random() > clamp(1.55 - M.markup * .62, .06, .95) * rich) continue; if (--M.stock[k] <= 0) delete M.stock[k]; M.till += c; sum += c; n++; M.log.unshift([items[k].name, c]); M.log.length = min(M.log.length, 8) }
    if (n && lotAt(G.player.pos)?.id === id) { G.audio.play('coin'); G.hud.tell(`${n === 1 ? 'A customer buys something' : n + ' customers buy something'}: +${sum.toLocaleString('en')} gold in the till.`) } }
}
/** Hyran dras varje dag, ur kassan först. Tre obetalda dagar och hyresvärden byter lås. */
function day() { for (const id in s.premises) { const M = s.premises[id], L = lots().find(q => q.id === id); if (!L) continue; let r = L.rent; const a = min(M.till, r); M.till -= a; r -= a; const b = min(s.gold, r); s.gold -= b; r -= b; if (r > 0) { M.debt++; if (M.debt >= 3) { G.hud.system('Evicted', [`The landlord has changed the locks on <b>${M.name ?? 'your shop'}</b>.`, 'Your goods were left on the steps.']); M.till = 0; leave(id) } else G.hud.tell(`You could not pay the rent for ${M.name ?? 'your shop'}. ${3 - M.debt} days left.`) } else M.debt = 0 } }

export function updatePremises() { if (P.ghost) { if (!G.player.alive || G.player.mount || dist(G.player.pos, P.ghost.L) > 16) { const g = drop(); if (g.old) set(g.L, g.old) } else aim() } for (const L of lots()) { const M = mine(L.id); if (!M) continue; const near = G.near(L) < 90; for (const it of M.items) { if (P.ghost?.old === it) continue; const on = P.live.has(it); if (near && !on) set(L, it); else if (!near && on) unset(it) } } }
/** Det som går att göra i lokalen. ui = sidorna som öppnas. */
export function options(offer, ui) {
  if (P.ghost) { const p = G.player.pos; offer(p, 9, `Put the ${P.ghost.f.name.toLowerCase()} here`, put); offer(p, 9, 'Turn it', () => { P.ghost.r = (P.ghost.r + PI / 2) % (PI * 2) }, 'o'); return }
  const p = G.player.pos; for (const L of lots()) { if (abs(p.x - L.x) > 16 || abs(p.z - L.z) > 16) continue; if (!mine(L.id)) { offer(L.out, 3.4, 'Read the notice: shop to let', () => ui.lot(L)); if (lotAt(p)) offer(p, 3, 'Read the notice: shop to let', () => ui.lot(L)); continue } if (!lotAt(p)) continue; const M = mine(L.id); let used = false
    for (const it of M.items) { const f = FURNITURE[it.k], [x, z] = at(L, it.x, it.z); if (!f.use && it.k !== 'counter' && !f.room) continue; if (dist({ x, z }, p) > max(...f.size) + 1.5) continue; used = true; offer({ x, z }, 4, it.k === 'counter' ? 'Mind the shop' : f.room ? 'Stock the shelves' : { forge: 'Work the forge', brew: 'Brew potions', cook: 'Cook', sleep: 'Sleep' }[f.use], () => it.k === 'counter' ? ui.lot(L) : f.room ? ui.shelves(L) : ui[f.use]()) } if (!used) offer(p, 1.5, 'Mind the shop', () => ui.lot(L)) }
}
/** Avbryter flytten. */
export const letGo = () => { if (!P.ghost) return false; const g = drop(); if (g.old) set(g.L, g.old); return true }
