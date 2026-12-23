/**
 * Möbleringsläget: taket lyfts av, kameran hänger över rummet och möblerna följer
 * pekaren. Klicka för att ställa, klicka på något som står för att flytta det,
 * rulla för att vrida. Allt går att ångra och allt säljs tillbaka för hela priset.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { FURNITURE, KINDS, CLOTHS, WOODS, FLOORS, WALLS, PLANS } from '../systems/furniture.js'
import { mine, mesh, set, unset, at, local, paint, blockedBy, refund, charm, roomIn, shelved, ceiling, ground } from '../systems/premises.js'
import { sin, cos, PI, abs, clamp, damp, round, max, hypot } from '../core/math.js'

const $ = q => document.querySelector(q), money = n => Math.round(n).toLocaleString('en').replace(/,/g, ' ')
let D = null
/** Små bilder av möblerna, ritade en gång i taget när de syns. */
const pics = {}, queue = []
function snap(id, w, c) {
  const n = 132, r = G.renderer, S = new T.Scene(), rt = snap.rt ??= new T.WebGLRenderTarget(n, n, { samples: 4 }), f = FURNITURE[id], m = mesh(id, w, c), cam = new T.PerspectiveCamera(26, 1, .1, 40); m.geometry.computeBoundingSphere(); m.geometry.computeBoundingBox(); const b = m.geometry.boundingBox, o = b.getCenter(new T.Vector3()), R = b.getSize(new T.Vector3()).length() / 2, d = R / sin(.226) * .98; void f; m.rotation.y = f.wall != null ? .35 : .6; o.applyAxisAngle(new T.Vector3(0, 1, 0), m.rotation.y); S.add(m, new T.HemisphereLight('#eef2ff', '#8a7688', 2.1)); const l = new T.DirectionalLight('#fff0dc', 2.4); l.position.set(3, 6, 5); S.add(l)
  const up = f.flat ? .95 : .42; cam.position.set(o.x, o.y + sin(up) * d, o.z + cos(up) * d); cam.lookAt(o); S.updateMatrixWorld(true); const old = r.getRenderTarget(), px = new Uint8Array(n * n * 4), cp = r.clippingPlanes, a = r.getClearAlpha(), cc = r.getClearColor(new T.Color()); r.clippingPlanes = []; r.setRenderTarget(rt); r.setClearColor('#000000', 0); r.clear(); r.render(S, cam); r.readRenderTargetPixels(rt, 0, 0, n, n, px); r.setRenderTarget(old); r.setClearColor(cc, a); r.clippingPlanes = cp; m.material.dispose()
  const cv = document.createElement('canvas'); cv.width = cv.height = n; const g = cv.getContext('2d'), im = g.createImageData(n, n), enc = v => { v /= 255; return 255 * (v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055) }; for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) { const i = ((n - 1 - y) * n + x) * 4, q = (y * n + x) * 4, al = px[i + 3]; im.data[q] = enc(px[i]); im.data[q + 1] = enc(px[i + 1]); im.data[q + 2] = enc(px[i + 2]); im.data[q + 3] = al } g.putImageData(im, 0, 0); return cv.toDataURL()
}

