/** Människor i städer och byar. De går sina ärenden, minns oförrätter och kan skadas. */
import { G } from '../core/game.js'
import { level } from '../core/state.js'
import { Creature } from './creature.js'
import { Animator, clips } from './animator.js'
import { Trail } from '../gfx/fx.js'
import { person } from './humanoid.js'
import { height, inCity, CITY } from '../world/map.js'
import { V } from '../combat/combat.js'
import { sin, cos, PI, dist, heading, angle, abs, turn, range, random, pick, max, min, rng, hypot, nearest } from '../core/math.js'

// ---------- Gatunätet som folk går längs ----------
const N = { a: [0, 98], b: [0, 58], p1: [0, 27], p2: [-15, 10], p3: [15, 10], p4: [0, -7], d: [-57, 58], e: [57, 58], f: [-57, 10], g: [57, 10], h: [-57, -42], i: [57, -42], j: [0, -42], k: [0, -88], l: [-91, 10], m: [91, 10], n: [-78, 58], o: [78, 58], q: [-78, -42], r: [78, -42] }
const links = {}; for (const e of 'a-b b-p1 p1-p2 p1-p3 p2-p4 p3-p4 p4-j j-k b-d b-e d-f e-g f-h g-i h-j i-j p2-f p3-g f-l g-m d-n e-o h-q i-r'.split(' ')) { const [x, y] = e.split('-'); (links[x] ??= []).push(y); (links[y] ??= []).push(x) }

const chat = ['Lovely day for not being eaten.', 'They say the crystal cracked. In my day crystals had manners.', 'Have you tried the soup? Do not try the soup.', 'My cousin went to Moon Mountain. He came back a morning person. Horrible.', 'You smell of slime. Professionally, I hope.', 'The bakery is out of buns. This is how kingdoms fall.', 'I would join the Guild, but I have a cat.', 'Thirty orcs, east of the south road. Thirty! And one toothbrush.', 'Hild made me hit a dummy for an hour. The dummy won.', 'Careful with the wizards. They tip poorly.', 'Is that your real hair?', 'I once saw a dragon yawn. Lost my eyebrows.', 'Frost on acid, dear. Everyone knows that.', 'If you see a goblin in a colander, that is mine. The colander.', 'The guards here do not joke. I tried.', 'A horse from Fenna will cost you. Walking costs you more.', 'Ember Mountain is glowing again. Good for laundry.', 'My knees say rain. My knees are liars.', 'The King’s portrait has three crowns now. Had.', 'Buy a better sword before you buy a better hat.']
const alarm = ['Help! Guards!', 'Murder! Well, nearly!', 'Not the face!', 'GUARDS!', 'What is wrong with you?!']
const guardTalk = ['Move along, citizen.', 'Weapons sheathed inside the walls.', 'Nothing to report. Suspicious.', 'I took a fireball to the knee.', 'Stay off the lawn.']

