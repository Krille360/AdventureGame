/** Människor i städer och byar. De går sina ärenden, minns oförrätter och kan skadas. */
import { G } from '../core/game.js'
import { mindOf, regard, remark, banter, gawk } from '../systems/minds.js'
import { level } from '../core/state.js'
import { Creature } from './creature.js'
import { Animator, clips } from './animator.js'
import { Trail } from '../gfx/fx.js'
import { person } from './humanoid.js'
import { STYLES } from './hair.js'
import { height, cityAt, seats, CITY } from '../world/map.js'
import { spots } from '../world/town.js'
import { Dens } from '../world/dens.js'
import { discard } from '../gfx/kit.js'
import { steer, detour, feel } from './nav.js'
import { porches } from '../world/build.js'
import { V } from '../combat/combat.js'
import { vacant, heir } from '../systems/life.js'
import { sin, cos, PI, dist, heading, angle, abs, turn, range, random, pick, max, min, rng, hypot, nearest } from '../core/math.js'

// ---------- Gatunätet som folk går längs ----------
const N = { a: [0, 150], b: [0, 58], p1: [0, 27], p2: [-15, 10], p3: [15, 10], p4: [0, -7], d: [-57, 58], e: [57, 58], f: [-57, 10], g: [57, 10], h: [-57, -42], i: [57, -42], j: [0, -42], k: [0, -96], k2: [0, -140], l: [-144, 10], m: [144, 10], s: [0, 108], t: [-57, 108], u: [57, 108], v: [-106, 108], w: [106, 108], x: [-106, 58], y: [106, 58], z: [-106, 10], aa: [106, 10], ab: [-106, -42], ac: [106, -42], ad: [-106, -96], ae: [106, -96], af: [-57, -96], ag: [57, -96], n: [-128, 58], o: [128, 58], q: [-128, -42], r: [128, -42], ah: [-82, -9], ai: [-74, 14] }
const weave = (N, list) => { const links = {}; for (const e of list) { const [x, y] = e.split('-'); (links[x] ??= []).push(y); (links[y] ??= []).push(x) } return { N, links } }
const nets = { empire: weave(N, 'a-s s-b b-p1 p1-p2 p1-p3 p2-p4 p3-p4 p4-j j-k k-k2 b-d b-e d-f e-g f-h g-i h-j i-j p2-f p3-g f-ai ai-z z-l g-aa aa-m d-x e-y x-n y-o h-ab i-ac ab-q ac-r s-t s-u t-v u-w t-d u-e v-x w-y x-z y-aa z-ab aa-ac ab-ad ac-ae ad-af ae-ag af-k ag-k af-h ag-i ai-ah'.split(' ')) }
/** De runda städerna: torget, fyra gator och ringen däremellan. */
for (const c of seats) { const N2 = {}, L = [], ring = c.r * .62; for (let i = 0; i < 8; i++) { const a = i * PI / 4; if (i !== 4) { N2['r' + i] = [c.x + sin(a) * ring, c.z + cos(a) * ring]; if (i !== 3) L.push(`r${i}-r${(i + 1) % 8}`) } if (i % 2 === 0) { const q = c.core * .86; N2['c' + i] = [c.x + sin(a) * q, c.z + cos(a) * q]; L.push(`c${i}-c${(i + 2) % 8}`); if (i !== 4) { L.push(`r${i}-c${i}`); N2['o' + i] = [c.x + sin(a) * (c.r - 5), c.z + cos(a) * (c.r - 5)]; L.push(`r${i}-o${i}`) } } } nets[c.id] = weave(N2, L) }

