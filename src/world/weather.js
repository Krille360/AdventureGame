/**
 * Vädret: vind som vandrar och kommer i byar, moln, regn, snö och åska. Allt som
 * bryr sig om vinden läser G.wind (meter per sekund, [x, z]) och G.weather.
 */
import * as T from 'three'
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { uniforms } from '../gfx/toon.js'
import { height, biome, hallAt, below, WATER } from './map.js'
import { sin, cos, random, range, damp, clamp, TAU, max } from '../core/math.js'

/** Varje väder: [vind, moln, regn, hur länge i sekunder, vad det kan bli sedan]. */
export const SKIES = {
  clear: { name: 'Clear', wind: 1.1, cloud: 0, rain: 0, t: [200, 420], next: { breezy: 5, cloudy: 4 } },
  breezy: { name: 'Windy', wind: 5.2, cloud: .18, rain: 0, t: [120, 260], next: { clear: 4, cloudy: 4 } },
  cloudy: { name: 'Overcast', wind: 2.6, cloud: .75, rain: 0, t: [70, 170], next: { rain: 6, clear: 3, breezy: 2 } },
  rain: { name: 'Rain', wind: 2.9, cloud: .95, rain: .6, t: [130, 280], next: { cloudy: 5, storm: 3, clear: 2 } },
  storm: { name: 'Storm', wind: 8.6, cloud: 1, rain: 1, t: [70, 150], next: { rain: 6, breezy: 2 } },
}
const W = G.weather = { kind: 'clear', wind: 1.1, cloud: 0, rain: 0, flash: 0, dir: .7, snow: false, inside: false }
G.wind = [.8, .5]
let left = 160, gustT = 0, gust = 1, gustTo = 1, bolt = 9, told = null
const local = P => below(P) ? 'cave' : P.y > 34 ? 'snow' : biome(P.x, P.z)
/** Byter väder. quiet = utan att någon säger något. */
export function turnTo(kind, secs, quiet) {
  W.kind = kind; left = secs ?? range(...SKIES[kind].t); s.sky = [kind, Math.round(left)]
  if (!quiet && G.hud && !W.inside && told !== kind) G.hud.tell({ clear: 'The sky clears.', breezy: 'The wind picks up. Hold on to your hat.', cloudy: 'Clouds roll in.', rain: W.snow ? 'It starts to snow.' : 'It starts to rain.', storm: W.snow ? 'A snowstorm sweeps in.' : 'A storm breaks. Find a roof.' }[kind]); told = kind
}
const choose = L => { let r = random() * Object.values(L).reduce((a, b) => a + b, 0); for (const k in L) if ((r -= L[k]) < 0) return k; return 'clear' }

// ---------- Regnet: streck runt kameran som ritas helt på grafikkortet ----------
let drops, flakes, rings, ringL
function build() {
  const N = 5200, P = [], E = [], box = [34, 20, 34]; for (let i = 0; i < N; i++) { const p = [random() * box[0], random() * box[1], random() * box[2]], q = random(); P.push(...p, ...p); E.push(0, q, 1, q) }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); g.setAttribute('e', new T.Float32BufferAttribute(E, 2))
  const u = { time: uniforms.time, fall: { value: new T.Vector3(0, -19, 0) }, off: { value: new T.Vector3() }, much: { value: 0 }, col: { value: new T.Color('#dfeaf4') } }
  const V = `attribute vec2 e; uniform vec3 fall,off; uniform float much; varying float a; const vec3 B=vec3(${box.map(v => v.toFixed(1)).join()});
    void main(){ vec3 p=mod(position+off-cameraPosition,B)-B*.5; `
  drops = new T.LineSegments(g, new T.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: u, vertexShader: V + `p-=fall*.046*e.x; a=step(e.y,much)*(e.x<.5?.06:.8)*smoothstep(15.,6.,length(p.xz)); gl_Position=projectionMatrix*viewMatrix*vec4(p+cameraPosition,1.); }`, fragmentShader: 'uniform vec3 col; varying float a; void main(){ if(a<.02) discard; gl_FragColor=vec4(col,a); }' })); drops.off = u.off
  const g2 = new T.BufferGeometry(); g2.setAttribute('position', new T.Float32BufferAttribute(P.filter((_, i) => i % 6 < 3), 3)); g2.setAttribute('e', new T.Float32BufferAttribute(E.filter((_, i) => i % 4 < 2), 2)); const u2 = { ...u, off: { value: new T.Vector3() } }
  flakes = new T.Points(g2, new T.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: u2, vertexShader: V + `p.x+=sin(position.y*3.+off.y*1.3)*.35; p.z+=cos(position.x*3.+off.y)*.35; a=step(e.y,much)*smoothstep(16.,8.,length(p.xz)); vec4 m=viewMatrix*vec4(p+cameraPosition,1.); gl_Position=projectionMatrix*m; gl_PointSize=(34.+30.*e.y)/max(1.,-m.z); }`, fragmentShader: 'varying float a; void main(){ float d=length(gl_PointCoord-.5); if(d>.5||a<.02) discard; gl_FragColor=vec4(.96,.98,1.,a*smoothstep(.5,.2,d)); }' })); flakes.off = u2.off
  rings = new T.InstancedMesh(new T.RingGeometry(.6, 1, 10).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#eef6fb', transparent: true, opacity: .42, depthWrite: false }), 110); ringL = Array.from({ length: 110 }, () => ({ t: random(), x: 0, y: -99, z: 0 }))
  for (const o of [drops, flakes, rings]) { o.frustumCulled = false; o.visible = false; o.renderOrder = 4; G.scene.add(o) }
}
const m = new T.Matrix4(), v0 = new T.Vector3(), one = new T.Vector3(), q0 = new T.Quaternion()