/** Öppnar läget i lokalen L. */
export function decorate(L) {
  if (D) return; const p = G.player; p.dismount?.(); G.input.suspend(); document.body.classList.add('decor')
  D = { L, tab: 'shop', side: 0, yaw: L.ry, y: L.ry, pitch: 1.02, zoom: 1, z: 1, hold: null, over: null, wood: s.taste?.[0] ?? 0, cloth: s.taste?.[1] ?? 0, grid: true, undo: [], x: innerWidth / 2, my: innerHeight / 2, ray: new T.Raycaster(), planes: [new T.Plane(new T.Vector3(0, -1, 0), 0), new T.Plane(new T.Vector3(0, 0, 1), 0)], far: 0 }
  const e = D.el = document.createElement('div'); e.id = 'decor'; document.body.append(e)
  e.innerHTML = `<div class="top"><b></b><span class="gold"></span><span class="charm"></span><i></i><button data-a="plans">Furnish for me</button><button data-a="floor">Floor</button><button data-a="wall">Walls</button><button data-a="undo" title="Undo, Z">↶ Undo</button><button data-a="grid" class="on" title="Snap to grid, G">Grid</button><button data-a="done" class="go">Done</button></div><aside hidden></aside><div class="tip"></div><div class="dock"><nav>${KINDS.map(([k, n]) => `<button data-k="${k}">${n}</button>`).join('')}</nav><div class="shelf"></div></div><div class="views"><button data-a="left" title="Turn the room, Q">⟲</button><button data-a="right" title="Turn the room, E">⟳</button><button data-a="in">+</button><button data-a="out">−</button></div>`
  e.addEventListener('click', ev => { const b = ev.target.closest('button'); if (!b || !e.contains(b)) return; ev.stopPropagation(); G.audio.play('ui'); if (b.dataset.k) { D.tab = b.dataset.k; shelf() } else if (b.dataset.f) take(b.dataset.f); else act(b.dataset.a, b) })
  const v = $('#view'); D.off = []; const on = (t, n, f, o) => { t.addEventListener(n, f, o); D.off.push(() => t.removeEventListener(n, f, o)) }
  on(v, 'pointermove', ev => { D.x = ev.clientX; D.my = ev.clientY; if (D.drag) { const dx = ev.clientX - D.drag[0]; if (D.drag[2] || hypot(dx, ev.clientY - D.drag[1]) > 7) { D.drag[2] = true; D.yaw -= ev.movementX * .008; D.pitch = clamp(D.pitch + ev.movementY * .005, .5, 1.5) } } ev.stopImmediatePropagation() }, true)
  on(v, 'pointerdown', ev => { ev.stopImmediatePropagation(); ev.preventDefault(); D.x = ev.clientX; D.my = ev.clientY; if (ev.pointerType !== 'mouse') aim(true); if (ev.button === 0) click(); else if (ev.button === 2) D.drag = [ev.clientX, ev.clientY, false] }, true)
  on(window, 'pointerup', ev => { if (ev.button === 2 && D.drag) { const moved = D.drag[2]; D.drag = null; if (moved) D.side = null; else if (D.hold) act('cancel') } }, true)
  on(v, 'wheel', ev => { ev.stopImmediatePropagation(); ev.preventDefault(); if (D.hold && !ev.ctrlKey) spin((ev.deltaY > 0 ? 1 : -1) * (ev.shiftKey ? PI / 12 : PI / 4)); else D.zoom = clamp(D.zoom * (ev.deltaY > 0 ? 1.12 : .89), .45, 1.5) }, { capture: true, passive: false })
  on(window, 'keydown', ev => { if (ev.target.tagName === 'INPUT') return; ev.stopImmediatePropagation(); ev.preventDefault(); const k = { Escape: D.hold ? 'cancel' : 'done', KeyR: 'turn', KeyQ: 'left', KeyE: 'right', KeyG: 'grid', KeyZ: 'undo', KeyX: 'sell', Delete: 'sell', Backspace: 'sell', KeyC: 'cloth', KeyV: 'woods', Enter: 'done', Equal: 'in', NumpadAdd: 'in', Minus: 'out', NumpadSubtract: 'out' }[ev.code]; if (k) act(k) }, true); on(window, 'keyup', ev => ev.stopImmediatePropagation(), true)
  G.decor = { camera: cam, tick }; shelf(); info()
}
/** Tillbaka till vanliga spelet. */
export function finish() {
  if (!D) return; cancel(); for (const f of D.off) f(); D.el.remove(); document.body.classList.remove('decor'); G.renderer.clippingPlanes = []; s.taste = [D.wood, D.cloth]; const L = D.L; D = null; G.decor = null; const p = G.player, M = mine(L.id); if (M) { const [u, w] = local(L, p.pos.x, p.pos.z); if (M.items.some(i => { const f = FURNITURE[i.k]; return !f.flat && f.wall == null && !f.hang && !f.small && abs(i.x - u) < f.size[0] + .5 && abs(i.z - w) < f.size[1] + .5 })) { const [x, z] = at(L, 0, L.b - .7); p.place(x, z) } } G.input.resume(); save()
}
export const decorating = () => !!D

// ---------- Ångra ----------
const state = () => { const M = mine(D.L.id); return JSON.stringify({ i: M.items, g: s.gold, f: M.floor, w: M.wall }) }
const mark = () => { D.undo.push(state()); if (D.undo.length > 60) D.undo.shift() }
function restore(t) { const M = mine(D.L.id), q = JSON.parse(t); for (const i of M.items) unset(i); M.items = q.i; s.gold = q.g; M.floor = q.f; M.wall = q.w; for (const i of M.items) set(D.L, i); paint(D.L); save(); info() }