const chat = ['Lovely day for not being eaten.', 'They say the crystal cracked. In my day crystals had manners.', 'Have you tried the soup? Do not try the soup.', 'My cousin went to Moon Mountain. He came back a morning person. Horrible.', 'You smell of slime. Professionally, I hope.', 'The bakery is out of buns. This is how kingdoms fall.', 'I would join the Guild, but I have a cat.', 'Thirty orcs, east of the south road. Thirty! And one toothbrush.', 'Hild made me hit a dummy for an hour. The dummy won.', 'Careful with the wizards. They tip poorly.', 'Is that your real hair?', 'I once saw a dragon yawn. Lost my eyebrows.', 'Frost on acid, dear. Everyone knows that.', 'If you see a goblin in a colander, that is mine. The colander.', 'The guards here do not joke. I tried.', 'A horse from Fenna will cost you. Walking costs you more.', 'Ember Mountain is glowing again. Good for laundry.', 'My knees say rain. My knees are liars.', 'The King’s portrait has three crowns now. Had.', 'Buy a better sword before you buy a better hat.']
const alarm = ['Help! Guards!', 'Murder! Well, nearly!', 'Not the face!', 'GUARDS!', 'What is wrong with you?!']
const speech = {
  elf: ['The trees say you walk loudly.', 'I am three hundred and twelve. I still cannot parallel park a swan.', 'Humans. So brief. So sweaty.', 'Do not lean on the World Tree. She remembers.', 'Mind the mushrooms. They glow when they judge you.', 'The Queen has been thinking about a reply since spring.', 'We do not have a word for hurry. We have eleven for sigh.', 'Your ears are adorable. Do they grow?', 'I planted that forest. Yes, that one.', 'Our bread keeps for a year. Nobody has wanted to check.'],
  beast: ['You smell of roads. Good roads.', 'My cousin is a bear. An actual bear. We do not talk about it.', 'Fight, eat, sleep, drum. That is a full day.', 'Do not touch the tail.', 'Orcs took my brother. We took him back. And their tent.', 'Smooth-skin! Where is the rest of your fur?', 'I am not growling. That is my thinking noise.', 'The Chieftain laughs with all her teeth. Count them.', 'Who threw the ball? WHO THREW THE BALL?', 'Meat first. Then names.'],
  human: ['That is the end of the world, over there. Mind the step.', 'We have one lighthouse, one king and four umbrellas.', 'The wind took my hat. It lives in the sea now.', 'The Empire forgets we exist. It is very peaceful.', 'If you see a light out at sea, wave. It is only polite.', 'Soup is fish. Bread is also fish.', 'The King fixes his own roof. Badly.', 'You came all this way? On purpose?'],
}
const wardTalk = { elf: ['The moon watches. So do I.', 'Walk softly, traveller.', 'No fires under the canopy.'], beast: ['Claws in, friend.', 'You look strong. Try nothing.', 'I can hear your heart. Relax.'], human: ['Keep to the left when it storms.', 'Quiet post. I like it.', 'Lantern lit. All is well.'] }
const guardTalk = ['Move along, citizen.', 'Weapons sheathed inside the walls.', 'Nothing to report. Suspicious.', 'I took a fireball to the knee.', 'Stay off the lawn.']

