/** Tangentbord, mus med muslås eller fritt läge, och pekskärm. */
import { G } from './game.js'
import { s, save } from './state.js'
import * as UI from '../ui/panels.js'
import { drink, eatBest, quick } from '../systems/larder.js'
import { fishing, tug, sip } from '../systems/wilds.js'
import { camp } from '../ui/market.js'
import { letGo } from '../systems/premises.js'
import { ride } from '../systems/ride.js'
import { toggle as umbrella } from '../systems/umbrella.js'
import { clamp, hypot } from './math.js'

const $ = q => document.querySelector(q), SK = { KeyF: 'dodge', KeyZ: 'z', KeyX: 'x', KeyC: 'c', KeyR: 'r', KeyG: 'g', KeyV: 'v', KeyT: 't', KeyQ: 'q' }, SORA = { KeyK: 'lmb', KeyL: 'z', KeyO: 'x', KeyU: 'q', KeyI: 'dodge' }
export class Input {
  keys = new Set(); yaw = 0; pitch = .2; zoom = 6.4; joy = [0, 0]; free = false; soft = false; touch = false; edge = 0; want = false
  constructor() {
    const v = this.view = $('#view'), H = $('#hud'); this.lockBtn = $('#lock')
    addEventListener('keydown', e => this.#down(e)); addEventListener('keyup', e => { this.keys.delete(e.code); if (e.code === 'KeyE' || e.code === 'Space') this.reeling = false; if (SK[e.code]) G.player.release(SK[e.code]); if (G.buddy && SORA[e.code]) G.buddy.release(SORA[e.code]) })
    addEventListener('blur', () => this.clear()); addEventListener('contextmenu', e => { if (e.target === v || H.contains(e.target)) e.preventDefault() })
    document.addEventListener('pointerlockchange', () => { if (this.locked) { this.free = this.soft = false; this.hadLock = true } else { this.clear(); if (this.hadLock && !UI.isOpen() && G.running && !this.letGo && performance.now() - this.closed > 500) UI.menu(); else if (!UI.isOpen() && !this.free) this.soft = true; this.letGo = false } this.#hint() })
    document.addEventListener('pointerlockerror', () => { if (performance.now() - this.closed < 2500) this.soft = true; else this.goFree(); this.#hint() })
    document.addEventListener('mousemove', e => { if (UI.isOpen() || this.touch || !G.running) return; if (this.locked || this.free || this.soft) { const x = clamp(e.movementX, -300, 300), y = clamp(e.movementY, -300, 300); this.look(x * s.sens, y * s.sens) } this.edge = this.free ? e.clientX < 24 ? -1 : e.clientX > innerWidth - 24 ? 1 : 0 : 0 })
    addEventListener('mouseup', e => { if (e.button === 3 && UI.isOpen()) { e.preventDefault(); UI.back() } })
    v.addEventListener('pointerdown', e => {
      G.audio.start(); if (UI.isOpen() || !G.running) return
      if (e.pointerType !== 'mouse') { this.setTouch(); this.drag = { id: e.pointerId, x: e.clientX, y: e.clientY }; v.setPointerCapture(e.pointerId); return }
      if (!this.locked && !this.free) { this.grab(); if (!this.soft) return } if (fishing()) { this.reeling = true; tug(); return } G.player.press(e.button === 2 ? 'rmb' : e.button === 0 ? 'lmb' : 'c')
    })
    addEventListener('pointerup', e => { this.reeling = false; if (e.pointerType === 'mouse') { G.player?.release(e.button === 2 ? 'rmb' : 'lmb') } if (this.drag?.id === e.pointerId) this.drag = null })
    v.addEventListener('pointermove', e => { if (this.drag?.id !== e.pointerId) return; this.look((e.clientX - this.drag.x) * .006, (e.clientY - this.drag.y) * .006); this.drag.x = e.clientX; this.drag.y = e.clientY })
    v.addEventListener('wheel', e => { if (s.first) { if (e.deltaY > 0) { s.first = false; this.zoom = 3 } return } if (this.zoom <= 2.4 && e.deltaY < 0 && !G.buddy) { s.first = true; return } this.zoom = clamp(this.zoom + e.deltaY * .005, 2.4, 15) }, { passive: true })
    this.lockBtn.onclick = () => this.grab()
    const J = $('#joy'), stick = e => { const r = J.getBoundingClientRect(), x = e.clientX - r.left - r.width / 2, y = e.clientY - r.top - r.height / 2, l = Math.max(38, hypot(x, y)); this.joy = [x / l, y / l]; $('#nub').style.transform = `translate(${x / l * 36}px,${y / l * 36}px)` }
    J.onpointerdown = e => { J.setPointerCapture(e.pointerId); stick(e) }; J.onpointermove = e => { if (J.hasPointerCapture(e.pointerId)) stick(e) }; J.onlostpointercapture = () => { this.joy = [0, 0]; $('#nub').style.transform = '' }
    $('#jump').onpointerdown = () => G.player.jump(); $('#radar').onclick = UI.map; $('#bMenu').onclick = UI.menu; $('#bBag').onclick = UI.bag; $('#bClass').onclick = UI.stats; $('#quest').onclick = UI.journal; G.quick = quick
    if (matchMedia('(pointer:coarse)').matches && !matchMedia('(any-pointer:fine)').matches) this.setTouch()
  }
  get locked() { return document.pointerLockElement === this.view }
  closed = -9999
  look(x, y) { this.yaw -= x; this.pitch = clamp(this.pitch + y, -1.5, 1.5) }
  setTouch() { this.touch = true; document.body.classList.add('touch'); this.#hint() }
  touchAim() { if (this.touch) { const t = G.player.aim.near; if (t) this.assist = t } }
  /** Be om muslås. Nekas det går vi över till fritt läge utan att störa. */
  grab() { if (this.touch || this.locked) return; const no = () => { if (performance.now() - this.closed < 2500 || this.soft) { this.soft = true; this.#hint() } else this.goFree() }; try { const r = this.view.requestPointerLock?.(); if (r?.catch) r.catch(no); else if (!this.view.requestPointerLock) this.goFree(); setTimeout(() => { if (!this.locked && !this.free && !UI.isOpen()) no() }, 900) } catch { this.goFree() } }
  goFree() { if (this.free || this.touch) return; this.free = true; this.#hint(); G.hud?.tell('Free mouse mode. Move the mouse to look, push the edge of the screen to keep turning.') }
  #hint() { this.lockBtn.hidden = this.locked || this.free || this.soft || this.touch || UI.isOpen() || !G.running; document.body.style.cursor = (this.free || this.soft) && !UI.isOpen() ? 'none' : '' }
  suspend() { this.clear(); this.want = this.locked || this.soft; this.soft = false; if (this.locked) { this.letGo = true; document.exitPointerLock() } this.#hint() }
  /**
   * Efter Esc får webbläsaren inte låsa musen direkt, då släpper den låset igen
   * och menyn skulle öppnas på nytt. Kameran följer musen ändå och låset
   * kommer tillbaka vid nästa klick.
   */
  resume(viaEsc) { this.closed = performance.now(); if (this.want) { if (viaEsc) this.soft = true; else this.grab() } this.#hint() }
  reeling = false
  clear() { this.keys.clear(); this.edge = 0; this.reeling = false; if (G.player) for (const k in { ...G.player.held }) G.player.release(k) }
  #down(e) {
    if (!G.running || e.target.tagName === 'INPUT' && e.code !== 'Escape') return; const c = e.code; if (['Space', 'Tab', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(c)) e.preventDefault(); if (e.repeat) return; G.audio.start()
    if (c === 'Escape' && !UI.isOpen() && letGo()) { e.preventDefault(); return }
    if (c === 'Escape') { e.preventDefault(); if (UI.isOpen()) { if (!UI.locked) UI.close(true) } else if (performance.now() - this.closed > 300) UI.menu(); return }
    if (c === 'Backspace' && UI.isOpen()) { e.preventDefault(); return UI.back() }
    const P = { KeyM: 'map', KeyB: 'bag', KeyJ: 'journal', KeyP: 'party', KeyI: 'stats', KeyK: 'character' }; if (UI.isOpen()) { if (!UI.locked && (P[c] || c === 'KeyE')) P[c] && UI.tab && UI.tab !== P[c] ? UI.jump(P[c]) : UI.close(); return }
    if (G.buddy && SORA[c]) return G.buddy.press(SORA[c]); this.keys.add(c); if (e.ctrlKey || e.metaKey) return
    if (fishing() && (c === 'KeyE' || c === 'Space')) { this.reeling = true; tug(); return }
    if (P[c]) return UI[P[c]](); if (SK[c]) return G.player.press(SK[c])
    if (c === 'Space') G.player.jump(); if (c === 'KeyE') G.hud.action?.(); if (c === 'KeyO' || c === 'Digit8') G.hud.other?.(); if (c === 'KeyH') drink(s.bag.potion2 && G.player.life < G.player.max * .45 ? 'potion2' : 'potion'); if (/^Digit[1-4]$/.test(c)) quick(+c[5] - 1); if (c === 'KeyY') ride(); if (c === 'KeyU') { s.first = !s.first; save(); G.audio.play('ui') } if (c === 'KeyN') { s.pvp = !s.pvp; save(); G.audio.play('ui'); G.hud.tell(s.pvp ? 'Friendly fire is on. Blows land on whoever you aim at.' : 'Friendly fire is off.') } if (c === 'Digit5') eatBest(); if (c === 'Digit6') camp(); if (c === 'Digit7') sip(); if (c === 'Digit9') umbrella(); if (c === 'KeyL') { if (this.free) { this.free = false; this.grab() } else { this.letGo = true; document.exitPointerLock?.(); this.goFree() } }
  }
  /** Shift springer. På pekskärm springer man när spaken trycks längst ut. */
  get sprint() { return this.keys.has('ShiftLeft') || this.keys.has('ShiftRight') || hypot(this.joy[0], this.joy[1]) > .93 }
  /** Rörelseriktning i världen. */
  move(dt) { if (this.free) this.yaw -= this.edge * dt * 2.6; const K = this.keys, a = G.buddy ? 0 : 1, x = K.has('KeyD') - K.has('KeyA') + a * (K.has('ArrowRight') - K.has('ArrowLeft')) + this.joy[0], z = K.has('KeyS') - K.has('KeyW') + a * (K.has('ArrowDown') - K.has('ArrowUp')) + this.joy[1], l = hypot(x, z); if (l < .08) return null; const k = Math.min(1, l) / l, c = Math.cos(this.yaw), q = Math.sin(this.yaw); return { x: (x * c + z * q) * k, z: (z * c - x * q) * k } }
}