// ---------- Knappar ----------
function act(a, b) {
  const M = mine(D.L.id), h = D.hold
  if (a === 'done') return finish(); if (a === 'cancel') return cancel(); if (a === 'left' || a === 'right') { D.side = (D.side ?? Math.round((D.yaw - D.L.ry) / (PI / 2))) + (a === 'left' ? 1 : -1); D.yaw = D.L.ry + D.side * PI / 2; return }
  if (a === 'in' || a === 'out') { D.zoom = clamp(D.zoom * (a === 'in' ? .85 : 1.18), .45, 1.5); return } if (a === 'turn') return h ? spin(PI / 2) : null; if (a === 'grid') { D.grid = !D.grid; D.el.querySelector('[data-a=grid]').classList.toggle('on', D.grid); return }
  if (a === 'undo') { cancel(); const t = D.undo.pop(); if (t) { restore(t); G.audio.play('page') } else G.audio.play('deny'); return }
  if (a === 'sell') { const i = h?.old ?? D.over; if (h && !h.old) return cancel(); if (!i) return; const f = FURNITURE[i.k]; if (f.room && shelved(D.L.id) > roomIn(D.L.id) - f.room) { G.audio.play('deny'); return tip('Empty the shelves first.') } if (h) { drop() } else { mark(); unset(i); M.items.splice(M.items.indexOf(i), 1) } if (h) M.items = M.items.filter(q => q !== i); s.gold += refund(i); D.over = null; G.audio.play('coin'); info(); return save() }
  if (a === 'cloth' || a === 'woods') { const k = a === 'cloth' ? 'cloth' : 'wood', n = (a === 'cloth' ? CLOTHS : WOODS).length; return tint(k, ((h?.[k] ?? (D.over ? D.over[k[0]] ?? 0 : D[k])) + 1) % n) }
  if (a === 'dye') return tint(b.dataset.t, +b.dataset.v)
  if (a === 'floor' || a === 'wall') return sheet(a); if (a === 'plans') return sheet('plans'); if (a === 'close') { D.el.querySelector('aside').hidden = true; D.sheet = null; return info() }
  if (a === 'lay') { const [t, id] = b.dataset.v.split(':'), O = t === 'floor' ? FLOORS : WALLS, c = O[id].price - (O[M[t]]?.price ?? 0); if (s.gold < c) { G.audio.play('deny'); return tip('You cannot afford that.') } mark(); s.gold -= c; M[t] = id; paint(D.L); G.audio.play('craft'); save(); info(); return sheet(t) }
  if (a === 'plan') return plan(b.dataset.v)
}
/** Byter färg på det man håller, det man pekar på eller nästa man köper. */
function tint(k, v) { D[k] = v; const h = D.hold; if (h) { h[k] = v; rebuild() } else if (D.over) { mark(); const i = D.over; i[k[0]] = v; unset(i); set(D.L, i); save() } shelf(); info() }
function rebuild() { const h = D.hold; if (!h) return; if (h.m) { G.scene.remove(h.m); h.m.material.dispose() } const m = h.m = mesh(h.k, h.wood, h.cloth); m.material.transparent = true; m.material.opacity = .86; m.castShadow = false; m.raycast = () => {}; G.scene.add(m) }
/** Plockar upp en ny möbel ur katalogen. */
function take(k) { cancel(); if (s.gold < FURNITURE[k].price) { G.audio.play('deny'); return tip('You cannot afford that yet.') } D.hold = { k, r: 0, wood: D.wood, cloth: D.cloth, old: null, y: 0, x: 0, z: 0 }; rebuild(); info() }
/** Lyfter något som redan står. */
function lift(i) { mark(); D.hold = { k: i.k, r: i.r, wood: i.w ?? 0, cloth: i.c ?? 0, old: i, back: { ...i }, y: i.y ?? 0, x: i.x, z: i.z, turned: true }; unset(i); rebuild(); D.over = null; G.audio.play('pick', null, .6); info() }
function drop() { const h = D.hold; if (h?.m) { G.scene.remove(h.m); h.m.material.dispose() } D.hold = null; return h }
function cancel() { const h = drop(); if (h?.old) { Object.assign(h.old, h.back); set(D.L, h.old); D.undo.pop() } if (D) { tip(''); info() } }
function spin(a) { const h = D.hold; if (!h || FURNITURE[h.k].wall != null) return; h.r = Math.atan2(sin(h.r + a), cos(h.r + a)); h.turned = true; G.audio.play('ui', null, .5) }
/** Klick i rummet: ställ ned det man håller, annars lyft det man pekar på. */
function click() {
  const h = D.hold, M = mine(D.L.id); if (!h) { if (D.over) lift(D.over); return } if (!h.ok) { G.audio.play('deny'); return tip(h.why ?? 'It does not fit there.') }
  if (h.old) { drop(); Object.assign(h.old, { x: h.x, z: h.z, r: h.r, y: h.y, w: h.wood, c: h.cloth }); set(D.L, h.old); bring(h) } else { const f = FURNITURE[h.k]; if (s.gold < f.price) { cancel(); return tip('You cannot afford another.') } mark(); s.gold -= f.price; const i = { k: h.k, x: h.x, z: h.z, r: h.r, y: h.y, w: h.wood, c: h.cloth }; M.items.push(i); set(D.L, i); if (s.gold < f.price) cancel() }
  G.audio.play('land', G.player.pos, .5); save(); info()
}
/** Småsaker som stod på möbeln följer med när den flyttas. */
function bring(h) { const f = FURNITURE[h.k]; if (!f.top) return; const b = h.back, c = cos(-b.r), q = sin(-b.r); for (const i of mine(D.L.id).items) { if (!FURNITURE[i.k].small || abs((i.y ?? 0) - f.top) > .1) continue; const dx = i.x - b.x, dz = i.z - b.z, u = dx * c + dz * q, w = -dx * q + dz * c; if (abs(u) > f.size[0] + .1 || abs(w) > f.size[1] + .1) continue; unset(i); i.x = h.x + u * cos(h.r) + w * sin(h.r); i.z = h.z - u * sin(h.r) + w * cos(h.r); i.r += h.r - b.r; set(D.L, i) } }

