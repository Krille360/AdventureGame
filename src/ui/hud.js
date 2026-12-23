/** Allt som ligger ovanpå spelvärlden. */
import * as T from 'three'
import { G } from '../core/game.js'
import { nameOf } from '../systems/minds.js'
import { s, level, xpFor, rank } from '../core/state.js'
import { zoneName, camps, isSafe, hallAt, realms } from '../world/map.js'
import { icon, itemIcon } from './icons.js'
import { drawRadar } from './atlas.js'
import { goal, tracker } from '../systems/quests.js'
import { buffName, items, have, eatBest } from '../systems/larder.js'
import { fishing, sip, skinMax } from '../systems/wilds.js'
import { camp } from './market.js'
import { skyName } from '../world/weather.js'
import { toggle as brolly } from '../systems/umbrella.js'
import { law } from '../systems/law.js'
import { dist, clamp, max } from '../core/math.js'
import { bust } from './portrait.js'

const $ = q => document.querySelector(q), v = new T.Vector3()
const ROWS = [[['r', 'R'], ['g', 'G'], ['v', 'V'], ['t', 'T']], [['dodge', 'F'], ['z', 'Z'], ['x', 'X'], ['c', 'C'], ['q', 'Q', 'ult'], ['rmb', 'RMB', 'big'], ['lmb', 'LMB', 'big']]], KEYS = ROWS.flat()
export class HUD {
  constructor() {
    const h = this.el = $('#hud')
    h.innerHTML = `<div id="labels"></div><div id="fallen">You have fallen</div>
      <svg id="reticle" viewBox="0 0 26 26"><g stroke="currentColor" fill="none" stroke-width="2.200" stroke-linecap="round"><path d="M13 1v5M13 20v5M1 13h5M20 13h5"/><circle cx="13" cy="13" r="1"/></g></svg>
      <div id="me"><div id="face"></div><div class="bars"><div class="row"><b id="who">Kai</b><span id="rank"></span></div><div class="bar" id="hp"><i class="lag"></i><i class="fill"></i><i class="shield"></i></div><div class="bar" id="res"><i></i></div><div class="bar" id="exp"><i></i></div><div id="nums"><span></span><span></span></div><div id="body"><span title="Hunger" class="food"><i></i></span><span title="Thirst" class="water"><i></i></span><span title="Warmth" class="warmth"><i></i></span></div></div></div>
      <div id="wanted" hidden></div><div id="buffs"></div><button id="quest"><b></b><span></span></button><div id="crew"></div>
      <button id="radar" aria-label="Open map"><canvas width="312" height="312"></canvas></button><div id="tools"><button id="bMenu" aria-label="Menu">☰</button><button id="bBag" aria-label="Bag">B</button><button id="bClass" aria-label="Stats">I</button></div><div id="clock"></div>
      <div id="boss"><b></b><em></em><div class="bar"><i class="lag"></i><i class="fill"></i></div><div class="bar poise"><i></i></div></div>
      <div id="zone"></div><div id="toast" role="status"></div><div id="shout"></div><div id="sys" role="status"></div><button id="act" hidden></button><button id="act2" hidden></button><div id="reel" hidden><b></b><div class="bar tension"><i></i></div><div class="bar line"><i></i></div></div><button id="lock" hidden>Click to play</button><div id="gains"></div>
      <div id="quick"></div><div id="keys"><span><kbd>I</kbd> Stats</span><span><kbd>K</kbd> Skills</span><span><kbd>B</kbd> Bag</span><span><kbd>J</kbd> Journal</span><span><kbd>M</kbd> Map</span><span><kbd>Y</kbd> Horse</span><span><kbd>Shift</kbd> Sprint</span></div><div id="sora" hidden><b>Sora</b><div class="bar"><i></i></div><div class="bar res"><i></i></div></div><div id="night"></div>
      <div id="joy"><div id="nub"></div></div><button id="jump" aria-label="Jump">▲</button><div id="skills"></div>`
    this.wearFace()
    this.pops = []; this.nodes = []; this.t = {}; this.gloom = 0; this.tick = 0; this.radar = $('#radar canvas'); this.refreshSkills()
  }
  /** Hjältens eget ansikte i hörnet. */
  wearFace() { try { $('#face').style.backgroundImage = `url(${bust(s.hero.look, G.player.clsId)})` } catch { /* utan bild går det också */ } }
  /** Systemfönster som glider in mitt på skärmen, för de stora ögonblicken. */
  system(title, lines) { const e = $('#sys'); e.innerHTML = `<h4>${title}</h4>${lines.map(t => `<p>${t}</p>`).join('')}`; e.classList.remove('on'); void e.offsetWidth; e.classList.add('on'); clearTimeout(this.sysT); this.sysT = setTimeout(() => e.classList.remove('on'), 4600) }
  refreshSkills() {
    const p = G.player, c = p.cls, box = $('#skills'), sig = c.name +  KEYS.map(([k]) => p.slots[k]?.id ?? '-').join(); if (this.sig !== sig) {
      if (this.sig) this.wearFace(); this.sig = sig; box.innerHTML = ROWS.map(row => `<div class="rowk">${row.map(([k, n, big = '']) => [k, n, big, p.slots[k]]).map(([k, n, big, q]) => `<div class="slot ${big}"><button class="skill ${q ? '' : 'none'}" data-k="${k}" title="${q ? `${q.name}: ${q.desc}` : 'Not learned yet'}">${icon(q ? q.icon : 'lock')}<span class="cd"></span></button><kbd>${n}</kbd></div>`).join('')}</div>`).join('')
      box.querySelectorAll('.skill').forEach(b => { const k = b.dataset.k; b.onpointerdown = e => { e.preventDefault(); G.input.touchAim(); p.press(k) }; b.onpointerup = b.onpointercancel = () => p.release(k) }); this.btn = Object.fromEntries([...box.querySelectorAll('.skill')].map(b => [b.dataset.k, [b, b.querySelector('.cd')]])); document.documentElement.style.setProperty('--res', c.res.color)
    }
    if (p.brews && p.clsId === 'alchemist') this.btn.lmb[0].style.color = p.brews[(p.brew ?? 0) % p.brews.length].color; else this.btn.lmb[0].style.color = ''
  }
  popup(p, text, cls = '') { if (this.pops.length > 34) this.pops.shift(); this.pops.push({ p: new T.Vector3(p.x + (Math.random() - .5) * .5, p.y + (cls === 'pain' || cls === 'heal' ? 2.3 : .3), p.z), text, cls: 'pop ' + cls, t: 0, life: ['gold', 'alarm'].includes(cls) ? 1.1 : .75 }) }
  /** Tips som bara visas en gång. */
  hint(id, t) { if (s.tips[id] > 1) return; s.tips[id] = (s.tips[id] ?? 0) + 1; this.tell(t) }
  nap() { const n = $('#night'); n.classList.add('on'); setTimeout(() => n.classList.remove('on'), 1100) }
  tell(t) { this.#flash('#toast', t, 3.2) }
  shout(who, t) { $('#shout').innerHTML = `<small>${who}</small>${t}`; this.#flash('#shout', null, 3.6) }
  #flash(q, t, life) { const e = $(q); if (t != null) e.textContent = t; e.style.opacity = 1; this.t[q] = life }
  loot(it, n) { const d = document.createElement('div'); d.textContent = `+${n} ${it.name ?? it}`; const g = $('#gains'); g.append(d); while (g.children.length > 6) g.firstChild.remove(); setTimeout(() => d.remove(), 3000) }
  pain(k) { G.post.u.hurt.value = max(G.post.u.hurt.value, k) }
  dim(t) { this.gloom = t }
  /** Döden är på riktigt. En förlust i ringen är bara en förlust: den visas en stund och är glömd. */
  fallen() { const e = $('#fallen'); clearTimeout(this.lostT); e.className = 'on'; e.textContent = 'You have fallen' } risen() { if (!$('#fallen').classList.contains('lost')) $('#fallen').className = '' }
  lost(t = 'You have lost') { const e = $('#fallen'); e.textContent = t; e.className = 'on lost'; clearTimeout(this.lostT); this.lostT = setTimeout(() => { e.className = 'lost' }, 2600) }

  /** Text fäst vid en punkt i världen. */
  #label(pos, y, html, cls = '') {
    v.set(pos.x, pos.y + y, pos.z).project(G.camera); if (v.z > 1 || Math.abs(v.x) > (G.split ? .98 : 1.05) || Math.abs(v.y) > 1.05) return; const W = G.split ? innerWidth / 2 : innerWidth
    let n = this.nodes[this.used]; if (!n) { n = { el: document.createElement('div'), html: '', cls: '' }; $('#labels').append(n.el); this.nodes.push(n) } this.used++
    if (n.html !== html) { n.el.innerHTML = html; n.html = html } if (n.cls !== cls) { n.el.className = cls; n.cls = cls } if (n.off) { n.el.hidden = false; n.off = false }
    n.el.style.transform = `translate(${((v.x + 1) / 2 * W).toFixed(1)}px,${((1 - v.y) / 2 * innerHeight).toFixed(1)}px) translate(-50%,-100%)`
  }
  update(dt) {
    const p = G.player, P = p.pos; this.used = 0
    for (const q in this.t) if ((this.t[q] -= dt) <= 0) { $(q).style.opacity = 0; delete this.t[q] }
    const u = G.post.u; u.hurt.value = max(p.alive && p.life < p.max * .25 ? .35 + Math.sin(G.time * 5) * .12 : 0, u.hurt.value - dt * 1.8); this.gloom -= dt; u.dim.value += ((this.gloom > 0 ? 1 : 0) - u.dim.value) * Math.min(1, dt * 4)
    // namn och liv: bara det som är relevant
    let D = $('#drill'); if (G.drill && !D) { D = document.createElement('div'); D.id = 'drill'; $('#hud').append(D) } if (D) { if (!G.drill) D.remove(); else D.innerHTML = `<span>${Math.ceil(G.drill.t)} s</span><span>${G.drill.score} points</span>` }
    const g = G.waypoint?.t > G.time ? dist(G.waypoint, P) < 5 ? (G.waypoint = null, goal()) : { x: G.waypoint.x, z: G.waypoint.z } : goal(), foes = G.enemies.filter(a => a.active && !a.dead && !a.dragon).map(a => [dist(a.pos, P), a]).filter(([d, a]) => d < 13 || a.state === 'fight' && d < 32 || a === p.aim.target).sort((a, b) => a[0] - b[0]).slice(0, 14)
    for (const [d, a] of foes) this.#label(a.pos, a.height + .25, `${d < 16 || a === p.aim.target ? `<span class="rk">${a.rank}</span>${a.st.hare > 0 ? 'Startled Hare' : a.name}` : ''}<div class="hp"><i style="width:${Math.ceil(a.hp / a.max * 100)}%"></i></div>`)
    for (const a of G.animals) if (a.active && !a.dead && (a.hp < a.max || a === p.aim.target)) this.#label(a.pos, a.height + .1, `${a.name}<div class="hp"><i style="width:${Math.ceil(a.hp / a.max * 100)}%"></i></div>`)
    const room = hallAt(P.x, P.z); for (const n of G.folk) { if (!n.active || n.dead) continue; const d = dist(n.pos, P); if (d > 30 || n.role !== 'guard' && hallAt(n.pos.x, n.pos.z) !== room) continue; const hot = law.wanted.size && n.role === 'guard' && n.foe, bar = n.hp < n.max && d < 24 ? `<div class="hp"><i style="width:${Math.ceil(n.hp / n.max * 100)}%"></i></div>` : ''; if (n.line && d < 18) this.#label(n.pos, 2.55, `<q>${n.line}</q>`, 'say'); else if ((n.named || n.keeper) && !n.sit && d < 13 || n === p.aim.target && d < 16 || hot || bar) this.#label(n.pos, 2.5, `<span class="${hot ? 'foe' : 'pal'}">${nameOf(n)}</span>${n.title && d < 13 ? `<small>${n.title}</small>` : ''}${bar}`) }
    for (const f of G.fighters) if (f !== p && f.alive !== false && dist(f.pos, P) < 34) this.#label(f.pos, f.height + (f.mount ? 1.4 : .3), f.rogue ? `<span class="foe">${f.rank ? `<span class="rk">${f.rank}</span>` : ''}${f.name}</span><div class="hp"><i style="width:${Math.ceil(f.life / f.max * 100)}%"></i></div>` : `<span class="pal">${f.name}</span>`)
    if (g && dist(g, P) > 9 && dist(g, P) < 90) this.#label({ x: g.x, y: g.y ?? P.y, z: g.z }, 4, `<span class="way">▼</span><br>${Math.round(dist(g, P))} m`)
    this.pops = this.pops.filter(o => (o.t += dt) < o.life); for (const o of this.pops) this.#label(o.p, o.t * 1.5, String(o.text), o.cls)
    for (let i = this.used; i < this.nodes.length; i++) if (!this.nodes[i].off) { this.nodes[i].el.hidden = true; this.nodes[i].off = true }
    // sikte
    const R = $('#reticle'); const tgt = p.aim.target, pal = tgt?.friendly?.(p); R.classList.toggle('hot', !!tgt && !pal); R.classList.toggle('pal', !!pal); R.querySelector('circle').setAttribute('r', p.held.draw != null ? 11 - clamp(p.held.draw / .55) * 9 : 1)
    for (const k in this.btn) { const [b, c] = this.btn[k], S = p.slots[k], cd = p.cd[k] ?? 0, t = cd > .15 && k !== 'lmb' ? cd > 1 ? Math.ceil(cd) : cd.toFixed(1) : ''; if (c.textContent !== String(t)) c.textContent = t; b.classList.toggle('off', !!S?.cost && p.res < S.cost); b.classList.toggle('on', p.held[k] != null); if (k === 'q') b.classList.toggle('full', !!S && p.res >= S.cost && cd <= 0) }
    this.#reel(); if ((this.tick -= dt) > 0) return; this.tick = .1
    const set = (q, k) => { $(q).style.transform = `scaleX(${clamp(k)})` }, L = level()
    set('#hp .fill', p.life / p.max); set('#hp .lag', p.life / p.max); set('#hp .shield', p.shield / p.max); set('#res i', p.res / p.pool); set('#exp i', (s.exp - xpFor(L)) / (xpFor(L + 1) - xpFor(L)))
    $('#rank').textContent = 'Rank ' + rank(); $('#who').textContent = `${s.hero.name} · ${p.cls.name}`; const N = $('#nums').children; N[0].textContent = `Lv ${L} · ${Math.ceil(p.life)} / ${p.max}`; N[1].textContent = `${s.gold.toLocaleString('en')} gold`; this.#quick(); const NB = $('#body').children; [s.food, s.water, s.warmth].forEach((v, i) => { NB[i].firstChild.style.transform = `scaleX(${clamp(v / 100)})`; NB[i].classList.toggle('low', v < 25) })
    const W = $('#wanted'), owe = law.owed(); W.hidden = !owe && !law.wanted.has(p); if (!W.hidden) { W.className = law.wanted.has(p) ? 'on' : ''; W.textContent = law.wanted.has(p) ? `Wanted · ${law.owed(law.where)} gold` : `Bounty ${owe} gold` }
    const so = $('#sora'); so.hidden = !G.split; if (G.split) { const b = G.buddy; so.querySelectorAll('i')[0].style.transform = `scaleX(${clamp(b.life / b.max)})`; so.querySelectorAll('i')[1].style.transform = `scaleX(${clamp(b.res / b.pool)})` } this.el.classList.toggle('split', !!G.split)
    $('#buffs').innerHTML = Object.entries(p.buffs).filter(([k]) => buffName(k)).map(([k, t]) => `<span>${buffName(k)} ${Math.ceil(t)}</span>`).join('') + (p.sick > 0 ? '<span class="bad">Queasy</span>' : '') + (p.burn > 0 ? '<span class="bad">Burning</span>' : '') + (p.slow > 0 ? '<span class="bad">Chilled</span>' : '')
    const [a, b] = tracker(), Q = $('#quest'); Q.children[0].textContent = a; Q.children[1].textContent = b + (g ? ` · ${Math.round(dist(g, P))} m` : '')
    $('#crew').innerHTML = G.fighters.filter(f => f !== p && !f.rogue && (!f.rival || f.follow > G.time) && !f.bout).map(f => `<div>${f.name}<div class="bar"><i style="transform:scaleX(${clamp(f.life / f.max)})"></i></div></div>`).join('')
    const boss = G.enemies.filter(e => e.boss && e.active && !e.dead && (e.dragon ? e.state !== 'sleep' && e.state !== 'parley' : e.state === 'fight') && dist(e.pos, P) < 75).sort((a, b) => dist(a.pos, P) - dist(b.pos, P))[0] ?? (G.duel?.alive ? Object.assign(G.duel, { hp: G.duel.life }) : null), B = $('#boss'); G.boss = boss; B.classList.toggle('on', !!boss)
    if (boss) { B.children[0].textContent = boss.name; B.children[1].textContent = boss.rank; set('#boss .fill', boss.hp / boss.max); set('#boss .lag', boss.hp / boss.max); $('#boss .poise').hidden = !boss.dragon; if (boss.dragon) set('#boss .poise i', boss.poise / (100 + boss.phase * 25)) }
    const land = law.here, z = zoneName(P); if (land !== this.land) { const first = this.land === undefined; this.land = land; if (!first) { const r = realms[land], e = $('#zone'); this.zone = z; e.innerHTML = `<span style="color:${r.pale}">${r.name}</span><small>${r.sub ?? 'Welcome back across the border'}</small>`; e.style.opacity = 1; this.t['#zone'] = 4; G.audio.play('horn', null, .35) } } else if (z !== this.zone) { this.zone = z; const c = camps.find(c => c.name === z), e = $('#zone'); e.innerHTML = z + (c && !c.leader?.dead ? `<small>Enemy camp · Rank ${c.leader?.rank ?? c.rank ?? 'A'}</small>` : isSafe(P) ? '<small>Safe ground</small>' : ''); e.style.opacity = 1; this.t['#zone'] = 2.6 }
    const hh = (G.day * 24 + 7) % 24; $('#clock').textContent = `${String(Math.floor(hh)).padStart(2, '0')}:${String(Math.floor(hh % 1 * 6) * 10).padStart(2, '0')} · ${skyName()} · ${z}`
    drawRadar(this.radar)
  }
  #quick() { const h = s.quick.map((id, i) => `<div class="${id && have(id) ? '' : 'out'}">${id ? itemIcon(items[id]) : ''}<kbd>${i + 1}</kbd><b>${id ? have(id) : ''}</b></div>`).join('') + `<div class="util" title="Eat">${icon('meat')}<kbd>5</kbd></div><div class="util" title="Make camp">${icon('tent')}<kbd>6</kbd></div><div class="util ${s.skin ? '' : 'out'}" title="Drink from your waterskin, ${s.skin} of ${skinMax()} sips left">${icon('drop')}<kbd>7</kbd><b>${s.skin}</b></div>${s.umbrella ? `<div class="util ${s.brolly ? '' : 'out'}" title="Umbrella">${icon('umbrella')}<kbd>9</kbd></div>` : ''}`; if (h !== this.qh) { this.qh = h; $('#quick').innerHTML = h; [...$('#quick').children].forEach((d, i) => { d.onpointerdown = e => { e.preventDefault(); i < 4 ? G.quick(i) : i === 4 ? eatBest() : i === 5 ? camp() : i === 6 ? sip() : brolly() } }) } }
  /** Fiskekampen: hur spänd linan är och hur långt fisken är från land. */
  #reel() { const a = fishing(), e = $('#reel'), on = !!a && a.state !== 'fly'; if (e.hidden === on) e.hidden = !on; if (!on) return; const f = a.state === 'fight'; e.className = a.state + (a.tension > .8 ? ' hot' : ''); const t = f ? 'Hold to reel, let go when it strains' : a.state === 'bite' ? 'NOW!' : 'Waiting for a bite'; if (e.firstChild.textContent !== t) e.firstChild.textContent = t; e.children[1].firstChild.style.transform = `scaleX(${f ? clamp(a.tension) : 0})`; e.children[2].firstChild.style.transform = `scaleX(${f ? clamp(a.reel) : 0})` }
  prompt(t, fn, t2, fn2) { const q = $('#act2'); this.other = fn2; if (q.hidden !== !fn2) q.hidden = !fn2; const h2 = `<kbd>${G.buddy ? 8 : 'O'}</kbd>${t2}`; if (fn2 && this.pt2 !== h2) { q.innerHTML = h2; this.pt2 = h2 } q.onclick = () => this.other?.(); const e = $('#act'); this.action = fn; e.hidden = !fn; const h = `<kbd>E</kbd>${t}`; if (fn && this.pt !== h) { e.innerHTML = h; this.pt = h } e.onclick = () => this.action?.() }
}