export class Townsman extends Creature {
  constructor(o) {
    super(person(o.named || o.ruler ? { fine: true, ...o.look } : o.look), o.x, o.z, { max: o.role === 'guard' ? 1 : 160, r: .42, voice: 'human', kind: 'folk', blood: '#8c3a3a', yaw: o.yaw ?? 0, ...o })
    this.realm = o.realm ?? 'empire'; this.net_ = o.net ?? this.realm; this.net = nets[this.net_]; this.links = this.net.links; if (o.name === undefined) this.name = 'Townsperson'
    this.home2 = this.yaw; this.anim = new Animator(this.rig, o.stance ?? 'none'); if (o.role === 'guard') { this.trail = new Trail('#dfe6ea', 10); this.hp = this.max = 900; this.weight = 2.2 }
    this.t = range(0, 5); this.owl = random() < .35; this.state = 'calm'; this.side = range(-2.2, 2.2); this.talkT = range(5, 40); if (o.walk) { this.at = o.walk; this.next = pick(this.links[o.walk]) } if (o.up) this.pos.y += o.up
  }
  /** Vakter är fiender till den som är efterlyst. */
  friendly(f) { return !(this.role === 'guard' && this.hunts(f)) }
  /** Vakter bryr sig bara om brott i sitt eget land. */
  hunts(f) { return G.law.wanted.has(f) && G.law.where === this.realm }
  say(t, life = 3.4) { this.line = t; this.lineT = life }
  hurtBy(src, n, o) { if (o.dot && !src) return; G.onAssault?.(src, this, n); this.threat = src; if (this.role === 'guard') return; this.state = 'flee'; this.t = 9; if (random() < .6) this.say(pick(alarm)); if (this.anim) this.anim.play('hurt') }
  interrupt() { this.atk = null }
  onDie(src) {
    this.anim.play('die'); this.anim.express(1, 99); this.corpseT = this.role ? 30 : 26; this.back = 1e9; G.bury(this); this.line = null; this.trail?.update(1, false); G.law.crime(src, this, 'kill')
  }
  update(dt) {
    const d = G.near(this.pos)
    if (this.dead) { this.back -= dt; this.deadT += dt; this.rig.mat.userData.u.flash.value = max(0, this.rig.mat.userData.u.flash.value - dt * 8); if (d < 80 && this.active) this.anim.update(dt); if (this.deadT > 150 && d > 9 && this.active) this.show(false); return }
    if (this.indoors) { if ((G.night ?? 0) > .35 || G.weather.rain > .3) { this.show(false); return } this.indoors = false; this.porch = null }
    if (this.away) { this.show(false); return } if (d > 88 && !(this.role === 'guard' && this.foe)) { this.show(false); if (this.walk && random() < dt * .1) this.stride(3, dt); else if (this.role === 'guard' && !this.walk && dist(this.pos, this.home) > 2 && G.near(this.home) > 70) { this.pos.set(this.home.x, height(this.home.x, this.home.z) + (this.up ?? 0), this.home.z); this.yaw = this.home2; this.nav = null } return } if (!this.active) this.show(true)
    const k = this.status(dt); if (this.dead) return; this.lineT = (this.lineT ?? 0) - dt; if (this.lineT < 0) this.line = null; if (this.reply && (this.reply.t -= dt) < 0) { const r = this.reply; this.reply = null; if (this.state === 'calm') r.fn() }
    if (this.hp < this.max && G.time - (this.lastHit ?? -99) > 12) this.hp = min(this.max, this.hp + this.max * .1 * dt)
    if (G.outcast && this.state === 'calm' && (this.eyeT = (this.eyeT ?? random()) - dt) < 0) { this.eyeT = .35; G.dread(this, dist(G.player.pos, this.pos)) }
    let v = 0, y = this.yaw; const P = nearest(G.fighters.filter(f => !f.minion && !f.ai), this.pos)?.pos ?? G.player.pos, near = dist(P, this.pos)
    if (!k) v = 0
    else if (this.role === 'guard') [v, y] = this.duty(dt)
    else if (this.state === 'flee') { this.t -= dt; const o = this.threat?.pos ?? P; const g = o !== P && nearest(G.folk.filter(q => q.role === 'guard' && !q.dead && q.active), this.pos); y = g && dist(g.pos, this.pos) < 40 && dist(g.pos, o) > 3 ? steer(this, g.pos, dt) : feel(this.pos, heading(o, this.pos) + sin(G.time * 2 + this.home.x) * .5); v = 5.4; if (g && dist(g.pos, this.pos) < 4 && !this.told) { this.told = true; g.pause = 0; this.say(pick(['That one! There!', 'Guard! Over there!'])) } if (this.t < 0) { this.state = 'calm'; this.threat = null } }
    else if (!this.keeper && !this.named && !this.sit && G.law.panic(this.pos)) { this.state = 'cower'; if (this.anim.name !== 'cower') this.anim.play('cower'); this.t = 3 }
    else if (this.state === 'cower') { this.t -= dt; if (this.t < 0) { this.state = 'calm'; this.anim.stop() } }
    else if (this.walk && ((G.night ?? 0) > .55 && !this.owl || G.weather.rain > .4 && !this.rig.parasol)) [v, y] = this.homeward(dt)
    else if (this.walk) [v, y] = this.stroll(dt, near, P)
    else this.post(dt, near, P, n => { y = n })
    this.yaw = turn(this.yaw, y, dt * 6); if (v || this.push.lengthSq() > .01) { this.physics(dt, sin(this.yaw) * v * k, cos(this.yaw) * v * k); if (this.up) this.pos.y += this.up }
    this.rig.root.rotation.y = this.yaw; this.anim.update(dt, { speed: v * k, idle: !v }); if (this.trail) this.trail.update(dt, this.anim.trailing, this.rig.bones.wpn, 1.2, 1.8)
    if (!this.line && this.state === 'calm' && near < 5.5 && (this.talkT -= dt) < 0) { this.talkT = range(16, 45); if (random() < .55 && !this.sit && !this.keeper) this.say(random() < .3 ? pick(this.role === 'guard' ? wardTalk[this.realm] ?? guardTalk : this.lines ?? speech[this.realm] ?? chat) : remark(this)) }
    if (near < 11 && this.state === 'calm' && G.player.casts !== this.sawCast) { if (this.sawCast != null && !this.sit && random() < .16) gawk(this); this.sawCast = G.player.casts }
  }
  /** Står på sin plats: hantverk, samtal, applåder. */
  post(dt, near, P, face) {
    const busy = this.job && this.anim.name === this.job; if (this.job && !busy && !this.anim.clip && (near > 4 || this.always)) this.anim.play(this.job)
    if (near < 5 && !this.sit && !this.always) { if (busy) this.anim.stop(); face(heading(this.pos, P)); if (!this.met) { this.met = true; if (regard(this) > -20 || this.keeper) this.anim.play(pick(['wave', 'nod'])); else this.anim.express(7, 2) } else if (!this.anim.clip && random() < dt * .22) this.anim.play(pick(['talk1', 'talk2', 'nod'])) } else { face(this.home2); if (near > 14) this.met = false }
    if (this.onJob && busy && this.anim.t % this.anim.clip.dur > this.anim.clip.hit && this.beat !== Math.floor(this.anim.loops ?? 0)) { this.beat = Math.floor(this.anim.loops ?? 0); this.onJob() }
  }
  /** På kvällen går folk hem till närmaste dörr och kommer ut igen på morgonen. */
  homeward(dt) { const p = this.porch ??= nearest(porches.filter(q => dist(q, this.pos) < 60), this.pos) ?? this.home, d = dist(p, this.pos); if (d < 1.1) { this.indoors = true; if (d < 30) G.audio.play('door', this.pos, .5); return [0, this.yaw] } return [2.3, steer(this, p, dt)] }
  /** Vill något: handla, träffa folk vid torget, vila benen. Olika människor vill olika saker olika ofta. */
  think() {
    const m = mindOf(this), c = seats.find(q => q.id === (this.net_ ?? this.realm)) ?? null, mid = c && dist(c, this.pos) < c.r + 10 ? c : this.realm === 'empire' && !c ? { x: 0, z: 10, core: 9 } : null
    const shops = G.folk.filter(k => k.keeper && k.active && !k.dead && ['tomes', 'potions', 'weapons', 'armour', 'inn'].includes(k.shop) && dist(k.pos, this.pos) < 48), r = random()
    if (shops.length && r < .5 + m.greed * .2) { const k = shops.sort((a, b) => (hypot(a.pos.x, a.pos.z) * 7.3 + m.age) % 5 - (hypot(b.pos.x, b.pos.z) * 7.3 + m.age) % 5)[Math.floor(random() * Math.min(2, shops.length))], a = k.yaw + range(-.45, .45); this.plan = { kind: 'shop', who: k, x: k.home.x + sin(a) * 4, z: k.home.z + cos(a) * 4, t: 70 } }
    else if (mid) { const a = random() * PI * 2, q = (mid.core ?? 9) * range(.55, .85); this.plan = { kind: 'meet', x: mid.x + sin(a) * q, z: mid.z + cos(a) * q, face: mid, t: 70 } }
  }
  errand(dt) {
    const p = this.plan, d = dist(this.pos, p), done = () => { this.plan = null; const { N } = this.net; let b = null, k = 1e9; for (const n in N) { const l = hypot(N[n][0] - this.pos.x, N[n][1] - this.pos.z); if (l < k) { k = l; b = n } } this.at = b; this.next = b; return [0, this.yaw] }
    if ((p.t -= dt) < 0) return done()
    if (!p.here) { if (d > 1.3) return [this.pace ?? 1.7, steer(this, p, dt)]; p.here = true; p.t = range(8, 20) }
    const to = p.who?.pos ?? p.face, y = to ? heading(this.pos, to) : this.yaw
    if (p.kind === 'shop' && !p.asked && p.who && !p.who.dead) { p.asked = true; this.say(pick(['The usual, please.', 'How much? For THAT?', 'Do you have it in brown?', 'My husband sent me. I do not know what it is called.', 'Is it fresh? Is it supposed to move?', 'I will take two. No. One. No. Two.']), 3.4); this.anim.play('talk2'); this.anim.speaking = G.time + 2; const k = p.who; k.reply = { t: 2.8, fn: () => { k.say(pick(['Coming right up.', 'For you? Same price as everyone.', 'Mind the wet floor.', 'You said that last week.', 'No refunds. Not after last time.']), 3); k.anim.speaking = G.time + 2 } } }
    else if (!this.anim.clip && random() < dt * .3) this.anim.play(pick(p.kind === 'meet' ? ['stretch', 'look', 'laugh', 'talk1'] : ['look', 'nod', 'talk2']))
    return [0, y]
  }
  stride(v, dt) { const { N, links } = this.net, g = N[this.next], a = Math.atan2(g[0] - this.pos.x, g[1] - this.pos.z), tx = g[0] + cos(a) * this.side, tz = g[1] - sin(a) * this.side, d = hypot(tx - this.pos.x, tz - this.pos.z); if (d < 1.4 + v * dt) { const L = links[this.next].filter(n => n !== this.at); this.at = this.next; this.next = L.length ? pick(L) : links[this.at][0]; if (random() < .3) this.pause = range(2, 7) } return [v, this.active ? steer(this, this.mark = Object.assign(this.mark ?? {}, { x: tx, z: tz }), dt) : Math.atan2(tx - this.pos.x, tz - this.pos.z)] }
  stroll(dt, near, P) {
    if ((this.pause = (this.pause ?? 0) - dt) > 0) { if (!this.anim.clip && random() < dt * .4) this.anim.play(pick(['look', 'stretch', 'talk1', 'nod'])); return [0, near < 4 ? heading(this.pos, P) : this.yaw] }
    if (near < 1.3) return [0, heading(this.pos, P)]
    if (near < 7 && regard(this) < -50 && this.role !== 'guard' && random() < dt * .4) { this.say(remark(this), 2.6); this.next = this.at }
    // två som möts stannar ibland och pratar
    if (random() < dt * .25) { const o = G.folk.find(q => q !== this && q.walk && !q.dead && q.role !== 'guard' && !(q.pause > 0) && dist(q.pos, this.pos) < 2.6); if (o) { const t = range(4, 9); this.pause = o.pause = t; this.yaw = heading(this.pos, o.pos); o.yaw = this.yaw + PI; this.pause = o.pause = Math.max(t, near < 26 ? banter(this, o) : 5); return [0, this.yaw] } }
    if (this.plan) return this.errand(dt); if (random() < dt * .045 && near < 80) this.think()
    return this.stride(this.pace ?? 1.7, dt)
  }