// ---------- Färdiga förslag ----------
function plan(id) {
  const P = PLANS[id], L = D.L, M = mine(L.id), back = M.items.reduce((a, i) => a + refund(i), 0) + (FLOORS[M.floor]?.price ?? 0) + (WALLS[M.wall]?.price ?? 0), cost = priceOfPlan(id); if (shelved(L.id)) { G.audio.play('deny'); return tip('Take your goods off the shelves first.') } if (s.gold + back < cost) { G.audio.play('deny'); return tip(`That costs ${money(cost)} gold.`) }
  cancel(); mark(); for (const i of M.items) unset(i); M.items = []; s.gold += back - (FLOORS[P.floor].price + WALLS[P.wall].price); M.floor = P.floor; M.wall = P.wall; paint(L)
  for (const [k, x, z, r = 0, y] of P.list(L.a, L.b)) { if (k === 'chandelier' && L.hall) continue; const f = FURNITURE[k], q = fit(L, k, x, z, r, y); if (!q) continue; const i = { k, x: q[0], z: q[1], r, y: q[2], w: P.wood, c: P.cloth }; M.items.push(i); set(L, i); s.gold -= f.price } D.wood = P.wood; D.cloth = P.cloth; G.audio.play('quest'); save(); D.el.querySelector('aside').hidden = true; D.sheet = null; shelf(); info(); tip(`${P.name}. Move anything you like, or press Z to undo.`)
}
/** Hittar närmaste plats där möbeln ryms. */
function fit(L, k, x, z, r, y) {
  const f = FURNITURE[k], yy = f.wall != null ? y ?? f.wall : f.hang ? ceiling(L) : y ?? 0, cl = (v, m) => clamp(v, -m, m), ex = f.size[0] * abs(cos(r)) + f.size[1] * abs(sin(r)), ez = f.size[0] * abs(sin(r)) + f.size[1] * abs(cos(r)); if (f.wall != null) return blockedBy(L, k, x, z, r, yy) ? null : [x, z, yy]
  for (let d = 0; d < 1.6; d += .2) for (let i = 0; i < (d ? 12 : 1); i++) { const a = i / 12 * PI * 2, X = cl(x + sin(a) * d, L.a - ex), Z = cl(z + cos(a) * d, L.b - ez); if (!blockedBy(L, k, X, Z, r, yy)) return [X, Z, yy] } return null
}
const priceOfPlan = id => { const P = PLANS[id]; return FLOORS[P.floor].price + WALLS[P.wall].price + P.list(D.L.a, D.L.b).reduce((a, [k]) => a + FURNITURE[k].price, 0) }

