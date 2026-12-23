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
import { FURNITURE, FLOORS, WALLS, shape } from './furniture.js'
import { lathe } from '../gfx/kit.js'
import { dist, sin, cos, PI, abs, random, clamp, max, min, round, pick } from '../core/math.js'

export { FURNITURE } from './furniture.js'
const models = {}
/** Modellen för en möbel i en viss träsort och textilfärg. */
export const mesh = (id, w = 0, c = 0) => { const g = models[id + w + '|' + c] ??= (() => { const k = new Kit(); shape(k, id, w, c); return k.bake(2).geometry })(), m = new T.Mesh(g, toon({ vertexColors: true, side: T.DoubleSide }, { glow: true, fabric: textiles() })); m.castShadow = m.receiveShadow = true; return m }
/** Var varorna står på hyllorna. */
const SLOTS = { shelf: i => [-.72 + (i % 4) * .48, .29 + Math.floor(i / 4) * .66 + (i > 7 ? .66 : 0), .04], display: i => [-.6 + (i % 4) * .4, .93, -.2 + Math.floor(i / 4) * .4], wallshelf: i => [-.45 + i * .3, .03, .16], stand: () => null, rack: () => null }
/** Bygger de varor som syns på en möbel. */
function goodsOn(it, L) {
  const slot = SLOTS[it.k]; if (!slot) return null; const all = Object.entries(mine(L.id).stock).flatMap(([k, n]) => Array(min(n, 6)).fill(k)), racks = mine(L.id).items.filter(q => SLOTS[q.k]?.(0)), n = racks.indexOf(it), k = new Kit(), full = Math.ceil(FURNITURE[it.k].room * clamp(.3 + shelved(L.id) / max(1, roomIn(L.id)), 0, 1)); if (!all.length) return null; k.bone('b', null, 0, 0, 0); let any = false
  for (let i = 0; i < FURNITURE[it.k].room; i++) { const id = i < full ? all[(i * racks.length + n * 5) % all.length] : null, p = slot((i * 5 + n) % FURNITURE[it.k].room); if (!id || !p) continue; any = true; const q = items[id], c = q.color ?? '#c9a45a', a = i * 1.7
    if (q.use || q.kind === 'potion') k.add('b', lathe([[.05, 0], [.075, .05], [.07, .13], [.026, .18], [.024, .24]], 10), c, p, 1, [0, 0, 0], .35).add('b', 'cyl', '#7a5140', [p[0], p[1] + .26, p[2]], [.05, .04, .05]); else if (/ore|bar|gem|metal|stone|rune/.test(q.kind ?? '')) k.add('b', 'gem', c, [p[0], p[1] + .09, p[2]], [.2, .18, .16], [0, a, 0]); else if (/fish|meat|roast/.test(q.kind ?? '')) k.add('b', 'orb', c, [p[0], p[1] + .06, p[2]], [.24, .12, .14], [0, a, 0]); else k.add('b', 'orb', c, [p[0], p[1] + .08, p[2]], [.17, .16, .17]).add('b', 'orb', '#c9a878', [p[0] + .06, p[1] + .05, p[2] + .06], [.1, .1, .1]) }
  if (!any) return null; const m = new T.Mesh(k.bake(2).geometry, toon({ vertexColors: true, side: T.DoubleSide }, { glow: true })); m.castShadow = true; return m
}
export const lots = () => spots.lots ?? []
export const mine = id => s.premises[id]
const P = G.premises = { hour, day, live: new Map(), rooms: new Map() }
export const at = (L, x, z) => [L.x + x * cos(L.ry) + z * sin(L.ry), L.z - x * sin(L.ry) + z * cos(L.ry)]
export const local = (L, x, z) => { const u = x - L.x, w = z - L.z; return [u * cos(L.ry) - w * sin(L.ry), u * sin(L.ry) + w * cos(L.ry)] }
/** I vilken lokal står man? */
export const lotAt = (p, m = .4) => lots().find(L => { if (abs(p.x - L.x) > 14 || abs(p.z - L.z) > 14) return false; const [u, w] = local(L, p.x, p.z); return abs(u) < L.a + m && abs(w) < L.b + m })
/** Taket och hyllhöjden i lokalen. */
export const ground = L => L.y + (L.hall ? .1 : .17)
export const ceiling = L => L.hall ? 4.35 : 3.62
/** Lägger en möbel på sin plats. it = { k, x, z, r, y, w, c } i lokalens egna mått. */
export function set(L, it) {
  const f = FURNITURE[it.k], m = mesh(it.k, it.w, it.c), [x, z] = at(L, it.x, it.z), r = L.ry + it.r, y = ground(L) + (it.y ?? 0); m.position.set(x, y, z); m.rotation.y = r; m.userData.it = it; G.scene.add(m)
  const c = abs(cos(r)), q = abs(sin(r)), solid = !(f.flat || f.wall != null || f.hang || f.small || f.step), B = solid ? [block(x, z, f.size[0] * c + f.size[1] * q, f.size[0] * q + f.size[1] * c, 2)] : [], e = { m, B, it, L }
  if (f.lamp != null) { e.lamp = { pos: new T.Vector3(x + sin(r) * (f.wall != null ? .3 : 0), y + f.lamp, z + cos(r) * (f.wall != null ? .3 : 0)), hall: L.hall, street: !L.hall }; lamps.push(e.lamp) } if (f.fire && f.fire !== true) { e.fire = { pos: new T.Vector3(x, y + f.fire, z), size: .26, village: true } } else if (it.k === 'forge') { const [fx, fz] = at(L, it.x - .7 * cos(it.r), it.z + .7 * sin(it.r)); e.fire = { pos: new T.Vector3(fx, L.y + 1, fz), size: .34, village: true }; fires.push(e.fire) }
  e.goods = goodsOn(it, L); if (e.goods) m.add(e.goods); P.live.set(it, e); return e
}
export function unset(it) { const e = P.live.get(it); if (!e) return; G.scene.remove(e.m); e.m.material.dispose(); if (e.goods) { e.goods.geometry.dispose(); e.goods.material.dispose() } unblock(e.B); if (e.lamp) lamps.splice(lamps.indexOf(e.lamp), 1); if (e.fire && fires.includes(e.fire)) { fires.splice(fires.indexOf(e.fire), 1); if (e.fire.flame) G.scene.remove(e.fire.flame) } P.live.delete(it) }
/** Ställer om varorna på hyllorna när lagret ändrats. */
export function restock(id) { for (const e of P.live.values()) if (e.L.id === id && SLOTS[e.it.k]) { if (e.goods) { e.m.remove(e.goods); e.goods.geometry.dispose() } e.goods = goodsOn(e.it, e.L); if (e.goods) e.m.add(e.goods) } }