  // ---------- Vaktens arbete ----------
  duty(dt) {
    this.max = 520 + level() * 95; if (!this.tuned) { this.tuned = true; this.hp = this.max } this.wait = (this.wait ?? 0) - dt
    if (this.atk) return this.swing(dt)
    if ((this.scan = (this.scan ?? 0) - dt) < 0) { this.scan = .3; const W = [...G.law.wanted.keys()].filter(f => f.alive && !(f.hidden > 0) && dist(f.pos, this.pos) < 62 && this.hunts(f) && (cityAt(f.pos.x, f.pos.z, 26) === this.realm || dist(f.pos, this.home) < 45)), M = G.enemies.filter(e => !e.dead && e.active && !e.dragon && e.state === 'fight' && dist(e.pos, this.pos) < 24); this.foe = nearest([...W, ...M], this.pos); if (this.foe && !this.shouted && W.includes(this.foe)) { this.shouted = true; if (random() < .5) this.say(pick(['Halt, in the name of the King!', 'Drop the weapon!', 'You are under arrest!', 'Stop right there!'])) } if (!this.foe) this.shouted = false }
    const f = this.foe; if (f && !f.dead) {
      const d = dist(f.pos, this.pos) - f.r, y = steer(this, f.pos, dt), open = !detour(this); if (d < 2.9 && open && this.wait < 0) { this.atk = { t: 0, clip: pick(['stab', 'sweep', 'stab']) }; const c = clips[this.atk.clip]; this.atk.sp = .85; this.atk.hit = c.hit / .85; this.atk.dur = c.dur / .85; this.anim.play(this.atk.clip, { speed: .85 }); this.anim.express(2, 1); G.audio.voice('human', 'attack', this.pos); return [0, y] }
      const crowd = G.folk.some(o => o !== this && o.role === 'guard' && !o.dead && dist(o.pos, this.pos) < 1.3); // de sprider ut sig och skär av flyktvägen i stället för att springa på led
      const lead = open && d > 5 ? heading(this.pos, { x: f.pos.x + (f.vx ?? 0) * .55, z: f.pos.z + (f.vz ?? 0) * .55 }) + sin(this.home.x * 3 + this.home.z) * .5 * min(1, (d - 5) / 8) : y; return [d > 2.3 ? 8.1 : 0, lead + (crowd && open ? sin(this.home.x) * .7 : 0)]
    }
    if (this.walk) { if ((this.pause = (this.pause ?? 0) - dt) > 0) { if (!this.anim.clip && random() < dt * .5) this.anim.play('look'); return [0, this.yaw] } return this.stride(2, dt) }
    const d = dist(this.pos, this.home); if (d > 1) return [min(d > 12 ? 5.2 : 3.4, d * 2), steer(this, this.home, dt)]; const p = G.player; if (dist(p.pos, this.pos) < 4 && !this.met) { this.met = true; this.anim.play('salute') } else if (dist(p.pos, this.pos) > 14) this.met = false; return [0, this.home2 + sin(G.time * .3 + this.home.x) * .35]
  }
  swing(dt) {
    const A = this.atk, f = this.foe; A.t += dt; if (!f || f.dead) { this.atk = null; return [0, this.yaw] } const y = heading(this.pos, f.pos)
    if (!A.done && A.t > A.hit) { A.done = true; G.audio.play('swingHeavy', this.pos, .7); const dmg = 20 + level() * 3.4; for (const q of [f, ...G.law.wanted.keys()].filter((q, i, L) => L.indexOf(q) === i)) if (!q.dead && dist(q.pos, this.pos) < 3.5 + q.r && abs(angle(heading(this.pos, q.pos) - this.yaw)) < (A.clip === 'sweep' ? 1.3 : .6)) q.hurt ? q.hurt(dmg, { src: this, kb: 6, stun: .15 }) : q.take(dmg * 2.2, { src: this, kb: 5, stun: .3, dir: V(sin(this.yaw), 0, cos(this.yaw)) }) }
    if (A.t > A.dur) { this.atk = null; this.wait = range(.5, 1.2) } return [A.t < A.hit && dist(f.pos, this.pos) > 2.4 ? 3 : 0, A.t < A.hit - .1 ? y : this.yaw]
  }
}

