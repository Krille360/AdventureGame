/** Kontinentens form: kust, länder och gränser. Allt annat på kartan utgår härifrån. */
import { hypot, sin, cos, abs, min, noise } from '../core/math.js'

export const RADIUS = 1820, SIZE = 3770
/** Gränsen i öster, spetsen vid världens ände och linjen mellan alver och djurfolk. */
const EAST = 726, TIP = 1392, SPLIT = 190

export const realms = {
  empire: { id: 'empire', name: 'The Eldorian Empire', short: 'the Empire', capital: 'Lightholm', color: '#a93a3f', pale: '#e0a79a', at: [-560, 640], guard: 'City Guard', people: 'human' },
  elf: { id: 'elf', name: 'Elowyn', short: 'Elowyn', sub: 'Realm of the Elves', capital: 'Sylvanor', color: '#1f7f74', pale: '#8fd0bd', at: [1010, -760], guard: 'Moon Warden', people: 'elf' },
  beast: { id: 'beast', name: 'Rukhara', short: 'Rukhara', sub: 'Clans of the Beastfolk', capital: 'Thornfang', color: '#b9641f', pale: '#edbb7a', at: [1000, 960], guard: 'Clan Warrior', people: 'beast' },
  human: { id: 'human', name: 'Lastlight', short: 'Lastlight', sub: 'Kingdom at the Edge of the World', capital: 'Lastlight Keep', color: '#3a62a8', pale: '#a5bde4', at: [1590, -330], guard: 'Lantern Guard', people: 'human' },
}

const warp = (x, z) => [
  x + (noise(x * .0045 + 3, z * .0045) - .5) * 170 + (noise(x * .019 + 9, z * .019) - .5) * 38,
  z + (noise(x * .0045 + 40, z * .0045 + 7) - .5) * 170 + (noise(x * .019 + 50, z * .019) - .5) * 38,
]
export function realmAt(x, z) {
  if (x > 2600) return 'empire' // under jord gäller kejsarens lag
  if (x < 600) return 'empire'
  const [u, v] = warp(x, z); return u < EAST ? 'empire' : u > TIP ? 'human' : v < SPLIT ? 'elf' : 'beast'
}
/** Ungefärligt avstånd till närmaste landgräns. */
export function frontier(x, z) {
  if (x < 500) return 999
  const [u, v] = warp(x, z); return min(abs(u - EAST), u > EAST ? abs(u - TIP) : 999, u > EAST && u < TIP ? abs(v - SPLIT) : 999)
}
/** Avstånd in från kusten. Negativt är hav. Vikar och uddar bryter upp cirkeln. */
export const shore = (x, z) => RADIUS - 14 - hypot(x, z) - 104 * noise(x * .0034 + 70, z * .0034 + 11) - 26 * noise(x * .021, z * .021 + 5)

export function rolling(x, z) {
  let h = 2.6 + sin(x * .043) * 2.7 + cos(z * .05) * 2.9 + sin(x * .13 - z * .086) * 1.1 + sin((x + z) * .017 + 1) * 3.2
  h += (noise(x * .011 + 5, z * .011) - .42) * 13
  return h
}