// ---------- Golv och väggar ----------
const skins = {}
/** Målar mönstret till ett golv eller en vägg, en ruta på två gånger två meter. */
function skin(id) {
  return skins[id] ??= (() => { const n = 512, c = document.createElement('canvas'); c.width = c.height = n; const g = c.getContext('2d'), fill = (col, x = 0, y = 0, w = n, h = n) => { g.fillStyle = col; g.fillRect(x, y, w, h) }, R = i => (sin(i * 127.1) * 43758.5) % 1, mix = (a, k) => '#' + new T.Color(a).multiplyScalar(k).getHexString()
    const grain = (x, y, w, h, col, s) => { fill(col, x, y, w, h); g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip(); g.strokeStyle = 'rgba(40,20,14,.16)'; for (let i = 0; i < 5; i++) { g.lineWidth = 1 + abs(R(s + i)) * 2; g.beginPath(); const o = abs(R(s * 3 + i)) * (w > h ? h : w); w > h ? (g.moveTo(x, y + o), g.bezierCurveTo(x + w * .3, y + o + 6, x + w * .6, y + o - 7, x + w, y + o + 2)) : (g.moveTo(x + o, y), g.bezierCurveTo(x + o + 6, y + h * .3, x + o - 7, y + h * .6, x + o + 2, y + h)); g.stroke() } g.restore(); g.strokeStyle = 'rgba(30,14,12,.55)'; g.lineWidth = 3; g.strokeRect(x, y, w, h) }
    if (id === 'oak' || id === 'dark') { const b = id === 'oak' ? '#b3804f' : '#5f4034'; for (let r = 0; r < 8; r++) { const o = (r * 197) % 512; for (const s of [-1, 0]) grain(r * 64, o + s * 512, 64, 512, mix(b, .9 + abs(R(r + s)) * .22), r * 9 + s) } }
    if (id === 'parquet') for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) for (let k = 0; k < 4; k++) (i + j) % 2 ? grain(i * 128 + k * 32, j * 128, 32, 128, mix('#a8713f', .86 + abs(R(i * 9 + j * 5 + k)) * .28), i + j * 4 + k * 16) : grain(i * 128, j * 128 + k * 32, 128, 32, mix('#b98550', .86 + abs(R(i * 7 + j * 3 + k)) * .28), i + j * 4 + k * 16 + 99)
    if (id === 'tile') for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) { fill((i + j) % 2 ? mix('#e9e2d4', .95 + abs(R(i + j * 4)) * .07) : mix('#4a4d62', .92 + abs(R(i * 3 + j)) * .16), i * 128, j * 128, 128, 128); g.strokeStyle = 'rgba(40,34,48,.6)'; g.lineWidth = 4; g.strokeRect(i * 128, j * 128, 128, 128) }
    if (id === 'stone') { fill('#6e6872'); for (let i = 0; i < 3; i++) for (let j = -1; j < 4; j++) { g.fillStyle = mix('#a39a94', .86 + abs(R(i * 5 + (j + 3) % 3 * 2)) * .24); const x = i * 171 + 5, y = j * 171 + (i % 2) * 85 + 5; g.beginPath(); g.roundRect(x, y, 161, 161, 18); g.fill() } }
    if (id === 'tatami') { const mat = (x, y, w, h, s) => { fill(s % 2 ? '#c9bd83' : '#d2c78f', x, y, w, h); g.strokeStyle = 'rgba(110,100,50,.35)'; g.lineWidth = 1.5; for (let i = 0; i < (w > h ? h : w); i += 6) { g.beginPath(); w > h ? (g.moveTo(x, y + i), g.lineTo(x + w, y + i)) : (g.moveTo(x + i, y), g.lineTo(x + i, y + h)); g.stroke() } g.fillStyle = '#3a4a3a'; w > h ? (g.fillRect(x, y, w, 13), g.fillRect(x, y + h - 13, w, 13)) : (g.fillRect(x, y, 13, h), g.fillRect(x + w - 13, y, 13, h)) }; mat(0, 0, 256, 512, 0); mat(256, 0, 256, 512, 1) }
    const low = (a, b) => { fill(a, 0, 350, n, 162); g.strokeStyle = b; g.lineWidth = 6; for (let i = 0; i < 4; i++) g.strokeRect(i * 128 + 16, 376, 96, 108); fill(b, 0, 340, n, 14); fill(b, 0, 498, n, 14) }
    if (id === 'cream') { fill('#efe2c6'); for (let i = 0; i < 70; i++) { g.fillStyle = i % 2 ? 'rgba(255,250,235,.25)' : 'rgba(190,160,120,.10)'; g.beginPath(); g.ellipse(abs(R(i)) * n, abs(R(i * 3)) * n, 50, 20, R(i) * 3, 0, 7); g.fill() } low('#8a6349', '#6b4538') }
    if (id === 'panel') { for (let i = 0; i < 4; i++) { grain(i * 128, 0, 128, n, mix('#8a6040', .92 + abs(R(i)) * .14), i * 7); g.strokeStyle = 'rgba(40,20,14,.5)'; g.lineWidth = 5; g.strokeRect(i * 128 + 18, 30, 92, 270); g.strokeRect(i * 128 + 18, 340, 92, 140) } }
    if (id === 'damask' || id === 'forest') { const a = id === 'damask' ? '#7c2c38' : '#35584a'; fill(a); g.fillStyle = mix(a, 1.34); for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) { g.save(); g.translate(i * 128 + 64, j * 128 + (i % 2) * 64 - 10); for (const s of [-1, 1]) { g.beginPath(); g.moveTo(0, -46); g.bezierCurveTo(s * 34, -26, s * 34, 12, 0, 44); g.bezierCurveTo(s * 14, 10, s * 12, -14, 0, -46); g.fill(); g.beginPath(); g.ellipse(s * 34, 24, 7, 17, s * .7, 0, 7); g.fill() } g.beginPath(); g.arc(0, 0, 6, 0, 7); g.fill(); g.restore() } low(id === 'damask' ? '#4a2a28' : '#5a3f30', '#33201f') }
    if (id === 'stripe') { for (let i = 0; i < 8; i++) fill(i % 2 ? '#c9d4e2' : '#5b7396', i * 64, 0, 64, n); g.fillStyle = '#d9a94a'; for (let i = 0; i < 8; i++) g.fillRect(i * 64 - 2, 0, 4, n); low('#efe6d6', '#cfc4b4') }
    if (id === 'paper') { fill('#f4ecd8'); g.strokeStyle = '#4a3028'; g.lineWidth = 7; for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) g.strokeRect(i * 128, j * 128 - 20, 128, 128); g.lineWidth = 18; for (const x of [0, 256, 512]) { g.beginPath(); g.moveTo(x, 0); g.lineTo(x, n); g.stroke() } fill('#5b3a2f', 0, 420, n, 92); g.strokeRect(0, 420, n, 92) }
    if (id === 'brick') { fill('#b8a898'); for (let r = 0; r < 12; r++) for (let i = -1; i < 5; i++) { g.fillStyle = mix('#a85a45', .8 + abs(R(r * 7 + (i + 5) % 5)) * .36); g.beginPath(); g.roundRect(i * 128 + (r % 2) * 64 + 3, r * 42.66 + 3, 121, 37, 5); g.fill() } }
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.wrapS = t.wrapT = T.RepeatWrapping; t.anisotropy = 8; return t })()
}
/** Lägger nytt golv och tapetserar. Gamla lager tas bort först. */
export function paint(L) {
  for (const m of P.rooms.get(L.id) ?? []) { G.scene.remove(m); m.geometry.dispose(); m.material.map.dispose(); m.material.dispose() } P.rooms.delete(L.id); const M = mine(L.id); if (!M || !M.floor && !M.wall) return; const out = [], h = L.hall ? 3.3 : 3.2, add = (id, w, d, u, v, x, y, z, rx, ry) => { const map = skin(id).clone(); map.repeat.set(u, v); map.needsUpdate = true; const g = new T.PlaneGeometry(w, d); if (rx) g.rotateX(rx); if (ry) g.rotateY(ry); const m = new T.Mesh(g, toon({ map, side: T.DoubleSide })), [X, Z] = at(L, x, z); m.position.set(X, ground(L) - .1 + y, Z); m.rotation.y = L.ry; m.receiveShadow = true; G.scene.add(m); out.push(m) }
  if (M.floor && M.floor !== 'none') add(M.floor, L.a * 2 + .3, L.b * 2 + .3, L.a + .15, L.b + .15, 0, .112, 0, -PI / 2, 0)
  if (M.wall && M.wall !== 'none') { const v = 1; add(M.wall, L.a * 2 + .1, h, L.a, v, 0, h / 2 + .1, -L.b - .03, 0, 0); add(M.wall, L.b * 2 + .1, h, L.b, v, -L.a - .03, h / 2 + .1, 0, 0, PI / 2); add(M.wall, L.b * 2 + .1, h, L.b, v, L.a + .03, h / 2 + .1, 0, 0, -PI / 2) }
  P.rooms.set(L.id, out)
}
export const roomIn = id => (mine(id)?.items ?? []).reduce((a, i) => a + (FURNITURE[i.k].room ?? 0), 0), charm = id => { const seen = {}, M = mine(id); return (FLOORS[M?.floor]?.charm ?? 0) + (WALLS[M?.wall]?.charm ?? 0) + (M?.items ?? []).reduce((a, i) => a + (FURNITURE[i.k].charm ?? 0) / (1 + (seen[i.k] = (seen[i.k] ?? 0) + 1) * .35), 0) }, shelved = id => Object.values(mine(id)?.stock ?? {}).reduce((a, b) => a + b, 0)
export function rent(L) { if (s.gold < L.deposit) return false; s.gold -= L.deposit; s.premises[L.id] = { name: null, items: [], stock: {}, markup: 1.2, till: 0, debt: 0, log: [] }; G.audio.play('coin'); G.audio.play('quest'); save(); return true }
export function leave(id) { const M = mine(id); for (const it of M.items) unset(it); delete M.floor; delete M.wall; const L = lots().find(q => q.id === id); if (L) paint(L); for (const k in M.stock) give(k, M.stock[k]); s.gold += M.till; delete s.premises[id]; save() }

