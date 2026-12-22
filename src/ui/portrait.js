/** Klassporträtten renderas av de riktiga modellerna, en gång. */
import * as T from 'three'
import { G } from '../core/game.js'
import { classes } from '../combat/classes.js'
import { person } from '../actors/humanoid.js'
import { Animator } from '../actors/animator.js'

const shots = {}
const pose = { swordsman: ['slash1', .07], knight: ['heavy1', .3], hunter: ['draw', .6], mage: ['raise', .36], alchemist: ['throw', .1] }
export function portrait(id) {
  return shots[id] ??= (() => {
    const w = 330, h = 440, r = G.renderer, S = new T.Scene(), cam = new T.PerspectiveCamera(29, w / h, .1, 30), rt = new T.WebGLRenderTarget(w, h, { samples: 4 }); S.background = new T.Color(['#8ea37c', '#a08a78', '#8c9a6a', '#7f86a6', '#a5936d'][Object.keys(pose).indexOf(id)])
    S.add(new T.HemisphereLight('#dfeaff', '#7a6788', 1.75)); const l = new T.DirectionalLight('#fff0dc', 2.3); l.position.set(3, 6, 6); S.add(l)
    const c = classes[id], rig = person({ hair: 'messy', hairColor: '#2a2434', ...c.look({}) }), a = new Animator(rig, c.stance); a.blink = 9; for (let i = 0; i < 30; i++) a.update(.03); a.play(pose[id][0]); for (let t = 0; t < pose[id][1]; t += .01) a.update(.01); rig.root.rotation.y = id === 'hunter' ? .9 : .35; S.add(rig.root); cam.position.set(0, 1.75, 5.6); cam.lookAt(0, 1.25, 0); S.updateMatrixWorld(true)
    const old = r.getRenderTarget(), px = new Uint8Array(w * h * 4); r.setRenderTarget(rt); r.clear(); r.render(S, cam); r.readRenderTargetPixels(rt, 0, 0, w, h, px); r.setRenderTarget(old); rt.dispose()
    const cv = document.createElement('canvas'); cv.width = w; cv.height = h; const g = cv.getContext('2d'), im = g.createImageData(w, h), enc = v => { v /= 255; return 255 * (v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055) }; for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = ((h - 1 - y) * w + x) * 4, o = (y * w + x) * 4; im.data[o] = enc(px[i]); im.data[o + 1] = enc(px[i + 1]); im.data[o + 2] = enc(px[i + 2]); im.data[o + 3] = 255 } g.putImageData(im, 0, 0); return cv.toDataURL('image/jpeg', .9)
  })()
}
