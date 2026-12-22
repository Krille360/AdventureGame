/** Mark, hav och himmel. */
import * as T from 'three'
import { G } from '../core/game.js'
import { height, road, camps, stops } from './map.js'
import { toon, uniforms } from '../gfx/toon.js'
import { hypot, noise, abs, clamp, smooth, sin, cos, TAU } from '../core/math.js'

const pal = Object.fromEntries(Object.entries({
  sand: '#e9d2a0', road: '#cda673', road2: '#b98f62', snow: '#e9eef2', rock: '#85838f', rock2: '#6d6a7c', ash: '#75677f', ash2: '#5a4e69',
  autumn: '#cf9a4c', autumn2: '#b97f3c', deep: '#5d9152', deep2: '#4a7c4b', mint: '#a3bf74', mint2: '#87ab68', grass: '#8fb95a', grass2: '#74a24d', mud: '#8d6f55',
}).map(([k, v]) => [k, new T.Color(v)]))
const out = new T.Color()

/** Markens färg i en punkt, även gräset hämtar sin ton härifrån. */
export function groundColor(x, z, h = height(x, z)) {
  const r = hypot(x, z), n = noise(x * .11, z * .11), n2 = noise(x * .6 + 9, z * .6), wob = (n2 - .5) * 1.8, mix = (a, b) => out.copy(pal[n + (n2 - .5) * .3 > .52 ? a : b])
  if (r > 271 + wob * 2) return out.copy(pal.sand)
  const d = road(x, z) + wob * .5
  if (d < (abs(x) < 10 ? 3.6 : 2.4)) return out.copy(pal[d > (abs(x) < 10 ? 3 : 1.8) || n2 > .7 ? 'road2' : 'road'])
  for (const c of camps) if (hypot(x - c.x, z - c.z) < c.r - 2 + wob * 2) return out.copy(pal.mud).multiplyScalar(n2 > .55 ? 1.08 : .95)
  for (const [a, b] of stops) if (hypot(x - a, z - b) < 8 + wob * 2) return out.copy(pal.road2)
  if (h > 33 + wob * 3) return out.copy(pal.snow).multiplyScalar(n2 > .6 ? .94 : 1)
  if (hypot(x + 98, z + 58) < 43 + wob * 4) return mix('ash', 'ash2')
  if (h > 21 + wob * 3) return mix('rock', 'rock2')
  const bx = x + (noise(x * .035, z * .035) - .5) * 60 + wob * 3, bz = z + (noise(x * .035 + 40, z * .035) - .5) * 60 + wob * 3
  if (r > 130 && bx > 60 && bz > 65) return mix('autumn', 'autumn2')
  if (r > 120 && bx < -45) return mix('deep', 'deep2')
  if (bx > 44 && bz < -27) return mix('mint', 'mint2')
  return mix('grass', 'grass2')
}