// ---------- Möblera ----------
/** De fyra hörnen av en möbels plats på golvet. */
const box4 = (f, x, z, r) => { const c = cos(r), q = sin(r), [a, b] = f.size; return { x, z, c, q, a, b } }
/** Krockar två vridna rektanglar? */
const cross = (A, B) => { const dx = B.x - A.x, dz = B.z - A.z; for (const [P1, P2] of [[A, B], [B, A]]) for (const [ux, uz, ext] of [[P1.c, -P1.q, P1.a], [P1.q, P1.c, P1.b]]) { const d = abs(dx * ux + dz * uz), o = P2.a * abs(P2.c * ux - P2.q * uz) + P2.b * abs(P2.q * ux + P2.c * uz); if (d > ext + o - .05) return false } return true }
/** Får möbeln stå här? Svaret är null när det går bra, annars varför inte. */
export function blockedBy(L, k, x, z, r, y = 0, skip) {
  const f = FURNITURE[k], A = box4(f, x, z, r), ex = f.size[0] * abs(cos(r)) + f.size[1] * abs(sin(r)), ez = f.size[0] * abs(sin(r)) + f.size[1] * abs(cos(r)); if (f.wall == null && (abs(x) + ex > L.a + .06 || abs(z) + ez > L.b + .06)) return 'It does not fit inside.'
  if (!f.flat && !f.hang && f.wall == null && !f.small && abs(x) - ex < .85 && z + ez > L.b - 1.1) return 'Keep the doorway clear.'
  for (const i of mine(L.id).items) { if (i === skip) continue; const q = FURNITURE[i.k]; if (f.flat || q.flat) continue; if (!!f.hang !== !!q.hang || !!f.small !== !!q.small) continue; if ((f.wall != null) !== (q.wall != null)) continue
    if (f.wall != null) { if (abs(Math.atan2(sin(i.r - r), cos(i.r - r))) < .1 && abs((i.x - x) * cos(r) - (i.z - z) * sin(r)) < f.size[0] + q.size[0] - .03 && abs((i.y ?? 0) - y) < f.high + q.high - .05) return 'Something hangs there already.'; continue } if (f.small && abs((i.y ?? 0) - y) > .2) continue; if (cross(A, box4(q, i.x, i.z, i.r))) return 'Something stands there already.' } return null
}
export const refund = it => FURNITURE[it.k]?.price ?? 0

