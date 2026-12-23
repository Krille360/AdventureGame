/** Följeslagare, namngivna personer, Sora (spelare två) och arenan. */
import { G } from '../core/game.js'
import { s, save, level } from '../core/state.js'
import { Fighter } from '../combat/fighter.js'
import { add, later, crowd, settle, settleAbroad, dress, kinOf } from '../actors/townsfolk.js'
import { quadruped } from '../actors/beasts.js'
import { height, stops, seats, realms, ARENA } from '../world/map.js'
import { spots } from '../world/town.js'
import { foes, inFight } from '../combat/combat.js'
import { duelist, verdict } from '../combat/brain.js'
import { recs, embody, updateRivals, settle as rate, simulate, wile, enroll } from './rivals.js'
import { YARD } from '../world/map.js'
import { steer, detour, clear } from '../actors/nav.js'
import { dist, heading, sin, cos, nearest, random, abs, angle, hypot, turn, rng, PI, pick } from '../core/math.js'

export const roster = [
  { name: 'Yuna', cls: 'hunter', role: 'Hunter', desc: 'Keeps her distance and never misses twice.', look: { hair: 'tail', hairColor: '#ecd2a4', soft: true, eyes: '#4c8a7a', kit: { coat: '#3f6270', cape: '#34525e', scarf: undefined } } },
  { name: 'Iris', cls: 'mage', role: 'Healer', desc: 'Mends the party and throws a little lightning when bored.', look: { hair: 'long', hairColor: '#b9b3d9', soft: true, eyes: '#8a62b0', kit: { coat: '#cfc3dd', trim: '#8b6fae', hat: false } } },
  { name: 'Bryn', cls: 'knight', role: 'Guardian', desc: 'Draws the enemy’s anger. You take a quarter less damage.', look: { hair: 'short', hairColor: '#b5553c', eyes: '#557a9c', kit: { helm: false, coat: '#3d5a52', cape: undefined, shieldColor: '#3d5a52' } } },
]
export const villagers = [], resting = [], keepers = [], stalled = []; G.horses = stalled
const kit = { hunter: { outfit: 'hunter', weapon: 'bow', sleeve: '#e6dcc8' }, mage: { outfit: 'mage', weapon: 'staff' }, knight: { outfit: 'knight', weapon: 'hammer', shield: 'tower' } }
const preview = r => { const { kit: k, ...l } = r.look; return { ...l, ...kit[r.cls], ...k } }

