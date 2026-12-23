/**
 * Vatten: havet som sväller och rinner in mot land, ringar som sprider sig när
 * någon vadar, fiskar eller dricker, och fontäner med riktiga strålar.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { uniforms } from './toon.js'
import { height, WATER, RADIUS } from '../world/map.js'
import { hypot, sin, cos, abs, PI, TAU, random, max, min, floor, clamp, range } from '../core/math.js'

// ---------- Ringar på ytan: en liten vågsimulering som följer spelaren ----------
const N = 144, CELL = .22, SPAN = N * CELL
let now = new Float32Array(N * N), was = new Float32Array(N * N), next = new Float32Array(N * N), energy = 0, ox = 0, oz = 0
const pix = new Uint8Array(N * N * 4).fill(128), tex = new T.DataTexture(pix, N, N, T.RGBAFormat); tex.magFilter = tex.minFilter = T.LinearFilter; tex.needsUpdate = true
const shared = { time: uniforms.time, rip: { value: tex }, ripAt: { value: new T.Vector3(0, 0, SPAN) }, light: { value: 1 }, sky: { value: new T.Color('#9fc9d6') }, sunDir: { value: new T.Vector3(0, 1, 0) } }

/** En droppe, ett steg eller ett kast på ytan vid (x, z). */
export function ripple(x, z, power = .3, r = 2) {
  const cx = (x - ox) / CELL, cz = (z - oz) / CELL; if (cx < r + 2 || cz < r + 2 || cx > N - r - 3 || cz > N - r - 3) return
  for (let j = floor(cz - r); j <= cz + r; j++) for (let i = floor(cx - r); i <= cx + r; i++) { const d = hypot(i - cx, j - cz) / r; if (d < 1) { const q = power * (1 - 2 * d * d); now[j * N + i] -= q; was[j * N + i] -= q } }
  energy = 4
}
function recenter(P) {
  const nx = floor(P.x / CELL) * CELL - SPAN / 2, nz = floor(P.z / CELL) * CELL - SPAN / 2, dx = Math.round((nx - ox) / CELL), dz = Math.round((nz - oz) / CELL); if (abs(dx) < 18 && abs(dz) < 18) return
  const a = new Float32Array(N * N), b = new Float32Array(N * N); if (abs(dx) < N && abs(dz) < N) for (let j = max(0, -dz); j < min(N, N - dz); j++) for (let i = max(0, -dx); i < min(N, N - dx); i++) { const k = j * N + i, o = (j + dz) * N + i + dx; a[k] = now[o]; b[k] = was[o] }
  now = a; was = b; ox = nx; oz = nz; shared.ripAt.value.set(ox, oz, SPAN); energy = max(energy, .1)
}
function wave() { // vågekvationen i långsam fart, med lite seghet så att rutnätet aldrig syns
  for (let j = 1; j < N - 1; j++) for (let i = 1, k = j * N + 1; i < N - 1; i++, k++) { const a = now[k], b = was[k], la = now[k - 1] + now[k + 1] + now[k - N] + now[k + N] - 4 * a; next[k] = a + (a - b) * .992 + la * .13 + (la - (was[k - 1] + was[k + 1] + was[k - N] + was[k + N] - 4 * b)) * .055 - a * .003 }
  const t = was; was = now; now = next; next = t
}
function upload() {
  for (let j = 1; j < N - 1; j++) for (let i = 1, k = j * N + 1; i < N - 1; i++, k++) { const e = min(i, j, N - 1 - i, N - 1 - j) / 12, f = (e < 1 ? e : 1) * 260, q = k * 4; pix[q] = clamp(128 + now[k] * f, 0, 255); pix[q + 1] = clamp(128 + (now[k + 1] - now[k - 1]) * f * 1.5, 0, 255); pix[q + 2] = clamp(128 + (now[k + N] - now[k - N]) * f * 1.5, 0, 255) }
  tex.needsUpdate = true
}

