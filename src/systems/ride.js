/** Kalla på hästen, eller hoppa av. */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { hallAt } from '../world/map.js'
import { horseCoats, mountUp } from './party.js'

export function ride() {
  const p = G.player; if (p.mount) return p.dismount(); const h = horseCoats.find(c => c.id === s.horse)
  if (!h) return G.hud.tell('You have no horse. Fenna sells them at Hoof & Halter, by the east gate.'); if (hallAt(p.pos.x, p.pos.z)) return G.hud.tell(`${h.name} does not do indoors.`); if (p.calm < 2 || p.busy || !p.alive) return G.hud.tell(`${h.name} waits until the shouting stops.`); mountUp(p, h.coat)
}
