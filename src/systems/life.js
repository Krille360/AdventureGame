/**
 * Liv och död. Hjälten dör en gång. Folket likaså: den som dör ligger kvar,
 * platsen står tom några dagar och sedan kommer någon annan och tar över.
 */
import { G } from '../core/game.js'
import { s, save, level, rank } from '../core/state.js'
import { person, sexOf } from '../actors/humanoid.js'
import { Animator } from '../actors/animator.js'
import { Trail } from '../gfx/fx.js'
import { discard } from '../gfx/kit.js'
import { kinOf, crowd } from '../actors/townsfolk.js'
import { firstNames } from './opinions.js'
import { fallenHero, dropHero } from '../core/account.js'
import { height } from '../world/map.js'
import { library, learn, knows } from '../combat/book.js'
import { roll } from './gifts.js'
import { rng, round } from '../core/math.js'

// ---------- Stadsfolket ----------
const hash = t => { let h = 7; for (const c of t) h = (h * 31 + c.charCodeAt(0)) % 2147483647; return h || 1 }
export const ident = o => `${o.realm ?? 'empire'}|${o.name}|${round(o.x)}|${round(o.z)}`
const grave = o => s.graves?.[ident(o)]
/** Står platsen tom just nu? */
export const vacant = o => { const g = grave(o); return !!g && s.day < g.d }
const PRE = /^(King|Queen|Jarl|Baron|Count|Lord|Lady|Chieftain|Master|Professor|Captain|Madame|Sir|Herald|Steward|Chamberlain|Doorkeeper|Butler|Grandmother|Skipper|Old|Silent)\s/
/** Den som tar över efter en död. Samma syssla, nytt ansikte. */
export function heir(o) {
  const g = grave(o); if (!g) return o; const R = rng(hash(ident(o)) + g.n * 7919), l = o.look ?? {}, sex = R() < .5 ? 'f' : 'm', title = PRE.exec(o.name)?.[1], swap = { King: 'Queen', Queen: 'King', Baron: 'Baroness', Lord: 'Lady', Lady: 'Lord' }, keep = title && !['Old', 'Silent', 'Grandmother'].includes(title)
  const kin = l.orc ? kinOf.orc : l.elf ? kinOf.elf : l.beast ? kinOf.beast : kinOf.human, S = keep && ['King', 'Queen', 'Lady', 'Lord', 'Baron'].includes(title) ? (title === 'King' || title === 'Baron' || title === 'Lord' ? 'm' : 'f') : sex, names = firstNames[l.orc ? 'orc' : l.elf ? 'elf' : l.beast ? 'beast' : 'human'].filter((_, i) => i % 2 === (S === 'f' ? 1 : 0)); void swap
  const look = kin(R, { sex: S, outfit: l.outfit, coat: l.coat, trim: l.trim, apron: l.apron, cape: l.cape, crown: l.crown, weapon: l.weapon, wt: l.wt, at: l.at, helm: l.helm, shield: l.shield, shieldColor: l.shieldColor, plume: l.plume, hat: l.hat }), plain = !o.named && !o.keeper
  return { ...o, look, name: plain || o.role === 'guard' ? o.name : `${keep ? title + ' ' : ''}${R.pick(names)}`, was: o.name, soul: g.n }
}
/** Någon dör. role avgör hur snabbt platsen fylls. */
G.bury = t => { if (!t.o0) return; const k = ident(t.o0), n = (s.graves[k]?.n ?? 0) + 1, wait = t.role === 'guard' ? 1 : t.ruler || t.queen ? 3 : t.keeper || t.named ? 2 : 4; s.graves[k] = { d: s.day + wait, n }; const K = Object.keys(s.graves); if (K.length > 500) delete s.graves[K[0]]; if (t.keeper || t.named) G.hud.tell(`${t.name} is dead. ${t.keeper ? 'The counter will stand empty for a couple of days.' : 'Eldoria is quieter now.'}`); (s.deeds ??= {}).buried = (s.deeds.buried ?? 0) + 1; save() }
/** En by som härjats medan man var någon annanstans: några av dem som bodde där finns inte längre. */
G.mourn = (v, n) => { let k = 0; for (const r of crowd.list) { if (k >= n) break; if ((r.x - v.x) ** 2 + (r.z - v.z) ** 2 > 900 || r.e || !r.o || vacant(r.o) || r.o.named) continue; const id = ident(r.o); s.graves[id] = { d: s.day + 5, n: (s.graves[id]?.n ?? 0) + 1 }; k++ } save(); return k }
/** En efterträdare kliver in i den dödes ställe, i samma objekt. */
export function succeed(t) {
  const h = heir(t.o0); discard(t.rig); t.rig = person(h.look); t.look = h.look; t.name = h.name; t.was = h.was; t.soul = h.soul; t.mind = null; t.met = false; t.pos = t.rig.root.position; t.pos.set(t.home.x, height(t.home.x, t.home.z) + (t.up ?? 0), t.home.z); G.scene.add(t.rig.root); t.anim = new Animator(t.rig, t.stance ?? 'none'); if (t.role === 'guard') { t.trail?.remove(); t.trail = new Trail('#dfe6ea', 10) }
  t.dead = false; t.gone = false; t.hp = t.max; t.st = {}; t.state = 'calm'; t.deadT = 0; t.height = t.rig.height; if (t.walk) { t.at = t.walk; t.next = t.links[t.walk][0] } t.show(false)
}
/** Ny dag. */
G.dawn = () => { s.day++; for (const t of G.folk) if (t.dead && t.o0 && s.graves[ident(t.o0)] && !vacant(t.o0) && G.near(t.home) > 14) succeed(t); G.premises?.day?.(); G.guild?.day?.(); save() }

// ---------- Hjälten ----------
/** Kristallen: vad en ny hjälte har med sig från födseln. */
export function birth(p) { if (s.gifts) return false; s.gifts = roll(library[s.cls].filter(e => !knows(e))); for (const g of s.gifts) learn(library[s.cls].find(e => e.id === g.id)); G.refit(); void p; save(); return true }
/** Spelets hjälte är död. Sparfilen stryks och namnet ristas på stenen bakom gillet. */
export function bury(who, by) { const stone = { name: s.hero.name, cls: s.cls, level: level(), rank: rank(), by, day: s.day + 1, at: Date.now() }; try { fallenHero(who.user, stone); dropHero(who.user, who.hero) } catch { /* kunde inte sparas */ } return stone }
void sexOf