/** Ett steg. Körs innan figurerna, så att tyget får rätt vind. */
export function updateWeather(dt) {
  if (!drops) { build(); if (s.sky && SKIES[s.sky[0]]) turnTo(s.sky[0], s.sky[1], true) }
  const P = G.player.pos, B = local(P), K = SKIES[W.kind]; W.inside = !!hallAt(P.x, P.z) || B === 'cave'; W.snow = B === 'snow'
  if ((left -= dt) < 0) turnTo(choose(K.next)); if (s.sky) s.sky[1] = Math.round(left)
  const dry = B === 'savanna' ? .25 : 1, high = clamp((P.y - 10) / 40), night = G.night ?? 0; W.wind = damp(W.wind, K.wind * (1 + high * .7) * (B === 'coast' ? 1.3 : 1), .35, dt); W.cloud = damp(W.cloud, K.cloud * (B === 'savanna' ? .5 : 1), .16, dt); W.rain = damp(W.rain, K.rain * dry, .3, dt)
  // vinden vrider sig sakta och kommer i byar
  W.dir += dt * .02 * sin(G.time * .037 + 1); if ((gustT -= dt) < 0) { gustT = range(1.2, 5.5); gustTo = random() < .3 ? range(1.4, 2.1) : range(.45, 1.1) } gust = damp(gust, gustTo, 1.8, dt)
  const w = W.inside ? .12 : W.wind * gust; G.wind[0] = sin(W.dir) * w; G.wind[1] = cos(W.dir) * w; uniforms.wind.value = damp(uniforms.wind.value, .55 + w * .3, 2, dt); uniforms.gust.value.set(G.wind[0], G.wind[1]).multiplyScalar(.055)
  // åska
  W.flash = max(0, W.flash - dt * 3.2); if (W.kind === 'storm' && W.rain > .5 && !W.snow && (bolt -= dt) < 0) { bolt = range(6, 20); if (!W.inside) { W.flash = 1; setTimeout(() => { if (W.rain > .3) W.flash = max(W.flash, .8) }, 130) } const far = range(.4, 2.8); setTimeout(() => G.audio?.play('thunder', null, W.inside ? .35 : 1 / (.6 + far * .5)), far * 900) }
  // regn och snö
  const fall = W.snow ? -2.1 : -19, on = W.rain > .03 && !W.inside, D = W.snow ? flakes : drops; (W.snow ? drops : flakes).visible = false; D.visible = on; if (on) { const k = W.snow ? 1.1 : .75; D.off.x = (D.off.x + G.wind[0] * k * dt) % 3400; D.off.z = (D.off.z + G.wind[1] * k * dt) % 3400; D.off.y = (D.off.y + fall * dt) % 2000; drops.material.uniforms.fall.value.set(G.wind[0] * .75, fall, G.wind[1] * .75); drops.material.uniforms.much.value = flakes.material.uniforms.much.value = clamp(W.rain * 1.05); drops.material.uniforms.col.value.set('#e2ecf5').multiplyScalar(1 - night * .55) }
  rings.visible = on && !W.snow; if (rings.visible) { const n = Math.round(110 * W.rain); ringL.forEach((o, i) => { o.t += dt * 3.1; if (o.t > 1) { o.t = random() * .3; const a = random() * TAU, r = 1.5 + random() ** .6 * 13; o.x = P.x + sin(a) * r; o.z = P.z + cos(a) * r; const y = height(o.x, o.z); o.y = i < n && !hallAt(o.x, o.z) ? max(y, WATER) + .03 : -99; if (y < WATER && random() < .35) G.ripple?.(o.x, o.z, .06) } m.compose(v0.set(o.x, o.y, o.z), q0, one.setScalar(.02 + o.t * .1)); rings.setMatrixAt(i, m) }); rings.instanceMatrix.needsUpdate = true }
}
/** Hur vått och blåsigt det är för den som står här utan tak. */
export const exposure = p => W.inside || hallAt(p.x, p.z) || below(p) ? 0 : W.rain * (W.snow ? .28 : .36) + clamp((W.wind - 3) / 9) * .16
export const skyName = () => W.rain > .1 && W.snow ? W.kind === 'storm' ? 'Snowstorm' : 'Snow' : SKIES[W.kind].name
