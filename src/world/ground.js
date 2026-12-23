/** Mark, hav och himmel. */
import * as T from 'three'
import { G } from '../core/game.js'
import { soil as height, soil, hallAt, below, road, peaks, street, inCity, shape, biome, shore, RADIUS, SIZE, YARD, ARENA, WATER, CITY, MARKET } from './map.js'
import { lamps, fires } from './build.js'
import { DUNGEONS } from './depths.js'
import { stream, flow, sweep, KEY } from './stream.js'
import { toon, uniforms } from '../gfx/toon.js'
import { hypot, noise, abs, clamp, smooth, sin, cos, min, TAU } from '../core/math.js'

const pal = Object.fromEntries(Object.entries({
  sand: '#e9d2a0', road: '#cda673', road2: '#b98f62', snow: '#e9eef2', rock: '#85838f', rock2: '#6d6a7c', ash: '#75677f', ash2: '#5a4e69',
  autumn: '#cf9a4c', autumn2: '#b97f3c', deep: '#5d9152', deep2: '#4a7c4b', mint: '#a3bf74', mint2: '#87ab68', grass: '#8fb95a', grass2: '#74a24d', mud: '#8d6f55', stone: '#c2b6a2', stone2: '#aea18e', yard: '#c9a877', yard2: '#b8956a',
  drift: '#e3ebee', drift2: '#cddbe2', wheat: '#d9bf66', wheat2: '#c7a84f', elven: '#7fb694', elven2: '#5f9d84', plain: '#d2b062', plain2: '#bf964c', heath: '#9cab72', heath2: '#8a8f72', moon: '#d6dad6', moon2: '#bcc9c8', clay: '#c08a5a', clay2: '#a8734a', moss: '#4f7a4a', frost: '#b9cfdd', frost2: '#f7fafc', flag: '#a9adb3', flag2: '#949aa3',
}).map(([k, v]) => [k, new T.Color(v)]))
const out = new T.Color()

