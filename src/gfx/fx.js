/** Effekter i tecknad stil: platta puffar, stjärnblixtar, bladspår, magiska cirklar. */
import * as T from 'three'
import { G } from '../core/game.js'
import { height } from '../world/map.js'
import { sin, cos, PI, TAU, range, clamp, random, lerp, max, floor } from '../core/math.js'

const m4 = new T.Matrix4(), q = new T.Quaternion(), s3 = new T.Vector3(), col = new T.Color(), up = new T.Vector3(0, 1, 0), tmp = new T.Vector3()
const V = (x, y, z) => new T.Vector3(x, y, z)

/** Knölig molntuss, så att rök och damm inte ser ut som bollar. */
function cloudlet() {
  const pos = [], nor = [], idx = [], ball = new T.IcosahedronGeometry(1, 1), P = ball.attributes.position
  for (const [x, y, z, r] of [[0, 0, 0, .62], [.48, .12, .1, .42], [-.42, -.08, .22, .46], [.05, .46, -.12, .4], [-.12, -.42, -.18, .38], [.16, .02, -.5, .42], [.1, -.15, .5, .36]])
    for (let i = 0; i < P.count; i++) { pos.push(P.getX(i) * r + x, P.getY(i) * r + y, P.getZ(i) * r + z); nor.push(P.getX(i), P.getY(i), P.getZ(i)); idx.push(idx.length) }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3)); g.setIndex(idx); return g
}
const turn = new T.Euler()

class Pool {
  constructor(geo, mat, n, write) { this.mesh = new T.InstancedMesh(geo, mat, n); this.mesh.frustumCulled = false; this.mesh.count = 0; this.n = n; this.items = []; this.write = write; G.scene.add(this.mesh); this.mesh.setColorAt(0, col.set('#fff')) }
  add(o) { if (this.items.length >= this.n) this.items.shift(); o.t = 0; this.items.push(o); return o }
  update(dt) {
    const L = this.items; let j = 0
    for (let i = 0; i < L.length; i++) { const o = L[i]; o.t += dt; if (o.t < o.life) L[j++] = o }
    L.length = j
    for (let i = 0; i < j; i++) {
      const o = L[i]
      if (o.v) { o.v.y -= (o.g ?? 0) * dt; if (o.drag) o.v.multiplyScalar(Math.exp(-o.drag * dt)); o.p.addScaledVector(o.v, dt); if (o.floor && o.p.y < o.ground) { o.p.y = o.ground; o.v.y *= -.35; o.v.x *= .6; o.v.z *= .6 } }
      this.write(o, clamp(o.t / o.life), m4); this.mesh.setMatrixAt(i, m4); this.mesh.setColorAt(i, col.set(o.ramp ? o.ramp[Math.min(o.ramp.length - 1, floor(o.t / o.life * o.ramp.length))] : o.color)); this.extra?.(i, o)
    }
    this.mesh.count = j; this.mesh.instanceMatrix.needsUpdate = true; this.mesh.instanceColor.needsUpdate = true
  }
}

function atlas() {
  const c = document.createElement('canvas'); c.width = 512; c.height = 256; const g = c.getContext('2d'); g.fillStyle = g.strokeStyle = '#fff'; g.lineCap = 'round'
  const cell = (i, fn) => { g.save(); g.translate((i % 4) * 128 + 64, floor(i / 4) * 128 + 64); fn(); g.restore() }
  const star = (n, R, r, jag = 0) => { g.beginPath(); for (let i = 0; i < n * 2; i++) { const a = i / n * PI, l = i % 2 ? r : R * (1 - jag * ((i * 7) % 5) / 5); g.lineTo(sin(a) * l, cos(a) * l) } g.closePath(); g.fill() }
  cell(0, () => star(4, 62, 9)); cell(1, () => star(9, 60, 24, .4))
  cell(2, () => { g.fillRect(-13, -38, 26, 76); g.fillRect(-38, -13, 76, 26) })
  cell(3, () => { g.beginPath(); g.ellipse(0, 0, 40, 16, .6, 0, TAU); g.fill() })
  cell(4, () => { g.lineWidth = 9; g.beginPath(); g.arc(0, 0, 50, 0, TAU); g.stroke() })
  cell(5, () => { g.beginPath(); g.arc(0, 0, 44, 0, TAU); g.fill() })
  cell(6, () => { g.lineWidth = 12; for (let i = 0; i < 3; i++) { g.beginPath(); g.moveTo(-34 + i * 30, -44); g.lineTo(-24 + i * 30, 44); g.stroke() } })
  cell(7, () => { g.beginPath(); g.moveTo(0, 40); g.bezierCurveTo(-60, -4, -36, -48, 0, -20); g.bezierCurveTo(36, -48, 60, -4, 0, 40); g.fill() })
  const t = new T.CanvasTexture(c); return t
}
export const ICON = { star: 0, burst: 1, cross: 2, leaf: 3, ring: 4, dot: 5, claw: 6, heart: 7 }

