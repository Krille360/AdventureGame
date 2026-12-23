/** Porträtt som renderas av de riktiga modellerna. */
import * as T from 'three'
import { G } from '../core/game.js'
import { classes } from '../combat/classes.js'
import { person } from '../actors/humanoid.js'
import { Animator } from '../actors/animator.js'
import { discard } from '../gfx/kit.js'

const shots = {}, faces = { swordsman: { sex: 'm', muscle: .5, show: 1, hair: 'messy', hairColor: '#2a2434' }, knight: { sex: 'f', show: 1, hair: 'braid', hairColor: '#e0bb5c' }, hunter: { sex: 'f', show: 2, hair: 'tail', hairColor: '#8a4a30', eyes: '#5a8a5a' }, mage: { sex: 'f', show: 2, bust: .6, hair: 'long', hairColor: '#7a5ac0', eyes: '#8a62b0' }, alchemist: { sex: 'm', show: 1, hair: 'wolf', hairColor: '#dfe6ea', eyes: '#4fb0a8' }, smith: { sex: 'm', show: 2, muscle: 1, hair: 'short', hairColor: '#8a4a30', beard: true } }
const pose = { swordsman: ['slash1', .07], knight: ['heavy1', .3], hunter: ['draw', .6], mage: ['raise', .36], alchemist: ['throw', .1] }
/** Hela utseendet för en hjälte: kropp och ansikte ur look, kläder ur klassen. */
export const dressed = (look, cls, gear = { w: 1, a: 1 }) => ({ fine: true, hair: 'messy', hairColor: '#2a2434', ...look, ...(classes[cls]?.look(look) ?? look.kit), wt: gear.w, at: gear.a })
/** Ritar en figur till en bild. at/look = kamera och blickpunkt, clip = [rörelse, tid]. */
export function snapshot(opts, { w = 330, h = 440, fov = 26, at = [0, 1.7, 5.2], look = [0, 1.3, 0], turn = .35, clip, stance = 'none', bg = '#8ea37c', mood = 0, speed = 0, guard = 0, air = false } = {}) {
  const r = G.renderer, S = new T.Scene(), cam = new T.PerspectiveCamera(fov, w / h, .1, 30), rt = new T.WebGLRenderTarget(w, h, { samples: 4 }); S.background = new T.Color(bg)
  S.add(new T.HemisphereLight('#dfeaff', '#7a6788', 1.75)); const l = new T.DirectionalLight('#fff0dc', 2.3); l.position.set(3, 6, 6); S.add(l)
  const rig = person(opts), a = new Animator(rig, stance); a.blink = 9; a.phase = 1; for (let i = 0; i < 30; i++) a.update(.03, { speed, guard, air }); if (clip) { a.play(clip[0]); for (let t = 0; t < clip[1]; t += .01) a.update(.01, { speed, guard, air }) } if (mood) rig.face?.(mood); rig.root.rotation.y = turn; S.add(rig.root); cam.position.set(...at); cam.lookAt(...look); S.updateMatrixWorld(true)
  const old = r.getRenderTarget(), px = new Uint8Array(w * h * 4); r.setRenderTarget(rt); r.clear(); r.render(S, cam); r.readRenderTargetPixels(rt, 0, 0, w, h, px); r.setRenderTarget(old); rt.dispose(); discard(rig)
  const cv = document.createElement('canvas'); cv.width = w; cv.height = h; const g = cv.getContext('2d'), im = g.createImageData(w, h), enc = v => { v /= 255; return 255 * (v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055) }; for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = ((h - 1 - y) * w + x) * 4, o = (y * w + x) * 4; im.data[o] = enc(px[i]); im.data[o + 1] = enc(px[i + 1]); im.data[o + 2] = enc(px[i + 2]); im.data[o + 3] = 255 } g.putImageData(im, 0, 0); return cv.toDataURL('image/jpeg', .9)
}
/** Klassporträtt till klassvalet. */
export const portrait = id => shots[id] ??= snapshot({ fine: true, ...faces[id], ...classes[id].look({}) }, { stance: classes[id].stance, clip: pose[id], turn: id === 'hunter' ? .9 : .35, bg: ['#8ea37c', '#a08a78', '#8c9a6a', '#7f86a6', '#a5936d'][Object.keys(pose).indexOf(id)] })
/** Hjältens ansikte, till HUD och kort. */
export const bust = (look, cls, size = 160) => { const k = look.build?.[1] ?? 1; return shots[JSON.stringify([look, cls, size])] ??= snapshot(dressed({ ...look, kit: { ...look.kit, helm: false } }, cls), { w: size, h: size, fov: 11, at: [.2, 1.96 * k, 3.1], look: [0, 1.9 * k, 0], turn: .28, bg: '#6d8fb0' }) }
/** Hjälten i helfigur med sin utrustning, till statusfönstret. */
export const figure = (look, cls, gear) => shots[JSON.stringify([look, cls, gear])] ??= snapshot(dressed(look, cls, gear), { w: 420, h: 600, fov: 25, at: [0, 1.5, 6.4], look: [0, 1.12, 0], stance: classes[cls].stance, turn: cls === 'hunter' ? .7 : .4, bg: '#0d2747' })