/** Markens färg i en punkt, även gräset hämtar sin ton härifrån. `paved` blir 1 på stenlagd mark. */
export let paved = 0
const tones = { autumn: ['autumn', 'autumn2'], deep: ['deep', 'deep2'], mint: ['mint', 'mint2'], meadow: ['grass', 'grass2'], snow: ['drift', 'drift2'], wheat: ['wheat', 'wheat2'], elven: ['elven', 'elven2'], savanna: ['plain', 'plain2'], coast: ['heath', 'heath2'] }
/** Torgens och gatornas mönster i de andra huvudstäderna. */
export function seatPaving(c, x, z) { const dx = x - c.x, dz = z - c.z, d = hypot(dx, dz); if (d < c.core) return true; if (d > c.r + 4) return false; const w = c.realm === 'elf' ? 2.6 : 3; if (min(abs(dx), abs(dz)) < w) return true; return abs(d - c.r * .62) < 2 }
export function groundColor(x, z, h = height(x, z)) {
  paved = 0
  const n = noise(x * .11, z * .11), n2 = noise(x * .6 + 9, z * .6), wob = (n2 - .5) * 1.8, mix = (a, b) => out.copy(pal[n + (n2 - .5) * .3 > .52 ? a : b])
  const out2 = abs(x) > 1000 || abs(z) > 1000 || hypot(x, z) > 1500
  if (out2 && shore(x, z) < 11 + wob * 2) return out.copy(pal.sand)
  if (inCity(x, z, 4)) {
    if (hypot(x - ARENA.x, z - ARENA.z) < ARENA.r || abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b) return out.copy(pal[n2 > .6 ? 'yard2' : 'yard'])
    const d = street(x, z) + wob * .25; if (d < 0 || z < CITY.z0 && abs(x) < 62 && z > CITY.z0 - 40 && abs(abs(x) - 34) > 15 || hypot(x - MARKET.x, z - MARKET.z) < MARKET.r) { paved = 1; return out.copy(pal[n2 + n * .5 > .85 ? 'stone2' : 'stone']) } if (d < 1.4) return out.copy(pal.road2); return mix('grass', 'grass2')
  }
  const F = shape(x, z).flats
  for (const f of F) if (f.seat && seatPaving(f.seat, x + wob * .3, z + wob * .3)) { const k = f.seat.realm; if (k !== 'beast') paved = 1; return out.copy(pal[{ elf: ['moon', 'moon2'], beast: ['clay', 'clay2'], human: ['flag', 'flag2'], empire: ['stone', 'stone2'] }[k][n2 + n * .5 > .85 ? 1 : 0]]) }
  const d = road(x, z) + wob * .5
  if (d < 3) return out.copy(pal[d > 2.3 || n2 > .7 ? 'road2' : 'road'])
  for (const f of F) { const l = hypot(x - f.x, z - f.z); if (f.camp && l < f.camp.r - 2 + wob * 2) return out.copy(pal.mud).multiplyScalar(n2 > .55 ? 1.08 : .95); if (f.stop && l < 9 + wob * 2) return out.copy(pal.road2) }
  if (h > 46 + wob * 3) return out.copy(pal.snow).multiplyScalar(n2 > .6 ? .94 : 1)
  if (hypot(x - peaks[3].x, z - peaks[3].z) < 66 + wob * 4) return mix('ash', 'ash2')
  if (h > 27 + wob * 3) return mix('rock', 'rock2')
  if (h < WATER + .7 + wob * .3) return out.copy(pal.sand).multiplyScalar(h < WATER ? .72 : .95)
  const B = biome(x + wob * 3, z + wob * 3), c = mix(...tones[B])
  // stora färgskiftningar, fläckar av jord, mossa och torrt gräs
  const m = noise(x * .016 + 40, z * .016), p = noise(x * .052 - 7, z * .052 + 3), w = (m - .5) * (B === 'snow' ? .05 : .2); c.r *= 1 + w; c.b *= 1 - w * 1.2; c.multiplyScalar(.93 + p * .14)
  const q = patch[B]; if (q) { if (p > .66) c.lerp(pal[q[0]], Math.min(.42, (p - .66) * 3) * (.6 + n2 * .5)); else if (p < .3) c.lerp(pal[q[1]], Math.min(.42, (.3 - p) * 3) * (.6 + n2 * .5)) }
  if (d < 6.5) c.lerp(pal.road2, .34 * (1 - (d - 3) / 3.5) * (.5 + n2)); if (h < WATER + 1.6) c.multiplyScalar(.88)
  return c
}
const patch = { autumn: ['road2', 'deep'], deep: ['mint2', 'moss'], mint: ['wheat', 'grass2'], meadow: ['wheat2', 'deep'], snow: ['frost', 'frost2'], wheat: ['road', 'grass'], elven: ['mint', 'moss'], savanna: ['clay', 'heath'], coast: ['plain', 'deep2'] }

/** Bakad markbild och höjdkarta, delas med kartan och vattnet. */
export const baked = { n: 1200, px: null, hn: 1201, heights: null, tex: null }
/** Närmaste rutornas detaljerade markbilder, används av minikartan. */
export let detail = null