const LIB = /* glsl */`
  uniform float time,light; uniform vec3 sky,sunDir,ripAt; uniform sampler2D rip;
  float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
  float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
  vec3 ring(vec2 p){ vec2 u=(p-ripAt.xy)/ripAt.z; vec2 e=step(abs(u-.5),vec2(.49)); return (texture2D(rip,u).rgb-.502)*2.*e.x*e.y; }
  // långa dyningar: höjd och lutning
  vec3 swell(vec2 p){ vec3 o=vec3(0.); vec2 d; float a;
    d=vec2(.42,.17); a=dot(p,d)+time*1.05; o+=vec3(sin(a),cos(a)*d)*.5; d=vec2(-.21,.55); a=dot(p,d)+time*1.35; o+=vec3(sin(a),cos(a)*d)*.3; d=vec2(.83,-.61); a=dot(p,d)+time*1.9; o+=vec3(sin(a),cos(a)*d)*.16; return o; }`

/** Havet. Nätet är tätast vid kameran så att dyningarna verkligen lyfter ytan. */
export function buildSea(hmap, S) {
  const rings = [0], A = 96, pos = [], idx = []; for (let r = 1.2; r < 3200; r *= 1.115) rings.push(r)
  for (const r of rings) for (let i = 0; i < A; i++) { const a = i / A * TAU; pos.push(sin(a) * r, 0, cos(a) * r) }
  for (let j = 1; j < rings.length; j++) for (let i = 0; i < A; i++) { const a = (j - 1) * A + i, b = (j - 1) * A + (i + 1) % A, c = a + A, d = b + A; idx.push(a, c, b, b, c, d) }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setIndex(idx)
  const sea = new T.Mesh(g, new T.ShaderMaterial({
    transparent: true, uniforms: { ...shared, fogColor: { value: G.scene.fog.color }, hmap: { value: hmap } },
    vertexShader: `varying vec3 w; uniform sampler2D hmap; ${LIB}
      void main(){ w=vec3(position.x+cameraPosition.x,${WATER},position.z+cameraPosition.z); float r=length(position.xz); vec2 uv=w.xz/${S.toFixed(1)}+.5; float inside=step(max(abs(uv.x-.5),abs(uv.y-.5)),.499);
        float dep=mix(9.,${WATER}-texture2D(hmap,uv).r,inside), k=smoothstep(.1,3.5,dep)*(1.-smoothstep(90.,260.,r));
        w.y+=swell(w.xz).x*.24*k+ring(w.xz).x*.22*(1.-smoothstep(14.,20.,r)); gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); }`,
    fragmentShader: `varying vec3 w; uniform vec3 fogColor; uniform sampler2D hmap; ${LIB}
      float dep(vec2 p){ vec2 uv=p/${S.toFixed(1)}+.5; return mix(9.,${WATER}-texture2D(hmap,uv).r,step(max(abs(uv.x-.5),abs(uv.y-.5)),.499)); }
      // penseldrag som följer med strömmen i två faser, så att de aldrig hoppar
      float drift(vec2 p,vec2 f,float s){ float a=fract(time*.16),b=fract(time*.16+.5); return mix(n((p-f*a*6.)*vec2(.3,.8)*s),n((p-f*b*6.+17.)*vec2(.3,.8)*s),abs(a-.5)*2.); }
      void main(){ float far=length(w-cameraPosition), depth=dep(w.xz); vec3 rp=ring(w.xz), sw=swell(w.xz);
        vec2 g=vec2(dep(w.xz+vec2(3.,0.))-dep(w.xz-vec2(3.,0.)),dep(w.xz+vec2(0.,3.))-dep(w.xz-vec2(0.,3.))); float gl=length(g);
        vec2 flow=normalize(vec2(.8,.35)-g/(gl+.4)*1.6*(1.-smoothstep(2.,9.,depth))+vec2(-g.y,g.x)/(gl+.4)*.5);
        vec2 bend=sw.yz*.5+rp.yz*2.2, q=w.xz+bend+vec2(n(w.xz*.5+time*.3),n(w.zx*.5-time*.25))*1.1;
        float a=n(q*.35+time*.15), b=drift(q,flow,1.), c2=abs(n(q*.8+time*.25)-.5);
        vec3 c=mix(vec3(.20,.52,.54),vec3(.07,.35,.46),smoothstep(.1,1.4,depth)); c=mix(c,vec3(.035,.2,.33),smoothstep(3.,16.,depth+(length(w.xz)-${RADIUS}.)*.12));
        vec3 v=normalize(cameraPosition-w), N=normalize(vec3(-sw.y*.22-rp.y*1.6,1.,-sw.z*.22-rp.z*1.6)); float fr=pow(1.-max(0.,dot(v,N)),3.); c=mix(c,sky,clamp(fr,0.,1.)*.6);
        c*=1.+.10*(step(.28,sw.x)-step(sw.x,-.34))*(1.-smoothstep(60.,180.,far)); // dyningens ljusa rygg och mörka dal
        c+=vec3(.12,.17,.16)*step(.68,b)*(.4+.6*fr); c+=vec3(.10,.15,.14)*step(c2,.022)*(1.-smoothstep(20.,70.,far));
        vec3 hv=normalize(v+sunDir); float sp=step(.982-.02*a,max(0.,dot(hv,N))-abs(a-.5)*.03)*step(.58,n(q*2.4+time)); c+=vec3(.55,.5,.38)*sp;
        c=mix(c,vec3(.90,.96,.95),clamp(step(.085,rp.x)*.8+step(.045,rp.x)*.25,0.,.85)); c*=1.-.16*step(.06,-rp.x)-.12*step(.16,-rp.x);
        float roll=fract(depth*.62+time*.17+a*.45), f1=.10+.09*sin(time*1.1+a*8.);
        float foam=step(depth,(f1+.05)*min(1.,gl*1.2+.1))+step(roll,.085*min(1.,gl*.9)*(1.-smoothstep(.3,2.3,depth)))*step(.38,n(q*1.3+3.))+step(abs(depth-.42-.12*sin(time*.8+a*6.)),.024*min(1.,gl))*step(.45,n(q*1.3));
        c=mix(c,vec3(.88,.93,.9),clamp(foam,0.,1.)*step(depth,8.)); c*=light; c=mix(c,fogColor,1.-exp(-pow(far*.0036,2.)));
        gl_FragColor=vec4(c,mix(.68,1.,smoothstep(.0,1.1,depth))); }`,
  }))
  sea.renderOrder = 1; sea.frustumCulled = false; G.scene.add(sea); G.sea = shared; return sea
}

