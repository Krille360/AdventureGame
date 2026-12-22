/** Mark, hav och himmel. */
import * as T from 'three'
import { G } from '../core/game.js'
import { height, road, camps, stops, peaks, street, inCity, RADIUS, SIZE, YARD, ARENA, WATER } from './map.js'
import { toon, uniforms } from '../gfx/toon.js'
import { hypot, noise, abs, clamp, smooth, sin, cos, TAU } from '../core/math.js'

const pal = Object.fromEntries(Object.entries({
  sand: '#e9d2a0', road: '#cda673', road2: '#b98f62', snow: '#e9eef2', rock: '#85838f', rock2: '#6d6a7c', ash: '#75677f', ash2: '#5a4e69',
  autumn: '#cf9a4c', autumn2: '#b97f3c', deep: '#5d9152', deep2: '#4a7c4b', mint: '#a3bf74', mint2: '#87ab68', grass: '#8fb95a', grass2: '#74a24d', mud: '#8d6f55', stone: '#c2b6a2', stone2: '#aea18e', yard: '#c9a877', yard2: '#b8956a',
}).map(([k, v]) => [k, new T.Color(v)]))
const out = new T.Color()

/** Markens färg i en punkt, även gräset hämtar sin ton härifrån. `paved` blir 1 på stenlagd mark. */
export let paved = 0
export function groundColor(x, z, h = height(x, z)) {
  paved = 0
  const r = hypot(x, z), n = noise(x * .11, z * .11), n2 = noise(x * .6 + 9, z * .6), wob = (n2 - .5) * 1.8, mix = (a, b) => out.copy(pal[n + (n2 - .5) * .3 > .52 ? a : b])
  if (r > RADIUS - 9 + wob * 2) return out.copy(pal.sand)
  if (inCity(x, z, 4)) {
    if (hypot(x - ARENA.x, z - ARENA.z) < ARENA.r || abs(x - YARD.x) < YARD.a && abs(z - YARD.z) < YARD.b) return out.copy(pal[n2 > .6 ? 'yard2' : 'yard'])
    const d = street(x, z) + wob * .25; if (d < 0 || z < -92 && abs(x) < 40) { paved = 1; return out.copy(pal[n2 + n * .5 > .85 ? 'stone2' : 'stone']) } if (d < 1.4) return out.copy(pal.road2); return mix('grass', 'grass2')
  }
  const d = road(x, z) + wob * .5
  if (d < 3) return out.copy(pal[d > 2.3 || n2 > .7 ? 'road2' : 'road'])
  for (const c of camps) if (hypot(x - c.x, z - c.z) < c.r - 2 + wob * 2) return out.copy(pal.mud).multiplyScalar(n2 > .55 ? 1.08 : .95)
  for (const [a, b] of stops) if (hypot(x - a, z - b) < 9 + wob * 2) return out.copy(pal.road2)
  if (h > 46 + wob * 3) return out.copy(pal.snow).multiplyScalar(n2 > .6 ? .94 : 1)
  if (hypot(x - peaks[3].x, z - peaks[3].z) < 66 + wob * 4) return mix('ash', 'ash2')
  if (h > 27 + wob * 3) return mix('rock', 'rock2')
  if (h < WATER + .7 + wob * .3) return out.copy(pal.sand).multiplyScalar(h < WATER ? .72 : .95)
  const bx = x + (noise(x * .02, z * .02) - .5) * 130 + wob * 3, bz = z + (noise(x * .02 + 40, z * .02) - .5) * 130 + wob * 3
  if (r > 220 && bx > 110 && bz > 130) return mix('autumn', 'autumn2')
  if (r > 200 && bx < -100) return mix('deep', 'deep2')
  if (bx > 90 && bz < -50) return mix('mint', 'mint2')
  return mix('grass', 'grass2')
}

/** Bakad markbild och höjdkarta, delas med kartan och vattnet. */
export const baked = { n: 1400, px: null, hn: 591, heights: null, tex: null }