// ---------- Handel ----------
export const priceOf = (id, k) => max(1, round((items[k].price ? items[k].price * .85 : items[k].sell * 1.3) * mine(id).markup))
export function shelve(id, k, n) { setTimeout(() => restock(id), 0); const M = mine(id), q = min(n, have(k), roomIn(id) - shelved(id)); if (q <= 0) return 0; give(k, -q); M.stock[k] = (M.stock[k] ?? 0) + q; save(); return q }
export function unshelve(id, k) { setTimeout(() => restock(id), 0); const M = mine(id), n = M.stock[k]; if (!n) return; delete M.stock[k]; give(k, n); save() }
/** En timme i spelet: några kunder tittar in. Lockelsen avgör hur många, priset hur många som köper. */
function hour() {
  for (const id in s.premises) { const M = s.premises[id], L = lots().find(q => q.id === id); if (!L || !M.items.some(i => i.k === 'counter' || i.k === 'corner')) continue; const K = Object.keys(M.stock); if (!K.length) continue; const guests = (L.city === 'empire' ? 1.6 : .9) + charm(id) * .07 + min(2, K.length * .22) + (G.night > .6 ? -1.2 : 0); let sum = 0, n = 0
    for (let i = 0; i < guests && Object.keys(M.stock).length; i++) { if (random() > guests - i) break; const k = pick(Object.keys(M.stock)), c = priceOf(id, k), rich = c > 20000 ? .12 : c > 2000 ? .35 : 1; if (random() > clamp(1.55 - M.markup * .62, .06, .95) * rich) continue; if (--M.stock[k] <= 0) delete M.stock[k]; M.till += c; sum += c; n++; M.log.unshift([items[k].name, c]); M.log.length = min(M.log.length, 8) } if (n) restock(id)
    if (n && lotAt(G.player.pos)?.id === id) { G.audio.play('coin'); G.hud.tell(`${n === 1 ? 'A customer buys something' : n + ' customers buy something'}: +${sum.toLocaleString('en')} gold in the till.`) } }
}
/** Hyran dras varje dag, ur kassan först. Tre obetalda dagar och hyresvärden byter lås. */
function day() { for (const id in s.premises) { const M = s.premises[id], L = lots().find(q => q.id === id); if (!L) continue; let r = L.rent; const a = min(M.till, r); M.till -= a; r -= a; const b = min(s.gold, r); s.gold -= b; r -= b; if (r > 0) { M.debt++; if (M.debt >= 3) { G.hud.system('Evicted', [`The landlord has changed the locks on <b>${M.name ?? 'your shop'}</b>.`, 'Your goods were left on the steps.']); M.till = 0; leave(id) } else G.hud.tell(`You could not pay the rent for ${M.name ?? 'your shop'}. ${3 - M.debt} days left.`) } else M.debt = 0 } }