export function gather() {
  enroll()
  const g = spots.guild, at = p => ({ x: p.x, z: p.z, yaw: p.yaw }), keep = (shop, name, title, p, look, o = {}) => { const k = add({ name, title, shop, keeper: true, ...at(p), look: { hair: 'messy', hairColor: '#6b4538', outfit: 'plain', at: 1, ...look }, ...o }); keepers.push(k); return k }
  keep('reception', 'Elsie', 'Receptionist', { ...g.keeper, x: g.keeper.x, z: g.keeper.z, yaw: PI / 2 }, { hair: 'tail', hairColor: '#c98a5a', soft: true, eyes: '#5a8a5a', coat: '#7c2f38', outfit: 'own', top: 'vest', bottom: 'skater', legs: 'thigh', shoes: 'heels', accent: '#c99a45', show: 1, bust: .8, butt: .8, fine: true, glasses: true }, { job: 'write' })
  G.npcs.mira = add({ name: 'Mira', title: 'Deputy Guildmaster', named: true, ...at(g.mira), look: { hair: 'long', hairColor: '#b0403d', coat: '#3d6b52', outfit: 'own', top: 'vest', bottom: 'long', legs: 'stocking', shoes: 'heels', accent: '#c99a45', show: 1, bust: .95, hips: .7, butt: .9, glasses: true, elf: true, soft: true, eyes: '#a9683a' } })
  // gillesmästaren sitter en trappa upp, och nästan ingen har sett henne
  { const O = spots.office; G.npcs.master = add({ name: 'Isolde Ravenhart', title: 'Guildmaster, rank S', named: true, master: true, ...at(O.desk), look: { fine: true, sex: 'f', hair: 'flow', hairColor: '#dfe6ea', eyes: '#c0453f', skin: '#f6d8c4', outfit: 'regalia', show: 2, bust: 1.1, hips: .75, butt: 1, muscle: .4, coat: '#7c2f38', trim: '#d9a441', at: 5, scar: true, makeup: '#7c2f38', build: [1.02, 1.08] } }); add({ name: 'Bertil', title: 'Quartermaster', named: true, bertil: true, ...at(g.hand), job: 'wipe', look: { sex: 'm', hair: 'short', hairColor: '#8a8790', beard: 'long', muscle: .7, outfit: 'own', top: 'shirt', bottom: 'trousers', show: 1, coat: '#6b5a4a' } }) }
  G.npcs.leon = add({ name: 'Sir Leon', named: true, x: 5.4, z: -143, yaw: -.3, stance: 'sword', look: { hair: 'short', hairColor: '#e0bb5c', coat: '#e4dccb', outfit: 'swordsman', weapon: 'sword', cape: '#35507f' } })
  keep('tomes', 'Professor Quill', 'Magic Tomes', { ...spots.tomes.keeper, x: spots.tomes.keeper.x, z: spots.tomes.keeper.z, yaw: -PI / 2 }, { hairColor: '#b8b4b8', beard: true, coat: '#5b4a86', outfit: 'mage', eyes: '#6d5aa0' }, { job: 'write' })
  keep('potions', 'Juniper', 'Potions', { x: spots.potions.keeper.x, z: spots.potions.keeper.z, yaw: 0 }, { hair: 'long', hairColor: '#7fae58', soft: true, coat: '#6f8a4a', apron: '#e6dcc8', eyes: '#4d7a5a' }, { job: 'wipe' })
  keep('weapons', 'Hakon', 'Weapons', { x: spots.weapons.keeper.x, z: spots.weapons.keeper.z, yaw: 0 }, { hair: 'short', hairColor: '#8a4a30', beard: true, coat: '#6b4a42', apron: '#5a3f34' })
  add({ name: 'Smith’s Apprentice', named: true, x: spots.anvil.x, z: spots.anvil.z, yaw: spots.anvil.yaw, always: true, job: 'smith', onJob: () => { G.audio.play('anvil', spots.anvil.hit); G.fx.spark(spots.anvil.hit, '#ffd27a', { n: 9, speed: 5, size: .04 }) }, stance: 'hammer', look: { hair: 'messy', hairColor: '#3a2d33', outfit: 'plain', coat: '#7a5a42', apron: '#4a3830', weapon: 'hammer', wt: 0 } })
  keep('armour', 'Madame Plume', 'Armour', { x: spots.armour.keeper.x, z: spots.armour.keeper.z, yaw: PI }, { hair: 'long', hairColor: '#4d3b52', soft: true, coat: '#8f6f9a', outfit: 'guild', eyes: '#8a6a9a' }, { job: 'wipe' })
  keep('inn', 'Old Tam', 'Innkeeper', { x: spots.inn.keeper.x, z: spots.inn.keeper.z, yaw: PI }, { hair: 'short', hairColor: '#d8d2c8', beard: true, coat: '#a8643c', apron: '#efe6d2' }, { job: 'wipe' })
  keep('stable', 'Fenna', 'Horses', spots.stable, { hair: 'tail', hairColor: '#e0bb5c', soft: true, coat: '#6b7a4a', outfit: 'hunter' })
  keep('trainer', 'Captain Hild', 'Master-at-arms', spots.trainer, { hair: 'short', hairColor: '#a8a4aa', soft: true, coat: '#7c2f38', outfit: 'swordsman', weapon: 'sword', wt: 2, cape: '#3a3547', eyes: '#4f6a86' }, { stance: 'sword' })
  keep('arena', 'Magnus', 'Arena Master', spots.arenaKeeper, { hair: 'messy', hairColor: '#2a2434', beard: true, coat: '#c99a45', outfit: 'guild' })
  const V = [['Nell', '#7d3844', '#a95a48', 'guild'], ['Tova', '#d37039', '#3d6c60', 'hunter'], ['Gorm', '#4e3549', '#8a6f49', 'alchemist'], ['Aya', '#e2dcd2', '#55598a', 'mage'], ['Rin', '#4c8f89', '#4a7d76', 'guild'], ['Skipper Jo', '#8a8790', '#35507f', 'plain'], ['Fern', '#7fa356', '#5b7a4a', 'hunter'], ['Amberlyn', '#d9a441', '#8a4f47', 'guild']], R = rng(77)
  // de åtta gamla byarna har sina namngivna, de nya får en byäldste var
  const plainLook = Array.from({ length: 14 }, () => dress(R)), more = ['Osric', 'Hedda', 'Bram', 'Tilde', 'Ulf', 'Maren', 'Joss', 'Edda', 'Corwin', 'Sunniva', 'Pell', 'Greta', 'Anselm', 'Birgit', 'Tobias', 'Wenna', 'Falk', 'Ingrid', 'Olaf', 'Dagny'], abroadNames = { elf: ['Faelan', 'Ilmarin', 'Caelith', 'Nimue', 'Thalion'], beast: ['Old Brakk', 'Sesha', 'Grumm', 'Tikka'], human: ['Widow Crane', 'Barnaby Reef'] }
  stops.forEach((p, i) => {
    const [x, z] = p, id = p.realm, kin = kinOf[id]
    if (i < 8) { const [name, hairColor, coat, outfit] = V[i]; later({ name, named: true, x: x + 3.6, z: z + 3.4, yaw: 3.9, look: { hair: ['long', 'tail', 'messy', 'long', 'short', 'messy', 'tail', 'long'][i], hairColor, coat, outfit, soft: ![2, 5].includes(i), beard: i === 5, hat: false } }, [villagers]) }
    else later({ name: (id === 'empire' ? more : abroadNames[id]).shift() ?? 'Elder', title: `Elder of ${p.name}`, elder: id, realm: id, named: true, x: x + 3.6, z: z + 3.4, yaw: 3.9, look: kin(R, { outfit: 'guild' }) }, [villagers])
    for (let k = 0; k < 4; k++) later({ name: 'Villager', realm: id, x: x + R.range(-9, 9), z: z + R.range(-9, 9), yaw: R() * 6, look: id === 'empire' ? R.pick(plainLook) : kin(R), job: R.pick(['wipe', 'write', null]) })
  })
  abroad(R)
  roster.forEach((r, i) => resting.push(add({ name: r.name, named: true, i, ...at(g.rest[i]), stance: ['bow', 'staff', 'hammer'][i], look: preview(r) })))
  // publik, bänksittare och gäster
  spots.crowd.forEach((p, i) => add({ name: 'Spectator', x: p.x, z: p.z, yaw: p.yaw, up: p.up, sit: true, always: true, job: i % 2 ? 'cheer' : 'clapping', look: dress(R) })); spots.benches.forEach((p, i) => i % 2 && add({ name: 'Townsperson', x: p.x, z: p.z, yaw: p.yaw + PI, sit: true, always: true, job: 'sitchair', look: dress(R) }))
  spots.inn.seats.forEach((p, i) => add({ name: 'Guest', x: p.x, z: p.z, yaw: p.yaw, sit: true, always: true, job: i % 2 ? 'sitchair' : 'toast', look: dress(R) })); add({ name: 'Bard', named: true, ...at(spots.inn.bard), always: true, job: 'lute', onJob: () => G.audio.strum?.(spots.inn.bard), look: { ...dress(R), hair: 'long', hairColor: '#b0703d', coat: '#7a3f6a', soft: true } })
  spots.stalls.forEach((p, i) => keepers.push(add({ name: ['Fruit Seller', 'Potter', 'Fishmonger', 'Draper', 'Greengrocer'][i], title: ['Fruit and drink', 'Pots', 'Fish and rods', 'Cloth and umbrellas', 'Food and drink'][i], ...[0, 2, 3, 4].includes(i) ? { keeper: true, shop: ['greens', '', 'angler', 'draper', 'greens'][i] } : {}, x: p.x, z: p.z, yaw: p.yaw, job: 'wipe', look: dress(R, { apron: '#e6dcc8' }) })))
  spots.stalls4.forEach((p, i) => { const h = quadruped('Horse', horseCoats[i].coat); h.root.position.set(p.x, height(p.x, p.z), p.z); h.root.rotation.y = p.yaw; G.scene.add(h.root); stalled.push({ rig: h, i, t: random() * 5 }) })
  { // de utstötta: samma sorts kunder, helt andra leverantörer
    const H = spots.hollow, D = o => ({ demon: true, horns: .9, hornColor: '#2a1f28', skin: '#b9a2b8', eyes: '#ff8a3a', mark: '#ff8a4a', wings: 0, sex: 'f', fine: true, ...o }), O = (R_, o) => kinOf.orc(R_, { rough: false, fine: true, ...o }), who = (shop, name, title, at_, look, o = {}) => later({ name, title, shop, sign: { potions: 'The Crooked Kettle', weapons: 'Second-Hand Steel', armour: 'Patch & Prayer' }[shop], hollow: true, keeper: true, realm: 'empire', x: at_.x, z: at_.z, yaw: at_.yaw, look, ...o }, [keepers])
    who('potions', 'Sethra', 'Remedies', H.posts.potions, D({ hair: 'chignon', hairColor: '#dfe6ea', outfit: 'own', top: 'corset', bottom: 'long', legs: 'stocking', shoes: 'boots', coat: '#5b3a4a', accent: '#c99a45', show: 1, bust: .8, butt: .8, glasses: true }), { job: 'wipe' }); who('weapons', 'Gorrak One-Tusk', 'Weapons and tools', H.posts.weapons, O(R, { sex: 'm', hair: 'slick', coat: '#5a3f34', apron: '#4a3830', beard: true, muscle: 1 }), { job: 'wipe' })
    who('armour', 'Varka', 'Armour and umbrellas', H.posts.armour, O(R, { sex: 'f', hair: 'lowtwin', hairColor: '#8a4a30', outfit: 'own', top: 'vest', bottom: 'shorts', legs: 'thigh', shoes: 'boots', coat: '#4a4377', accent: '#c99a45', show: 1 }), { job: 'wipe' }); who('greens', 'Mugg', 'Stew, mostly', H.posts.greens, O(R, { sex: 'm', hair: 'bun', coat: '#6b7a4a', apron: '#e6dcc8', muscle: .7 }), { job: 'stir' })
    who('lessons', 'Azrik', 'Teaches anyone', H.posts.lessons, D({ sex: 'm', hair: 'halfup', hairColor: '#2a2434', skin: '#8a5a7a', muscle: .8, outfit: 'swordsman', weapon: 'sword', wt: 3, coat: '#3a2f4a', cape: '#1f1626', horns: 1.5, wings: .9, show: 1 }), { stance: 'sword' }); who('broker', 'Rook', 'Broker of odd jobs', H.posts.broker, D({ hair: 'layers', hairColor: '#7c2f38', skin: '#d8a0a0', eyes: '#ffd24a', outfit: 'own', top: 'jacket', bottom: 'leather', legs: 'thigh', shoes: 'long', coat: '#2f2a38', accent: '#7c2f38', show: 2, bust: .9, butt: .9, horns: .7 }), { job: 'write' })
    for (let i = 0; i < 5; i++) { const a = i * 1.26 + .5; later({ name: ['Exile', 'Deserter', 'Hedge Witch', 'Poacher', 'Drummer'][i], hollow: true, x: H.x + Math.sin(a) * 4.2, z: H.z + Math.cos(a) * 4.2, yaw: a + PI, job: [null, 'clapping', 'write', null, 'lute'][i], look: i % 2 ? O(R, { rough: i === 3 }) : i === 4 ? dress(R) : D({ sex: i ? 'f' : 'm', hair: i ? 'wavy' : 'short', hairColor: '#4a3a4a', skin: ['#a9b0d0', '#c96a5a'][i % 2], outfit: 'plain', coat: '#5b4a42' }) }) }
  }
  settle(); syncTeam()
}
/** Härskare, köpmän och mästare i de andra länderna. */
function abroad(R) {
  const E = kinOf.elf, B = kinOf.beast, H = dress, who = {
    elf: { ruler: ['Queen Aelith', 'Queen of Elowyn', E(R, { hair: 'long', hairColor: '#dfe6ea', coat: '#e6e2f0', cape: '#2f8f84', outfit: 'mage', hat: false, trim: '#d9a441', eyes: '#7a5ac0', soft: true, build: [1, 1.2] })],
      master: ['Master Erendil', 'Teaches elven arts', E(R, { hair: 'tail', hairColor: '#c9b6e0', coat: '#2f6f78', outfit: 'hunter', weapon: 'bow', wt: 4, at: 3, soft: false }), 'bow'],
      tomes: ['Lirael', E(R, { outfit: 'mage', hat: false, coat: '#5b4a9a' })], weapons: ['Saelis', E(R, { coat: '#2f6f78' })], potions: ['Moss', E(R, { coat: '#4d8a5a', apron: '#e6e2d8' })], armour: ['Ysmera', E(R, { coat: '#7a5a8a' })] },
    beast: { ruler: ['Chieftain Rhaka', 'Chieftain of Rukhara', B(R, { beast: 'lion', full: true, mane: '#7a3320', coat: '#7a2f24', cape: '#5b3a2a', outfit: 'swordsman', at: 4, trim: '#e6dcc4', build: [1.3, 1.26] })],
      master: ['Stormpaw', 'Teaches the clan ways', B(R, { beast: 'wolf', full: true, fur: '#dfe3e8', coat: '#3f4a6a', outfit: 'swordsman', weapon: 'sword', wt: 3, at: 3, build: [1.12, 1.12] }), 'sword'],
      tomes: ['Grandmother Owlear', B(R, { beast: 'hare', full: true, fur: '#cfc6ba', coat: '#3f6f7a' })], weapons: ['Gnash', B(R, { beast: 'bear', full: true, coat: '#6b4a42', apron: '#5a3f34' })], potions: ['Vix', B(R, { beast: 'fox', full: false, coat: '#8a5a7a' })], armour: ['Tuck', B(R, { beast: 'cat', full: true, coat: '#5f7a4c' })] },
    human: { ruler: ['King Osbert the Small', 'King of Lastlight', H(R, { hair: 'messy', hairColor: '#d8d2c8', beard: true, coat: '#3a62a8', cape: '#7c2f38', outfit: 'guild', trim: '#d9a441', build: [.92, .84] })],
      tomes: ['Pernilla', H(R, { coat: '#5b4a86', glasses: true })], weapons: ['One-Eyed Sten', H(R, { beard: true, coat: '#5a4a42', apron: '#4a3830' })], potions: ['Briny Maud', H(R, { hairColor: '#8a8790', soft: true, coat: '#4a8a7a' })], armour: ['Nils', H(R, { coat: '#5b6577' })] },
  }
  for (const id in who) {
    const S = spots.abroad[id], W = who[id], P = p => ({ x: p.x, z: p.z, yaw: p.yaw })
    later({ name: W.ruler[0], title: W.ruler[1], ruler: id, realm: id, named: true, always: true, job: 'sitchair', ...P(spots.courts[id].ruler), look: W.ruler[2] }, [villagers])
    if (W.master) later({ name: W.master[0], title: W.master[1], shop: 'master', keeper: true, realm: id, ...P(S.master), look: W.master[2], stance: W.master[3] }, [keepers])
    for (const shop of ['tomes', 'weapons', 'potions', 'armour']) later({ name: W[shop][0], title: { tomes: 'Magic Tomes', weapons: 'Weapons', potions: 'Potions', armour: 'Armour' }[shop], shop, keeper: true, realm: id, ...P(S.keep[shop]), look: W[shop][1], job: 'wipe' }, [keepers])
  }
  // kungaparet i Lightholm och borgherrarna i de fria städerna
  const P = p => ({ x: p.x, z: p.z, yaw: p.yaw }), C = spots.courts, lord = (id, name, title, look) => later({ name, title, ruler: id, realm: seats.find(c => c.id === id)?.realm ?? 'empire', named: true, always: true, job: 'sitchair', ...P(C[id].ruler), look }, [villagers])
  lord('empire', 'King Aldric', 'King of Eldoria', H(R, { hair: 'long', hairColor: '#d8d2c8', beard: true, coat: '#7c2f38', cape: '#7c2f38', outfit: 'guild', trim: '#ffcf4a', crown: true, eyes: '#4f6a86', build: [1.08, 1.06] })); later({ name: 'Queen Maribel', title: 'Queen of Eldoria', named: true, always: true, job: 'sitchair', queen: true, ...P(C.empire.queen), look: H(R, { hair: 'long', hairColor: '#b0703d', soft: true, coat: '#35507f', cape: '#35507f', outfit: 'mage', hat: false, trim: '#ffcf4a', crown: true, eyes: '#5a8a5a' }) }, [villagers])
  later({ name: 'Court Musician', named: true, always: true, job: 'lute', onJob: () => G.audio.strum?.(C.empire.bard), ...P(C.empire.bard), look: H(R, { hair: 'tail', hairColor: '#8a4a30', coat: '#7a3f6a', soft: true }) })
  lord('wintermere', 'Jarl Sigrun', 'Jarl of Wintermere', H(R, { hair: 'tail', hairColor: '#e6dfd0', soft: true, coat: '#35507f', cape: '#8f939c', outfit: 'swordsman', at: 3, trim: '#cfd6da', build: [1.04, 1.04] })); lord('goosegate', 'Baron Humphrey', 'Baron of Goosegate', H(R, { hair: 'short', hairColor: '#8a4a30', beard: true, coat: '#c08a3a', cape: '#7a5a3d', outfit: 'guild', build: [1.16, .98] })); lord('barley-cross', 'Lady Rosamund', 'Lady of Barley Cross', H(R, { hair: 'long', hairColor: '#e0bb5c', soft: true, coat: '#a93a3f', outfit: 'mage', hat: false, trim: '#e8d49a' })); lord('whitby-hollow', 'Count Valerian', 'Count of Whitby Hollow', H(R, { skin: '#eadfe0', hair: 'long', hairColor: '#2a2434', coat: '#2f3a34', cape: '#4d1f2a', outfit: 'guild', eyes: '#c0453f', build: [.98, 1.06] })); lord('lunareth', 'Lord Thalorien', 'Keeper of the Tides', E(R, { hair: 'long', hairColor: '#a8c8e0', coat: '#5b4a9a', cape: '#3f7f9a', outfit: 'guild', build: [1, 1.14] }))
  const aides = { empire: 'Chamberlain Aldous', elf: 'Herald Ielenna', beast: 'Doorkeeper Mogga', human: 'Old Gregor', wintermere: 'Steward Ivar', goosegate: 'Butler Finch', 'barley-cross': 'Steward Maud', 'whitby-hollow': 'Silent Edgar', lunareth: 'Herald Saria' }
  for (const id in C) { const realm = seats.find(c => c.id === id)?.realm ?? 'empire'; later({ name: aides[id], title: `Steward of ${C[id].name}`, shop: 'steward', court: id, keeper: true, realm, ...P(C[id].steward), look: kinOf[realm](R, { outfit: 'guild', coat: '#3a3547', trim: '#d9a441', at: 1 }) }, [keepers]) }
  const folk = { wintermere: ['Eirik', 'Solveig', 'Torsten', 'Ragna'], goosegate: ['Wilfred', 'Hazel', 'Barnabas', 'Poppy'], 'barley-cross': ['Aldwin', 'Clover', 'Mungo', 'Beatrix'], 'whitby-hollow': ['Mordecai', 'Lenore', 'Silas', 'Agatha'], lunareth: ['Corwyn', 'Nereia', 'Elwing', 'Saelthas'] }
  for (const c of seats) if (!c.capital) ['weapons', 'potions', 'armour', 'tomes'].forEach((shop, i) => later({ name: folk[c.id][i], title: { tomes: 'Magic Tomes', weapons: 'Weapons', potions: 'Potions', armour: 'Armour' }[shop], shop, sign: spots.abroad[c.id].shops[i], keeper: true, realm: c.realm, ...P(spots.abroad[c.id].keep[shop]), look: kinOf[c.realm](R, { apron: i < 2 ? '#e6dcc8' : undefined }), job: 'wipe' }, [keepers]))
  settleAbroad(realms)
}
export const horseCoats = [{ id: 'bay', name: 'Biscuit', coat: '#8a5234', price: 450, desc: 'Steady. Afraid of nothing except ducks.' }, { id: 'grey', name: 'Thunder', coat: '#9a9aa4', price: 900, desc: 'Fast, and knows it.' }, { id: 'black', name: 'Midnight', coat: '#3a3540', price: 1600, desc: 'Looks excellent on a hill.' }, { id: 'white', name: 'Duchess', coat: '#e6dfd0', price: 2400, desc: 'Will not walk through mud. Do not ask her.' }]

