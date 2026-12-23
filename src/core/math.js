export const { PI, sin, cos, hypot, abs, max, min, floor, sqrt, atan2, round, random } = Math
export const TAU = PI * 2
export const clamp = (n, a = 0, b = 1) => max(a, min(b, n))
export const lerp = (a, b, t) => a + (b - a) * t
export const smooth = t => ((t = clamp(t)), t * t * (3 - 2 * t))
/** Bildfrekvensoberoende utjämning mot ett mål. */
export const damp = (a, b, rate, dt) => a + (b - a) * (1 - Math.exp(-rate * dt))
export const angle = d => atan2(sin(d), cos(d))
export const turn = (from, to, step) => from + clamp(angle(to - from), -step, step)
export const dist = (a, b) => hypot(a.x - b.x, a.z - b.z)
export const heading = (from, to) => atan2(to.x - from.x, to.z - from.z)
export const nearest = (list, p) => {
  let best = null, d = Infinity
  for (const a of list) { const l = dist(a.pos ?? a, p); if (l < d) { d = l; best = a } }
  return best
}

/** Slumptal med frö, så att världen ser likadan ut varje gång. */
export function rng(seed) {
  seed = Math.abs(seed) % 2147483647 || 1 // ett negativt frö skulle ge tomma val
  const f = () => (seed = (seed * 16807) % 2147483647) / 2147483647
  f.pick = a => a[floor(f() * a.length)]
  f.range = (a, b) => a + f() * (b - a)
  return f
}
export const pick = a => a[floor(random() * a.length)]
export const range = (a, b) => a + random() * (b - a)

const hash = (x, y) => { const s = sin(x * 127.1 + y * 311.7) * 43758.5453; return s - floor(s) }
export function noise(x, y) {
  const i = floor(x), j = floor(y), u = smooth(x - i), v = smooth(y - j)
  return lerp(lerp(hash(i, j), hash(i + 1, j), u), lerp(hash(i, j + 1), hash(i + 1, j + 1), u), v)
}