export async function buildGround(say) {
  const N = baked.n, S = SIZE, px = baked.px = new Uint8Array(N * N * 4), hn = baked.hn, H = baked.heights = new Float32Array(hn * hn)
  for (let j = 0; j < hn; j++) { if (j % 300 === 0) await say(`Raising the mountains… ${Math.round(j / hn * 100)} %`); for (let i = 0; i < hn; i++) H[j * hn + i] = height(i / (hn - 1) * S - S / 2, j / (hn - 1) * S - S / 2) }
  const hAt = (i, j) => H[Math.min(hn - 1, Math.round((j + .5) / N * (hn - 1))) * hn + Math.min(hn - 1, Math.round((i + .5) / N * (hn - 1)))]
  for (let j = 0; j < N; j++) {
    if (j % 100 === 0) await say(`Inking four countries… ${Math.round(j / N * 100)} %`)
    for (let i = 0; i < N; i++) {
      const x = (i + .5) / N * S - S / 2, z = (j + .5) / N * S - S / 2, k = (j * N + i) * 4, h = hAt(i, j)
      if (h < -14) { px[k] = 60; px[k + 1] = 110; px[k + 2] = 120; continue }
      const c = groundColor(x, z, h), p = paved; c.convertLinearToSRGB()
      px[k] = clamp(c.r) * 255; px[k + 1] = clamp(c.g) * 255; px[k + 2] = clamp(c.b) * 255; px[k + 3] = p * 255
    }
  }
  const picture = (data, n) => { const t = new T.DataTexture(data, n, n); t.colorSpace = T.SRGBColorSpace; t.magFilter = T.LinearFilter; t.minFilter = T.LinearMipmapLinearFilter; t.generateMipmaps = true; t.anisotropy = 4; t.needsUpdate = true; return t }
  const hf = new Uint16Array(hn * hn); for (let i = 0; i < hf.length; i++) hf[i] = T.DataUtils.toHalfFloat(H[i]); baked.tex = new T.DataTexture(hf, hn, hn, T.RedFormat, T.HalfFloatType); baked.tex.magFilter = baked.tex.minFilter = T.LinearFilter; baked.tex.needsUpdate = true

  /** wide = hur många meter bilden täcker, så att penseldragen blir lika stora i alla rutor. */
  const paper = (map, wide) => {
    const mat = toon({ map }, { ground: true }), base = mat.onBeforeCompile
    mat.onBeforeCompile = sh => {
      base(sh); sh.uniforms.uW = { value: 1.5 / wide }
      // penseldrag: kanterna bryts upp och ytan får breda, matta stråk. Gatsten ritas i shadern.
      sh.fragmentShader = sh.fragmentShader.replace('#include <map_pars_fragment>', '#include <map_pars_fragment>\nuniform float uW;').replace('#include <map_fragment>', `
      vec2 bw=vec2(pn(vW.xz*1.7),pn(vW.zx*1.7+31.))-.5;
      vec4 tx=texture2D(map,vMapUv+bw*uW); diffuseColor.rgb*=tx.rgb;
      float st=pn(vec2(vW.x*.55+vW.z*.35,vW.z*1.9-vW.x*.8));
      diffuseColor.rgb*=.965+.07*smoothstep(.54,.58,st)-.05*smoothstep(.76,.8,pn(vW.xz*.42+4.));
      float near=1.-smoothstep(9.,30.,length(vViewPosition)), pale=smoothstep(.62,.8,dot(tx.rgb,vec3(.333))), up=inverseTransformDirection(normalize(vNormal),viewMatrix).y;
      // korta penseldrag nära, bar jord där det sluttar, glitter i snön
      if(tx.a<.5){ float g1=pn(vec2(vW.x*7.+vW.z*2.,vW.z*2.3)), g2=pn(vec2(vW.x*2.1-vW.z*.7,vW.z*8.)); diffuseColor.rgb*=1.+near*(1.-pale*.7)*(.10*smoothstep(.62,.68,g1)-.10*smoothstep(.66,.72,g2));
        float peb=ph(floor(vW.xz*3.3)); vec2 pf=fract(vW.xz*3.3)-.5; diffuseColor.rgb*=1.-near*.16*step(.955,peb)*smoothstep(.24,.18,length(pf*vec2(1.,1.5)));
        float slope=smoothstep(.93,.80,up); diffuseColor.rgb=mix(diffuseColor.rgb,mix(vec3(.40,.30,.23),vec3(.55,.60,.70),pale)*(.85+.3*st),slope*.62);
        vec2 sp=floor(vW.xz*26.); float tw=ph(sp+floor(uTime*1.6)); diffuseColor.rgb+=pale*near*step(.9965,tw)*.7*(1.-uDark*.5); }
      if(tx.a>.5){ vec2 q=vW.xz*1.25+bw*.25; q.x+=.5*mod(floor(q.y),2.); vec2 id=floor(q), f=fract(q)-.5; float far=smoothstep(14.,46.,length(vViewPosition)); float e=max(abs(f.x),abs(f.y)); float r=ph(id); diffuseColor.rgb*=mix(.88+.2*r,1.,far); diffuseColor.rgb*=mix(1.-.34*smoothstep(.41,.46,e+.05*pn(vW.xz*8.)),.95,far); }`)
    }
    mat.customProgramCacheKey = () => 'ground'; return mat
  }
  const wide = paper(picture(px, N), S)

  // Terrängen i rutor: grov på håll, fin nära, och en egen skarp markbild för de fina.
  const L = 130
  const tile = function* (ci, cj, seg, mat) {
    const n = seg + 1, x0 = ci * L, z0 = cj * L, st = L / seg, P = new Float32Array((n * n + n * 4) * 3), Nn = new Float32Array(P.length), U = new Float32Array((n * n + n * 4) * 2), I = [], hh = new Float32Array((n + 2) * (n + 2))
    for (let j = -1; j <= n; j++) { for (let i = -1; i <= n; i++) hh[(j + 1) * (n + 2) + i + 1] = height(x0 + i * st, z0 + j * st); if (j % 12 === 0) yield }
    const at = (i, j) => hh[(j + 1) * (n + 2) + i + 1], put = (k, i, j, drop) => { const x = x0 + i * st, z = z0 + j * st, a = at(i - 1, j) - at(i + 1, j), b = at(i, j - 1) - at(i, j + 1), l = hypot(a, 2 * st, b); P[k * 3] = x; P[k * 3 + 1] = at(i, j) - drop; P[k * 3 + 2] = z; Nn[k * 3] = a / l; Nn[k * 3 + 1] = 2 * st / l; Nn[k * 3 + 2] = b / l; U[k * 2] = x / S + .5; U[k * 2 + 1] = z / S + .5 }
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { put(j * n + i, i, j, 0); if (i && j) { const a = (j - 1) * n + i - 1, b = a + 1, c = a + n, d = c + 1; I.push(a, c, b, b, c, d) } }
    yield; let k = n * n; for (const [f, g] of [[i => [i, 0], 0], [i => [i, n - 1], 1], [i => [0, i], 1], [i => [n - 1, i], 0]]) { for (let i = 0; i < n; i++) { const [a, b] = f(i); put(k + i, a, b, 3); if (i) { const [c, d] = f(i - 1), u = d * n + c, v = b * n + a, w = k + i - 1, y = k + i; g ? I.push(u, w, v, v, w, y) : I.push(u, v, w, v, y, w) } } k += n }
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(P, 3)); g.setAttribute('normal', new T.BufferAttribute(Nn, 3)); g.setAttribute('uv', new T.BufferAttribute(U, 2)); g.setIndex(I); const m = new T.Mesh(g, mat); m.receiveShadow = true; return m
  }
  const D = 156, step = L / (D - 4)
  const low = stream({ size: L, near: 800, far: 960, *build(i, j) { if (hypot((i + .5) * L, (j + .5) * L) > RADIUS + L) return null; const m = yield* tile(i, j, 22, wide); G.scene.add(m); return m }, drop(m) { if (m) { G.scene.remove(m); m.geometry.dispose() } } })
  const fine = detail = stream({ size: L, near: 205, far: 300,
    *build(i, j) {
      const x0 = i * L - 2 * step, z0 = j * L - 2 * step, data = new Uint8Array(D * D * 4)
      for (let b = 0; b < D; b++) { for (let a = 0; a < D; a++) { const k = (b * D + a) * 4, c = groundColor(x0 + (a + .5) * step, z0 + (b + .5) * step), p = paved; c.convertLinearToSRGB(); data[k] = clamp(c.r) * 255; data[k + 1] = clamp(c.g) * 255; data[k + 2] = clamp(c.b) * 255; data[k + 3] = p * 255 } if (b % 4 === 0) yield }
      const t = picture(data, D), w = D * step; t.repeat.set(S / w, S / w); t.offset.set((-S / 2 - x0) / w, (-S / 2 - z0) / w); const mat = paper(t, w), m = yield* tile(i, j, 78, mat); G.scene.add(m); return { m, t, mat, data, n: D, x: x0, z: z0, w, key: KEY(i, j) }
    },
    drop(c) { const l = low.live.get(c.key); if (l?.v) l.v.visible = true; G.scene.remove(c.m); c.m.geometry.dispose(); c.t.dispose(); c.mat.dispose() },
  })
  let k = 0
  G.terrain = (points, ms) => { const done = flow(points, ms ?? (G.time < .3 ? Infinity : 3)); if (++k % 6 === 1 || ms) { sweep(points); for (const [q, c] of low.live) if (c.v) c.v.visible = !fine.live.has(q) } return done }

  const sea = new T.Mesh(new T.CircleGeometry(3000, 90).rotateX(-Math.PI / 2), new T.ShaderMaterial({
    uniforms: { time: uniforms.time, fogColor: { value: G.scene.fog.color }, hmap: { value: baked.tex }, sky: { value: new T.Color('#9fc9d6') }, light: { value: 1 }, sunDir: { value: new T.Vector3(0, 1, 0) } },
    vertexShader: 'varying vec3 w; void main(){ w=(modelMatrix*vec4(position,1.)).xyz; gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); }',
    fragmentShader: `varying vec3 w; uniform float time,light; uniform vec3 fogColor,sky,sunDir; uniform sampler2D hmap;
      float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
      float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
      void main(){ float r=length(w.xz); vec2 uv=w.xz/${S}.+.5; float inside=step(max(abs(uv.x-.5),abs(uv.y-.5)),.499);
        float depth=mix(9.,${WATER}-texture2D(hmap,uv).r,inside);
        vec2 q=w.xz+vec2(n(w.xz*.5+time*.3),n(w.zx*.5-time*.25))*1.3; float a=n(q*.35+time*.15), b=n(q*vec2(.22,.7)-time*.22), c2=abs(n(q*.8+time*.25)-.5);
        vec3 c=mix(vec3(.17,.46,.50),vec3(.07,.33,.44),smoothstep(.1,1.,depth)); c=mix(c,vec3(.035,.2,.33),smoothstep(3.,16.,depth+(r-${RADIUS}.)*.12));
        vec3 v=normalize(cameraPosition-w); float fr=pow(1.-max(0.,v.y),3.); c=mix(c,sky,fr*.55);
        c+=vec3(.12,.17,.16)*step(.7,b)*(.35+.65*fr); c+=vec3(.10,.15,.14)*step(c2,.022)*(1.-smoothstep(20.,70.,length(w-cameraPosition)));
        vec3 hv=normalize(v+sunDir); float sp=step(.985-.02*a,pow(max(0.,hv.y),1.)-abs(a-.5)*.03)*step(.62,n(q*2.4+time)); c+=vec3(.55,.5,.38)*sp;
        float f1=.10+.09*sin(time*1.1+a*8.), foam=step(depth,f1+.05)+step(abs(depth-.42-.12*sin(time*.8+a*6.)),.028)*step(.4,n(q*1.3))+step(abs(depth-.8-.15*sin(time*.6+a*5.)),.02)*step(.6,n(q));
        c=mix(c,vec3(.88,.93,.9),clamp(foam,0.,1.)*inside);
        c*=light; c=mix(c,fogColor,1.-exp(-pow(length(w-cameraPosition)*.0036,2.)));
        gl_FragColor=vec4(c,mix(.72,1.,smoothstep(.0,.9,depth))); }`, transparent: true,
  }))
  sea.position.y = WATER; sea.renderOrder = 1; G.scene.add(sea); G.sea = sea.material.uniforms
}