// ---------- Vilka som bor här ----------
const tones = ['#f2c7a0', '#f2c7a0', '#e3b088', '#c98f64', '#9a6844', '#f6d5b8']
const hc = ['#2a2434', '#6b4538', '#b0703d', '#e0bb5c', '#8a8790', '#b0403d', '#4d3b52'], coats = ['#7a5a3d', '#4d6b52', '#5b6a88', '#8a4f47', '#6b5a7a', '#a8794a', '#3f6270', '#8f8560'], eyes = ['#4f86b8', '#7a5a3a', '#5a8a5a', '#8a6a9a']
/** Kropp på slump: kön, byst, muskler och hur vågat någon klär sig. Alla är vuxna. */
export function frame(R, o = {}) { const sex = o.sex ?? (o.soft != null ? o.soft ? 'f' : 'm' : R() < .5 ? 'f' : 'm'), f = sex === 'f'; return { sex, hair: R.pick(STYLES[sex].slice(0, -1))[0], show: R.pick(f ? [0, 0, 1, 1, 1, 2, 2, 3] : [0, 0, 0, 1, 1, 1, 2]), ...f ? { bust: +R.range(.2, 1.35).toFixed(1), hips: +R.range(.25, .95).toFixed(1), butt: +R.range(.2, 1.3).toFixed(1), muscle: R() < .2 ? .5 : .15 } : { muscle: +(R() ** 1.4).toFixed(1), beard: R() < .22 ? R() < .3 ? 'long' : true : undefined } } }
/** Slumpad garderob för den som inte har arbetskläder. */
const garb = (R, o, B) => { if (o.outfit || o.apron) return {}; const f = B.sex === 'f'; if (R() < .3) return {}; return { outfit: 'own', top: R.pick(f ? ['blouse', 'vest', 'corset', 'corset', 'shoulder', 'shoulder', 'jacket', 'coat', 'shirt', 'crop', 'halter', 'corset'] : ['shirt', 'vest', 'vest', 'coat', 'jacket']), bottom: R.pick(f ? ['long', 'long', 'mini', 'skater', 'layers', 'plaid', 'trousers', 'shorts', 'leather', 'sarong', 'cheeky'] : ['trousers']), legs: f ? R.pick(['bare', 'bare', 'thigh', 'stocking', 'garter', 'thigh']) : 'bare', shoes: R.pick(f ? ['ankle', 'boots', 'heels', 'long', 'sandals'] : ['boots', 'ankle']), accent: R.pick(coats), legColor: R.pick(['#2a2434', '#e6dcc8', '#5b4a3a']) } }
export function dress(R, o = {}) { const B = frame(R, o); return { ...B, skin: R.pick(tones), hairColor: R.pick(hc), coat: R.pick(coats), trousers: R.pick(['#3a3547', '#5b4a3d', '#4a5560']), eyes: R.pick(eyes), outfit: R.pick(['plain', 'plain', 'plain', 'guild']), at: 1, trim: R.pick(['#8a6a3c', '#c99a45', '#6b4538']), ...garb(R, o, B), ...o } }
export const guardLook = i => ({ sex: i % 3 === 1 ? 'f' : 'm', muscle: .6, show: i % 3 === 1 ? 1 : 0, outfit: 'knight', helm: i % 3 !== 1, weapon: 'spear', wt: 1, at: 1, coat: '#7c2f38', plume: '#35507f', hair: 'short', shield: i % 3 === 0 ? 'round' : undefined, shieldColor: '#7c2f38', cape: '#7c2f38' })
/** o0 minns vem platsen tillhörde från början. Är någon död där står den tom, eller så har en efterträdare tagit över. */
export function add(o) { const t = new Townsman(heir(o)); t.o0 = o; if (vacant(o)) { t.dead = true; t.deadT = 999; t.back = 1e9 } G.folk.push(t); return t }
/** Folk långt bort får kropp först när någon närmar sig. lists = tillfälliga listor de ska stå i så länge de finns. */
export const crowd = new Dens({ near: 118, far: 165, make(r) { const t = add(r.o); for (const L of r.lists ?? []) L.push(t); r.born?.(t); return t }, drop(r) { const t = r.e; if (t.foe && !t.dead) return false; t.trail?.remove(); if (t.hare) discard(t.hare); discard(t.rig); for (const L of [G.folk, ...r.lists ?? []]) { const i = L.indexOf(t); if (i >= 0) L.splice(i, 1) } } })
export const later = (o, lists, born) => crowd.add({ x: o.x, z: o.z, o, lists, born, get gone() { return vacant(o) } })