export function syncTeam() {
  for (const f of [...G.fighters]) if (f.mate != null && !s.team.includes(f.mate)) drop(f)
  for (const i of s.team) if (!G.fighters.some(f => f.mate === i)) { const r = roster[i], n = resting[i], f = new Fighter({ name: r.name, cls: r.cls, look: r.look, ai: true, max: 130 }); f.mate = i; const near = dist(n.pos, G.player.pos) < 30; near ? f.place(n.pos.x, n.pos.z) : f.place(G.player.pos.x + 1.5, G.player.pos.z + 1.5); G.fighters.push(f) }
  resting.forEach(n => { n.away = s.team.includes(n.i) })
}
G.dropFighter = f => drop(f)
function drop(f) { f.dismount(); G.scene.remove(f.rig.root); f.trail.remove(); const i = G.fighters.indexOf(f); if (i >= 0) G.fighters.splice(i, 1) }
/** Följeslagaren går hem. grudge = måste blidkas innan den följer med igen. */
export function sendHome(f, grudge) { s.team = s.team.filter(i => i !== f.mate); if (grudge) (s.grudge ??= {})[f.mate] = true; drop(f); syncTeam(); save() }

const step = .4, tap = (f, k) => { f.press(k); f.release(k) }
/** Den som anfaller en vän först, sedan den som nästan är död, sedan den närmaste. */
function choose(f, L) { let b = null, k = 1e9; for (const a of L) { const v = dist(a.pos, f.pos) - (a.focus === G.player && !a.tauntBy ? 4 : 0) - (1 - a.hp / a.max) * 6 - (a.marked > 0 ? 5 : 0) - (f.clsId === 'mage' && a.def?.keep ? 3 : 0); if (v < k) { k = v; b = a } } return b }
/** Kliver ur ringar på marken innan de smäller. */
function hazard(f) { for (const h of G.hazards) if (h.until > G.time && dist(h, f.pos) < h.r + .9) return h; return null }
function think(f, dt) {
  if (f.rogue?.pos && (f.duel != null || f.bout)) return f.rogue.alive === false ? null : f.immune > .6 && !f.bout ? null : duelist(f, f.rogue, dt, { skill: f.skill ?? .8 })
  const own = f.rival && !f.rogue, P = own ? f.guide : G.player, slot = own ? 0 : s.team.indexOf(f.mate), enemy = f.rogue; let foe
  if (enemy) { foe = enemy.alive ? enemy : null; if (!foe || dist(f.pos, foe.pos) > 60) f.done = true }
  else if (own) { if (f.life < f.max * .3) f.shy = G.time + 14; foe = f.shy > G.time ? null : f.foe && !f.foe.dead && f.foe.active && dist(f.foe.pos, f.pos) < 26 ? f.foe : (f.foe = choose(f, G.enemies.filter(a => !a.dead && a.active && !a.dragon && !a.boss && dist(a.pos, f.pos) < (f.follow > G.time ? 22 : a.state === 'fight' ? 18 : 14)))); if (f.foe?.dead) f.foe = null }
  else foe = f.foe && !f.foe.dead && f.foe.active && dist(f.foe.pos, P.pos) < 28 && !(f.foe.friendly?.(f)) ? f.foe : (f.foe = choose(f, foes(f).filter(a => a.kind !== 'fighter' && (a.state === 'fight' && dist(a.pos, P.pos) < 24 || a === P.aim.target && P.calm < 3) && a.role !== 'guard')))
  const d = dist(f.pos, P.pos); let tx = P.pos.x - sin(P.yaw + (slot ? .7 : -.7)) * 2.8, tz = P.pos.z - cos(P.yaw + (slot ? .7 : -.7)) * 2.8, stop = .9
  // ingen teleportering: de springer ikapp, rider när du rider, och går hem om de tappar bort dig
  f.hurry = !foe && d > (own ? 60 : 7); if (f.mate != null && !enemy) { if (P.mount && d > 5 && !f.mount && !foe && f.alive) mountUp(f, horseCoats[0].coat); else if (f.mount && (!P.mount && d < 7 || foe)) f.dismount(); f.lost = d > 150 ? (f.lost ?? 0) + dt : 0; if (f.lost > 30) { G.hud.tell(`${f.name} lost track of you and went back to the Guild.`); sendHome(f); return null } }
  if (foe) {
    const y = heading(f.pos, foe.pos), l = dist(f.pos, foe.pos) - foe.r, melee = f.clsId === 'knight' || f.clsId === 'swordsman'; f.aim.yaw = y; f.aim.target = foe; f.aim.point.copy(foe.pos); f.wish = null
    if (melee) { tx = foe.pos.x; tz = foe.pos.z; stop = foe.r + 1.5 } else { const keep = foe.dragon ? 17 : 9; if (l < keep * .55) { tx = f.pos.x - sin(y) * 4; tz = f.pos.z - cos(y) * 4 } else if (l < keep * 1.5) { tx = f.pos.x + cos(y) * (slot ? 1 : -1) * 2; tz = f.pos.z - sin(y) * (slot ? 1 : -1) * 2; stop = random() < .5 ? 3 : .5 } else { tx = foe.pos.x; tz = foe.pos.z } }
    if (foe.dragon && abs(angle(heading(foe.pos, f.pos) - foe.yaw)) < .5 && !melee) { tx = f.pos.x + cos(y) * 6; tz = f.pos.z - sin(y) * 6; stop = .1 }
    f.brain = (f.brain ?? 0) - dt * (own ? 1.3 : 1)
    if (f.brain <= 0) {
      f.brain = step; const cd = k => f.slots[k] && (f.cd[k] ?? 0) <= 0 && f.res >= (f.slots[k].cost ?? 0), wind = foe.action && foe.action.t < .25 || foe.atk && foe.atk.t > (foe.atk.hit ?? 1) - .3
      if (wind && l < 4 && random() < .4 && !f.busy) { f.wish = { x: cos(y) * (random() < .5 ? 1 : -1), z: -sin(y) }; f.clsId === 'swordsman' && random() < .5 ? tap(f, 'rmb') : tap(f, 'dodge') }
      else if (f.clsId === 'hunter' && l < 28) { if (f.held.draw != null) f.release('lmb'); else if (cd('c') && foe.max > 500) tap(f, 'c'); else if (cd('rmb') && random() < .3) tap(f, 'rmb'); else if (cd('q') && random() < .1) tap(f, 'q'); else { f.press('lmb'); f.brain = .8 } }
      else if (f.clsId === 'mage' && l < 22) { const hurt = !enemy && G.fighters.filter(q => q.alive && q.heal && !q.rogue && q.life < q.max * .72 && dist(q.pos, f.pos) < 24).sort((a, b) => a.life / a.max - b.life / b.max)[0]; if (hurt && (f.mend ?? 0) < G.time) { f.mend = G.time + 5.5; f.act('raise', { lock: .6, speed: 1.4, at: { .42: () => { hurt.heal(hurt.max * .2); G.audio.play('heal', hurt.pos); G.fx.rune(hurt.pos, 1.6, '#a6d98f', 1); for (let i = 0; i < 6; i++) G.fx.icon({ x: hurt.pos.x, y: hurt.pos.y + 1, z: hurt.pos.z }, 'cross', '#a6d98f', { size: .4, spread: .7, life: .9 }) } } }) } else if (cd('z') && l < 5) tap(f, 'z'); else if (cd('x') && enemy && random() < .3) tap(f, 'x'); else if (cd('rmb') && random() < .4) tap(f, 'rmb'); else tap(f, 'lmb'); f.brain = .7 }
      else if (f.clsId === 'alchemist' && l < 22) { if (random() < .3) tap(f, 'rmb'); else if (f.life < f.max * .5 && cd('z')) tap(f, 'z'); else if (cd('q') && random() < .2) tap(f, 'q'); else tap(f, 'lmb'); f.brain = .75 }
      else if (f.clsId === 'swordsman') { if (l < 3) { const k = random(); if (k < .2 && cd('x')) tap(f, 'x'); else if (k < .3 && cd('q')) tap(f, 'q'); else tap(f, 'lmb') } else if (cd('z') && l < 10) tap(f, 'z') }
      else if (f.clsId === 'knight') { const group = foes(f).filter(a => dist(a.pos, f.pos) < 14).length; if (cd('c') && (group > 2 || foe.boss)) tap(f, 'c'); else if (l < 3) { if (cd('x') && (group > 2 || enemy && random() < .3)) tap(f, 'x'); else tap(f, 'lmb') } else if (cd('z') && l < 9 && l > 4) tap(f, 'z'); if (wind && random() < .6) f.held.rmb = 0; else delete f.held.rmb }
    }
  } else { f.aim.target = null; delete f.held.rmb; if (f.held.draw != null) { delete f.held.draw; delete f.held.lmb; f.anim.stop() } if (f.anger > 0) f.anger = Math.max(0, f.anger - dt * .01) }
  // en flaska när det blir knapert
  if (!enemy && f.life < f.max * .35 && !f.busy && (f.sip ?? 0) < G.time) { f.sip = G.time + 26; f.act('eat', { face: null, walk: .6, lock: .5, speed: 1.6, at: { .5: () => { f.heal(f.max * .35); G.audio.play('bubble', f.pos) } } }) }
  const h = !enemy && f.clsId !== 'knight' && hazard(f); if (h) { const y = dist(h, f.pos) < .3 ? f.yaw + PI : heading(h, f.pos); f.wish = { x: sin(y), z: cos(y) }; if (h.until - G.time < .45 && !f.busy && (f.cd.dodge ?? 0) <= 0) tap(f, 'dodge'); return f.wish }
  // runt hörn och genom portar i stället för rakt in i väggen
  if (hypot(tx - f.pos.x, tz - f.pos.z) > 2.5) { const go = f.aimFor = Object.assign(f.aimFor ?? {}, { x: tx, z: tz }), y = steer(f, go, dt); if (detour(f) || f.nav.goal !== go) return { x: sin(y), z: cos(y) } }
  if (foe && f.held.draw == null && ['hunter', 'mage', 'alchemist'].includes(f.clsId) && !clear(f.pos, foe.pos, true)) { const y = steer(f, foe.pos, dt); return { x: sin(y), z: cos(y) } }
  const dx = tx - f.pos.x, dz = tz - f.pos.z, l = hypot(dx, dz); return l > stop ? { x: dx / l * Math.min(1, l / 2.5), z: dz / l * Math.min(1, l / 2.5) } : null
}