export class Townsman extends Creature {
  constructor(o) {
    super(person(o.look), o.x, o.z, { max: o.role === 'guard' ? 1 : 160, r: .42, voice: 'human', kind: 'folk', blood: '#8c3a3a', yaw: o.yaw ?? 0, ...o })
    this.home2 = this.yaw; this.anim = new Animator(this.rig, o.stance ?? 'none'); if (o.role === 'guard') { this.trail = new Trail('#dfe6ea', 10); this.hp = this.max = 900; this.weight = 2.2 }
    this.t = range(0, 5); this.state = 'calm'; this.side = range(-2.2, 2.2); this.talkT = range(5, 40); if (o.walk) { this.at = o.walk; this.next = pick(links[o.walk]) } if (o.up) this.pos.y += o.up
  }
  /** Vakter är fiender till den som är efterlyst. */
  friendly(f) { return !(this.role === 'guard' && G.law.wanted.has(f)) }
  say(t, life = 3.4) { this.line = t; this.lineT = life }
  hurtBy(src, n, o) { if (o.dot && !src) return; G.onAssault?.(src, this, n); this.threat = src; if (this.role === 'guard') return; this.state = 'flee'; this.t = 9; if (random() < .6) this.say(pick(alarm)); if (this.anim) this.anim.play('hurt') }
  interrupt() { this.atk = null }
  onDie(src) {
    this.anim.play('die'); this.anim.express(1, 99); this.corpseT = this.role ? 30 : 26; this.back = this.role === 'guard' ? 70 : this.keeper || this.named ? 32 : 100; this.line = null; this.trail?.update(1, false); G.law.crime(src, this, 'kill')
  }
  update(dt) {
    const d = G.near(this.pos)
    if (this.dead) { this.back -= dt; this.deadT += dt; this.rig.mat.userData.u.flash.value = max(0, this.rig.mat.userData.u.flash.value - dt * 8); if (d < 80) this.anim.update(dt); if (this.back < 0 && (d > 12 || this.named || this.keeper)) { this.dead = false; this.hp = this.max; this.state = 'calm'; this.anim.stop(); this.anim.moodT = 0; this.pos.set(this.home.x, height(this.home.x, this.home.z) + (this.up ?? 0), this.home.z); if (this.walk) { this.at = this.walk; this.next = pick(links[this.walk]) } if (this.keeper) this.say('Ow. We have a returns policy, you know.') } return }
    if (this.away) { this.show(false); return } if (d > 88 && !(this.role === 'guard' && this.foe)) { this.show(false); if (this.walk && random() < dt * .1) this.stride(3, dt); return } if (!this.active) this.show(true)
    const k = this.status(dt); if (this.dead) return; this.lineT = (this.lineT ?? 0) - dt; if (this.lineT < 0) this.line = null
    if (this.hp < this.max && G.time - (this.lastHit ?? -99) > 12) this.hp = min(this.max, this.hp + this.max * .1 * dt)
    let v = 0, y = this.yaw; const P = nearest(G.fighters.filter(f => !f.minion && !f.ai), this.pos)?.pos ?? G.player.pos, near = dist(P, this.pos)
    if (!k) v = 0
    else if (this.role === 'guard') [v, y] = this.duty(dt)
    else if (this.state === 'flee') { this.t -= dt; const o = this.threat?.pos ?? P; y = heading(o, this.pos) + sin(G.time * 2 + this.home.x) * .5; v = 5.4; if (this.t < 0) { this.state = 'calm'; this.threat = null } }
    else if (!this.keeper && !this.named && !this.sit && G.law.panic(this.pos)) { this.state = 'cower'; if (this.anim.name !== 'cower') this.anim.play('cower'); this.t = 3 }
    else if (this.state === 'cower') { this.t -= dt; if (this.t < 0) { this.state = 'calm'; this.anim.stop() } }
    else if (this.walk) [v, y] = this.stroll(dt, near, P)
    else this.post(dt, near, P, n => { y = n })
    this.yaw = turn(this.yaw, y, dt * 6); if (v || this.push.lengthSq() > .01) { this.physics(dt, sin(this.yaw) * v * k, cos(this.yaw) * v * k); if (this.up) this.pos.y += this.up }
    this.rig.root.rotation.y = this.yaw; this.anim.update(dt, { speed: v * k, idle: !v }); if (this.trail) this.trail.update(dt, this.anim.trailing, this.rig.bones.wpn, 1.2, 1.8)
    if (!this.line && this.state === 'calm' && near < 5.5 && (this.talkT -= dt) < 0) { this.talkT = range(16, 45); if (random() < .5 && !this.sit) this.say(pick(this.role === 'guard' ? guardTalk : this.lines ?? chat)) }
  }
  /** Står på sin plats: hantverk, samtal, applåder. */
  post(dt, near, P, face) {
    const busy = this.job && this.anim.name === this.job; if (this.job && !busy && !this.anim.clip && (near > 4 || this.always)) this.anim.play(this.job)
    if (near < 5 && !this.sit && !this.always) { if (busy) this.anim.stop(); face(heading(this.pos, P)); if (!this.met) { this.met = true; this.anim.play(pick(['wave', 'nod'])) } else if (!this.anim.clip && random() < dt * .22) this.anim.play(pick(['talk1', 'talk2', 'nod'])) } else { face(this.home2); if (near > 14) this.met = false }
    if (this.onJob && busy && this.anim.t % this.anim.clip.dur > this.anim.clip.hit && this.beat !== Math.floor(this.anim.loops ?? 0)) { this.beat = Math.floor(this.anim.loops ?? 0); this.onJob() }
  }
  stride(v, dt) { const g = N[this.next], a = Math.atan2(g[0] - this.pos.x, g[1] - this.pos.z), tx = g[0] + cos(a) * this.side, tz = g[1] - sin(a) * this.side, d = hypot(tx - this.pos.x, tz - this.pos.z); if (d < 1.4 + v * dt) { const L = links[this.next].filter(n => n !== this.at); this.at = this.next; this.next = L.length ? pick(L) : this.at === 'a' ? 'b' : links[this.at][0]; if (random() < .3) this.pause = range(2, 7) } return [v, Math.atan2(tx - this.pos.x, tz - this.pos.z)] }
  stroll(dt, near, P) {
    if ((this.pause = (this.pause ?? 0) - dt) > 0) { if (!this.anim.clip && random() < dt * .4) this.anim.play(pick(['look', 'stretch', 'talk1', 'nod'])); return [0, near < 4 ? heading(this.pos, P) : this.yaw] }
    if (near < 1.3) return [0, heading(this.pos, P)]
    // två som möts stannar ibland och pratar
    if (random() < dt * .25) { const o = G.folk.find(q => q !== this && q.walk && !q.dead && q.role !== 'guard' && !(q.pause > 0) && dist(q.pos, this.pos) < 2.6); if (o) { const t = range(4, 9); this.pause = o.pause = t; this.yaw = heading(this.pos, o.pos); o.yaw = this.yaw + PI; this.anim.play('talk1'); o.anim.play('nod'); if (near < 12) this.say(pick(chat)); return [0, this.yaw] } }
    return this.stride(this.pace ?? 1.7, dt)
  }