/** Äldre sparfiler: banderollen stod förr på golvet och hänger nu på väggen. */
const mend = (M, L) => { M.v = 9; for (const i of M.items) { const f = FURNITURE[i.k]; if (f?.wall != null && i.y == null) { i.y = f.wall; i.r = 0; i.z = -L.b; i.x = clamp(i.x, -L.a + 1, L.a - 1) } } M.items = M.items.filter(i => FURNITURE[i.k]) }
export function updatePremises() { for (const L of lots()) { const M = mine(L.id); if (!M) continue; if (M.v !== 9) mend(M, L); const near = G.near(L) < 90; if (near !== P.rooms.has(L.id) && (M.floor || M.wall)) { if (near) paint(L); else { for (const m of P.rooms.get(L.id)) { G.scene.remove(m); m.geometry.dispose(); m.material.dispose() } P.rooms.delete(L.id) } } for (const it of M.items) { const on = P.live.has(it); if (!FURNITURE[it.k]) continue; if (near && !on) set(L, it); else if (!near && on) unset(it) } } }
/** Det som går att göra i lokalen. ui = sidorna som öppnas. */
export function options(offer, ui) {
  const p = G.player.pos; for (const L of lots()) { if (abs(p.x - L.x) > 16 || abs(p.z - L.z) > 16) continue; if (!mine(L.id)) { offer(L.out, 3.4, 'Read the notice: shop to let', () => ui.lot(L)); if (lotAt(p)) offer(p, 3, 'Read the notice: shop to let', () => ui.lot(L)); continue } if (!lotAt(p)) continue; const M = mine(L.id); let used = false
    for (const it of M.items) { const f = FURNITURE[it.k], [x, z] = at(L, it.x, it.z); if (!f.use && it.k !== 'counter' && it.k !== 'corner' && !f.room) continue; if (dist({ x, z }, p) > max(...f.size) + 1.5) continue; used = true; offer({ x, z }, 4, it.k === 'counter' || it.k === 'corner' ? 'Mind the shop' : f.room ? 'Stock the shelves' : { forge: 'Work the forge', brew: 'Brew potions', cook: 'Cook', sleep: 'Sleep' }[f.use], () => it.k === 'counter' || it.k === 'corner' ? ui.lot(L) : f.room ? ui.shelves(L) : ui[f.use]()) } if (!used) offer(p, 1.5, 'Mind the shop', () => ui.lot(L)); offer(p, 9, 'Furnish', () => ui.decor(L), 'o') }
}