// ---------- Hästar ----------
export function mountUp(f, coat) { if (f.mount || !f.alive || f.busy || f.air) return; f.mount = quadruped('Horse', coat); G.scene.add(f.mount.root); f.guard = 0; f.held = {}; G.audio.play('neigh', f.pos); G.fx.puff(f.pos, '#cbb99c', { n: 12, size: .45, speed: 2 }) }

// ---------- Sora: piltangenter, K hugg, L och O förmågor, U stort anfall, I undvik ----------
export function toggleBuddy(cls) {
  if (G.buddy) { drop(G.buddy); G.buddy = null; return }
  const b = G.buddy = new Fighter({ name: 'Sora', cls, look: { hair: 'messy', hairColor: '#8fb9c8', eyes: '#a9683a', kit: cls === 'knight' ? {} : { coat: '#8a3f38', cape: cls === 'mage' || cls === 'alchemist' ? undefined : '#6d3430', scarf: '#d9a441' } } }); b.camYaw = G.input.yaw; b.place(G.player.pos.x + 1.5, G.player.pos.z); G.fighters.push(b)
}
function buddyMove(b, dt) {
  const K = G.input.keys, x = K.has('ArrowRight') - K.has('ArrowLeft'), z = K.has('ArrowDown') - K.has('ArrowUp'), y = G.split ? b.camYaw : (b.camYaw = G.input.yaw), l = hypot(x, z) || 1
  if (G.split && x) b.camYaw = turn(b.camYaw, b.camYaw - x, dt * 1.6)
  let foe = nearest(foes(b).filter(a => dist(a.pos, b.pos) < 22 && a.state !== 'sleep'), b.pos); const kai = G.player; if (!foe && s.pvp && dist(kai.pos, b.pos) < 16 && abs(angle(heading(b.pos, kai.pos) - b.yaw)) < .6 && !inFight(b)) foe = kai
  b.aim.target = foe; b.aim.yaw = foe ? heading(b.pos, foe.pos) : b.yaw; b.aim.point.set(b.pos.x + sin(b.aim.yaw) * 10, 0, b.pos.z + cos(b.aim.yaw) * 10); b.aim.point.y = height(b.aim.point.x, b.aim.point.z) + 1
  b.wish = x || z ? { x: (x * cos(y) + z * sin(y)) / l, z: (z * cos(y) - x * sin(y)) / l } : null; return b.wish
}