export function buildSky() {
  const mat = new T.ShaderMaterial({
    side: T.BackSide, depthWrite: false, fog: false,
    uniforms: { time: uniforms.time, top: { value: new T.Color() }, low: { value: new T.Color() }, warm: { value: new T.Color() }, sunDir: { value: new T.Vector3(0, 1, 0) }, night: { value: 0 } },
    vertexShader: 'varying vec3 d; void main(){ d=position; gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.); gl_Position.z=gl_Position.w*.99999; }',
    fragmentShader: `varying vec3 d; uniform float time,night; uniform vec3 top,low,warm,sunDir;
      float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
      float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
      float fbm(vec2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*n(p);p=p*2.03+7.1;a*=.5;}return s;}
      void main(){ vec3 v=normalize(d);
        float y=v.y+(n(v.xz*7.)-.5)*.03;
        vec3 c=mix(low,top,smoothstep(-.02,.5,y));
        float s=max(0.,dot(v,sunDir));
        c=mix(c,warm,.55*pow(s,6.)*(1.-smoothstep(.0,.6,v.y))+.25*pow(s,40.));
        c=mix(c,vec3(1.,.96,.84),step(.9986,s));
        if(night>.05){ vec2 q=v.xz/(v.y+.6)*60.; c+=night*step(.9965,h(floor(q)))*step(.05,v.y)*.7; }
        // stackmoln i två platta toner, som på en målad bakgrund
        vec2 u=v.xz/(max(v.y,0.)+.23)*1.25+time*.0035;
        float f=fbm(u*1.15), edge=.5+.12*smoothstep(.0,.5,v.y);
        float cl=smoothstep(edge,edge+.018,f), body=smoothstep(edge+.035,edge+.06,fbm(u*1.15+sunDir.xz*.13+vec2(0.,.05)));
        vec3 lit=mix(vec3(.98,.965,.93),warm*1.15,.32), shade=mix(low,top,.42)*.9+.1;
        c=mix(c,mix(lit,shade,body*.75),cl*smoothstep(.0,.1,v.y)*.93);
        gl_FragColor=vec4(c,1.); }`,
  })
  const sky = new T.Mesh(new T.SphereGeometry(1400, 32, 20), mat); sky.frustumCulled = false; sky.renderOrder = -1
  G.scene.add(sky)

  const hemi = new T.HemisphereLight('#dfeaff', '#7a6788', 1.75), sun = new T.DirectionalLight('#fff', 2.3)
  sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); sun.shadow.normalBias = .09; sun.shadow.bias = -.0004; sun.shadow.radius = 3
  Object.assign(sun.shadow.camera, { left: -46, right: 46, top: 46, bottom: -46, near: 10, far: 260 })
  G.scene.add(hemi, sun, sun.target)
  // tre varma ljus som flyttar sig till de närmaste lyktorna och eldarna
  const glows = Array.from({ length: 3 }, () => { const l = new T.PointLight('#ffb25e', 0, 15, 1.5); G.scene.add(l); return l }), warm = new T.Color('#ffb25e'), cool = new T.Color('#a8d8ff'); let pickT = 0
  G.sun = sun

  // Dygnet: morgon, dag, solnedgång och en ljus sommarnatt
  const keys = [
    [0, '#3f83bd', '#c5e0df', '#ffe2b0', '#fff2dc', 2.3, 1.75, '#c3dcdf', 0],
    [.46, '#4079b6', '#cfe0d6', '#ffdca4', '#ffedcf', 2.25, 1.7, '#c8dbd8', 0],
    [.56, '#51548f', '#efb18a', '#ffa066', '#ffc391', 2.0, 1.5, '#dba993', .05],
    [.66, '#141c40', '#39406e', '#6d5a86', '#8f9ce0', .62, .74, '#2c3358', 1],
    [.86, '#141c40', '#39406e', '#6d5a86', '#8f9ce0', .62, .74, '#2c3358', 1],
    [.94, '#3a5488', '#d9a8a4', '#ffb48f', '#f0cdd0', 1.6, 1.4, '#b39fb0', .25],
    [1, '#3f83bd', '#c5e0df', '#ffe2b0', '#fff2dc', 2.3, 1.75, '#c3dcdf', 0],
  ].map(k => k.map((v, i) => typeof v === 'string' ? new T.Color(v) : v))
  const dir = new T.Vector3(), tmp = new T.Color(), near = []
  G.day = .08
  /** Skuggorna följer den som kameran tittar på, även i delad skärm. */
  G.lightFor = (P, cam) => { const s = 92 / 2048 * 8; sun.target.position.set(Math.round(P.x / s) * s, P.y, Math.round(P.z / s) * s); sun.position.copy(sun.target.position).addScaledVector(dir, 130); sun.target.updateMatrixWorld(); sky.position.copy(cam.position) }
  return dt => {
    { const d = G.day + dt / 1080; if (d >= 1) G.dawn?.(); G.day = d % 1 }
    let i = 0; while (keys[i + 1][0] < G.day) i++
    const a = keys[i], b = keys[i + 1], t = smooth((G.day - a[0]) / (b[0] - a[0])), u = mat.uniforms
    u.top.value.lerpColors(a[1], b[1], t); u.low.value.lerpColors(a[2], b[2], t); u.warm.value.lerpColors(a[3], b[3], t)
    const deep = G.player && below(G.player.pos), D = deep && hallAt(G.player.pos.x, G.player.pos.z); sky.visible = !deep
    sun.color.lerpColors(a[4], b[4], t); sun.intensity = a[5] + (b[5] - a[5]) * t; hemi.intensity = a[6] + (b[6] - a[6]) * t
    G.scene.fog.color.lerpColors(a[7], b[7], t); u.night.value = a[8] + (b[8] - a[8]) * t
    G.sea.sky.value.copy(u.low.value); G.sea.light.value = .45 + .55 * sun.intensity / 2.3; uniforms.dark.value = u.night.value; G.night = u.night.value
    // under jord finns varken sol eller himmel, bara facklor
    if (deep && D && !D.calm) { const F = DUNGEONS[D.dungeon].theme; sun.intensity = .3; hemi.intensity = .98; G.scene.fog.color.set(F.fog); G.scene.fog.density = .021; uniforms.dark.value = 1 } else G.scene.fog.density = .0034
    // skuggans färg följer dagen: blå mitt på dagen, vinröd i solnedgången, djupblå på natten
    uniforms.shade.value.setRGB(.37, .37, .5).lerp(tmp.copy(b[3]).multiplyScalar(.52), clamp(1 - abs(G.day - .56) / .12) * .55).lerp(tmp.setRGB(.24, .27, .46), u.night.value * .8)
    if ((pickT -= dt) < 0 && G.player) { pickT = .4; const P = G.player.pos; near.length = 0; for (const l of lamps) { const q = l.pos ?? l, k = (q.x - P.x) ** 2 + (q.z - P.z) ** 2; if (k < 900) near.push([k, l.tint ? Object.assign(q, { tint: l.tint }) : q, 1, l.tint]) } for (const f of fires) { const q = f.pos ?? f, k = (q.x - P.x) ** 2 + (q.z - P.z) ** 2; if (k < 900) near.push([k - 40, q, 2]) } near.sort((a, b) => a[0] - b[0]) }
    glows.forEach((l, i) => { const n = near[i], hall = G.player && hallAt(G.player.pos.x, G.player.pos.z), on = n ? (n[2] > 1 ? .35 + .65 * u.night.value : u.night.value) + (hall ? .3 : 0) + (n[1].cave || n[1].tint ? 1.45 : 0) : 0; if (n && l.n !== n[1]) { l.n = n[1]; l.intensity = 0; l.position.set(n[1].x, (n[1].y ?? soil(n[1].x, n[1].z)) + (n[2] > 1 ? 1.4 : n[1].y == null ? 3.5 : 0), n[1].z); l.color.copy(G.law?.here === 'elf' && n[2] < 2 ? cool : warm); if (n[3]) l.color.set(n[3]).lerp(warm, .3) } l.intensity += (on * (n?.[2] > 1 ? 15 : 13) * (.93 + .07 * sin(G.time * 9 + i * 2) * sin(G.time * 5.3)) - l.intensity) * Math.min(1, dt * 5) })
    const rise = .52 + .26 * cos(G.day * TAU), az = -.9 + sin(G.day * TAU) * .5
    dir.set(sin(az) * cos(rise), sin(rise), cos(az) * cos(rise)); u.sunDir.value.copy(dir); G.sea.sunDir.value.copy(dir)
  }
}