// ---------- Fontäner, dammar och brunnar ----------
const basins = []
/**
 * at = mitten i världen (marknivå). R/level = bassängens radie och yta.
 * bowls = [r, y, tilR, tilY] skålar som svämmar över. jets = [antal, r, y, tilR, topp, tilY] strålar.
 */
export function fountain(at, o) { basins.push({ x: at.x, y: at.y, z: at.z, ox: 1, oz: 1, foam: .5, ...o }) }

/** Allt fontänvatten blir ett enda nät per slag, i rutor så att bara det nära ritas. */
export function buildWaters() {
  const cells = {}, bag = (b, k) => (cells[`${k}|${floor(b.x / 220)},${floor(b.z / 220)}`] ??= { k, p: [], a: [], c: [], i: [] })
  const quad = (B, n, m, f) => { const s = B.p.length / 3; for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) { const [x, y, z, u, v, q] = f(i / n, j / m); B.p.push(x, y, z); B.a.push(u, v, q) } for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) { const a = s + j * (n + 1) + i; B.i.push(a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2) } }
  for (const b of basins) {
    const P = bag(b, 0); b.hits = []; const disc = (R, y, ox = 1, oz = 1, foam = b.foam) => quad(P, 28, 5, (u, v) => { const a = u * TAU, r = v * R; return [b.x + sin(a) * r * ox, b.y + y, b.z + cos(a) * r * oz, sin(a) * r, cos(a) * r, R + (foam > 0 ? 100 * floor(foam * 10) : 0)] })
    disc(b.R, b.level, b.ox, b.oz)
    for (const [r, y, r1, y1] of b.bowls ?? []) { const F = bag(b, 1); disc(r, y, 1, 1, .3); quad(F, 40, 7, (u, v) => { const a = u * TAU, R = r + (r1 - r) * Math.sqrt(v), Y = y + .02 + (y1 - y) * v * v; return [b.x + sin(a) * R, b.y + Y, b.z + cos(a) * R, u * Math.round(r * 9), v * (y - y1), 0] }); for (let i = 0; i < 10; i++) b.hits.push([r1, i / 10 * TAU, y1]) }
    for (const [n, r, y, r1, top, y1 = b.level] of b.jets ?? []) for (let i = 0; i < n; i++) {
      const a = (i + .5) / n * TAU, F = bag(b, 1), h1 = Math.sqrt(top - y), t = h1 / (h1 + Math.sqrt(top - y1)); b.hits.push([r1, a, y1])
      const at = v => { const q = (v - t) / (v < t ? t : 1 - t); return [r + (r1 - r) * v, top - (v < t ? top - y : top - y1) * q * q] }
      quad(F, 5, 16, (u, v) => { const [R, Y] = at(v), k = .045 + v * .07, o = u * TAU, side = cos(o) * k, up = sin(o) * k; return [b.x + sin(a) * R + cos(a) * side, b.y + Y + up, b.z + cos(a) * R - sin(a) * side, u * 2 + i * 3, v * 3.4, 1] })
    }
  }
  const uni = { ...shared, fogColor: { value: G.scene.fog.color } }, vertexShader = `attribute vec3 data; varying vec3 w,d; ${LIB} void main(){ d=data; w=position; w.xz+=FALL*step(.5,d.z)*vec2(sin(time*9.+d.y*5.+d.x),cos(time*8.+d.y*6.))*.02*d.y; gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); }`
  const fog = 'float far=length(w-cameraPosition); c=mix(c,fogColor,1.-exp(-pow(far*.0036,2.)));'
  const mats = [new T.ShaderMaterial({ uniforms: uni, defines: { FALL: '0.' }, vertexShader, fragmentShader: `varying vec3 w,d; uniform vec3 fogColor; ${LIB}
    void main(){ float foam=floor(d.z/100.)/10., R=mod(d.z,100.), r=length(d.xy); vec3 rp=ring(w.xz); vec2 q=w.xz+rp.yz*1.4+vec2(n(w.xz*1.6+time*.7),n(w.zx*1.6-time*.6))*.5;
      vec3 v=normalize(cameraPosition-w); float fr=pow(1.-max(0.,v.y),3.), live=step(.01,foam); vec3 c=mix(vec3(.30,.62,.68),vec3(.20,.48,.58),smoothstep(0.,.9,1.-r/R)); c=mix(c,sky,fr*.5);
      c+=vec3(.16,.2,.18)*step(abs(n(q*1.7+time*.35)-.5),.035); c+=vec3(.10,.13,.12)*step(.93-.05*fr,sin(r*6.5-time*4.2+n(q*2.)*2.2))*live;
      c=mix(c,vec3(.92,.97,.97),clamp(step(R-.10-.05*sin(time*2.+n(q*3.)*6.),r)*.8+step(1.-foam*.55,n(q*3.4+time*.9))*live*.8+step(.09,rp.x)*.6,0.,.9)); c*=1.-.15*step(.07,-rp.x);
      vec3 hv=normalize(v+sunDir); c+=vec3(.5,.46,.36)*step(.93,hv.y)*step(.74,n(q*4.+time*1.3)); c*=light; ${fog} gl_FragColor=vec4(c,1.); }` }),
  new T.ShaderMaterial({ uniforms: uni, defines: { FALL: '1.' }, transparent: true, depthWrite: false, side: T.DoubleSide, vertexShader, fragmentShader: `varying vec3 w,d; uniform vec3 fogColor; ${LIB}
    void main(){ float jet=step(.5,d.z), s=n(vec2(d.x*2.2,d.y*mix(2.2,3.,jet)-time*mix(4.,6.5,jet))), t=n(vec2(d.x*5.+9.,d.y*1.3-time*mix(5.,8.,jet)));
      float a=mix(.34,.72,jet)+.45*step(.52,s); if(jet<.5) a*=step(.2+.22*d.y,s*.6+t*.6); else a*=step(.16+.09*d.y,t*.5+s*.6);
      vec3 c=mix(vec3(.50,.78,.86),vec3(.95,.99,1.),step(.55,s)+.35*step(.62,t)); c=mix(c,vec3(1.),(1.-jet)*step(d.y,.08)); c*=light; ${fog} if(a<.05) discard; gl_FragColor=vec4(c,clamp(a,0.,.92)); }` })]
  for (const B of Object.values(cells)) { const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(B.p, 3)); g.setAttribute('data', new T.Float32BufferAttribute(B.a, 3)); g.setIndex(B.i); const m = new T.Mesh(g, mats[B.k]); m.renderOrder = 1 + B.k; G.scene.add(m) }
}