export async function buildGround(say) {
  const N = baked.n, S = SIZE, px = baked.px = new Uint8Array(N * N * 4), hn = baked.hn, H = baked.heights = new Float32Array(hn * hn)
  for (let j = 0; j < hn; j++) for (let i = 0; i < hn; i++) H[j * hn + i] = height(i / (hn - 1) * S - S / 2, j / (hn - 1) * S - S / 2)
  const hAt = (i, j) => H[Math.min(hn - 1, Math.round((j + .5) / N * (hn - 1))) * hn + Math.min(hn - 1, Math.round((i + .5) / N * (hn - 1)))]
  for (let j = 0; j < N; j++) {
    if (j % 200 === 0) await say(`Inking the mountains… ${Math.round(j / N * 100)} %`)
    for (let i = 0; i < N; i++) {
      const x = (i + .5) / N * S - S / 2, z = (j + .5) / N * S - S / 2, k = (j * N + i) * 4
      if (hypot(x, z) > RADIUS + 14) { px[k] = 60; px[k + 1] = 110; px[k + 2] = 120; continue }
      const c = groundColor(x, z, hAt(i, j)), p = paved; c.convertLinearToSRGB()
      px[k] = clamp(c.r) * 255; px[k + 1] = clamp(c.g) * 255; px[k + 2] = clamp(c.b) * 255; px[k + 3] = p * 255
    }
  }
  const map = new T.DataTexture(px, N, N); map.colorSpace = T.SRGBColorSpace; map.magFilter = T.LinearFilter; map.minFilter = T.LinearMipmapLinearFilter; map.generateMipmaps = true; map.anisotropy = 4; map.needsUpdate = true
  const hf = new Uint16Array(hn * hn); for (let i = 0; i < hf.length; i++) hf[i] = T.DataUtils.toHalfFloat(H[i]); baked.tex = new T.DataTexture(hf, hn, hn, T.RedFormat, T.HalfFloatType); baked.tex.magFilter = baked.tex.minFilter = T.LinearFilter; baked.tex.needsUpdate = true

  const mat = toon({ map }, { ground: true }), base = mat.onBeforeCompile
  mat.onBeforeCompile = sh => {
    base(sh)
    // penseldrag: kanterna bryts upp och ytan får breda, matta stråk. Gatsten ritas i shadern.
    sh.fragmentShader = sh.fragmentShader.replace('#include <map_fragment>', `
      vec2 bw=vec2(pn(vW.xz*1.7),pn(vW.zx*1.7+31.))-.5;
      vec4 tx=texture2D(map,vMapUv+bw*1.5/${S}.); diffuseColor.rgb*=tx.rgb;
      float st=pn(vec2(vW.x*.55+vW.z*.35,vW.z*1.9-vW.x*.8));
      diffuseColor.rgb*=.965+.07*step(.56,st)-.05*step(.78,pn(vW.xz*.42+4.));
      if(tx.a>.5){ vec2 q=vW.xz*1.25+bw*.25; q.x+=.5*mod(floor(q.y),2.); vec2 id=floor(q), f=fract(q)-.5; float far=smoothstep(14.,46.,length(vViewPosition)); float e=max(abs(f.x),abs(f.y)); float r=ph(id); diffuseColor.rgb*=mix(.88+.2*r,1.,far); diffuseColor.rgb*=mix(1.-.34*smoothstep(.41,.46,e+.05*pn(vW.xz*8.)),.95,far); }`)
  }
  mat.customProgramCacheKey = () => 'ground'

  // Terrängen i rutor: grov på håll, fin nära. Fina rutor byggs när man närmar sig.
  const C = 10, L = S / C
  const tile = (ci, cj, seg) => {
    const n = seg + 1, x0 = ci * L - S / 2, z0 = cj * L - S / 2, st = L / seg, P = new Float32Array((n * n + n * 4) * 3), Nn = new Float32Array(P.length), U = new Float32Array((n * n + n * 4) * 2), I = [], hh = new Float32Array((n + 2) * (n + 2))
    for (let j = -1; j <= n; j++) for (let i = -1; i <= n; i++) hh[(j + 1) * (n + 2) + i + 1] = height(x0 + i * st, z0 + j * st)
    const at = (i, j) => hh[(j + 1) * (n + 2) + i + 1], put = (k, i, j, drop) => { const x = x0 + i * st, z = z0 + j * st, a = at(i - 1, j) - at(i + 1, j), b = at(i, j - 1) - at(i, j + 1), l = hypot(a, 2 * st, b); P.set([x, at(i, j) - drop, z], k * 3); Nn.set([a / l, 2 * st / l, b / l], k * 3); U.set([x / S + .5, z / S + .5], k * 2) }
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { put(j * n + i, i, j, 0); if (i && j) { const a = (j - 1) * n + i - 1, b = a + 1, c = a + n, d = c + 1; I.push(a, c, b, b, c, d) } }
    let k = n * n; for (const [f, g] of [[i => [i, 0], 0], [i => [i, n - 1], 1], [i => [0, i], 1], [i => [n - 1, i], 0]]) { for (let i = 0; i < n; i++) { const [a, b] = f(i); put(k + i, a, b, 3); if (i) { const [c, d] = f(i - 1), u = d * n + c, v = b * n + a, w = k + i - 1, y = k + i; g ? I.push(u, w, v, v, w, y) : I.push(u, v, w, v, y, w) } } k += n }
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(P, 3)); g.setAttribute('normal', new T.BufferAttribute(Nn, 3)); g.setAttribute('uv', new T.BufferAttribute(U, 2)); g.setIndex(I); const m = new T.Mesh(g, mat); m.receiveShadow = true; return m
  }
  const tiles = []; for (let j = 0; j < C; j++) for (let i = 0; i < C; i++) { const cx = (i + .5) * L - S / 2, cz = (j + .5) * L - S / 2; if (hypot(cx, cz) > RADIUS + L * .75) continue; const low = tile(i, j, 22); G.scene.add(low); tiles.push({ i, j, cx, cz, low }) }
  G.terrain = points => {
    let budget = G.time < .3 ? 99 : 1
    for (const t of tiles) { const d = Math.min(...points.map(p => Math.max(abs(t.cx - p.x), abs(t.cz - p.z)))), want = d < L * 1.15; if (want && !t.hi && budget-- > 0) { t.hi = tile(t.i, t.j, 78); G.scene.add(t.hi) } if (t.hi) { t.hi.visible = want; t.low.visible = !want; if (d > L * 3) { G.scene.remove(t.hi); t.hi.geometry.dispose(); t.hi = null } } }
  }

  const sea = new T.Mesh(new T.CircleGeometry(1300, 90).rotateX(-Math.PI / 2), new T.ShaderMaterial({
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
  sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); sun.shadow.normalBias = .09; sun.shadow.bias = -.0004; sun.shadow.radius = 2
  Object.assign(sun.shadow.camera, { left: -46, right: 46, top: 46, bottom: -46, near: 10, far: 260 })
  G.scene.add(hemi, sun, sun.target)
  G.sun = sun

  // Dygnet: morgon, dag, solnedgång och en ljus sommarnatt
  const keys = [
    [0, '#3f83bd', '#c5e0df', '#ffe2b0', '#fff2dc', 2.3, 1.75, '#c3dcdf', 0],
    [.45, '#4079b6', '#cfe0d6', '#ffdca4', '#ffedcf', 2.25, 1.7, '#c8dbd8', 0],
    [.62, '#51548f', '#efb18a', '#ffa066', '#ffc391', 2.0, 1.5, '#dba993', 0],
    [.75, '#27315f', '#7a6f9b', '#e78d7e', '#aab0ea', 1.0, 1.12, '#585a86', .9],
    [.88, '#2f4577', '#a58fae', '#ffb48f', '#d5c4ea', 1.3, 1.3, '#8d85a8', .5],
    [1, '#3f83bd', '#c5e0df', '#ffe2b0', '#fff2dc', 2.3, 1.75, '#c3dcdf', 0],
  ].map(k => k.map((v, i) => typeof v === 'string' ? new T.Color(v) : v))
  const dir = new T.Vector3()
  G.day = .08
  /** Skuggorna följer den som kameran tittar på, även i delad skärm. */
  G.lightFor = (P, cam) => { const s = 92 / 2048 * 8; sun.target.position.set(Math.round(P.x / s) * s, P.y, Math.round(P.z / s) * s); sun.position.copy(sun.target.position).addScaledVector(dir, 130); sun.target.updateMatrixWorld(); sky.position.copy(cam.position) }
  return dt => {
    G.day = (G.day + dt / 900) % 1
    let i = 0; while (keys[i + 1][0] < G.day) i++
    const a = keys[i], b = keys[i + 1], t = smooth((G.day - a[0]) / (b[0] - a[0])), u = mat.uniforms
    u.top.value.lerpColors(a[1], b[1], t); u.low.value.lerpColors(a[2], b[2], t); u.warm.value.lerpColors(a[3], b[3], t)
    sun.color.lerpColors(a[4], b[4], t); sun.intensity = a[5] + (b[5] - a[5]) * t; hemi.intensity = a[6] + (b[6] - a[6]) * t
    G.scene.fog.color.lerpColors(a[7], b[7], t); u.night.value = a[8] + (b[8] - a[8]) * t
    G.sea.sky.value.copy(u.low.value); G.sea.light.value = .45 + .55 * sun.intensity / 2.3; uniforms.dark.value = u.night.value; G.night = u.night.value
    const rise = .52 + .26 * cos(G.day * TAU), az = -.9 + sin(G.day * TAU) * .5
    dir.set(sin(az) * cos(rise), sin(rise), cos(az) * cos(rise)); u.sunDir.value.copy(dir); G.sea.sunDir.value.copy(dir)
  }
}