// ---------- Arenan ----------
export const champions = [
  { name: 'Pip the Persistent', cls: 'swordsman', lv: 2, prize: 80, line: '“This is my ninth try. I have a good feeling!”', look: { hair: 'messy', hairColor: '#c98a5a' } },
  { name: 'Odette the Kettle', cls: 'knight', lv: 6, prize: 220, line: '“I cook in this helmet.”', look: { hair: 'short', hairColor: '#8a8790' } },
  { name: 'Silent Wren', cls: 'hunter', lv: 10, prize: 520, line: '“…”', look: { hair: 'tail', hairColor: '#4d3b52', soft: true, kit: { coat: '#4a3d52', cape: '#2f2a3d', scarf: undefined } } },
  { name: 'Doctor Verdigris', cls: 'alchemist', lv: 15, prize: 1100, line: '“Please sign this waiver. And this one.”', look: { hair: 'long', hairColor: '#7fae58', kit: { coat: '#3f6a5a', scarf: undefined } } },
  { name: 'Seraphine', cls: 'mage', lv: 21, prize: 2300, line: '“I shall try to leave the hat intact.”', look: { hair: 'long', hairColor: '#e6dfd0', soft: true, eyes: '#c0453f', kit: { coat: '#7c2f38', trim: '#d9a441' } } },
  { name: 'The Undefeated', cls: 'swordsman', lv: 29, prize: 6000, line: '“Rank zero. At last, someone interesting.”', look: { hair: 'long', hairColor: '#2a2434', eyes: '#d9a441', kit: { coat: '#2f2a3d', cape: '#2f2a3d', scarf: undefined, wt: 4, at: 4 } } },
]
export function duel(i) {
  const c = champions[i], f = new Fighter({ name: c.name, cls: c.cls, look: c.look, ai: true, max: 100 }); Object.defineProperty(f, 'max', { get: () => Math.round((170 + c.lv * 62) * f.cls.hp) }); Object.defineProperty(f, 'power', { get: () => .7 + c.lv * .11 }); f.life = f.max; f.boss = true; f.rank = ['F', 'D', 'C', 'B', 'A', 'S'][i]; f.duel = i; f.rogue = G.player; f.skill = [.5, .62, .74, .82, .9, .97][i]
  f.place(ARENA.x, ARENA.z + 9); f.immune = 2.5; f.yaw = PI; G.player.place(ARENA.x, ARENA.z - 6); G.input.yaw = PI; G.input.pitch = .16; G.player.heal(G.player.max); G.fighters.push(f); G.duel = f; G.hud.shout(c.name, c.line); G.audio.play('horn', f.pos, .8); G.audio.crowd?.(1)
}
function judge() {
  const B = G.bout; if (B) { B.t += 1 / 60; if (B.over) return; const [a, b] = B.two, low = q => !q.alive || q.life < q.max * (B.floor ?? 0), ring = B.at ?? ARENA, away = [a, b].find(q => !q.ai && dist(q.pos, ring) > (ring.r ?? 15) + 9), lost = low(a) ? a : low(b) ? b : away; if (lost) { B.over = true; B.end(lost === a ? b : a, lost, !!away && !low(lost)) } return }
  const f = G.duel; if (!f) return; const p = G.player, out = dist(p.pos, ARENA) > ARENA.r + 5
  if (!f.alive) { G.duel = null; const c = champions[f.duel], first = s.arena <= f.duel; if (first) s.arena = f.duel + 1; const gold = first ? c.prize : Math.round(c.prize * .3); s.gold += gold; G.earn(Math.round(c.prize * (first ? .8 : .3))); G.audio.play('quest'); G.audio.crowd?.(2); G.hud.shout('Magnus', `“${pick(['What a fight!', 'The crowd goes wild!', 'Somebody fetch a broom!'])}”`); G.hud.tell(`${c.name} is beaten. ${gold} gold${first ? ' and a place on the wall of champions' : ''}.`); f.leave = 3.5; save() }
  else if (!p.alive || out) { G.duel = null; f.leave = .1; p.mercy = !p.alive; G.hud.lost(); G.hud.tell(out ? 'You left the ring. The duel is over.' : `${f.name} wins. No shame, and no fee.`) }
}