export function buildGround() {
  // Vägar och ängar bakas till en textur, skarpare än färg per hörn
  const N = 900, S = 590, px = new Uint8Array(N * N * 4)
  for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
    const x = (i + .5) / N * S - S / 2, z = (j + .5) / N * S - S / 2, k = (j * N + i) * 4
    const c = groundColor(x, z); c.convertLinearToSRGB()
    px[k] = clamp(c.r) * 255; px[k + 1] = clamp(c.g) * 255; px[k + 2] = clamp(c.b) * 255; px[k + 3] = 255
  }
  const map = new T.DataTexture(px, N, N); map.colorSpace = T.SRGBColorSpace; map.magFilter = T.LinearFilter; map.minFilter = T.LinearMipmapLinearFilter; map.generateMipmaps = true; map.needsUpdate = true

  const geo = new T.PlaneGeometry(S, S, 380, 380); geo.rotateX(-Math.PI / 2)
  const p = geo.attributes.position, uv = geo.attributes.uv
  for (let i = 0; i < p.count; i++) { const x = p.getX(i), z = p.getZ(i); p.setY(i, height(x, z)); uv.setXY(i, x / S + .5, z / S + .5) }
  geo.computeVertexNormals()
  const mat = toon({ map }, { ground: true })
  const base = mat.onBeforeCompile
  mat.onBeforeCompile = sh => {
    base(sh)
    // penseldrag: kanterna bryts upp och ytan får breda, matta stråk
    sh.fragmentShader = sh.fragmentShader.replace('#include <map_fragment>', `
      vec2 bw=vec2(pn(vW.xz*1.7),pn(vW.zx*1.7+31.))-.5;
      diffuseColor*=texture2D(map,vMapUv+bw*1.5/${S}.);
      float st=pn(vec2(vW.x*.55+vW.z*.35,vW.z*1.9-vW.x*.8));
      diffuseColor.rgb*=.965+.07*step(.56,st)-.05*step(.78,pn(vW.xz*.42+4.));`)
  }
  mat.customProgramCacheKey = () => 'ground'
  const mesh = new T.Mesh(geo, mat); mesh.receiveShadow = true
  G.scene.add(mesh)

  const sea = new T.Mesh(new T.CircleGeometry(700, 90).rotateX(-Math.PI / 2), new T.ShaderMaterial({
    uniforms: { time: uniforms.time, fogColor: { value: G.scene.fog.color } },
    vertexShader: 'varying vec3 w; void main(){ w=(modelMatrix*vec4(position,1.)).xyz; gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); }',
    fragmentShader: `varying vec3 w; uniform float time; uniform vec3 fogColor;
      float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
      float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
      void main(){ float r=length(w.xz), a=n(w.xz*.12+time*.12), b=n(w.xz*vec2(.16,.5)-time*.2);
        vec3 c=mix(vec3(.10,.42,.53),vec3(.05,.27,.42),smoothstep(290.,360.,r+a*30.));
        c=mix(c,vec3(.24,.60,.63),step(.72,b)*.55);
        float shore=r-283.-a*3.2-sin(time*.7+a*9.)*1.1;
        c=mix(c,vec3(.86,.93,.9),step(abs(shore),.55)+step(abs(shore-4.2),.22));
        c=mix(c,fogColor,1.-exp(-pow(length(w-cameraPosition)*.0036,2.)));
        gl_FragColor=vec4(c,1.); }`,
  }))
  sea.position.y = -2.5; G.scene.add(sea)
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
  const sky = new T.Mesh(new T.SphereGeometry(900, 32, 20), mat); sky.frustumCulled = false; sky.renderOrder = -1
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
  return dt => {
    G.day = (G.day + dt / 900) % 1
    let i = 0; while (keys[i + 1][0] < G.day) i++
    const a = keys[i], b = keys[i + 1], t = smooth((G.day - a[0]) / (b[0] - a[0])), u = mat.uniforms
    u.top.value.lerpColors(a[1], b[1], t); u.low.value.lerpColors(a[2], b[2], t); u.warm.value.lerpColors(a[3], b[3], t)
    sun.color.lerpColors(a[4], b[4], t); sun.intensity = a[5] + (b[5] - a[5]) * t; hemi.intensity = a[6] + (b[6] - a[6]) * t
    G.scene.fog.color.lerpColors(a[7], b[7], t); u.night.value = a[8] + (b[8] - a[8]) * t
    const rise = .52 + .26 * cos(G.day * TAU), az = -.9 + sin(G.day * TAU) * .5
    dir.set(sin(az) * cos(rise), sin(rise), cos(az) * cos(rise)); u.sunDir.value.copy(dir)
    const P = G.player.pos, s = 92 / 2048 * 8
    sun.target.position.set(Math.round(P.x / s) * s, P.y, Math.round(P.z / s) * s); sun.position.copy(sun.target.position).addScaledVector(dir, 130)
    sky.position.copy(G.camera.position)
  }
}