  // ---------- Vaktens arbete ----------
  duty(dt) {
    this.max = 520 + level() * 95; if (!this.tuned) { this.tuned = true; this.hp = this.max } this.wait = (this.wait ?? 0) - dt
    if (this.atk) return this.swing(dt)
    if ((this.scan = (this.scan ?? 0) - dt) < 0) { this.scan = .3; const W = [...G.law.wanted.keys()].filter(f => f.alive && !(f.hidden > 0) && dist(f.pos, this.pos) < 62 && inCity(f.pos.x, f.pos.z, 26)), M = G.enemies.filter(e => !e.dead && e.active && !e.dragon && e.state === 'fight' && dist(e.pos, this.pos) < 24); this.foe = nearest([...W, ...M], this.pos); if (this.foe && !this.shouted && W.includes(this.foe)) { this.shouted = true; if (random() < .5) this.say(pick(['Halt, in the name of the King!', 'Drop the weapon!', 'You are under arrest!', 'Stop right there!'])) } if (!this.foe) this.shouted = false }
    const f = this.foe; if (f && !f.dead) {
      const d = dist(f.pos, this.pos) - f.r, y = heading(this.pos, f.pos); if (d < 2.9 && this.wait < 0) { this.atk = { t: 0, clip: pick(['stab', 'sweep', 'stab']) }; const c = clips[this.atk.clip]; this.atk.sp = .85; this.atk.hit = c.hit / .85; this.atk.dur = c.dur / .85; this.anim.play(this.atk.clip, { speed: .85 }); this.anim.express(2, 1); G.audio.voice('human', 'attack', this.pos); return [0, y] }
      const crowd = G.folk.some(o => o !== this && o.role === 'guard' && !o.dead && dist(o.pos, this.pos) < 1.3); return [d > 2.3 ? 8.1 : 0, y + (crowd ? sin(this.home.x) * .7 : 0)]
    }
    if (this.walk) { if ((this.pause = (this.pause ?? 0) - dt) > 0) { if (!this.anim.clip && random() < dt * .5) this.anim.play('look'); return [0, this.yaw] } return this.stride(2, dt) }
    const d = dist(this.pos, this.home); if (d > 1) return [min(4, d * 2), heading(this.pos, this.home)]; const p = G.player; if (dist(p.pos, this.pos) < 4 && !this.met) { this.met = true; this.anim.play('salute') } else if (dist(p.pos, this.pos) > 14) this.met = false; return [0, this.home2 + sin(G.time * .3 + this.home.x) * .35]
  }
  swing(dt) {
    const A = this.atk, f = this.foe; A.t += dt; if (!f || f.dead) { this.atk = null; return [0, this.yaw] } const y = heading(this.pos, f.pos)
    if (!A.done && A.t > A.hit) { A.done = true; G.audio.play('swingHeavy', this.pos, .7); const dmg = 20 + level() * 3.4; for (const q of [f, ...G.law.wanted.keys()].filter((q, i, L) => L.indexOf(q) === i)) if (!q.dead && dist(q.pos, this.pos) < 3.5 + q.r && abs(angle(heading(this.pos, q.pos) - this.yaw)) < (A.clip === 'sweep' ? 1.3 : .6)) q.hurt ? q.hurt(dmg, { src: this, kb: 6, stun: .15 }) : q.take(dmg * 2.2, { src: this, kb: 5, stun: .3, dir: V(sin(this.yaw), 0, cos(this.yaw)) }) }
    if (A.t > A.dur) { this.atk = null; this.wait = range(.5, 1.2) } return [A.t < A.hit && dist(f.pos, this.pos) > 2.4 ? 3 : 0, A.t < A.hit - .1 ? y : this.yaw]
  }
}

