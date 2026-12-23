/**
 * Själva arket som alla menyer ritas på. Varje sida läggs i en historik, så att
 * man alltid kan backa ett steg. Esc stänger allt på en gång.
 */
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import mira from '../assets/mira.jpg'
import leon from '../assets/leon.jpg'
import vesper from '../assets/vesper.jpg'

const $ = q => document.querySelector(q), veil = $('#veil'), sheet = $('#sheet'), pics = { mira, leon, vesper }, stack = []
export let locked = false
/** Flikarna som går att hoppa mellan direkt. tab = den som är öppen. */
const TABS = [['stats', 'Stats', 'I'], ['character', 'Skills', 'K'], ['bag', 'Bag', 'B'], ['journal', 'Journal', 'J'], ['party', 'Party', 'P'], ['map', 'Map', 'M']]
export let tab = null
/** Sidorna bakom flikarna, ifyllda av panels.js. */
export const pages = {}
export const jump = id => { G.audio.play('ui'); stack.pop(); pages[id]() }
export const unlock = () => { locked = false }
export const forget = (n = 1) => { stack.length = Math.max(0, stack.length - n) }
export const clean = () => { stack.length = 0 }
export const isOpen = () => !veil.hidden

/** Gör en funktion till en sida i historiken. Samma sida igen ritar om i stället för att staplas. */
export const page = fn => function self(...a) { const i = stack.findIndex(e => e.self === self); if (i >= 0) stack.length = i; stack.push({ self, a }); fn(...a) }
export function back() { if (locked) return; stack.pop(); const p = stack.pop(); G.audio.play('page'); p ? p.self(...p.a) : close() }
export function close(viaEsc) { if (veil.hidden || locked) return; stack.length = 0; tab = null; veil.hidden = true; sheet.className = ''; G.paused = false; save(); G.input.resume(viaEsc === true) }

/** opts: [[text, funktion, avstängd]], första är huvudvalet */
export function open(title, body, opts = [], { pic, wide, must, skin = '', on = null } = {}) {
  const keep = !veil.hidden && sheet.dataset.t === title ? sheet.scrollTop : 0
  G.paused = true; if (veil.hidden) { G.input.suspend(); G.audio.play('page') } veil.hidden = false; locked = !!must; tab = on; if (on) { skin = 'system'; wide = true } sheet.className = `${wide ? 'wide' : ''} ${skin}`; sheet.dataset.t = title
  sheet.innerHTML = `<nav>${stack.length > 1 ? '<button class="back">← Back</button>' : '<span></span>'}${on ? `<div class="tabs" role="tablist">${TABS.map(([id, n, k]) => `<button role="tab" aria-selected="${id === on}" data-tab="${id}">${n}<kbd>${k}</kbd></button>`).join('')}</div>` : ''}${must ? '' : '<button class="x" aria-label="Close">Close <kbd>Esc</kbd></button>'}</nav>${pic ? `<div class="pic" style="background-image:url(${pics[pic]})"></div>` : ''}<h2>${title}</h2>${body}<div class="opts"></div>`
  sheet.querySelector('.back')?.addEventListener('click', back); sheet.querySelector('.x')?.addEventListener('click', () => close()); const o = sheet.querySelector('.opts')
  sheet.querySelectorAll('[data-tab]').forEach(b => { b.onclick = () => b.dataset.tab !== tab && jump(b.dataset.tab) })
  for (const [t, fn, off] of opts) { const b = document.createElement('button'); b.textContent = t; b.disabled = !!off; b.onclick = () => { G.audio.play('ui'); (fn ?? close)() }; o.append(b) } sheet.scrollTop = keep; return sheet
}
export const list = (box, rows) => { for (const [html, fn, cls, off] of rows) { const b = document.createElement('button'); b.innerHTML = html; b.className = cls ?? ''; b.disabled = !!off; b.onclick = () => { G.audio.play('ui'); fn() }; box.append(b) } }
export const poor = c => { G.audio.play('deny'); G.hud.tell(`You are ${(c - s.gold).toLocaleString('en')} gold short.`) }
export const row = (a, small, right) => `<span>${a}<br><small>${small}</small></span><small class="r">${right}</small>`
export const wallet = () => `<p class="soft">You have ${s.gold.toLocaleString('en')} gold.</p>`
export const money = n => Math.round(n).toLocaleString('en')
export const buy = (c, fn, again) => () => { if (s.gold < c) return poor(c); s.gold -= c; G.audio.play('coin'); fn(); save(); again() }
export const refused = who => open(who, '<p>“I do not serve people who are being chased by the guards. Come back when you are boring again.”</p>', [['Leave', () => close()]])
