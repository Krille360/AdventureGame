/**
 * Paraplyer av bambu och oljat papper. De hålls i vänster hand, lutas mot vinden,
 * håller regnet borta och fälls ihop så fort svärden kommer fram.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { toon } from '../gfx/toon.js'
import { reach } from '../actors/props.js'
import { sin, cos, TAU, PI, damp, clamp, random, max, hypot } from '../core/math.js'

/** paper = duken, ring = det vita fältet (ormögat), mark = mönstret. */
export const UMBRELLAS = {
  oil: { name: 'Plain Oilpaper Umbrella', price: 90, paper: '#d9b980', ring: '#e9d2a2', mark: null, desc: 'Bamboo and waxed paper. Smells of rain and tea.' },
  snake: { name: 'Red Snake-Eye Umbrella', price: 260, paper: '#a8322e', ring: '#f4ead6', mark: null, desc: 'One white ring on red. Nobody loses you in a crowd.' },
  indigo: { name: 'Indigo Wave Umbrella', price: 320, paper: '#2f4a7a', ring: '#e6e6dc', mark: 'wave', desc: 'The sea, folded forty times.' },
  blossom: { name: 'Blossom Umbrella', price: 480, paper: '#e8b0b8', ring: null, mark: 'flower', desc: 'Painted by hand, one petal at a time.' },
  bamboo: { name: 'Green Bamboo Umbrella', price: 420, paper: '#5e7f4d', ring: '#dfe6c8', mark: 'leaf', desc: 'Quiet as a garden.' },
  night: { name: 'Black Crane Umbrella', price: 1900, paper: '#231d2b', ring: null, mark: 'crane', desc: 'Gold cranes on black lacquer. For very important puddles.' },
}
const R = .74, H = .27, arts = {}, models = {}
/** Målar duken: spröt, ring och mönster, sett uppifrån. */
export function art(id) {
  return arts[id] ??= (() => { const U = UMBRELLAS[id], c = document.createElement('canvas'), n = 512; c.width = c.height = n; const g = c.getContext('2d'), M = n / 2; g.translate(M, M); g.fillStyle = U.paper; g.fillRect(-M, -M, n, n)
    if (U.ring) { g.strokeStyle = U.ring; g.lineWidth = 58; g.beginPath(); g.arc(0, 0, 150, 0, TAU); g.stroke() } g.lineCap = 'round'; const gold = '#d9a94a', pale = '#fbf1ea'
    if (U.mark === 'flower') for (let i = 0; i < 22; i++) { const a = i * 2.4, r = 60 + (i * 47) % 180, q = 13 + (i % 3) * 7; g.save(); g.translate(sin(a) * r, cos(a) * r); g.rotate(a); g.fillStyle = i % 3 ? pale : '#c9566a'; for (let k = 0; k < 5; k++) { g.rotate(TAU / 5); g.beginPath(); g.ellipse(0, -q * .62, q * .42, q * .6, 0, 0, TAU); g.fill() } g.fillStyle = gold; g.beginPath(); g.arc(0, 0, q * .22, 0, TAU); g.fill(); g.restore() }
    if (U.mark === 'wave') { g.strokeStyle = '#8fb0d0'; g.lineWidth = 4; for (let k = 0; k < 24; k++) { g.save(); g.rotate(k / 24 * TAU); for (let q = 0; q < 3; q++) { g.beginPath(); g.arc(0, -216, 28 - q * 8, PI * .05, PI * .95, true); g.stroke() } g.restore() } }
    if (U.mark === 'leaf') { g.fillStyle = '#2f4f34'; for (let k = 0; k < 9; k++) { g.save(); g.rotate(k / 9 * TAU + .2); g.translate(0, -196 + (k % 2) * 26); for (let q = -2; q <= 2; q++) { g.save(); g.rotate(q * .42); g.beginPath(); g.moveTo(0, 0); g.quadraticCurveTo(9, 24, 0, 58); g.quadraticCurveTo(-9, 24, 0, 0); g.fill(); g.restore() } g.restore() } }
    if (U.mark === 'crane') { g.strokeStyle = gold; g.fillStyle = gold; for (let k = 0; k < 5; k++) { g.save(); g.rotate(k / 5 * TAU); g.translate(0, -150); g.beginPath(); g.moveTo(-58, -8); g.quadraticCurveTo(-24, -46, 0, 0); g.quadraticCurveTo(24, -46, 58, -8); g.quadraticCurveTo(26, -12, 6, 22); g.lineTo(-6, 22); g.quadraticCurveTo(-26, -12, -58, -8); g.fill(); g.lineWidth = 5; g.beginPath(); g.moveTo(0, 0); g.quadraticCurveTo(-4, -26, 8, -42); g.stroke(); g.restore() } g.lineWidth = 6; g.beginPath(); g.arc(0, 0, 244, 0, TAU); g.stroke() }
    g.strokeStyle = 'rgba(40,24,20,.30)'; g.lineWidth = 2.4; for (let k = 0; k < 36; k++) { const a = k / 36 * TAU; g.beginPath(); g.moveTo(sin(a) * 20, cos(a) * 20); g.lineTo(sin(a) * 254, cos(a) * 254); g.stroke() } g.fillStyle = '#2a1f28'; g.beginPath(); g.arc(0, 0, 22, 0, TAU); g.fill()
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.anisotropy = 4; return t })()
}
let bones = null
/** Själva paraplyet. Skaftet går längs +z från handens grepp. */
function build(id) {
  if (!bones) { // spröt, skaft och topp delas av alla
    const seg = 36, P = [], U = [], I = [], ringN = 7; for (let i = 0; i <= ringN; i++) for (let j = 0; j <= seg * 2; j++) { const t = i / ringN, a = j / (seg * 2) * TAU, r = R * t, dip = j % 2 ? .012 * t : 0; P.push(sin(a) * r * (j % 2 ? .985 : 1), cos(a) * r * (j % 2 ? .985 : 1), H * (1 - t ** 1.35) - dip); U.push(.5 + sin(a) * t * .49, .5 + cos(a) * t * .49); if (i && j) { const w = seg * 2 + 1, q = (i - 1) * w + j - 1; I.push(q, q + w, q + 1, q + 1, q + w, q + w + 1) } }
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); g.setAttribute('uv', new T.Float32BufferAttribute(U, 2)); g.setIndex(I); g.computeVertexNormals()
    const ribs = [], rod = (a, b, r) => { const d = new T.Vector3().subVectors(b, a), c = new T.CylinderGeometry(r, r, d.length(), 5).translate(0, d.length() / 2, 0); c.applyQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 1, 0), d.normalize())).translate(a.x, a.y, a.z); ribs.push(c) }
    for (let k = 0; k < 18; k++) { const a = k / 18 * TAU, d = new T.Vector3(sin(a), cos(a), 0); rod(new T.Vector3(0, 0, H - .012), d.clone().multiplyScalar(R * .98).setZ(-.006), .0042); rod(new T.Vector3(0, 0, -.02), d.clone().multiplyScalar(R * .45).setZ(H * .62), .0034) }
    bones = { g, ribs }
  }
  const o = new T.Group(), top = models[id] ??= toon({ map: art(id), side: T.DoubleSide }), wood = models.wood ??= toon({ color: '#c39a5e' }), dark = models.dark ??= toon({ color: '#3a2a28' }), canopy = new T.Group(), L = .92, add = (geo, mat, to = o) => { const m = new T.Mesh(geo, mat); m.castShadow = true; to.add(m); return m }
  add(bones.g, top, canopy); for (const r of bones.ribs) add(r, wood, canopy).castShadow = false; add(new T.CylinderGeometry(.03, .045, .05, 12).rotateX(PI / 2).translate(0, 0, H + .012), dark, canopy); canopy.position.z = L - H; o.add(canopy)
  add(new T.CylinderGeometry(.0115, .0115, L + .2, 10).rotateX(PI / 2).translate(0, 0, L / 2 - .1), wood); add(new T.CylinderGeometry(.016, .016, .17, 10).rotateX(PI / 2), dark); o.canopy = canopy; return o
}
/** Fäller upp ett paraply i figurens vänsterhand. */
export function unfold(f, id) { const r = f.rig; if (r.parasol?.id === id) return; if (r.parasol) fold(f, true); const g = build(id); g.position.set(-.026, -.088, .004); r.bones.handL.add(g); r.parasol = { id, g, k: 0, open: true, lean: [0, 0] } }
/** Fäller ihop. now = genast. */
export function fold(f, now) { const p = f.rig?.parasol; if (!p) return; if (!now) { p.open = false; return } p.g.removeFromParent(); f.rig.parasol = null }