/** Runcirkel ritad för hand, används av magiker och alkemister. */
function runeTexture(kind) {
  const c = document.createElement('canvas'); c.width = c.height = 512; const g = c.getContext('2d'); g.translate(256, 256); g.strokeStyle = g.fillStyle = '#fff'
  const ring = (r, w) => { g.lineWidth = w; g.beginPath(); g.arc(0, 0, r, 0, TAU); g.stroke() }, poly = (n, r, o = 0, w = 5) => { g.lineWidth = w; g.beginPath(); for (let i = 0; i <= n; i++) g.lineTo(sin(i / n * TAU + o) * r, cos(i / n * TAU + o) * r); g.stroke() }
  ring(246, 7); ring(196, 4)
  if (kind === 'alchemy') { poly(3, 196); poly(3, 196, PI); ring(98, 4); poly(4, 98, 0); for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; g.save(); g.translate(sin(a) * 146, cos(a) * 146); g.fillStyle = '#000'; g.globalCompositeOperation = 'destination-out'; g.beginPath(); g.arc(0, 0, 24, 0, TAU); g.fill(); g.globalCompositeOperation = 'source-over'; ring(24, 5); poly(3, 13, i % 2 * PI, 4); g.restore() } }
  else { poly(4, 196, 0); poly(4, 196, PI / 4); ring(120, 4); poly(8, 120, 0, 3); g.beginPath(); for (let i = 0; i < 8; i++) { const a = i / 8 * TAU; g.lineTo(sin(a) * 96, cos(a) * 96); g.lineTo(sin(a + PI / 8) * 34, cos(a + PI / 8) * 34) } g.closePath(); g.lineWidth = 5; g.stroke() }
  for (let i = 0; i < 36; i++) { g.save(); g.rotate(i / 36 * TAU); g.translate(0, 221); g.lineWidth = 4; g.beginPath(); for (let k = 0; k < 4; k++) g.lineTo(((i * 13 + k * 29) % 19) - 9, ((i * 7 + k * 17) % 25) - 12); g.stroke(); g.restore() }
  const t = new T.CanvasTexture(c); t.anisotropy = 4; return t
}

const NOISE = 'float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);} float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}'
/** Yta som följer marken. mode: ring, fill (varning), cone, line, rune, scorch */
const groundFrag = {
  ring: 'float w=mix(.32,.02,t), r=v.x+ (n(vec2(v.y*9.,t*3.))-.5)*.05; float a=step(1.-w,r)*step(r,1.); a*=step(t*.9,n(vec2(v.y*14.,r*9.))+.25); gl_FragColor=vec4(mix(color,vec3(1.),step(.985-w*.4,r)*.6),a*alpha);',
  fill: 'float e=step(.955,v.x), hatch=step(.62,fract((w.x+w.z)*1.6+n(w.xz*2.)*.35)); float f=step(v.x,t); float a=max(e,max(f*.42+f*step(t-.05,v.x)*.4,hatch*.26)); gl_FragColor=vec4(color,a*alpha);',
  cone: 'float an=abs(v.y); if(an>spread) discard; float e=max(step(.965,v.x),step(spread-.035/max(v.x,.15),an)), hatch=step(.62,fract((w.x+w.z)*1.6+n(w.xz*2.)*.35)), f=step(v.x,t); gl_FragColor=vec4(color,max(e,max(f*.42,hatch*.26))*alpha);',
  line: 'float e=max(step(.94,abs(v.x*2.-1.)),step(.975,v.y)), hatch=step(.62,fract((w.x+w.z)*1.6+n(w.xz*2.)*.35)), f=step(v.y,t); gl_FragColor=vec4(color,max(e,max(f*.42,hatch*.26))*alpha);',
  rune: 'vec2 p=v.x*vec2(sin(v.y+spin),cos(v.y+spin))*.5+.5; float k=texture2D(map,p).a; float s=step(v.x,t*1.05); gl_FragColor=vec4(mix(color,vec3(1.),.35*k),(k+.10)*s*alpha);',
  pool: 'float r=v.x+(n(vec2(cos(v.y),sin(v.y))*2.5+seed)-.5)*.35; if(r>.88*smoothstep(0.,.12,t)) discard; float b=n(w.xz*1.8+time*vec2(.3,.5)), bub=step(.8,b); gl_FragColor=vec4(mix(color*(r>.78?.6:1.),vec3(1.),bub*.45),alpha*.82);',
}
const vert = 'attribute vec2 k; varying vec2 v; varying vec3 w; void main(){ v=k; w=position; gl_Position=projectionMatrix*viewMatrix*vec4(position,1.); gl_Position.z-=.0006*gl_Position.w; }'