/** En match mellan två kämpar. floor = hur lite liv som räknas som förlust. */
function bout(a, b, { at = ARENA, floor = 0, end }) {
  for (const [f, z, o] of [[a, 7, b], [b, -7, a]]) { f.dismount?.(); f.place(at.x, at.z + z * (at.r ?? 15) / 15); f.immune = 1.6; f.yaw = heading(f.pos, at); f.life = f.max; f.res = f.cls.res.start ?? f.pool; f.cd = {}; f.burn = f.sick = f.slow = 0; f.bout = true; f.score = 0; f.mind = null; if (f !== G.player && f !== G.buddy || b !== G.player && a !== G.player) f.rogue = o }
  if (a === G.player || b === G.player) { G.input.yaw = heading(at, G.player.pos); G.input.pitch = .16 } G.bout = { two: [a, b], floor, at, t: 0, end(w, l, out) { for (const f of [a, b]) if (f !== G.player && f !== G.buddy) verdict(f, f === a ? b : a, f === w); for (const f of [a, b]) { f.bout = false; f.rogue = null; f.held = {}; f.guard = 0; f.mind = null; f.spar = false } for (const f of [a, b]) { if (!f.alive) { f.alive = true; f.anim.stop() } f.life = Math.max(f.life, Math.round(f.max * .5)); f.immune = 2; f.burn = f.sick = 0 } G.bout = null; G.audio.crowd?.(2); if (l === G.player && !G.show) G.hud.lost(); end(w, l, out) } }; G.audio.play('horn', at, .8); if (at === ARENA) G.audio.crowd?.(1)
}
const hold = r => { r.busy = true; return r.f ?? embody(r, ARENA.x, ARENA.z) }, free = (r, wait = 3) => { setTimeout(() => { r.busy = false; r.t = 0 }, wait * 1000) }
/** Utmana en annan äventyrare. Räknas i rankningen. */
export function challenge(r, done) {
  const f = hold(r); f.skill = wile(r); bout(f, G.player, { end(w, l, out) { const won = w === G.player, d = rate(won ? null : r, won ? r : null), D = s.duels ??= { w: 0, l: 0 }; won ? D.w++ : D.l++; const gold = won ? 40 + r.m.lv * 14 : 0; s.gold += gold; G.earn(won ? 60 + r.m.lv * 22 : 25); G.audio.play(won ? 'quest' : 'page'); G.hud.shout(r.name, won ? pick(['“Good. Again some day. Soon.”', '“How did you … never mind. Well fought.”']) : pick(['“You will get there. Not today.”', '“I saw that coming. I see most things coming.”'])); G.hud.tell(`${out ? 'Out of the ring. ' : ''}${won ? `You win: +${d} rating, ${gold} gold` : `You lose ${d} rating`}.`); free(r); save(); done?.(won) } }); G.hud.shout(r.name, `“${r.line}”`)
}
/** Två äventyrare möts medan du ser på. Vadslagning är tillåten. */
export function watch(a, b, bet) { const A = hold(a), B = hold(b); A.skill = wile(a); B.skill = wile(b); G.show = true; bout(A, B, { end(w) { G.show = false; const r = w === A ? a : b, l = r === a ? b : a; rate(r, l); free(a); free(b); if (bet) { const won = bet.on === r; if (won) s.gold += bet.n * 2; G.audio.play(won ? 'coin' : 'deny'); G.hud.tell(won ? `${r.name} wins, and so do you: ${bet.n * 2} gold.` : `${r.name} wins. Your ${bet.n} gold belongs to Magnus now.`) } else G.hud.tell(`${r.name} beats ${l.name}.`); G.hud.shout('Magnus', `“${r.name.toUpperCase()}!”`); save() } }) }
/** Mot Sora: bäst av tre, med lika mycket liv. */
export function versus() { const b = G.buddy, score = [0, 0], round = () => { G.hud.shout(`Round ${score[0] + score[1] + 1}`, `${s.hero.name} ${score[0]} : ${score[1]} ${b.name}`); const was = s.pvp; s.pvp = true; bout(b, G.player, { floor: .02, end(w) { s.pvp = was; score[w === G.player ? 0 : 1]++; const n = Math.max(...score); if (n < 2) setTimeout(round, 1800); else { G.audio.play('quest'); G.hud.system('The Arena', [`<b>${score[0] > score[1] ? s.hero.name : b.name}</b> wins ${Math.max(...score)} to ${Math.min(...score)}.`]) } } }) }; round() }
/** Åtta kämpar, tre rundor. De matcher du inte är med i avgörs av rating. */
export function tournament() {
  const field = [...recs].sort((a, b) => Math.abs(a.m.elo - (s.elo ?? 900)) - Math.abs(b.m.elo - (s.elo ?? 900))).slice(0, 7), order = [null, ...field.sort(() => random() - .5)]; s.cups ??= 0
  const play = (L, n) => { const name = ['Quarter-final', 'Semi-final', 'Final'][n], opp = L[1]; const rest = []; for (let i = 2; i < L.length; i += 2) rest.push(simulate(L[i], L[i + 1])); G.hud.tell(rest.length ? `Elsewhere: ${rest.map(r => r.name).join(', ')} ${rest.length > 1 ? 'go' : 'goes'} through.` : 'Everybody is watching.'); G.hud.shout(name, `${s.hero.name} against ${opp.name}`); challenge(opp, won => { if (!won) { const g = [0, 60, 200][n]; s.gold += g; G.hud.tell(`Out in the ${name.toLowerCase()}.${g ? ` ${g} gold for the trouble.` : ''}`); return } const p = G.player; p.life = p.max; if (n === 2) { const g = 500 + level() * 45; s.gold += g; s.cups++; G.earn(700 + level() * 60); G.hud.system('Champion of the cup', [`Three wins. <b>${g} gold</b> and a cup that leaks.`, `Cups won: ${s.cups}.`]); save() } else setTimeout(() => play([null, ...rest], n + 1), 4200) }) }
  play(order, 0)
}
/** Sparring på träningsplatsen: ingen dör, och du lär dig mer än av någon docka. */
export const partners = [
  { name: 'Tim, Recruit', cls: 'swordsman', gap: -3, skill: .45, look: { hair: 'short', hairColor: '#c98a5a', kit: { coat: '#7a5a3d', cape: null, scarf: null, wt: 0, at: 0 } } }, { name: 'Sister Ash', cls: 'knight', gap: 0, skill: .7, look: { hair: 'bob', hairColor: '#8a8790', soft: true, kit: { helm: false, coat: '#5b6577', cape: null, wt: 1, at: 1 } } },
  { name: 'Fletcher Moss', cls: 'hunter', gap: 0, skill: .75, look: { hair: 'tail', hairColor: '#6b4538', kit: { coat: '#4d6b52', cape: null, scarf: null } } }, { name: 'Adept Nima', cls: 'mage', gap: 1, skill: .8, look: { hair: 'bun', hairColor: '#b0403d', soft: true, kit: { coat: '#4a4377', hat: false, cape: null } } }, { name: 'Captain Hild', cls: 'swordsman', gap: 4, skill: .95, look: { hair: 'short', hairColor: '#a8a4aa', soft: true, eyes: '#4f6a86', kit: { coat: '#7c2f38', cape: '#3a3547', scarf: null, wt: 2, at: 2 } } },
]
export function spar(i) {
  const c = partners[i], lv = Math.max(1, level() + c.gap), f = new Fighter({ name: c.name, cls: c.cls, look: c.look, ai: true, max: 100 }); Object.defineProperty(f, 'max', { get: () => Math.round((260 + lv * 62) * f.cls.hp) }); Object.defineProperty(f, 'power', { get: () => .5 + lv * .08 }); f.skill = c.skill; f.spar = true; G.fighters.push(f); G.hud.shout(c.name, pick(['“Whenever you are ready. That was a trick. Now.”', '“Guard up. Eyes open. Again until it is easy.”', '“Hit me like you mean it.”']))
  bout(f, G.player, { at: { ...YARD, z: YARD.z - 2, r: 11 }, floor: .14, end(w) { f.leave = 1.6; f.spar = false; const won = w === G.player; G.earn(won ? 40 + lv * 9 : 20 + lv * 4); G.hud.tell(won ? `${c.name} yields. You learned a lot.` : `${c.name} stops at the last moment. You learned a lot, mostly about ${pick(['footwork', 'humility', 'timing', 'the ground'])}.`); if (won) (s.spars ??= {})[i] = (s.spars[i] ?? 0) + 1; save() } }); f.spar = true
}