// ---------- Det som syns ----------
const tip = t => { const e = D?.el.querySelector('.tip'); if (e && e.textContent !== t) e.textContent = t; if (t) D.tipT = 3.4 }
function shelf() {
  const box = D.el.querySelector('.shelf'); D.el.querySelectorAll('nav button').forEach(b => b.classList.toggle('on', b.dataset.k === D.tab)); const keep = box.dataset.t === D.tab ? box.scrollLeft : 0; box.dataset.t = D.tab
  box.innerHTML = Object.entries(FURNITURE).filter(([, f]) => f.kind === D.tab).map(([k, f]) => { const id = k + D.wood + '|' + D.cloth; if (!pics[id] && !queue.some(q => q[0] === id)) queue.push([id, k, D.wood, D.cloth]); return `<button data-f="${k}" class="${s.gold < f.price ? 'dear' : ''}" title="${f.desc}"><img alt="" data-p="${id}" ${pics[id] ? `src="${pics[id]}"` : ''}><b>${f.name}</b><small>${money(f.price)}</small></button>` }).join(''); box.scrollLeft = keep
}
function info() {
  if (!D) return; const M = mine(D.L.id), h = D.hold, i = h ?? D.over, e = D.el; e.querySelector('.top b').textContent = M.name ?? `${s.hero.name}’s shop`; e.querySelector('.gold').textContent = `${money(s.gold)} gold`; e.querySelector('.charm').textContent = `Charm ${round(charm(D.L.id))} · ${roomIn(D.L.id)} shelf places`
  e.querySelectorAll('.shelf button').forEach(b => { b.classList.toggle('dear', s.gold < FURNITURE[b.dataset.f].price); b.classList.toggle('on', !!h && !h.old && h.k === b.dataset.f) }); if (D.sheet) return; const A = e.querySelector('aside'), w = h ? h.wood : i ? i.w ?? 0 : D.wood, c = h ? h.cloth : i ? i.c ?? 0 : D.cloth, f = i && FURNITURE[i.k], row = (t, L, on, col) => `<div class="dots">${L.map((q, n) => `<button data-a="dye" data-t="${t}" data-v="${n}" class="${n === on ? 'on' : ''}" style="--c:${col(q)}" title="${q.name}" aria-label="${q.name}"></button>`).join('')}</div>`
  A.hidden = false; const html = `<h3>${f ? f.name : 'Colours'}</h3>${f ? `<p>${f.desc}</p><p class="soft">Charm +${f.charm}${f.room ? `, ${f.room} shelf places` : ''}. ${h && !h.old ? `${money(f.price)} gold.` : `Sells back for ${money(refund(i))} gold.`}</p>` : '<p class="soft">Applies to what you buy next. Point at a piece to see it, click to move it.</p>'}<h4>Wood</h4>${row('wood', WOODS, w, q => q.b)}<h4>Cloth and paint</h4>${row('cloth', CLOTHS, c, q => q.c)}${h ? `<div class="do"><button data-a="turn">Turn <kbd>R</kbd></button><button data-a="cancel">${h.old ? 'Put back' : 'Stop'} <kbd>Esc</kbd></button>${h.old ? '<button data-a="sell">Sell <kbd>X</kbd></button>' : ''}</div>` : '<p class="hotkeys"><kbd>Wheel</kbd> turn or zoom <kbd>R</kbd> quarter turn <kbd>Q</kbd><kbd>E</kbd> turn the room <kbd>C</kbd> cloth <kbd>V</kbd> wood <kbd>X</kbd> sell <kbd>Z</kbd> undo</p>'}`; if (A.dataset.h !== html) { A.innerHTML = html; A.dataset.h = html }
}
function sheet(t) {
  D.sheet = t; const A = D.el.querySelector('aside'), M = mine(D.L.id); A.hidden = false; A.dataset.h = ''
  A.innerHTML = t === 'plans' ? `<h3>Furnish for me</h3><p class="soft">A whole room at once. What stands here now is bought back at full price, and you can undo it.</p><div class="rows">${Object.entries(PLANS).map(([k, q]) => `<button data-a="plan" data-v="${k}"><b>${q.name}</b><small>${money(priceOfPlan(k))} gold</small></button>`).join('')}</div><button data-a="close" class="link">Back</button>` : `<h3>${t === 'floor' ? 'Floor' : 'Walls'}</h3><div class="rows">${Object.entries(t === 'floor' ? FLOORS : WALLS).map(([k, q]) => `<button data-a="lay" data-v="${t}:${k}" class="${(M[t] ?? 'none') === k ? 'on' : ''}"><b>${q.name}</b><small>${q.price ? `${money(q.price)} gold, charm +${q.charm}` : 'Free'}</small></button>`).join('')}</div><button data-a="close" class="link">Back</button>`
}