// ---------- Folkslagen ----------
const elfHair = ['#efe6c8', '#dfe6ea', '#c9b6e0', '#a8d8c0', '#e0bb5c', '#6a4a3a'], elfCoats = ['#3f8a80', '#5b6fae', '#7a5a9a', '#d8dcd4', '#4d8a5a', '#8fae9a']
export const elf = (R, o = {}) => { const B = frame(R, o); return { elf: true, ...B, beard: undefined, ...R() < .5 ? { hair: 'long' } : {}, skin: R.pick(['#f6d8bd', '#f3d0b4', '#e6bd98', '#d9d2e0']), hairColor: R.pick(elfHair), coat: R.pick(elfCoats), trousers: R.pick(['#4a5560', '#5a5470', '#e6e2d8']), eyes: R.pick(['#2f8f84', '#7a5ac0', '#5aa0d0', '#c9a33a']), outfit: R.pick(['plain', 'guild', 'guild']), trim: '#d9c37a', at: 1, build: [.95, 1.07], ...R() < .3 && !o.outfit ? { outfit: 'regalia' } : garb(R, o, B), ...o } }
const kin = { cat: ['#8a8790', '#d89a55', '#3a3540', '#efe4d2'], wolf: ['#8f939c', '#6d6f7a', '#b9a58a'], fox: ['#c8662f', '#d07a3a', '#e6dfd6'], hare: ['#b99a78', '#e6ddcf', '#8a6f58'], bear: ['#6b4a34', '#4a3830', '#a87a4f'], lion: ['#d3a45a', '#c9924a'] }
const bulk = { bear: [1.24, 1.16], lion: [1.14, 1.12], wolf: [1.05, 1.06], hare: [.9, .92], cat: [.95, .97], fox: [.95, .98] }
export const beast = (R, o = {}) => { const b = o.beast ?? R.pick(Object.keys(kin)), full = ['bear', 'lion', 'wolf'].includes(b) ? R() < .85 : R() < .4, fur = R.pick(kin[b]); const B = frame(R, o); return { ...B, beard: undefined, muscle: B.sex === 'm' ? Math.max(.4, B.muscle) : .35, beast: b, fur, full: full && B.sex === 'm', skin: R.pick(['#e3b088', '#c98f64', '#f2c7a0', '#a8754f']), hairColor: full ? fur : R.pick([fur, '#3a2d33', '#6b4538']), coat: R.pick(['#a8553a', '#7a5a3d', '#5f7a4c', '#b08a4a', '#5b4a42']), trousers: R.pick(['#5b4a3d', '#6d4634', '#4a4038']), eyes: R.pick(['#d9a441', '#7fa84f', '#c0703a', '#5aa0b0']), outfit: R.pick(['plain', 'hunter', 'plain']), trim: '#e6dcc4', at: 1, build: bulk[b], stripe: b === 'cat' && R() < .5 ? '#4a3a34' : undefined, ...o } }
const orcSkin = ['#7f9a5c', '#6b8a4f', '#8fa86a', '#9aa05c', '#6f8f7a', '#a08a62']
/** Orcher: allt från tavelsköna till riktigt fula. rough = den fula sorten. */
export const orc = (R, o = {}) => { const B = frame(R, o), f = B.sex === 'f', rough = o.rough ?? R() < .34; return { ...B, orc: true, rough, muscle: +(f ? R.range(.35, .9) : R.range(.6, 1.1)).toFixed(1), show: R.pick([1, 2, 2, 3]), skin: R.pick(orcSkin), hair: R.pick(rough ? ['bald', 'bun', 'messy'] : f ? ['tail', 'braid', 'long', 'wolf', 'side'] : ['tail', 'bun', 'wolf', 'slick', 'braid']), hairColor: R.pick(['#2a2434', '#3a2d33', '#6b3a2a', '#8a8790']), eyes: R.pick(['#e0b94c', '#d9803a', '#c0453f', '#7fae58']), coat: R.pick(['#6a4a41', '#7a3a2a', '#5b4a3d', '#4a4a3a']), trousers: R.pick(['#4a3830', '#3a3547']), outfit: R.pick(['swordsman', 'hunter', 'plain']), makeup: f && !rough && R() < .5 ? '#7a2f35' : undefined, scar: R() < .3 || undefined, at: 1, trim: '#d8ccb0', build: f ? [1.04, 1.06] : [1.14, 1.12], ...o } }
export const kinOf = { elf, beast, human: dress, empire: dress, orc }
export const wardLook = (id, i) => ({
  elf: { elf: true, skin: '#f3d0b4', sex: i % 2 ? 'm' : 'f', show: 1 + i % 2, muscle: .4, hair: ['long', 'braid', 'tail'][i % 3], hairColor: ['#efe6c8', '#dfe6ea', '#c9b6e0'][i % 3], outfit: 'swordsman', weapon: 'spear', wt: 1, at: 3, coat: '#2f6f78', cape: '#1f5560', trim: '#e6dfb0', eyes: '#5aa0d0', shield: i % 3 === 0 ? 'round' : undefined, shieldColor: '#d8dcd4', build: [.98, 1.12] },
  beast: { ...beast(rng(31 + i * 17), { beast: ['wolf', 'bear', 'lion', 'wolf'][i % 4], full: true }), outfit: 'swordsman', weapon: 'spear', wt: 1, at: 2, coat: '#7a3a2a', trim: '#e6dcc4', cape: '#5b4a3a' },
  human: { outfit: 'knight', helm: true, weapon: 'spear', wt: 1, at: 1, coat: '#3a62a8', plume: '#efe6d2', hair: 'short', cape: '#2f4a80', shield: i % 2 ? 'round' : undefined, shieldColor: '#3a62a8' },
  empire: guardLook(i),
})[id]