export function updateParty(dt) {
  updateRivals(dt)
  judge(); crowd.update(dt); for (const n of [...G.folk]) n.update(dt)
  for (const h of stalled) { const d = G.near(h.rig.root.position); h.rig.root.visible = d < 80; if (d < 60) h.rig.animate(dt, { graze: sin(G.time * .3 + h.i * 2) > .2 ? 1 : 0 }) }
  if (s.team.includes(2) && G.fighters.some(f => f.mate === 2 && f.alive && !f.rogue)) G.player.buffs.bryn = .3
  for (const f of [...G.fighters]) {
    if (f === G.player) continue
    if (f.leave != null && (f.leave -= dt) < 0) { drop(f); continue }
    if (f.minion) { f.update(dt, f.foe && !f.foe.dead && f.foe.active && dist(f.foe.pos, f.owner.pos) < 22 ? f.foe : (f.foe = nearest(foes(f.owner).filter(a => dist(a.pos, f.owner.pos) < 16 && a.state !== 'sleep'), f.pos))); continue }
    if (f === G.buddy) { f.update(dt, buddyMove(f, dt)); continue }
    f.update(dt, f.alive ? think(f, dt) : null); if (f.rival && f.rogue && !f.bout && (f.done || f.gone || !f.rogue.alive || (f.rogueT = (f.rogueT ?? 45) - dt) < 0)) { f.rogue = null; f.anger = 0; f.warned = f.done = f.gone = false; f.rogueT = 45 } if (f.mate != null && f.rogue && (f.done || f.gone)) { G.hud.tell(`${f.name} storms off to the Guild. An apology might help.`); sendHome(f, true) }
  }
}
