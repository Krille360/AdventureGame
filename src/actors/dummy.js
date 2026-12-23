/** Träningsplatsen: dockor, tavlor, löpande mål, magikristaller och en karusell som slår tillbaka. */
import { G } from '../core/game.js'
import { s, save } from '../core/state.js'
import { Creature } from './creature.js'
import { Kit, limb, lathe, spawn } from '../gfx/kit.js'
import { spots } from '../world/town.js'
import { YARD, CITY } from '../world/map.js'
import { lesson, popup } from '../combat/combat.js'
import { PI, sin, cos, dist, hypot, angle, abs, heading, max, range } from '../core/math.js'

const models = {}, wood = '#6b4538', straw = '#d3b878', sack = '#b99a6b'
const make = {
  dummy(k) { k.bone('base', null, 0, 0, 0).bone('body', 'base', 0, .3, 0); k.add('base', 'cyl', wood, [0, .1, 0], [.9, .2, .9]).add('body', 'cyl', wood, [0, .7, 0], [.13, 1.7, .13]).add('body', 'cyl', wood, [0, 1.05, 0], [.1, 1.3, .1], [0, 0, PI / 2]); k.add('body', lathe([[0, .3], [.27, .4], [.33, .8], [.25, 1.2], [.1, 1.3]], 11), sack, [0, 0, 0]).add('body', 'orb', sack, [0, 1.5, 0], [.44, .5, .44]).add('body', 'cyl', '#7a5140', [0, .85, 0], [.7, .08, .7]).add('body', 'cyl', '#c0453f', [0, .95, .3], [.34, .03, .34], [PI / 2, 0, 0]).add('body', 'cyl', '#efe6d2', [0, .95, .315], [.18, .03, .18], [PI / 2, 0, 0]); for (const q of [-1, 1]) k.add('body', limb(.1, .13, .4), straw, [q * .55, 1.05, 0], 1, [0, 0, q * 1.2]).add('body', 'box', '#2a2434', [q * .08, 1.54, .21], [.07, .02, .02], [0, 0, .7]).add('body', 'box', '#2a2434', [q * .08, 1.54, .21], [.07, .02, .02], [0, 0, -.7]) },
  disc(k) { k.bone('base', null, 0, 0, 0).bone('body', 'base', 0, 1.5, 0); for (const q of [-1, 1]) k.add('base', 'cyl', wood, [q * .55, .75, -.12], [.1, 1.6, .1], [.08, 0, q * .12]); k.add('base', 'box', wood, [0, .1, -.05], [1.5, .12, .5]); [[1.7, '#d9c9a0', 0], [1.36, '#35507f', .15], [1.02, '#efe6d2', .165], [.68, '#c0453f', .18], [.3, '#f0c84a', .195]].forEach(([d, c, z]) => k.add('body', 'cyl', c, [0, 0, z], [d, z ? .06 : .3, d], [PI / 2, 0, 0])) },
  crystal(k) { k.bone('base', null, 0, 0, 0).bone('body', 'base', 0, 1.5, 0); k.add('base', lathe([[.5, 0], [.55, .1], [.3, .25], [.22, .7], [.34, .85], [0, .9]], 10), '#8f8478').add('body', 'gem', '#8fd0ea', [0, 0, 0], [.6, 1.1, .6], [0, 0, 0], .8); for (let i = 0; i < 4; i++) k.add('body', 'gem', '#cfeaf5', [sin(i * PI / 2) * .55, sin(i * 2) * .2, cos(i * PI / 2) * .55], [.14, .28, .14], [0, 0, 0], 1) },
  spinner(k) { k.bone('base', null, 0, 0, 0).bone('body', 'base', 0, .3, 0); k.add('base', 'cyl', wood, [0, .12, 0], [1.1, .24, 1.1]).add('body', 'cyl', wood, [0, .8, 0], [.2, 1.8, .2]).add('body', lathe([[0, .3], [.3, .45], [.34, .8], [.26, 1.1], [.12, 1.2]], 11), sack).add('body', 'orb', '#8a94a3', [0, 1.5, 0], [.46, .5, .46]).add('body', 'box', '#2a2434', [0, 1.52, .2], [.3, .05, .1]); k.add('body', 'cyl', wood, [0, 1.02, 0], [.09, 3.6, .09], [0, 0, PI / 2]).add('body', 'round', '#7a5140', [1.8, 1.02, 0], [.42, .42, .42]).add('body', 'box', '#35507f', [-1.75, 1.02, 0], [.1, .8, .7]) },
}
const build = id => models[id] ??= (() => { const k = new Kit(); make[id](k); return k.bake(id === 'spinner' ? 2.2 : 1.6) })()
class Dummy extends Creature {
  constructor(id, p, o = {}) { super(spawn(build(id)), p.x, p.z, { name: 'Training Dummy', kind: 'dummy', max: 1e9, r: .45, voice: 'none', blood: '#d3b878', weight: 60, dummy: true, id, yaw: PI, ...o }); this.height = o.height ?? 2; this.rig.root.rotation.y = this.yaw; this.sway = 0; this.v = 0; this.at0 = { x: p.x, z: p.z } }
  take(n, o = {}) {
    const p = G.shot, fresh = p && p.hit?.has(this) && p.t >= 0 && hypot(p.pos.x - this.pos.x, p.pos.z - this.pos.z) < 2.4 ? p : null; if (this.id === 'disc' && !o.dot) { // närmare mitten är bättre
      const y = this.pos.y + 1.5, off = fresh ? hypot(fresh.pos.y - y, (fresh.pos.x - this.pos.x) * cos(this.yaw) - (fresh.pos.z - this.pos.z) * sin(this.yaw)) : .5, pts = off < .17 ? 10 : off < .36 ? 7 : off < .56 ? 4 : off < .9 ? 2 : 1; this.score(o.src, pts, off < .17 ? 'BULLSEYE!' : null)
    } else if (this.id === 'crystal' && !o.dot) this.score(o.src, o.elem ? 5 : 2)
    return super.take(n, o)
  }
  score(src, pts, cry) { if (src !== G.player) return; const y = this.pos.y + 2.6; popup({ x: this.pos.x, y, z: this.pos.z }, cry ?? '+' + pts, cry ? 'gold' : 'heal'); if (cry) { G.audio.play('level', this.pos, .5); lesson(src, this, 'target', 1.5) } if (G.drill) { G.drill.score += pts; if (cry) G.drill.bulls++ } }
  hurtBy(src, n, o) { this.hp = this.max; this.v += o.heavy ? 9 : 4.5; G.audio.play(this.id === 'crystal' ? 'glass' : 'thunk', this.pos, .7); if (this.id === 'spinner' && src === G.player) this.spin = Math.min(3, (this.spin ?? 0) + (o.heavy ? 1.6 : 1)); void n }
  apply() {}
  transmute() { this.v += 9 }
  update() {}
}
export class Dummies {
  constructor() {
    const put = (id, x, z, o) => { const d = new Dummy(id, { x: YARD.x + x, z: YARD.z + z }, o); G.animals.push(d); return d }
    this.L = spots.dummies.slice(0, 4).map(p => { const d = new Dummy('dummy', p); G.animals.push(d); return d })
    const disc = (x, z, o) => put('disc', x, z, { name: 'Target', target: true, r: .75, height: 2.4, yaw: -PI / 2, ...o }); for (const z of [-11, -7.5, -4]) this.L.push(disc(14.5, z)); this.L.push(disc(14.5, 2, { slide: 3, name: 'Moving Target' }), disc(-1, 12.8, { yaw: PI, slide: 8, along: 'x', name: 'Moving Target' }))
    for (const [x, z] of [[-14, -2], [-14, 2.5], [-14, 7]]) this.L.push(put('crystal', x, z, { name: 'Spell Crystal', target: true, r: .5, height: 2.4 })); this.L.push(put('spinner', 9, 6.5, { name: 'Quintain', r: .5 }))
  }
  update(dt) {
    for (const d of this.L) {
      d.show(G.near(d.pos) < 75); if (!d.active) continue; const u = d.rig.mat.userData.u.flash; u.value = Math.max(0, u.value - dt * 8); d.v += (-d.sway * 130 - d.v * 5) * dt; d.sway += d.v * dt; d.push.set(0, 0, 0); const b = d.rig.bones.body
      if (d.slide) { const k = sin(G.time * (G.drill ? 1.15 : .7) + d.at0.x) * d.slide; if (d.along === 'x') { d.vx = cos(G.time * .7 + d.at0.x) * d.slide * .7; d.pos.x = d.at0.x + k } else { d.vz = cos(G.time * .7 + d.at0.x) * d.slide * .7; d.pos.z = d.at0.z + k } }
      if (d.id === 'crystal') { b.position.y = d.rig.rest.body[1] + sin(G.time * 1.4 + d.at0.z) * .12; b.rotation.y += dt * (.7 + abs(d.v) * .4); continue }
      if (d.id === 'spinner') { // slå den, och armen kommer runt. Ducka, blockera eller hoppa
        if (d.spin > 0) { d.spin -= dt * .55; b.rotation.y += dt * 6.5 * Math.min(1, d.spin + .3); if (d.spin > .05) for (const f of G.fighters) { const l = dist(f.pos, d.pos); if (l < 2.3 && l > .5 && !(f.air > 1.2) && abs(angle(heading(d.pos, f.pos) - (b.rotation.y + PI / 2 + d.yaw))) < .32 && G.time - (f.whacked ?? -9) > .7) { f.whacked = G.time; f.hurt(Math.max(3, f.max * .035), { src: d, kb: 6 }); G.audio.play('thunk', f.pos) } } }
        b.rotation.x = d.sway * .05; continue }
      b.rotation.set(d.sway * (d.id === 'disc' ? .1 : .16), sin(G.time * 9) * d.sway * .06, d.sway * .05)
    }
    const D = G.drill; if (D) { D.t -= dt; if (D.t <= 0 || dist(G.player.pos, YARD) > 26) finish(D) }
  }
}
/** Tävling mot klockan: poäng på allt som går att träffa på planen. */
export function drill() { G.drill = { t: 45, score: 0, bulls: 0 }; const p = G.player; p.place(YARD.x + 4, YARD.z - 6); G.input.yaw = -PI / 2; G.audio.play('horn', p.pos, .7); G.hud.shout('Captain Hild', '“Forty-five seconds. The yellow bit in the middle is ten. GO!”') }
function finish(D) { G.drill = null; const best = s.drill ?? 0, now = D.score, gold = Math.round(now * .6); if (now > best) s.drill = now; s.gold += gold; G.earn(now * 2); G.audio.play('quest'); G.hud.system('Target drill', [`<b>${now}</b> points, ${D.bulls} bullseyes.${now > best ? ' A new record!' : ` Record: ${best}.`}`, `${gold} gold and ${now * 2} XP.`]); save() }
void CITY; void max; void range