// ---------- Vilka som bor här ----------
const hairs = ['messy', 'long', 'tail', 'short'], hc = ['#2a2434', '#6b4538', '#b0703d', '#e0bb5c', '#8a8790', '#b0403d', '#4d3b52'], coats = ['#7a5a3d', '#4d6b52', '#5b6a88', '#8a4f47', '#6b5a7a', '#a8794a', '#3f6270', '#8f8560'], eyes = ['#4f86b8', '#7a5a3a', '#5a8a5a', '#8a6a9a']
export function dress(R, o = {}) { return { hair: R.pick(hairs), hairColor: R.pick(hc), coat: R.pick(coats), trousers: R.pick(['#3a3547', '#5b4a3d', '#4a5560']), eyes: R.pick(eyes), soft: R() < .5, outfit: R.pick(['plain', 'plain', 'plain', 'guild']), at: 1, trim: R.pick(['#8a6a3c', '#c99a45', '#6b4538']), ...o } }
export const guardLook = i => ({ outfit: 'knight', helm: true, weapon: 'spear', wt: 1, at: 1, coat: '#7c2f38', plume: '#35507f', hair: 'short', shield: i % 3 === 0 ? 'round' : undefined, shieldColor: '#7c2f38', cape: '#7c2f38' })
export function add(o) { const t = new Townsman(o); G.folk.push(t); return t }

export function settle() {
  const R = rng(1771), walkers = Object.keys(N)
  for (let i = 0; i < 34; i++) { const at = walkers[(i * 7) % walkers.length], [x, z] = N[at]; add({ name: R.pick(['Baker', 'Weaver', 'Clerk', 'Mason', 'Fishwife', 'Scholar', 'Carter', 'Tailor', 'Student', 'Retired Hero', 'Cartographer', 'Beekeeper']), x: x + R.range(-1.5, 1.5), z: z + R.range(-1.5, 1.5), walk: at, look: dress(R), pace: R.range(1.4, 2.1) }) }
  const posts = [[-5, CITY.z1 - 3, 0], [5, CITY.z1 - 3, 0], [CITY.x0 + 3, 5.5, -PI / 2], [CITY.x0 + 3, 14.5, -PI / 2], [CITY.x1 - 3, 5.5, PI / 2], [CITY.x1 - 3, 14.5, PI / 2], [-4, -106, 0], [4, -106, 0], [-3.6, -93, 0], [3.6, -93, 0], [30, -53, 0]]
  posts.forEach(([x, z, yaw], i) => add({ name: 'City Guard', role: 'guard', x, z, yaw, stance: 'spear', look: guardLook(i) }))
  ;['b', 'p2', 'p3', 'j', 'f', 'g', 'e', 'd'].forEach((at, i) => { const [x, z] = N[at]; add({ name: 'City Guard', role: 'guard', x: x + 1, z, walk: at, stance: 'spear', look: guardLook(i + 1) }) })
}