export class FX {
  constructor() {
    const two = new T.ShaderMaterial({ vertexShader: 'varying vec3 c; varying float l; varying vec3 q; void main(){ c=instanceColor; mat3 m=mat3(modelViewMatrix*instanceMatrix); vec3 n=normalize(m*normal); l=n.y*.75+n.x*-.4; q=position; gl_Position=projectionMatrix*modelViewMatrix*instanceMatrix*vec4(position,1.); }', fragmentShader: 'varying vec3 c; varying float l; void main(){ gl_FragColor=vec4(l>.28?mix(c,vec3(1.),.28):l>-.3?c:c*.62,1.); }' })
    this.puffs = new Pool(cloudlet(), two, 420, (o, t, m) => { const k = o.size * (t < .22 ? .45 + t / .22 * .55 : 1 - ((t - .22) / .78) ** 2) * (1 + (o.grow ?? 0) * t); q.setFromEuler(turn.set((o.spin0 ??= random() * 6), o.spin0 * 2.3 + t, o.spin0 * 1.7)); m.compose(o.p, q, s3.set(k, k, k)) })
    this.sparks = new Pool(new T.OctahedronGeometry(1), new T.MeshBasicMaterial(), 520, (o, t, m) => { const l = o.v.length(), k = o.size * (1 - t); q.setFromUnitVectors(up, tmp.copy(o.v).divideScalar(l || 1)); m.compose(o.p, q, s3.set(k, k * (1 + l * .16), k)) })
    this.chunks = new Pool(new T.DodecahedronGeometry(1), two, 260, (o, t, m) => { const k = o.size * (t > .75 ? (1 - t) * 4 : 1); q.setFromEuler(new T.Euler(o.t * o.spin, o.t * o.spin * .7, o.spin)); m.compose(o.p, q, s3.set(k, k * .8, k * 1.1)) })
    const quad = new T.PlaneGeometry(1, 1), cell = new T.InstancedBufferAttribute(new Float32Array(260 * 2), 2); quad.setAttribute('cell', cell)
    this.sprites = new Pool(quad, new T.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: { map: { value: atlas() } }, vertexShader: 'attribute vec2 cell; varying vec2 u; varying vec3 c; void main(){ c=instanceColor; u=(uv+vec2(mod(cell.x,4.),1.-floor(cell.x/4.)))*vec2(.25,.5); vec4 p=modelViewMatrix*vec4(instanceMatrix[3].xyz,1.); float s=length(instanceMatrix[0].xyz), a=cell.y; p.xy+=mat2(cos(a),-sin(a),sin(a),cos(a))*position.xy*s; p.z+=.25; gl_Position=projectionMatrix*p; }', fragmentShader: 'uniform sampler2D map; varying vec2 u; varying vec3 c; void main(){ float a=texture2D(map,u).a; if(a<.4) discard; gl_FragColor=vec4(c,1.); }' }), 260, (o, t, m) => { const k = o.size * (o.pop ? (t < .25 ? t / .25 * 1.15 : 1 - ((t - .25) / .75) ** 3) : 1 - t * t); m.compose(o.p, q.identity(), s3.set(k, k, k)) })
    this.sprites.extra = (i, o) => { cell.setXY(i, o.icon, (o.rot ?? 0) + o.t * (o.turn ?? 0)); cell.needsUpdate = true }
    this.live = []; this.runes = { magic: runeTexture('magic'), alchemy: runeTexture('alchemy') }
  }

  /** Egen modell med livslängd; fn(t 0–1, dt) */
  mesh(obj, life, fn, dispose = true) { G.scene.add(obj); const o = { obj, life, t: 0, fn, dispose }; this.live.push(o); fn?.(0, 0); return o }
  kill(o) { if (o) o.life = 0 }
  update(dt) {
    for (const p of [this.puffs, this.sparks, this.chunks, this.sprites]) p.update(dt)
    for (let i = this.live.length - 1; i >= 0; i--) {
      const o = this.live[i]; o.t += dt
      if (o.t >= o.life) { G.scene.remove(o.obj); if (o.dispose) { o.obj.geometry?.dispose(); o.obj.material?.dispose?.() } this.live.splice(i, 1) } else o.fn?.(o.t / o.life, dt)
    }
  }

  puff(p, color, { n = 1, size = .3, speed = 1, life = .6, rise = .6, spread = .2, grow = 0 } = {}) { for (let i = 0; i < n; i++) this.puffs.add({ p: V(p.x + range(-1, 1) * spread, p.y + range(-1, 1) * spread, p.z + range(-1, 1) * spread), v: V(range(-1, 1) * speed, range(.1, 1) * speed + rise, range(-1, 1) * speed), drag: 2.5, size: size * range(.6, 1.25), life: life * range(.65, 1.2), color: Array.isArray(color) ? color[floor(random() * color.length)] : color, grow }) }
  spark(p, color, { n = 8, speed = 7, size = .06, life = .35, g = 14, dir, cone = 1 } = {}) { for (let i = 0; i < n; i++) { const v = V(range(-1, 1), range(-.3, 1.1), range(-1, 1)).normalize(); if (dir) v.multiplyScalar(cone).add(dir).normalize(); this.sparks.add({ p: V(p.x, p.y, p.z), v: v.multiplyScalar(speed * range(.45, 1.2)), g, size: size * range(.7, 1.4), life: life * range(.6, 1.3), color }) } }
  chunk(p, color, { n = 6, speed = 5, size = .14, life = 1 } = {}) { for (let i = 0; i < n; i++) this.chunks.add({ p: V(p.x, p.y, p.z), v: V(range(-1, 1) * speed, range(.5, 1.3) * speed, range(-1, 1) * speed), g: 18, floor: true, ground: height(p.x, p.z) + .06, size: size * range(.5, 1.4), life: life * range(.7, 1.3), spin: range(-9, 9), color }) }
  icon(p, name, color, { size = .5, life = .5, rise = 1, spread = 0, pop = false, rot = 0, turn = 0 } = {}) { return this.sprites.add({ p: V(p.x + range(-1, 1) * spread, p.y + range(-.3, .3) * spread, p.z + range(-1, 1) * spread), v: V(0, rise, 0), icon: ICON[name], color, size, life, pop, rot, turn }) }

  /** Träff: stjärnblixt, gnistor längs slaget och en liten puff. */
  hit(p, color = '#fff2d0', { heavy = false, dir, blood } = {}) {
    this.icon(p, 'burst', '#fff8e6', { size: heavy ? 2.7 : 1.45, life: heavy ? .16 : .11, rise: 0, rot: random() * 6 }); this.icon(p, 'star', color, { size: heavy ? 3.8 : 2.1, life: heavy ? .22 : .15, rise: 0, rot: random() * 6 })
    this.spark(p, color, { n: heavy ? 16 : 8, speed: heavy ? 11 : 8, dir, cone: .8 })
    if (blood) this.chunk(p, blood, { n: heavy ? 7 : 4, speed: 3.4, size: .07, life: .6 })
  }

  ground(mode, pos, r, color, { life = 1, alpha = 1, yaw = 0, spread = .6, length = 0, width = 0, map, spin = 0, segs, rings, fn, flatY } = {}) {
    const P = [], K = [], I = [], line = mode === 'line'; segs ??= line ? 4 : clamp(Math.ceil(r * 5), 24, 56); rings ??= line ? Math.ceil(length) : clamp(Math.ceil(r * .9), 3, 9)
    for (let i = 0; i <= rings; i++) for (let j = 0; j <= segs; j++) {
      let x, z
      if (line) { const a = (j / segs - .5) * width, b = i / rings * length; x = pos.x + sin(yaw) * b + cos(yaw) * a; z = pos.z + cos(yaw) * b - sin(yaw) * a; K.push(j / segs, i / rings) }
      else { const a = (j / segs - .5) * TAU, l = i / rings; x = pos.x + sin(a + yaw) * l * r; z = pos.z + cos(a + yaw) * l * r; K.push(l, a) }
      P.push(x, flatY ?? height(x, z) + .09, z)
      if (i && j) { const a = (i - 1) * (segs + 1) + j - 1, b = a + segs + 1; I.push(a, b, a + 1, a + 1, b, b + 1) }
    }
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); g.setAttribute('k', new T.Float32BufferAttribute(K, 2)); g.setIndex(I)
    const u = { color: { value: new T.Color(color) }, t: { value: 0 }, alpha: { value: alpha }, spread: { value: spread }, map: { value: map ?? null }, spin: { value: 0 }, seed: { value: random() * 50 }, time: { value: 0 } }
    const m = new T.Mesh(g, new T.ShaderMaterial({ uniforms: u, transparent: true, depthWrite: false, side: T.DoubleSide, vertexShader: vert, fragmentShader: `varying vec2 v; varying vec3 w; uniform vec3 color; uniform float t,alpha,spread,spin,seed,time; uniform sampler2D map; ${NOISE} void main(){ ${groundFrag[mode]} }` }))
    m.frustumCulled = false; m.renderOrder = 2
    return this.mesh(m, life, (t, dt) => { u.t.value = t; u.spin.value += dt * spin; u.time.value = G.time; fn?.(t, u) })
  }
  /** Varning på marken innan en tung attack landar. */
  warn(kind, pos, r, life, opts = {}) { if (!opts.color) G.hazards.push({ x: pos.x, z: pos.z, r, until: G.time + life }); return this.ground(kind, pos, r, opts.color ?? '#e2493c', { life, alpha: .8, ...opts }) }
  shock(pos, r, color = '#fff0cf', life = .42) {
    this.ground('ring', pos, r, color, { life, segs: 56, rings: 8 })
    for (let i = 0; i < r * 2.2; i++) { const a = random() * TAU, d = r * range(.3, .8); this.puffs.add({ p: V(pos.x + sin(a) * d, height(pos.x + sin(a) * d, pos.z + cos(a) * d) + .2, pos.z + cos(a) * d), v: V(sin(a) * 4, range(.6, 2), cos(a) * 4), drag: 4, size: range(.2, .45), life: range(.4, .8), color: '#cbb99c' }) }
  }
  rune(pos, r, color, life, kind = 'magic', spin = .8) { return this.ground('rune', pos, r, color, { life, map: this.runes[kind], spin, alpha: 1, segs: 64, fn: (t, u) => { u.t.value = clamp(t * life / .35); u.alpha.value = clamp((1 - t) * life / .3) } }) }

  /** Halvmåne av luft efter ett hugg. */
  crescent(pos, yaw, { r = 2.4, tilt = 0, color = '#e8f6ff', life = .22, flip = 1, h = 1.15, arc = 2.6, width = .55 } = {}) {
    const g = new T.RingGeometry(r * (1 - width), r, 30, 3, PI / 2 - arc / 2, arc); g.rotateX(-PI / 2)
    const u = { t: { value: 0 }, color: { value: new T.Color(color) }, flip: { value: flip }, arc: { value: arc }, r: { value: r }, w: { value: width } }
    const m = new T.Mesh(g, new T.ShaderMaterial({ uniforms: u, side: T.DoubleSide, transparent: true, depthWrite: false, vertexShader: 'varying vec3 p; void main(){ p=position; gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.); }', fragmentShader: `varying vec3 p; uniform float t,flip,arc,r,w; uniform vec3 color; ${NOISE} void main(){ float a=(atan(p.x,-p.z)*flip/arc)+.5, l=(length(p.xz)/r-(1.-w))/w; float head=t*1.9; float body=smoothstep(head-.75,head-.05,a)*step(a,head); float edge=1.-pow(abs(a*2.-1.),2.2)*.9; if(l<1.-body*edge*(.75+.35*n(vec2(a*16.,l*2.)))) discard; gl_FragColor=vec4(l>.72?vec3(1.):color,.95); }` }))
    m.position.set(pos.x, pos.y + h, pos.z); m.rotation.set(0, yaw + PI, tilt, 'YXZ'); return this.mesh(m, life, t => { u.t.value = t })
  }

  bolt(a, b, color, { life = .2, jag = .5, width = .09, n = 9 } = {}) {
    const make = () => { const pts = []; for (let i = 0; i <= n; i++) { const p = a.clone().lerp(b, i / n); if (i && i < n) p.add(V(range(-jag, jag), range(-jag, jag), range(-jag, jag))); pts.push(p) } return pts }
    for (const [w, c] of [[width * 2.2, color], [width, '#fffdf0']]) { const g = new T.TubeGeometry(new T.CatmullRomCurve3(make(), false, 'catmullrom', 0), n * 2, w, 4), m = new T.Mesh(g, new T.MeshBasicMaterial({ color: c, transparent: true })); this.mesh(m, life, t => { m.material.opacity = t > .5 ? 2 - t * 2 : 1 }) }
  }
  pillar(pos, r, h, color, life = .5) {
    const m = new T.Mesh(new T.CylinderGeometry(r, r * 1.15, h, 20, 1, true), new T.ShaderMaterial({ uniforms: { t: { value: 0 }, color: { value: new T.Color(color) } }, side: T.DoubleSide, transparent: true, depthWrite: false, vertexShader: 'varying vec2 u; void main(){ u=uv; gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.); }', fragmentShader: `varying vec2 u; uniform float t; uniform vec3 color; ${NOISE} void main(){ float k=n(vec2(u.x*22.,u.y*3.-t*5.)); if(k<.42+t*.6+u.y*.35) discard; gl_FragColor=vec4(mix(color,vec3(1.),step(.8,k)*.8),.72); }` }))
    m.position.set(pos.x, pos.y + h / 2, pos.z); return this.mesh(m, life, t => { m.material.uniforms.t.value = t; m.scale.set(1 - t * .5, 1, 1 - t * .5) })
  }
  explode(p, r, colors = ['#fff0b8', '#f0a04b', '#c8503a', '#5b4350']) {
    this.icon(p, 'burst', '#fffbe8', { size: r * 3, life: .13, rise: 0, rot: random() * 6 })
    for (let i = 0; i < 12 + r * 5; i++) { const d = V(range(-1, 1), range(-.2, 1), range(-1, 1)).normalize(), k = floor(range(0, colors.length)); this.puffs.add({ p: V(p.x, p.y, p.z).addScaledVector(d, r * .3), v: d.multiplyScalar(r * range(1.4, 3.4)), drag: 4.5, size: r * range(.18, .4) * (1 - k * .08), life: range(.35, .6) + k * .13, ramp: colors.slice(Math.min(k, colors.length - 2)), g: -1.5 }) }
    this.spark(p, colors[1], { n: 14, speed: r * 4.5, size: .08, life: .5 })
  }
  /** Isnålar som skjuter upp ur marken. */
  ice(pos, r, n = 14, color = '#bfe3ec') {
    const g = new T.ConeGeometry(.24, 1, 5).translate(0, .5, 0), im = new T.InstancedMesh(g, new T.MeshToonMaterial({ color }), n), L = []
    for (let i = 0; i < n; i++) { const a = i / n * TAU + range(-.2, .2), d = r * Math.sqrt(range(.12, 1)); L.push({ x: pos.x + sin(a) * d, z: pos.z + cos(a) * d, h: range(1, 2.4) * (1.2 - d / r * .4), rx: cos(a) * .38, rz: -sin(a) * .38, w: range(.8, 1.5), d: d / r * .1 }) }
    im.frustumCulled = false; im.castShadow = true
    this.mesh(im, 1.5, t => { L.forEach((o, i) => { const k = clamp((t * 1.5 - o.d) / .1), e = t > .8 ? 1 - (t - .8) * 5 : 1; m4.compose(V(o.x, height(o.x, o.z) - .1, o.z), q.setFromEuler(new T.Euler(o.rx, 0, o.rz)), s3.set(o.w * e, max(.01, o.h * k * e), o.w * e)); im.setMatrixAt(i, m4) }); im.instanceMatrix.needsUpdate = true })
    this.puff({ x: pos.x, y: pos.y + .4, z: pos.z }, ['#e8f5f5', '#bfe3ec'], { n: 18, size: .5, speed: r, spread: r * .4, life: .7 })
  }
  speedLines(v = 1) { this.speed = max(this.speed ?? 0, v) }
}