// ---------- Per bildruta ----------
let acc = 0, drip = 0
const tread = new WeakMap(), V = (x, y, z) => new T.Vector3(x, y, z)
/** Den som går i vattnet drar med sig ytan: en svacka vid benen och en plog framför. */
function stir(o, dt, P) {
  const p = o.pos; if (!p || abs(p.x - P.x) > 15 || abs(p.z - P.z) > 15) return; const q = tread.get(o) ?? { x: p.x, z: p.z, wet: false }, v = min(14, hypot(p.x - q.x, p.z - q.z) / max(dt, .001)), feet = p.y, deep = feet < WATER - .08 && height(p.x, p.z) < WATER - .08
  if (deep) { const big = clamp((o.r ?? .4) / .4, .6, 4); if (!q.wet && (o.vy < -3 || v > 5)) { ripple(p.x, p.z, .7 * big, 3 + big); splash(p, 14 * big) } else if (v > .4) ripple(p.x + (p.x - q.x) * 6, p.z + (p.z - q.z) * 6, min(.42, .08 + v * .05) * big, 2.2 + big * .6); else if (random() < dt * 1.2) ripple(p.x, p.z, .06 * big, 2) }
  q.x = p.x; q.z = p.z; q.wet = deep; tread.set(o, q)
}
const splash = (p, n) => { for (let i = 0; i < n; i++) { const a = random() * TAU, v = range(1, 3.2); G.fx.sparks.add({ p: V(p.x + sin(a) * .3, WATER + .05, p.z + cos(a) * .3), v: V(sin(a) * v, range(2, 5), cos(a) * v), g: 13, size: range(.04, .08), life: .7, color: '#e6f4f5' }) } }
export function updateWater(dt) {
  const P = G.player.pos; recenter(P); if (dt <= 0) return
  for (const L of [G.fighters, G.enemies, G.folk]) for (const o of L ?? []) if (!o.dead) stir(o, dt, P)
  // droppar och ringar där strålarna slår ned
  if ((drip -= dt) < 0) { drip = .045; for (const b of basins) if (b.hits?.length && hypot(b.x - P.x, b.z - P.z) < 42) for (let i = 0; i < 2; i++) { const [r, a0, y] = b.hits[floor(random() * b.hits.length)], a = a0 + range(-.06, .06), x = b.x + sin(a) * r, z = b.z + cos(a) * r; ripple(x, z, .22, 2.2); G.fx.sparks.add({ p: V(x, b.y + y + .04, z), v: V(range(-.7, .7), range(.9, 2), range(-.7, .7)), g: 8, size: range(.025, .05), life: .4, color: '#eef9fa' }) } }
  if (energy > 0) { energy -= dt; acc = min(acc + dt, .05); let k = 0; while (acc > 1 / 60 && k++ < 3) { wave(); acc -= 1 / 60 } if (k) upload(); if (energy <= 0) { now.fill(0); was.fill(0); upload() } }
}
G.ripple = (x, z, p = .3) => ripple(x, z, p, 2 + p * 2)