// ---------- Kamera och pekare ----------
const eye = new T.Vector3(), mid = new T.Vector3(), v2 = new T.Vector2(), hit = new T.Vector3(), floor = new T.Plane(new T.Vector3(0, 1, 0), 0), wall = new T.Plane(), nrm = new T.Vector3()
function cam(c, dt) {
  const { L } = D, f = D.hold && FURNITURE[D.hold.k]; D.y += Math.atan2(sin(D.yaw - D.y), cos(D.yaw - D.y)) * (1 - Math.exp(-dt * 9)); D.z = damp(D.z, D.zoom, 9, dt); D.p = damp(D.p ?? 1.4, f?.hang || f?.wall != null ? Math.min(D.pitch, .78) : D.pitch, 7, dt)
  const wide = innerWidth > 900, asp = innerWidth / innerHeight, R = max(L.a / Math.min(1.25, asp * .78), L.b) * 3.5 * D.z + 2.4, y = L.y + .9; mid.set(L.x, y, L.z); eye.set(L.x + sin(D.y) * cos(D.p) * R, y + sin(D.p) * R, L.z + cos(D.y) * cos(D.p) * R); c.position.copy(eye); c.lookAt(mid); if (abs(c.fov - 40) > .05) c.fov = 40; c.setViewOffset(innerWidth, innerHeight, wide ? -innerWidth * .02 : 0, innerHeight * .1, innerWidth, innerHeight); c.updateProjectionMatrix(); c.updateMatrixWorld()
  // taket och väggen närmast kameran skärs bort
  const [P, N] = D.planes, a = D.y - L.ry, ext = L.a * abs(sin(a)) + L.b * abs(cos(a)) + .12; P.constant = damp(P.constant || L.y + 6, L.y + (f?.hang ? ceiling(L) + .1 : 3.02), 6, dt); N.normal.set(-sin(D.y), 0, -cos(D.y)); N.constant = ext + sin(D.y) * L.x + cos(D.y) * L.z; G.renderer.clippingPlanes = D.planes; G.player.rig.root.visible = false; const H = D.hemi ??= G.scene.children.find(q => q.isHemisphereLight); if (H) H.intensity = max(H.intensity, 1.5) * (L.hall ? 1.15 : 1.5)
}
const cast = () => { const c = G.camera; v2.set(D.x / innerWidth * 2 - 1, 1 - D.my / innerHeight * 2); D.ray.setFromCamera(v2, c); return D.ray.ray }
/** Möbeln under pekaren, uppifrån räknat. */
function under(skip) { const L = [...G.premises.live.values()].filter(e => e.L === D.L && e.it !== skip).map(e => e.m), H = D.ray.intersectObjects(L, false); return H.find(h => h.point.y < D.planes[0].constant && !(FURNITURE[h.object.userData.it.k].hang && D.planes[0].constant < D.L.y + 3.3)) ?? null }
function aim(force) {
  const { L } = D, r = cast(), h = D.hold; if (!h) { const o = under(), i = o?.object.userData.it ?? null; if (i !== D.over || force) { if (D.over) glow(D.over, null); D.over = i; if (i) glow(i, '#fff0b8'); info() } return }
  const f = FURNITURE[h.k], g = D.grid ? .25 : .05, sn = v => round(v / g) * g; let ok = true
  if (f.wall != null) { // hängs på den vägg man pekar på
    let best = 1e9; for (const [x, z, a, half] of [[0, -L.b, 0, L.a], [-L.a, 0, PI / 2, L.b], [L.a, 0, -PI / 2, L.b]]) { const [wx, wz] = at(L, x, z), ry = L.ry + a; nrm.set(sin(ry), 0, cos(ry)); if (r.direction.dot(nrm) >= -.02) continue; wall.setFromNormalAndCoplanarPoint(nrm, hit.set(wx, 0, wz)); const q = r.intersectPlane(wall, hit); if (!q) continue; const d = q.distanceTo(r.origin), [u, w] = local(L, q.x, q.z), along = a ? w : u; if (abs(along) > half + .6 || d > best) continue; best = d; const m = clamp(sn(along), -half + f.size[0], half - f.size[0]); h.x = a ? x : m; h.z = a ? m : z; h.r = a; h.y = clamp(sn(q.y - ground(L)), f.high + .1, 3.0 - f.high) } ok = best < 1e9
  } else {
    floor.constant = -(ground(L) + (f.hang ? ceiling(L) - .7 : 0)); let p = r.intersectPlane(floor, hit), y = f.hang ? ceiling(L) : 0
    if (f.small) { const o = under(h.old), i = o?.object.userData.it, q = i && FURNITURE[i.k]; if (q?.top) { floor.constant = -(ground(L) + q.top); p = r.intersectPlane(floor, hit) ?? p; y = q.top } } if (!p) return
    let [u, w] = local(L, p.x, p.z), ex = f.size[0] * abs(cos(h.r)) + f.size[1] * abs(sin(h.r)), ez = f.size[0] * abs(sin(h.r)) + f.size[1] * abs(cos(h.r)); const fine = y && f.small ? .02 : g; u = round(u / fine) * fine; w = round(w / fine) * fine
    if (f.back) { // ryggen mot väggen, om man är i närheten
      const near = [[w + L.b, 0], [u + L.a, PI / 2], [L.a - u, -PI / 2]].sort((a, b) => a[0] - b[0])[0]; if (near[0] < f.size[1] + .75 && !h.turned) { h.r = near[1]; ex = f.size[0] * abs(cos(h.r)) + f.size[1] * abs(sin(h.r)); ez = f.size[0] * abs(sin(h.r)) + f.size[1] * abs(cos(h.r)) } if (near[0] < f.size[1] + .5 && abs(Math.atan2(sin(h.r - near[1]), cos(h.r - near[1]))) < .1) { if (near[1] === 0) w = -L.b + f.size[1]; else u = Math.sign(-near[1]) * (L.a - f.size[1]) } }
    h.x = clamp(u, -L.a + ex, L.a - ex); h.z = clamp(w, -L.b + ez, L.b - ez); h.y = y
  }
  h.why = ok ? blockedBy(L, h.k, h.x, h.z, h.r, h.y, h.old) : 'Hang it on a wall.'; h.ok = !h.why; const [x, z] = at(L, h.x, h.z), m = h.m, y = ground(L) + h.y + (h.ok ? .015 : .05); m.position.x += (x - m.position.x) * (m.userData.on ? .45 : 1); m.position.z += (z - m.position.z) * (m.userData.on ? .45 : 1); m.position.y += (y - m.position.y) * (m.userData.on ? .45 : 1); const dr = Math.atan2(sin(L.ry + h.r - m.rotation.y), cos(L.ry + h.r - m.rotation.y)); m.rotation.y += dr * (m.userData.on ? .35 : 1); m.userData.on = true; m.material.userData.u.tint.value.set(h.ok ? '#dcffd8' : '#ff9a8a')
}
const glow = (i, c) => G.premises.live.get(i)?.m.material.userData.u.tint.value.set(c ?? '#ffffff')
function tick(dt) { if (!mine(D.L.id) || !G.player.alive || G.law.wanted.has(G.player)) return finish(); aim(); if (D.tipT > 0 && (D.tipT -= dt) <= 0) tip(''); if (queue.length) { const [id, k, w, c] = queue.shift(); if (!pics[id]) { pics[id] = snap(k, w, c); D.el.querySelectorAll(`[data-p="${id}"]`).forEach(m => { m.src = pics[id] }) } } }