/** Tygband efter ett blad. */
export class Trail {
  constructor(color = '#f4f8ff', n = 16) {
    this.n = n; this.pts = []; const g = new T.BufferGeometry(); this.P = new Float32Array(n * 6); this.A = new Float32Array(n * 2)
    g.setAttribute('position', new T.BufferAttribute(this.P, 3)); g.setAttribute('a', new T.BufferAttribute(this.A, 1)); const I = []; for (let i = 0; i < n - 1; i++) I.push(i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 1, i * 2 + 3, i * 2 + 2); g.setIndex(I)
    this.u = { color: { value: new T.Color(color) } }
    this.mesh = new T.Mesh(g, new T.ShaderMaterial({ uniforms: this.u, side: T.DoubleSide, transparent: true, depthWrite: false, vertexShader: 'attribute float a; varying float f,e; void main(){ f=a; e=mod(float(gl_VertexID),2.); gl_Position=projectionMatrix*viewMatrix*vec4(position,1.); }', fragmentShader: 'varying float f,e; uniform vec3 color; void main(){ if(e<1.-f) discard; gl_FragColor=vec4(e>.86-f*.12?vec3(1.):color,.35+.6*f); }' }))
    this.mesh.frustumCulled = false; this.mesh.visible = false; G.scene.add(this.mesh)
  }
  update(dt, on, bone, base, tip) {
    for (const p of this.pts) p.t += dt
    while (this.pts.length && this.pts[this.pts.length - 1].t > .13) this.pts.pop()
    if (on) { bone.updateWorldMatrix(true, false); const a = V(0, base, 0).applyMatrix4(bone.matrixWorld), b = V(0, tip, 0).applyMatrix4(bone.matrixWorld), l = this.pts[0]
      if (l && l.b.distanceTo(b) > .5) { const steps = Math.min(4, floor(l.b.distanceTo(b) / .4)); for (let i = 1; i < steps; i++) { const c = a.clone().lerp(l.a, 1 - i / steps), d = b.clone().lerp(l.b, 1 - i / steps), len = lerp(a.distanceTo(b), l.a.distanceTo(l.b), .5); d.sub(c).setLength(len).add(c); this.pts.unshift({ a: c, b: d, t: dt * (1 - i / steps) }) } }
      this.pts.unshift({ a, b, t: 0 }); while (this.pts.length > this.n) this.pts.pop() }
    this.mesh.visible = this.pts.length > 1; if (!this.mesh.visible) return
    for (let i = 0; i < this.n; i++) { const p = this.pts[Math.min(i, this.pts.length - 1)]; this.P.set([p.a.x, p.a.y, p.a.z, p.b.x, p.b.y, p.b.z], i * 6); this.A[i * 2] = this.A[i * 2 + 1] = i < this.pts.length ? 1 - p.t / .13 : 0 }
    const g = this.mesh.geometry; g.attributes.position.needsUpdate = g.attributes.a.needsUpdate = true
  }
  remove() { G.scene.remove(this.mesh) }
}