export function settle() {
  const R = rng(1771), walkers = Object.keys(N)
  const dressed = Array.from({ length: 24 }, (_, i) => i % 12 === 5 ? orc(R, { outfit: 'plain' }) : i % 12 === 9 ? elf(R) : i % 12 === 2 ? beast(R) : dress(R)); for (let i = 0; i < 62; i++) { const at = walkers[(i * 7) % walkers.length], [x, z] = N[at]; later({ name: R.pick(['Baker', 'Weaver', 'Clerk', 'Mason', 'Fishmonger', 'Scholar', 'Carter', 'Tailor', 'Musician', 'Retired Hero', 'Cartographer', 'Beekeeper']), x: x + R.range(-1.5, 1.5), z: z + R.range(-1.5, 1.5), walk: at, look: dressed[i % 24], pace: R.range(1.4, 2.1) }) }
  const posts = [[-5, CITY.z1 - 3, 0], [5, CITY.z1 - 3, 0], [CITY.x0 + 3, 5.5, -PI / 2], [CITY.x0 + 3, 14.5, -PI / 2], [CITY.x1 - 3, 5.5, PI / 2], [CITY.x1 - 3, 14.5, PI / 2], [-3.4, CITY.z0 + 4, 0], [3.4, CITY.z0 + 4, 0], [30, -53, 0]]
  posts.forEach(([x, z, yaw], i) => later({ name: 'City Guard', role: 'guard', x, z, yaw, stance: 'spear', look: guardLook(i) }))
  ;['b', 'p2', 'p3', 'j', 'f', 'g', 'e', 'd', 's', 'v', 'w', 'ad', 'ae', 'z', 'aa'].forEach((at, i) => { const [x, z] = N[at]; later({ name: 'City Guard', role: 'guard', x: x + 1, z, walk: at, stance: 'spear', look: guardLook(i + 1) }) })
}