const to = new T.Vector3(), up = new T.Vector3(), inv = new T.Matrix4()
/** Armen håller skaftet lodrätt, lite lutat mot vinden. Körs efter posen. */
export function carry(rig, dt) {
  const p = rig.parasol; if (!p) return; p.k = damp(p.k, p.open ? 1 : 0, 9, dt); if (!p.open && p.k < .04) { p.g.removeFromParent(); rig.parasol = null; return }
  const k = p.k, B = rig.bones, W = G.weather?.inside ? [0, 0] : G.wind, l = hypot(...W), lean = clamp(l / 18, 0, .3) / max(l, .1); p.g.canopy.scale.set(.12 + .88 * k, .12 + .88 * k, p.flip > 0 ? -.7 : 2.6 - 1.6 * k); p.flip = (p.flip ?? 0) - dt
  B.chest.updateWorldMatrix(true, false); inv.copy(B.chest.matrixWorld).invert(); up.set(-W[0] * lean, 1, -W[1] * lean).normalize().transformDirection(inv); to.set(.09, .1, .235); reach(rig, 'L', to, up, k, 0)
}
/** Spelaren fäller upp eller ihop sitt paraply. */
export function toggle() {
  const p = G.player, id = s.umbrella; if (!id) return G.hud.tell('You have no umbrella. The Draper on the market square sells them, and so do most armourers.'); if (p.mount) return G.hud.tell('Reins in one hand, umbrella in the other? No.')
  s.brolly = !s.brolly; G.audio.play('equip', null, .5); if (s.brolly) unfold(p, id); else fold(p)
}
export const sheltered = f => !!f.rig?.parasol?.open
/** Väljer själv åt spelaren när det ska vara uppe: aldrig i strid, till häst, i vatten eller under tak. */
export function updateUmbrellas() {
  const p = G.player, ok = s.brolly && s.umbrella && p.alive && !p.mount && p.calm > 1.2 && !p.busy && !p.guard && !(p.air > .6 && p.vy < -14) && !G.duel; if (ok && !G.weather.inside) { unfold(p, s.umbrella); if (G.weather.wind > 7.5 && random() < .0012) { p.rig.parasol.flip = 1.6; G.hud.tell('The wind turns your umbrella inside out.') } } else if (p.rig.parasol?.open) fold(p)
  const wet = G.weather.rain > .25 && !G.weather.inside; for (const t of G.folk) { if (!t.active || t.dead || t.role === 'guard' || !t.walk) continue; const own = t.owns ??= 1 + Math.floor(Math.abs(sin(t.home.x * 12.9 + t.home.z * 78.2)) * 1000), has = own % 5 < 3; if (wet && has && t.state === 'calm') unfold(t, Object.keys(UMBRELLAS)[own % 5]); else if (t.rig.parasol?.open) fold(t) }
}