/** Tecknad eld för lägerplatser. */
export function flame(size = 1, colors = ['#fff0b0', '#f2a03d', '#d2553a']) {
  const g = new T.Group()
  colors.forEach((c, i) => { const k = 1 - i * -.24, m = new T.Mesh(new T.ConeGeometry(.42 * k, 1.5 * k, 12, 7, true).translate(0, .7 * k, 0), new T.ShaderMaterial({ side: T.DoubleSide, uniforms: { time: { value: random() * 9 }, c: { value: new T.Color(c) }, k: { value: i } }, vertexShader: 'uniform float time,k; varying vec2 u; void main(){ u=uv; vec3 p=position; float y=uv.y; p.x+=sin(time*6.+y*5.+k)*.16*y; p.z+=cos(time*5.+y*6.+k*2.)*.16*y; p.xz*=1.+.35*sin(y*3.14); gl_Position=projectionMatrix*modelViewMatrix*vec4(p,1.); }', fragmentShader: `uniform float time; uniform vec3 c; varying vec2 u; ${NOISE} void main(){ if(n(vec2(u.x*9.,u.y*3.5-time*2.4))<u.y*1.05-.05) discard; gl_FragColor=vec4(c,1.); }` })); m.renderOrder = 3 - i; g.add(m) })
  g.scale.setScalar(size); g.tick = dt => g.children.forEach(m => { m.material.uniforms.time.value += dt }); return g
}