/** Fyller de andra städerna och gränsportarna med folk. */
export function settleAbroad(realms) {
  for (const c of seats) {
    const id = c.realm, R = rng(c.x * 3 + 7), S = spots.abroad[c.id], net = nets[c.id], at = Object.keys(net.N), n = { elf: 30, beast: 28, human: 18 }[c.id] ?? 14, G0 = realms[id].guard
    // ett begränsat antal utseenden per folk, så att modellerna kan delas
    const looks = Array.from({ length: 14 }, (_, i) => i === 6 && id !== 'human' ? orc(R) : kinOf[id](R)), jobs = { elf: ['Weaver', 'Star Reader', 'Gardener', 'Harpist', 'Scribe', 'Glassblower'], beast: ['Hunter', 'Tanner', 'Drummer', 'Wrestler', 'Shaman', 'Forager'], empire: ['Baker', 'Smith', 'Weaver', 'Carter', 'Clerk', 'Miller'], human: ['Fisher', 'Netmaker', 'Lamplighter', 'Shipwright', 'Fishwife'] }[id]
    for (let i = 0; i < n; i++) { const w = at[(i * 5) % at.length], [x, z] = net.N[w]; later({ name: R.pick(jobs), realm: id, net: c.id, x: x + R.range(-1.5, 1.5), z: z + R.range(-1.5, 1.5), walk: w, look: looks[i % 14], pace: R.range(1.3, 2.1) }) }
    S.idle.forEach((p, i) => later({ name: R.pick(jobs), realm: id, net: c.id, x: p.x, z: p.z, yaw: p.yaw, look: looks[(i + 5) % 14], job: { elf: ['lute', 'write', 'clapping', 'lute'], beast: ['cheer', 'clapping', 'cheer', 'toast', 'wipe', 'cheer'], human: ['wipe', 'toast', 'write', 'clapping'], empire: ['wipe', 'toast', 'write', 'clapping'] }[id][i % 4] ?? 'cheer', always: i % 2 === 0 }))
    S.guards.forEach((p, i) => later({ name: G0, role: 'guard', realm: id, net: c.id, x: p.x, z: p.z, yaw: p.yaw, stance: 'spear', look: wardLook(id, i % 6) })); for (let i = 0; i < 5; i++) { const w = 'r' + [0, 2, 6, 1, 7][i], [x, z] = net.N[w]; later({ name: G0, role: 'guard', realm: id, net: c.id, x, z, walk: w, stance: 'spear', look: wardLook(id, i) }) }
  }
    // slotten: vakter i raka led, hovfolk som väntar på audiens
  for (const id in spots.courts) {
    const S = spots.courts[id], c = seats.find(q => q.id === id), realm = c?.realm ?? 'empire', R = rng(id.length * 91 + 5), kin = kinOf[realm], net = c?.id ?? 'empire', G1 = id === 'empire' ? 'Royal Guard' : realms[realm].guard
    S.guards.forEach((p, i) => later({ name: G1, role: 'guard', royal: id, realm, net, x: p.x, z: p.z, yaw: p.yaw, stance: 'spear', look: id === 'empire' ? { ...guardLook(i), coat: '#35507f', cape: '#35507f', plume: '#d9a441', trim: '#ffcf4a', at: 3, shield: undefined } : wardLook(realm, i % 6) }))
    S.idle.forEach((p, i) => later({ name: R.pick(['Courtier', 'Envoy', 'Scribe', 'Page', 'Noble']), realm, net, x: p.x, z: p.z, yaw: p.yaw, look: kin(R, { outfit: 'guild', trim: '#d9a441', at: 1 }), job: R.pick(['talk1', 'write', 'clapping', null]) }))
  }
  spots.gates.forEach(g => g.posts.forEach((p, i) => { const id = i % 2 ? g.to : g.from; later({ name: realms[id].guard, role: 'guard', realm: id, x: p.x, z: p.z, yaw: p.yaw, stance: 'spear', look: wardLook(id, i) }) }))
}
