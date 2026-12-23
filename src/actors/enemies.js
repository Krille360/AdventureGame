/** Monster: beteende, attacker och läger. */
import * as T from 'three'
import { G } from '../core/game.js'
import { habits, landed, teach, choose, study } from '../combat/habits.js'
import { s } from '../core/state.js'
import { Creature } from './creature.js'
import { Animator, clips } from './animator.js'
import { brute, golem, person } from './humanoid.js'
import { orc as orcLook, frame } from './townsfolk.js'
import { slime, quadruped } from './beasts.js'
import { bones, spider, wraith, minotaur, demon, abyssQueen } from './fiends.js'
import { Trail } from '../gfx/fx.js'
import { toon, flat } from '../gfx/toon.js'
import { height, camps, blocked, sanctuary, isSafe, peaks, ranges, realmAt, shore, biome } from '../world/map.js'
import { Dens } from '../world/dens.js'
import { discard } from '../gfx/kit.js'
import { useEnemy } from '../world/depths.js'
import { steer, detour, clear, feel } from './nav.js'
import { V, shoot, lob, popup, threat } from '../combat/combat.js'
import { sin, cos, PI, TAU, dist, heading, angle, abs, turn, range, random, pick, max, min, clamp, hypot, rng } from '../core/math.js'

/**
 * attack: range = avstånd att börja från, reach/half = träffyta, hit = när den
 * landar, lunge = språng framåt. Klipp kommer från animatorn, andra sorter
 * har egna rörelser.
 */
export const types = {
  slime: { name: 'Crowned Slime', rank: 'F', make: () => { const r = slime(pick(['#5b9ec4', '#6bb0a0', '#8f86c9'])); r.root.scale.setScalar(.88); return r }, max: 62, r: .8, speed: 2.7, sight: 12, xp: 12, gold: 6, voice: 'slime', blood: '#6fb2d6', yields: [['jelly', 1, 2]], weight: .8,
    attacks: [{ id: 'leap', range: 4.6, reach: 1.7, half: 4, dmg: 10, dur: 1.15, hit: .82, cd: 1.6, kb: 5, lunge: 1 }] },
  wolf: { name: 'Rime Wolf', rank: 'E', make: () => quadruped('Wolf'), max: 155, r: .75, speed: 7.6, sight: 18, xp: 30, gold: 9, voice: 'wolf', yields: [['wolf', 1, 1], ['hide', 1, 1]], circle: 5.5,
    attacks: [{ id: 'pounce', range: 6.2, reach: 1.5, half: 1.2, dmg: 20, dur: .95, hit: .56, cd: 2.1, kb: 5, lunge: 1 }, { id: 'snap', range: 2.1, reach: 1.7, half: .9, dmg: 14, dur: .62, hit: .3, cd: 1.1, kb: 2 }] },
  goblin: { name: 'Goblin', rank: 'D', make: () => brute('goblin'), stance: 'axe', max: 155, r: .6, speed: 5.6, sight: 16, xp: 34, gold: 13, voice: 'goblin', blood: '#5f7a35', yields: [['goblin', 1, 1]], circle: 4, blade: [.1, .7],
    attacks: [{ clip: 'stab', range: 2.6, reach: 1.8, half: .7, dmg: 17, cd: 1.3, kb: 2, lunge: .7 }, { clip: 'chop', speed: 1.35, range: 2.2, reach: 1.8, half: .9, dmg: 22, cd: 1.7, kb: 4, lunge: .5 }] },
  goblinthrower: { name: 'Goblin Alchemist', rank: 'D', make: () => brute('goblinthrower'), stance: 'flask', max: 120, r: .6, speed: 5, sight: 20, xp: 38, gold: 16, voice: 'goblin', blood: '#5f7a35', yields: [['goblin', 1, 1]], keep: 10,
    attacks: [{ clip: 'throw', speed: .7, range: 16, dmg: 17, cd: 2.8, ranged: 'flask' }, { clip: 'stab', range: 2, reach: 1.7, half: .8, dmg: 12, cd: 1.5, kb: 3 }] },
  golem: { name: 'Rune Warden', rank: 'C', make: () => golem(), stance: 'none', max: 860, r: 1.3, speed: 2.5, sight: 15, xp: 95, gold: 26, voice: 'golem', blood: '#77707f', yields: [['rune', 1, 1]], weight: 3.2, armor: .15, stride: 1.4,
    attacks: [{ clip: 'slam', speed: .5, range: 4, reach: 5, half: 4, dmg: 39, cd: 2.6, kb: 10, warn: 'fill', shock: true, jumpable: true }, { clip: 'sweep', speed: .72, range: 3.4, reach: 3.8, half: 1.4, dmg: 32, cd: 2.2, kb: 9 }, { clip: 'hurl', speed: .7, range: 20, min: 8, dmg: 30, cd: 4.2, ranged: 'rock' }] },
  orc: { name: 'Orc Warrior', rank: 'C', make: () => warrior('orc'), stance: 'axe', max: 420, r: .9, speed: 4.6, sight: 17, xp: 72, gold: 24, voice: 'orc', blood: '#74302f', yields: [['orc', 1, 1]], weight: 1.7, circle: 5.5, blade: [.5, 1.1], stride: 1.15,
    attacks: [{ clip: 'chop', range: 3.2, reach: 2.9, half: .65, dmg: 34, cd: 2, kb: 6, lunge: 1.1, shock: 1.4 }, { clip: 'sweep', range: 2.9, reach: 2.8, half: 1.35, dmg: 28, cd: 2, kb: 7, lunge: .5 }] },
  orcspear: { name: 'Orc Spearthrower', rank: 'C', make: () => warrior('orcspear'), stance: 'spear', max: 300, r: .85, speed: 4.4, sight: 23, xp: 66, gold: 22, voice: 'orc', blood: '#74302f', yields: [['orc', 1, 1]], weight: 1.5, keep: 12, blade: [1.2, 1.8], stride: 1.15,
    attacks: [{ clip: 'hurl', range: 22, min: 5, dmg: 29, cd: 3.1, ranged: 'spear' }, { clip: 'stab', speed: .8, range: 3.6, reach: 3.5, half: .5, dmg: 25, cd: 1.8, kb: 5, lunge: .6 }] },
  bandit: { name: 'Redscarf Bandit', rank: 'D', make: () => rogue(false), stance: 'sword', max: 175, r: .5, speed: 6.4, sight: 18, xp: 52, gold: 34, voice: 'human', yields: null, circle: 4.4, blade: [.25, 1.28],
    attacks: [{ clip: 'slash1', speed: .55, range: 2.6, reach: 2.4, half: 1.1, dmg: 18, cd: 1.1, kb: 3, lunge: .8, chain: 'slash2' }, { clip: 'slash2', speed: .6, range: 2.6, reach: 2.4, half: 1.1, dmg: 18, cd: 1.3, kb: 3, lunge: .6 }, { clip: 'lunge', speed: .42, range: 6, min: 3, reach: 2.6, half: .5, dmg: 25, cd: 4, kb: 6, lunge: 3.4 }] },
  banditarcher: { name: 'Redscarf Archer', rank: 'D', make: () => rogue(true), stance: 'bow', max: 130, r: .5, speed: 6, sight: 26, xp: 50, gold: 32, voice: 'human', yields: null, keep: 13,
    attacks: [{ clip: 'shootbow', range: 26, dmg: 20, cd: 1.9, ranged: 'arrow' }, { clip: 'bash', speed: .8, range: 2, reach: 1.9, half: .9, dmg: 10, cd: 2, kb: 7 }] },
  banditking: { name: 'Bandit Queen', rank: 'B', boss: true, make: () => { const r = person({ sex: 'f', bust: .75, show: 3, muscle: .4, makeup: '#7c2f38', hair: 'wavy', hairColor: '#b0403d', outfit: 'swordsman', weapon: 'sword', wt: 4, at: 3, coat: '#7c2f38', cape: '#2f2a3d', scarf: '#c0453f', soft: true, eyes: '#d9a441' }); r.root.scale.setScalar(1.18); return r }, stance: 'sword', max: 3600, r: .6, speed: 7.6, sight: 22, xp: 640, gold: 420, voice: 'human', yields: null, weight: 2.2, blade: [.25, 1.35], leader: true,
    attacks: [{ clip: 'slash1', speed: .8, range: 2.9, reach: 2.8, half: 1.2, dmg: 27, cd: .6, kb: 3, lunge: 1.2, chain: 'slash2' }, { clip: 'slash2', speed: .8, range: 2.9, reach: 2.8, half: 1.2, dmg: 27, cd: .8, kb: 3, lunge: 1, chain: 'slash3' }, { clip: 'slash3', speed: .8, range: 3, reach: 3, half: .8, dmg: 40, cd: 1.6, kb: 8, lunge: 1, shock: 2 }, { clip: 'lunge', speed: .5, range: 11, min: 4, reach: 2.8, half: .6, dmg: 42, cd: 3.4, kb: 8, lunge: 7.5 }, { clip: 'spin', speed: .85, range: 3.4, reach: 3.4, half: 4, dmg: 24, cd: 7, kb: 5, whirl: true, warn: 'fill' }] },
  chief: { name: 'Goblin Chief', rank: 'B', boss: true, make: () => brute('chief'), stance: 'axe', max: 3800, r: 1.1, speed: 5.4, sight: 20, xp: 420, gold: 180, voice: 'goblin', size: 1.6, blood: '#5f7a35', yields: [['goblin', 2, 3], ['hide', 2, 2]], weight: 2.6, blade: [.5, 1.15], stride: 1.3, leader: true,
    attacks: [{ clip: 'sweep', speed: 1.25, range: 3.6, reach: 3.6, half: 1.4, dmg: 32, cd: 1.1, kb: 7, lunge: 1, chain: 'chop' }, { clip: 'chop', speed: 1.25, range: 3.6, reach: 3.6, half: .7, dmg: 39, cd: 1.3, kb: 7, lunge: 1.3, shock: 2 }, { clip: 'leapslam', range: 13, min: 5, reach: 4, half: 4, dmg: 48, cd: 5, kb: 10, leap: true, warn: 'fill', shock: 5, jumpable: true }] },
  general: { name: 'Orc General', rank: 'A', boss: true, make: () => brute('general'), stance: 'axe', max: 11500, r: 1.5, speed: 5, sight: 24, xp: 1300, gold: 600, voice: 'orc', size: 1.75, blood: '#74302f', yields: [['orc', 3, 5], ['hide', 2, 3], ['warhorn', 1, 1]], weight: 4, armor: .12, blade: [.9, 1.8], stride: 1.7, leader: true,
    attacks: [{ clip: 'sweep', speed: .92, range: 5.2, reach: 5.6, half: 1.5, dmg: 53, cd: .9, kb: 11, lunge: 1.6, chain: 'chop' }, { clip: 'chop', speed: .85, range: 5.4, reach: 5.6, half: .6, dmg: 69, cd: 1.7, kb: 10, lunge: 1.8, shock: 3.4 }, { clip: 'leapslam', speed: .92, range: 20, min: 7, reach: 6.5, half: 4, dmg: 80, cd: 7, kb: 14, leap: true, warn: 'fill', shock: 8, jumpable: true }, { clip: 'spin', speed: .8, range: 4.5, reach: 5.2, half: 4, dmg: 39, cd: 6, kb: 9, whirl: true, warn: 'fill' }] },
  // --- under jord ---
  skeleton: { name: 'Skeleton', rank: 'D', make: () => bones({ helm: random() < .4 }), stance: 'sword', max: 240, r: .5, speed: 5, sight: 16, xp: 60, gold: 22, voice: 'golem', blood: '#d8ccb0', yields: [['bone', 1, 2]], circle: 4.4, blade: [.25, 1.28],
    attacks: [{ clip: 'slash1', speed: .5, range: 2.6, reach: 2.4, half: 1.1, dmg: 22, cd: 1.2, kb: 3, lunge: .8, chain: 'slash2' }, { clip: 'slash2', speed: .55, range: 2.6, reach: 2.4, half: 1.1, dmg: 22, cd: 1.4, kb: 3, lunge: .6 }] },
  skeletonarcher: { name: 'Skeleton Archer', rank: 'D', make: () => bones({ gear: 'bow' }), stance: 'bow', max: 170, r: .5, speed: 4.8, sight: 24, xp: 62, gold: 22, voice: 'golem', blood: '#d8ccb0', yields: [['bone', 1, 2]], keep: 11,
    attacks: [{ clip: 'shootbow', range: 24, dmg: 22, cd: 2, ranged: 'arrow' }, { clip: 'bash', speed: .8, range: 2, reach: 1.9, half: .9, dmg: 12, cd: 2, kb: 6 }] },
  spider: { name: 'Cave Spider', rank: 'D', make: () => spider({ scale: .95 }), max: 210, r: .8, speed: 6.6, sight: 15, xp: 55, gold: 14, voice: 'goblin', size: .7, blood: '#7a8f3a', yields: [['spider', 1, 2], ['silk', 1, 1]], circle: 4.6,
    attacks: [{ id: 'pounce', range: 6.4, reach: 1.7, half: 1.2, dmg: 24, dur: 1, hit: .58, cd: 2.4, kb: 4, lunge: 1 }, { id: 'snap', range: 2.2, reach: 1.9, half: .9, dmg: 18, dur: .6, hit: .3, cd: 1.1, kb: 2 }, { id: 'spit', range: 15, min: 6, dmg: 14, dur: 1, hit: .5, cd: 5, ranged: 'web' }] },
  crystal: { name: 'Crystal Golem', rank: 'B', make: () => golem('crystal'), stance: 'none', max: 1500, r: 1.3, speed: 2.7, sight: 15, xp: 190, gold: 70, voice: 'golem', blood: '#c9a6ff', yields: [['gem', 1, 1], ['rune', 1, 2]], weight: 3.4, armor: .22, stride: 1.4,
    attacks: [{ clip: 'slam', speed: .5, range: 4, reach: 5, half: 4, dmg: 50, cd: 2.6, kb: 10, warn: 'fill', shock: true, jumpable: true }, { clip: 'sweep', speed: .72, range: 3.4, reach: 3.8, half: 1.4, dmg: 42, cd: 2.2, kb: 9 }, { clip: 'hurl', speed: .7, range: 20, min: 8, dmg: 38, cd: 4.2, ranged: 'rock' }] },
  wraith: { name: 'Wraith', rank: 'B', make: () => wraith(), max: 420, r: .6, speed: 5.4, sight: 20, xp: 150, gold: 48, voice: 'dragon', size: .4, blood: '#9fe8ff', yields: [['rune', 0, 1]], keep: 8, weight: .8,
    attacks: [{ id: 'bolt', range: 18, dmg: 34, dur: 1.1, hit: .6, cd: 2.4, ranged: 'soul' }, { id: 'snap', range: 2.4, reach: 2.2, half: 1, dmg: 32, dur: .8, hit: .42, cd: 1.4, kb: 3 }] },
  minotaur: { name: 'Minotaur', rank: 'A', make: () => minotaur({}), stance: 'axe', max: 3200, r: 1.2, speed: 5.6, sight: 20, xp: 520, gold: 210, voice: 'orc', size: 1.5, blood: '#74302f', yields: [['orc', 2, 3], ['hide', 1, 2]], weight: 3.2, armor: .1, blade: [.9, 1.8], stride: 1.5,
    attacks: [{ clip: 'sweep', speed: .95, range: 4.6, reach: 4.9, half: 1.5, dmg: 62, cd: 1.2, kb: 10, lunge: 1.4, chain: 'chop' }, { clip: 'chop', speed: .88, range: 4.8, reach: 4.9, half: .6, dmg: 78, cd: 1.9, kb: 9, lunge: 1.6, shock: 2.8 }] },
  demon: { name: 'Abyssal Knight', rank: 'A', make: () => demon(), stance: 'sword', max: 2100, r: .6, speed: 7, sight: 22, xp: 480, gold: 230, voice: 'human', size: 1.2, blood: '#5a1430', yields: null, weight: 2, circle: 4.6, blade: [.25, 1.35], armor: .12,
    attacks: [{ clip: 'slash1', speed: .72, range: 2.9, reach: 2.8, half: 1.2, dmg: 46, cd: .9, kb: 3, lunge: 1.1, chain: 'slash2' }, { clip: 'slash2', speed: .72, range: 2.9, reach: 2.8, half: 1.2, dmg: 46, cd: 1, kb: 3, lunge: 1 }, { clip: 'lunge', speed: .5, range: 9, min: 4, reach: 2.8, half: .6, dmg: 64, cd: 4, kb: 7, lunge: 6 }] },
  // --- väktare av trapporna ---
  slimeking: { name: 'King Slime', rank: 'D', boss: true, make: () => { const r = slime('#7a4fc0'); r.root.scale.setScalar(3.4); r.height = 4.6; return r }, max: 2600, r: 2.6, speed: 3.6, sight: 30, xp: 420, gold: 400, voice: 'slime', size: 2, blood: '#a98ae0', yields: [['jelly', 8, 12], ['crown', 1, 1]], weight: 5,
    attacks: [{ id: 'leap', range: 11, reach: 4.4, half: 4, dmg: 34, dur: 1.5, hit: 1.05, cd: 2, kb: 10, lunge: 1, warn: 'fill', shock: 5, jumpable: true }, { id: 'brood', range: 30, dur: 1.4, hit: .8, dmg: 0, cd: 14, ranged: 'summon', brood: ['slime', 3] }] },
  broodqueen: { name: 'The Brood Queen', rank: 'C', boss: true, make: () => spider({ color: '#6a3f3f', queen: true, scale: 2.6 }), max: 5200, r: 2.2, speed: 6, sight: 30, xp: 900, gold: 900, voice: 'goblin', size: 2, blood: '#7a8f3a', yields: [['silk', 4, 7], ['spider', 4, 6]], weight: 5,
    attacks: [{ id: 'pounce', range: 14, min: 4, reach: 3.8, half: 1.4, dmg: 48, dur: 1.2, hit: .7, cd: 3, kb: 9, lunge: 1 }, { id: 'snap', range: 4, reach: 3.8, half: 1, dmg: 40, dur: .7, hit: .36, cd: 1, kb: 5 }, { id: 'spit', range: 24, min: 6, dmg: 26, dur: 1, hit: .5, cd: 3.4, ranged: 'web' }, { id: 'brood', range: 30, dur: 1.5, hit: .8, dmg: 0, cd: 15, ranged: 'summon', brood: ['spider', 3] }] },
  crystaltitan: { name: 'The Glittering Titan', rank: 'B', boss: true, make: () => { const r = golem('crystal'); r.root.scale.setScalar(1.8); r.scale = 1.8; r.height *= 1.8; return r }, stance: 'none', max: 10500, r: 2.4, speed: 3.6, sight: 30, xp: 1900, gold: 2400, voice: 'golem', size: 1.6, blood: '#c9a6ff', yields: [['gem', 3, 5], ['rune', 3, 5]], weight: 6, armor: .25, stride: 2,
    attacks: [{ clip: 'slam', speed: .55, range: 6.5, reach: 8, half: 4, dmg: 70, cd: 2.4, kb: 12, warn: 'fill', shock: true, jumpable: true }, { clip: 'sweep', speed: .8, range: 5.6, reach: 6.4, half: 1.4, dmg: 60, cd: 1.6, kb: 10 }, { clip: 'hurl', speed: .8, range: 30, min: 8, dmg: 52, cd: 3, ranged: 'rock' }] },
  bonelord: { name: 'Sir Rattle the Unburied', rank: 'B', boss: true, make: () => bones({ helm: true, scale: 1.7, wt: 4, glow: '#ff8a5a' }), stance: 'sword', max: 9000, r: .9, speed: 6.4, sight: 30, xp: 1700, gold: 2000, voice: 'golem', size: 1.3, blood: '#d8ccb0', yields: [['bone', 6, 9], ['silver', 2, 4]], weight: 3, blade: [.25, 1.35], stride: 1.5,
    attacks: [{ clip: 'slash1', speed: .75, range: 4, reach: 4.2, half: 1.2, dmg: 50, cd: .8, kb: 4, lunge: 1.4, chain: 'slash2' }, { clip: 'slash2', speed: .75, range: 4, reach: 4.2, half: 1.2, dmg: 50, cd: 1, kb: 4, lunge: 1.2, chain: 'slash3' }, { clip: 'slash3', speed: .75, range: 4.2, reach: 4.4, half: .8, dmg: 72, cd: 2, kb: 9, lunge: 1, shock: 3 }, { clip: 'lunge', speed: .5, range: 13, min: 5, reach: 4, half: .6, dmg: 74, cd: 4, kb: 8, lunge: 9 }] },
  cantor: { name: 'The Bone Cantor', rank: 'B', boss: true, make: () => bones({ gear: 'staff', robe: '#4a2f5a', glow: '#b0ff8a', scale: 1.5 }), stance: 'staff', max: 11000, r: .9, speed: 5, sight: 34, xp: 2300, gold: 3200, voice: 'golem', size: 1.2, blood: '#d8ccb0', yields: [['bone', 5, 8], ['rune', 3, 5]], weight: 3, keep: 12,
    attacks: [{ clip: 'bolt1', speed: .7, range: 26, dmg: 56, cd: 1.6, ranged: 'soul' }, { clip: 'raise', speed: .8, range: 30, dmg: 0, cd: 13, ranged: 'summon', brood: ['skeleton', 4] }, { clip: 'slam', speed: .7, range: 5, reach: 6, half: 4, dmg: 66, cd: 4, kb: 12, warn: 'fill', shock: true, jumpable: true }] },
  weeper: { name: 'The Weeping Widow', rank: 'A', boss: true, make: () => wraith({ color: '#5a3f5a', glow: '#ff9ad8', scale: 2 }), max: 15000, r: 1.2, speed: 6.6, sight: 34, xp: 3600, gold: 6000, voice: 'dragon', size: .8, blood: '#ff9ad8', yields: [['rune', 5, 8], ['gem', 2, 4]], weight: 2, keep: 7,
    attacks: [{ id: 'bolt', range: 26, dmg: 66, dur: .8, hit: .45, cd: 1.1, ranged: 'soul' }, { id: 'pounce', range: 16, min: 5, reach: 3.4, half: 1.2, dmg: 78, dur: 1.1, hit: .66, cd: 4, kb: 7, lunge: 1 }, { id: 'brood', range: 30, dur: 1.5, hit: .8, dmg: 0, cd: 18, ranged: 'summon', brood: ['wraith', 2] }] },
  lich: { name: 'Ossivar the Lich', rank: 'SS', boss: true, make: () => bones({ gear: 'staff', robe: '#2a2f4a', crown: true, glow: '#7affc8', scale: 1.9, tone: '#d8d2c0' }), stance: 'staff', max: 42000, r: 1.1, speed: 5.6, sight: 40, xp: 12000, gold: 42000, voice: 'golem', size: 1.4, blood: '#7affc8', yields: [['mythril', 6, 10], ['gem', 4, 7], ['rune', 6, 9]], weight: 4, keep: 14, armor: .15,
    attacks: [{ clip: 'bolt1', speed: .9, range: 32, dmg: 92, cd: .9, ranged: 'soul', fan: 3 }, { clip: 'bolt2', speed: .9, range: 32, dmg: 88, cd: 1.3, ranged: 'soul', fan: 5 }, { clip: 'raise', speed: .9, range: 34, dmg: 0, cd: 12, ranged: 'summon', brood: ['skeleton', 5] }, { clip: 'slam', speed: .8, range: 6, reach: 8, half: 4, dmg: 120, cd: 4, kb: 14, warn: 'fill', shock: true, jumpable: true }] },
  gorehorn: { name: 'Gorehorn', rank: 'A', boss: true, make: () => minotaur({ color: '#7a5a3a', scale: 2 }), stance: 'axe', max: 17000, r: 1.4, speed: 6, sight: 34, xp: 4200, gold: 7000, voice: 'orc', size: 1.7, blood: '#74302f', yields: [['orc', 3, 5], ['hide', 3, 5]], weight: 4, armor: .12, blade: [.9, 1.8], stride: 1.7,
    attacks: [{ clip: 'sweep', speed: .95, range: 5.4, reach: 5.8, half: 1.5, dmg: 78, cd: .9, kb: 11, lunge: 1.6, chain: 'chop' }, { clip: 'chop', speed: .9, range: 5.6, reach: 5.8, half: .6, dmg: 96, cd: 1.7, kb: 10, lunge: 1.8, shock: 3.4 }, { clip: 'leapslam', speed: .95, range: 18, min: 7, reach: 6, half: 4, dmg: 110, cd: 7, kb: 14, leap: true, warn: 'fill', shock: 8, jumpable: true }] },
  asterion: { name: 'Asterion, Lord of the Labyrinth', rank: 'S', boss: true, make: () => minotaur({ boss: true, color: '#4a3a3a', scale: 2.5 }), stance: 'axe', max: 34000, r: 1.8, speed: 6.6, sight: 36, xp: 8800, gold: 22000, voice: 'orc', size: 2, blood: '#74302f', yields: [['mythril', 4, 7], ['hide', 4, 6]], weight: 5, armor: .16, blade: [.9, 1.8], stride: 2.1,
    attacks: [{ clip: 'sweep', speed: 1, range: 6.4, reach: 7, half: 1.5, dmg: 98, cd: .8, kb: 12, lunge: 2, chain: 'chop' }, { clip: 'chop', speed: .95, range: 6.6, reach: 7, half: .6, dmg: 124, cd: 1.4, kb: 11, lunge: 2.2, shock: 4.4 }, { clip: 'leapslam', speed: 1, range: 24, min: 7, reach: 8, half: 4, dmg: 140, cd: 6, kb: 16, leap: true, warn: 'fill', shock: 10, jumpable: true }, { clip: 'spin', speed: .85, range: 6, reach: 6.8, half: 4, dmg: 70, cd: 6, kb: 9, whirl: true, warn: 'fill' }] },
  obsidian: { name: 'The Obsidian Titan', rank: 'S', boss: true, make: () => { const r = golem('obsidian'); r.root.scale.setScalar(2.2); r.scale = 2.2; r.height *= 2.2; return r }, stance: 'none', max: 48000, r: 2.8, speed: 4, sight: 36, xp: 11000, gold: 30000, voice: 'golem', size: 1.9, blood: '#ff7a3a', yields: [['adamant', 3, 6], ['gem', 3, 6]], weight: 8, armor: .32, stride: 2.4,
    attacks: [{ clip: 'slam', speed: .6, range: 8, reach: 10, half: 4, dmg: 140, cd: 2.2, kb: 14, warn: 'fill', shock: true, jumpable: true }, { clip: 'sweep', speed: .85, range: 7, reach: 7.8, half: 1.4, dmg: 110, cd: 1.5, kb: 12 }, { clip: 'hurl', speed: .9, range: 34, min: 8, dmg: 100, cd: 2.2, ranged: 'rock' }] },
  malgrath: { name: 'Malgrath the Sleepless', rank: 'SS', boss: true, make: () => demon({ sex: 'm', fine: true, hair: 'flow', hairColor: '#2a1f28', muscle: 1, show: 2, horns: 1.5, wt: 9, at: 5 }, 1.75), stance: 'sword', max: 58000, r: 1, speed: 9, sight: 40, xp: 16000, gold: 60000, voice: 'human', size: 1.5, blood: '#5a1430', yields: null, weight: 4, blade: [.25, 1.35], armor: .16, stride: 1.6,
    attacks: [{ clip: 'slash1', speed: .95, range: 4.4, reach: 4.6, half: 1.2, dmg: 104, cd: .5, kb: 4, lunge: 1.8, chain: 'slash2' }, { clip: 'slash2', speed: .95, range: 4.4, reach: 4.6, half: 1.2, dmg: 104, cd: .6, kb: 4, lunge: 1.6, chain: 'slash3' }, { clip: 'slash3', speed: .95, range: 4.6, reach: 4.8, half: .8, dmg: 140, cd: 1.3, kb: 9, lunge: 1.4, shock: 4 }, { clip: 'lunge', speed: .6, range: 17, min: 5, reach: 4.4, half: .6, dmg: 150, cd: 3, kb: 9, lunge: 13 }, { clip: 'spin', speed: 1, range: 5, reach: 5.4, half: 4, dmg: 76, cd: 6, kb: 7, whirl: true, warn: 'fill' }] },
  heart: { name: 'Nyxara, Heart of the Abyss', rank: 'SSS', boss: true, make: abyssQueen, stance: 'sword', max: 120000, r: 1.1, speed: 9.4, sight: 44, xp: 42000, gold: 180000, voice: 'human', size: 1.3, blood: '#ff3a5a', yields: [['orichalcum', 6, 10], ['adamant', 6, 10], ['gem', 8, 12]], weight: 5, blade: [.25, 1.35], armor: .2, stride: 1.7,
    attacks: [{ clip: 'slash1', speed: 1, range: 4.8, reach: 5, half: 1.2, dmg: 128, cd: .5, kb: 4, lunge: 2, chain: 'slash2' }, { clip: 'slash2', speed: 1, range: 4.8, reach: 5, half: 1.2, dmg: 128, cd: .6, kb: 4, lunge: 1.8, chain: 'slash3' }, { clip: 'slash3', speed: 1, range: 5, reach: 5.2, half: .8, dmg: 170, cd: 1.2, kb: 10, lunge: 1.4, shock: 6 }, { clip: 'lunge', speed: .65, range: 20, min: 5, reach: 4.8, half: .6, dmg: 170, cd: 2.6, kb: 10, lunge: 15 }, { clip: 'raise', speed: 1.1, range: 34, min: 6, dmg: 120, cd: 2.4, ranged: 'soul', fan: 7 }, { clip: 'leapslam', speed: 1.1, range: 26, min: 9, reach: 9, half: 4, dmg: 190, cd: 7, kb: 16, leap: true, warn: 'fill', shock: 12, jumpable: true }, { clip: 'roar', speed: 1, range: 34, dmg: 0, cd: 24, ranged: 'summon', brood: ['demon', 2] }] },
}
clips.slam.hit ??= .36
/** Orcher i alla sorter: en del är grova bestar, andra vackra krigare av båda könen. Ett fast antal, så att modellerna delas. */
const warband = {}
function warrior(kind) {
  if (random() < .3) return brute(kind)
  const L = warband[kind] ??= (() => { const R = rng(kind.length * 991 + 7); return Array.from({ length: 7 }, (_, i) => orcLook(R, { sex: i % 2 ? 'm' : 'f', rough: i > 4, outfit: i % 3 ? 'swordsman' : 'hunter', weapon: kind === 'orc' ? 'axe' : 'spear', wt: 1, build: undefined })) })()
  const o = pick(L), r = person(o), k = o.sex === 'f' ? 1.16 : 1.24; r.root.scale.setScalar(k); r.scale = k; r.height *= k; return r
}
const redscarf = {}
const rogue = archer => { const L = redscarf[archer] ??= (() => { const R = rng(archer ? 311 : 77); return Array.from({ length: 6 }, (_, i) => ({ ...frame(R, { sex: i % 2 ? 'f' : 'm' }), show: 1 + i % 3, hairColor: R.pick(['#2a2434', '#6b4538', '#8a4a30', '#c98a5a']), outfit: archer ? 'hunter' : 'swordsman', weapon: archer ? 'bow' : 'sword', wt: 0, at: 0, coat: R.pick(['#5b4a3d', '#4d5548', '#5a4450']), scarf: '#c0453f', eyes: R.pick(['#7a5a3a', '#5a8a5a', '#8a8790']), scar: i % 3 === 0 || undefined })) })(); return person(pick(L)) }
/** Hur klipska de är, 0 till 5. Styr om de spärrar av, skenanfaller, blockerar, dricker och väljer offer. */
const wits = { slime: 0, golem: 1, wolf: 2, goblin: 2, orc: 2, orcspear: 3, goblinthrower: 3, bandit: 4, banditarcher: 4, chief: 4, general: 4, banditking: 5, skeleton: 2, skeletonarcher: 3, spider: 2, crystal: 1, wraith: 3, minotaur: 3, demon: 4, slimeking: 1, broodqueen: 3, crystaltitan: 1, bonelord: 4, cantor: 4, weeper: 4, lich: 5, gorehorn: 3, asterion: 4, obsidian: 2, malgrath: 5, heart: 5 }

/** Färre som slår samtidigt, fler som cirklar. Rättvist och farligare att se på. */
const tokens = new Map()

export class Enemy extends Creature {
  constructor(type, x, z, extra = {}) {
    // längre från huvudstaden är allt äldre, segare och bättre betalt
    const d = types[type], k = extra.tier ?? 0, titles = d.boss || !k ? '' : k === 1 ? 'Seasoned ' : 'Elder '; super(d.make(), x, z, { ...d, type, max: Math.round(d.max * (1 + k * .5)), xp: Math.round(d.xp * (1 + k * .65)), gold: Math.round(d.gold * (1 + k * .6)), name: titles + d.name, ...extra }); this.def = d; this.force = 1 + k * .28; this.state = 'idle'; this.t = range(0, 3); this.cds = {}; this.wait = 0; this.side = random() < .5 ? 1 : -1; this.arc = range(.35, .95); this.los = true; this.eye = range(0, .3); this.wit = Math.min(5, (wits[type] ?? 1) + (k > 1 ? 1 : 0)); this.nerve = range(.7, 1.35)
    if (d.stance) this.anim = new Animator(this.rig, d.stance); if (d.blade) this.trail = new Trail(d.boss ? '#f3b59a' : '#e8dccb', 12)
  }
  interrupt() { if (this.atk && !(this.boss)) { this.atk = null; this.anim?.stop(); this.wait = .5 } }
  hurtBy(src) { if (G.kindred?.(this, src)) { (this.grudge ??= new Set()).add(src); if (this.camp) this.camp.grudge = G.time + 240; for (const e of G.enemies) if (!e.dragon && !e.dead && dist(e.pos, this.pos) < 26) (e.grudge ??= new Set()).add(src) } if (src?.pos && this.state !== 'flee') { this.alert(src); if (this.anim && !this.atk && !this.boss && this.hp > 0) this.anim.play('hurt') } }
  alert(src, quiet) {
    if (this.dead || this.state === 'fight' || this.state === 'flee' || this.state === 'return' && !quiet && !this.camp) return
    if (src?.pos && isSafe(src.pos)) return; this.state = 'fight'; this.lost = 0; this.wait = range(.2, .9); if (this.anim?.name === 'sit') this.anim.stop()
    if (!quiet) { G.audio.voice(this.voice, 'alert', this.pos, this.size ?? 1); if (this.anim && !this.boss && random() < .5) this.anim.play(this.anim.stance === 'axe' ? 'roar' : 'nod', { speed: 1.5 }); popup({ x: this.pos.x, y: this.pos.y + this.height + .5, z: this.pos.z }, '!', 'alarm'); for (const a of G.enemies) if (a !== this && !a.dead && a.alert && !a.dragon && dist(a.pos, this.pos) < (a.camp && a.camp === this.camp ? 60 : a.type === this.type ? 13 : 0)) { if (a.camp) setTimeout(() => a.alert(src, true), 200 + dist(a.pos, this.pos) * 45); else a.alert(src, true) } if (this.camp?.leader && !this.camp.leader.dead) this.camp.leader.rally(true) }
  }
  target() {
    if (this.tauntBy?.alive) return this.tauntBy
    let best = null, k = 1e9; for (const f of G.fighters) { if (!f.alive || f.hidden > 0 || isSafe(f.pos) || G.kindred?.(this, f)) continue; const d = dist(f.pos, this.pos) - (f === this.focus ? 2.5 : 0) + (f.ai ? 2 : 0) - (this.wit > 2 ? (1 - f.life / f.max) * 5 + (['mage', 'alchemist'].includes(f.clsId) ? 2.5 : 0) + (f.anim?.name === 'eat' ? 4 : 0) : 0); if (d < k) { k = d; best = f } }
    return (this.focus = best)
  }

  update(dt) {
    const P = G.player.pos, far = G.near(this.pos)
    if (this.dead) { this.deadTick(dt, far); return }
    if (far > (this.camp ? 100 : this.deep ? 60 : 74)) { if (this.active) { this.show(false); if (this.state !== 'idle') { this.state = 'idle'; this.hp = this.max; this.pos.set(this.home.x, height(this.home.x, this.home.z), this.home.z) } } return }
    if (!this.active) this.show(true)
    const k = this.status(dt), D = this.def; if (this.dead) return; for (const c in this.cds) this.cds[c] -= dt; this.wait -= dt; let vx = 0, vz = 0, speed = 0, fx = this.yaw
    if (k) {
      const f = this.state === 'fight' || this.state === 'idle' ? this.target() : null
      if (this.state === 'idle') {
        // syn framåt, hörsel åt alla håll. Den som smyger bakom ryggen märks sent, väggar skymmer
        const loud = !f ? 0 : f.mount || f.speed > 7 ? .8 : f.speed > 1 ? .5 : .3, see = f && dist(f.pos, this.pos) < this.sight * (abs(angle(heading(this.pos, f.pos) - this.yaw)) < 1.2 ? 1 : loud) && this.sees(f, dt)
        if (see && !(this.camp && hypot(f.pos.x - this.camp.x, f.pos.z - this.camp.z) > this.camp.r + 14)) this.alert(f); else [vx, vz, fx] = this.idle(dt)
      } else if (this.state === 'fight') {
        const lair = this.camp ?? this.home, reach = this.camp ? this.camp.r + 34 : this.deep ? 90 : 38
        this.sees(f ?? this.focus, dt); if (f && this.los) { this.last = { x: f.pos.x, z: f.pos.z }; this.blind = 0 } else this.blind = (this.blind ?? 0) + dt
        if (this.blind > 3 && !this.atk && !this.boss && (!f || dist(f.pos, this.pos) > 7)) { this.state = 'seek'; this.t = 7; this.anim?.stop() } else if (this.shaken(f)) [vx, vz, fx] = [0, 0, this.yaw]
        else if (!f || hypot(this.pos.x - lair.x, this.pos.z - lair.z) > reach) { this.lost += dt; if (this.lost > (f ? .4 : 1.6)) { this.state = 'return'; this.atk = null; this.anim?.stop() } } else { this.lost = 0; if (this.atk) [vx, vz, fx] = this.attacking(dt * (this.st.slow > 0 ? .6 : 1), f); else [vx, vz, fx] = this.approach(dt, f) }
      } else if (this.state === 'seek') { // gå till den plats där målet syntes sist och se sig om
        this.t -= dt; const q = this.target(), l = this.last ?? this.home; if (q && dist(q.pos, this.pos) < this.sight * 1.1 && this.sees(q, dt)) { this.state = 'fight'; this.blind = 0; popup({ x: this.pos.x, y: this.pos.y + this.height + .5, z: this.pos.z }, '!', 'alarm') }
        else if (dist(this.pos, l) > 1.6 && this.t > 0) { fx = steer(this, l, dt); vx = sin(fx) * D.speed * .7; vz = cos(fx) * D.speed * .7 } else { fx = this.yaw + sin(G.time * 1.6 + this.home.x) * .05; if (this.anim && !this.anim.clip) this.anim.play('look'); if (this.t < 0) { this.state = 'return'; this.anim?.stop() } }
      } else if (this.state === 'flee') { this.t -= dt; const y = feel(this.pos, heading(this.scare?.pos ?? P, this.pos) + sin(G.time * 3 + this.home.x) * .5); vx = sin(y) * D.speed * 1.25; vz = cos(y) * D.speed * 1.25; fx = y; if (this.t < 0) { this.state = 'return' } }
      else { const d = dist(this.pos, this.home); this.hp = min(this.max, this.hp + this.max * .25 * dt); if (d < 1.5) this.state = 'idle'; else { fx = steer(this, this.home, dt); vx = sin(fx) * D.speed * 1.2; vz = cos(fx) * D.speed * 1.2 } }
      if (!this.atk) { // håll isär flocken
        for (const o of G.enemies) if (o !== this && !o.dead && o.active && !o.dragon) { const q = this.pos.x - o.pos.x, w = this.pos.z - o.pos.z, l = hypot(q, w), m = this.r + o.r + .35; if (l < m && l > .001) { vx += q / l * (m - l) * 6; vz += w / l * (m - l) * 6 } }
      }
      if (!this.fly) for (const o of G.fighters) if (o.alive) { const q = this.pos.x - o.pos.x, w = this.pos.z - o.pos.z, l = hypot(q, w) || .01, m = this.r + o.r + .25; if (l < m) { vx += q / l * (m - l) * 14; vz += w / l * (m - l) * 14 } }
      vx *= k; vz *= k
    } else if (this.atk && !this.boss) this.atk = null
    // städer och byar är fredade
    const z = sanctuary(this.pos.x, this.pos.z); if (z.d < 1.5) { const q = (1.5 - z.d) * 5 + 1; vx += z.nx * q; vz += z.nz * q; if (z.d < -.5) { this.pos.x += z.nx * dt * 9; this.pos.z += z.nz * dt * 9 } if (this.state === 'fight' && !this.boss) this.lost += dt * .5 }
    if (this.fly) { this.fly.t += dt; const u = clamp(this.fly.t / this.fly.d); this.air = sin(u * PI) * this.fly.h; this.vy = 0; vx = this.fly.vx; vz = this.fly.vz; if (u >= 1) { this.fly = null; this.air = 0 } }
    this.physics(dt, vx, vz); speed = hypot(vx, vz); this.yaw = turn(this.yaw, fx, dt * (this.atk ? this.turnRate ?? 6 : 8)); this.rig.root.rotation.y = this.yaw
    if (this.st.frozen > 0) return
    this.draw(dt, speed)
    if (this.weight > 3 && speed > 1) { this.stepT = (this.stepT ?? 0) + dt * speed; if (this.stepT > 3.4) { this.stepT = 0; G.audio.play('stomp', this.pos); if (far < 14) G.shake = max(G.shake, .08) } }
  }

  /** Fri sikt till målet? Kollas några gånger i sekunden. */
  sees(f, dt) { if (!f) return this.los = false; if ((this.eye -= dt) < 0) { this.eye = .28; this.los = dist(f.pos, this.pos) < 4 || clear(this.pos, f.pos, true) } return this.los }
  /** Den som kan fäkta tar emot slag framifrån och svarar direkt. Tunga slag går igenom. */
  guarded(o) {
    if (this.wit < 3 || this.def.keep || this.atk || this.state !== 'fight' || o.dot || o.heavy || !o.src?.pos || this.st.stun > 0 || (this.tired ?? 0) > G.time) return 1
    if (abs(angle(heading(this.pos, o.src.pos) - this.yaw)) > .9 || random() > .16 + this.wit * .05) return 1
    this.tired = G.time + 2.6; this.wait = .12; G.audio.play('clang', this.pos, .8); G.fx.spark(V(this.pos.x + sin(this.yaw) * .6, this.pos.y + this.height * .6, this.pos.z + cos(this.yaw) * .6), '#ffe6a8', { n: 9 }); popup({ x: this.pos.x, y: this.pos.y + this.height, z: this.pos.z }, 'Blocked', 'dim'); this.anim?.play('parry', { speed: 1.4 }); return .18
  }
  /** Klipska fiender dricker, helar varandra och går undan från en pil. */
  cunning(f, d) {
    if (this.wit < 3 || this.atk || this.fly || !f) return false
    if (!this.boss && !this.drank && this.hp < this.max * .38 && d > 5 && this.def.voice === 'human') { this.drank = true; this.anim.play('eat', { speed: 1.1 }); this.sipping = 1.1; popup({ x: this.pos.x, y: this.pos.y + this.height + .4, z: this.pos.z }, 'Drinking', 'dim') }
    if (this.type === 'goblinthrower' && !(this.cds.mend > 0)) { const pal = G.enemies.find(e => e !== this && !e.dead && e.active && !e.dragon && e.hp < e.max * .5 && dist(e.pos, this.pos) < 14); if (pal) { this.cds.mend = 9; this.anim.play('throw'); const o = V(this.pos.x, this.pos.y + 1.2, this.pos.z), me = this; shoot({ team: 'e', victims: [], pos: o, vel: lob(o, pal.pos, .7, 17), g: 17, r: .1, life: 1, mesh: new T.Mesh(new T.SphereGeometry(.14, 8, 6), flat('#d9737c')), onHit() {}, onGround() { if (pal.dead) return; pal.hp = min(pal.max, pal.hp + pal.max * .3); popup(pal.pos, '+' + Math.round(pal.max * .3), 'heal'); G.fx.puff(V(pal.pos.x, pal.pos.y + 1, pal.pos.z), ['#e8a0a8', '#f3d0c8'], { n: 10, size: .3 }); G.audio.play('glass', pal.pos, .6); void me } }); this.wait = .8; return true } }
    if (this.nimble < .4 && threat(this, .42) && random() < this.wit * .13) { this.nimble = 1.6; const y = heading(this.pos, f.pos) + this.side * 1.6; this.side *= -1; this.fly = { t: 0, d: .26, h: .25, vx: sin(y) * 8, vz: cos(y) * 8 }; G.audio.play('dash', this.pos, .4) }
    return false
  }
  /** Kvick nog att kliva undan när man laddar ett slag eller när en pil är på väg. Den som är svårt sårad backar en gång och ropar på hjälp. */
  shaken(f) {
    const D = this.def; if (this.boss || !f || this.atk) return false
    if ((this.nimble = (this.nimble ?? 1) - .016) < 0 && ['wolf', 'goblin', 'goblinthrower', 'bandit', 'banditarcher'].includes(this.type) && !this.fly) { const a = f.action, d = dist(f.pos, this.pos), swing = a && a.t < .2 && f.casts !== this.saw && d < 5 && abs(angle(heading(f.pos, this.pos) - f.yaw)) < .6; if (swing) { this.saw = f.casts; if (random() < (this.tier ? .42 : .26)) { this.nimble = 2.2; const y = heading(this.pos, f.pos) + this.side * 1.9; this.fly = { t: 0, d: .28, h: .4, vx: sin(y) * 9, vz: cos(y) * 9 }; this.anim?.play(random() < .5 && this.anim ? 'flip' : 'look', { speed: 2 }); G.audio.play('dash', this.pos, .5); G.fx.puff(this.pos, '#cbb99c', { n: 5, size: .25 }); this.side *= -1 } } }
    if (!this.cried && this.hp < this.max * .24 && D.circle && D.voice !== 'orc') { this.cried = true; const pal = G.enemies.filter(e => e !== this && !e.dead && !e.dragon && e.state !== 'fight' && dist(e.pos, this.pos) < 34); if (pal.length) { this.scare = f; this.state = 'flee'; this.t = 2.4; for (const e of pal) e.alert(f, true); popup({ x: this.pos.x, y: this.pos.y + this.height + .5, z: this.pos.z }, 'Help!', 'dim'); G.audio.voice(this.voice, 'alert', this.pos); return true } }
    return false
  }
  idle(dt) {
    this.t -= dt; const post = this.post
    // vargar jagar sin egen middag
    if (this.type === 'wolf' && !(this.hunger > G.time)) { const q = this.quarry && !this.quarry.dead && dist(this.quarry.pos, this.home) < 45 ? this.quarry : (this.quarry = random() < dt * .3 ? G.animals.find(a => !a.dead && a.active && a.shy && dist(a.pos, this.pos) < 17) : null); if (q) { const y = steer(this, q.pos, dt); if (dist(q.pos, this.pos) < 1.5) { q.take(30, { src: this, stun: .3 }); this.howlT = 0; G.audio.play('munch', this.pos); this.hunger = G.time + (q.dead ? 90 : 1.2) } return [sin(y) * this.def.speed, cos(y) * this.def.speed, y] } }
    if (post === 'fire') { this.yaw = heading(this.pos, this.camp); if (this.anim.name !== 'sit' && dist(this.pos, this.home) < 1) this.anim.play('sit'); if (random() < dt * .05) this.anim.express(2, .8); if (dist(this.pos, this.home) < 1) return [0, 0, this.yaw] }
    if (this.type === 'wolf' && !this.goal && random() < dt * .05) { this.howlT = 2.2; G.audio.voice('wolf', 'alert', this.pos) } if (post === 'camp' && this.anim && !this.anim.clip && !this.goal && random() < dt * .16) { const q = pick(['laugh', 'cheer', 'look', 'stretch', 'talk1']); this.anim.play(q); this.revel = q === 'cheer' ? 3 : 0; if (q === 'laugh') G.audio.voice(this.voice, 'attack', this.pos, 1.2) } if (this.revel > 0 && (this.revel -= dt) <= 0) this.anim.stop()
    if (post === 'guard') { const d = dist(this.pos, this.home); if (d < .8) return [0, 0, this.facing + sin(G.time * .5 + this.home.x) * .6] }
    if (this.t <= 0) { this.t = range(2.5, 6); const a = random() * TAU, r = range(1, post ? 5 : 8); this.goal = random() < .35 ? null : V(this.home.x + sin(a) * r, 0, this.home.z + cos(a) * r) }
    const g = post === 'fire' || post === 'guard' ? this.home : this.goal; if (!g || dist(g, this.pos) < .7) return [0, 0, this.yaw]
    const y = steer(this, g, dt), v = this.def.speed * .32; return [sin(y) * v, cos(y) * v, y]
  }

  approach(dt, f) {
    const D = this.def, d = dist(this.pos, f.pos) - f.r, direct = heading(this.pos, f.pos), way = steer(this, f.pos, dt), y = detour(this) ? way : direct, facing = abs(angle(y - this.yaw)) < .5
    if (this.leaderTick(dt, f, d)) return [0, 0, y]
    if (this.sipping > 0) { this.sipping -= dt; if (this.sipping <= 0) { this.hp = min(this.max, this.hp + this.max * .35); popup(this.pos, '+' + Math.round(this.max * .35), 'heal'); G.audio.play('bubble', this.pos) } return [-sin(y) * D.speed * .4, -cos(y) * D.speed * .4, y] }
    if (this.cunning(f, d)) return [0, 0, y]; if (this.wit > 2 && f.anim?.name === 'eat' && d < 7) this.wait = min(this.wait, .05) // den som dricker får inte vara ifred
    if (detour(this)) return [sin(y) * D.speed, cos(y) * D.speed, y] // något står i vägen: gå runt det först
    if (this.wait <= 0 && facing && (this.los || !D.keep)) {
      const busy = tokens.get(f) ?? 0, ok = D.attacks.filter(a => (this.cds[a.clip ?? a.id] ?? 0) <= 0 && d < a.range + (a.ranged ? 0 : this.r * .3) && d > (a.min ?? 0))
      if (ok.length && (this.boss || ok[0].ranged || busy < 3 || this.st.rage > 0 && busy < 6)) { this.begin(this.wit > 1 ? choose(this.type, ok) : pick(ok), f); return [0, 0, y] }
    }
    const v = D.speed, keep = D.keep
    if (keep) { this.side = random() < dt * .3 ? -this.side : this.side; const back = d < keep * .6 ? -1 : d > keep * 1.35 ? 1 : 0; return [(sin(y) * back + cos(y) * this.side * .45) * v * .8, (cos(y) * back - sin(y) * this.side * .45) * v * .8, y] }
    const reach = min(...D.attacks.filter(a => !a.ranged && !a.min).map(a => a.range)) * .8
    if (D.circle && (tokens.get(f) ?? 0) >= 3 && d < D.circle + 1.5) { // vänta på sin tur, i ring runt målet
      if (random() < dt * .25) this.side *= -1; const q = clamp((d - D.circle) * .7, -1, 1); return [(sin(y) * q + cos(y) * this.side * .8) * v * .5, (cos(y) * q - sin(y) * this.side * .8) * v * .5, y] }
    // flocken sprider ut sig och kommer från sidorna i stället för på ett led
    if (d > reach) { const mob = D.circle || this.wit > 1 ? G.enemies.filter(e => e.state === 'fight' && !e.dead && e.active && !e.def?.keep && !e.dragon && e.focus === f && dist(e.pos, f.pos) < 13) : [], i = mob.indexOf(this)
      // var och en tar sin plats runt målet, den klipska helst bakom ryggen
      if (i >= 0 && mob.length > 1 && d < 11) { const base = f.yaw + PI, a = base + (i - (mob.length - 1) / 2) * min(1.5, TAU / mob.length), px = f.pos.x + sin(a) * (reach + f.r), pz = f.pos.z + cos(a) * (reach + f.r), l = hypot(px - this.pos.x, pz - this.pos.z); if (l > 1.2) { let g = Math.atan2(px - this.pos.x, pz - this.pos.z); if (abs(angle(g - y)) < .5 && d < reach + 2.5 && abs(angle(heading(f.pos, this.pos) - a)) > 1) g = y + this.side * 1.2; return [sin(g) * v, cos(g) * v, y] } }
      const pack = mob.length > 1, q = pack ? y + this.side * this.arc * clamp((d - reach) / 7) : y; return [sin(q) * v, cos(q) * v, y] }
    if (this.wait > 0 && D.circle) return [cos(y) * this.side * v * .35, -sin(y) * this.side * v * .35, y]
    return [0, 0, y]
  }

  begin(a, f) {
    const c = a.clip && clips[a.clip], sp = (a.speed ?? 1) * (this.st.rage > 0 ? 1.18 : 1); this.atk = { a, f, t: 0, hit: (c ? c.hit ?? .5 : a.hit) / sp, dur: (c ? c.dur : a.dur) / sp, fired: false, sp, hold: this.wit > 2 && !a.ranged && !a.leap && !a.whirl && random() < habits().dodge * .16 * this.wit ? range(.22, .45) : 0 }
    this.anim?.play(a.clip, { speed: sp }); this.anim?.express(2, this.atk.dur); if (!a.ranged && !this.boss) tokens.set(f, (tokens.get(f) ?? 0) + 1)
    G.audio.voice(this.voice, 'attack', this.pos, this.size ?? 1); const T0 = this.atk
    if (a.leap) { const lead = .35, p = V(f.pos.x + (f.vx ?? 0) * lead, 0, f.pos.z + (f.vz ?? 0) * lead), z = sanctuary(p.x, p.z); if (z.d < 2) { p.x += z.nx * (2 - z.d); p.z += z.nz * (2 - z.d) } p.y = height(p.x, p.z); T0.land = p; G.fx.warn('fill', p, a.reach, T0.hit) }
    else if (a.warn) G.fx.warn('fill', this.pos.clone(), a.reach, T0.hit)
    if (a.whirl) T0.pulses = [.25, .5, .75, 1].map(k => k * T0.dur * .85)
  }
  attacking(dt, f) {
    const A = this.atk, a = A.a, D = this.def; if (A.hold > 0 && A.t > A.hit - .36) { A.hold -= dt; if (this.anim) this.anim.speed = .06; if (A.hold <= 0 && this.anim) this.anim.speed = A.sp; dt *= .06 } A.t += dt; const y = heading(this.pos, A.f.pos), before = A.t < A.hit - .16; let vx = 0, vz = 0, fx = before ? y : this.yaw; this.turnRate = before ? (this.boss ? 5 : 4) : .5
    // blänk strax innan träffen, läsbart även mitt i en folksamling
    if (!A.glint && A.t > A.hit - .3) { A.glint = true; const b = this.rig.bones.wpn ?? this.rig.bones.head, p = V(0, D.blade ? D.blade[1] : .2, 0); if (b) { b.updateWorldMatrix(true, false); G.fx.icon(p.applyMatrix4(b.matrixWorld), 'star', a.ranged ? '#ffe08a' : '#ff8a6a', { size: this.boss ? 2 : 1, life: .22, rise: 0, turn: 6, pop: true }) } }
    if (a.leap && !A.jump && A.t > A.hit * .4) { A.jump = true; const d = A.hit * .6; this.fly = { t: 0, d, h: 3 + dist(this.pos, A.land) * .16, vx: (A.land.x - this.pos.x) / d, vz: (A.land.z - this.pos.z) / d }; G.audio.play('dash', this.pos, 1.4); G.fx.puff(this.pos, '#cbb99c', { n: 10, size: .5, speed: 3 }) }
    if (a.id && !A.jump && A.t > A.hit - .34) { A.jump = true; const l = max(0, dist(this.pos, A.f.pos) - .8), d = .34; if (a.lunge) this.fly = { t: 0, d, h: this.rig.kind === 'slime' ? 1.7 * (this.boss ? 2.4 : 1) : .6, vx: sin(this.yaw) * min(l, a.range) / d, vz: cos(this.yaw) * min(l, a.range) / d } }
    else if (a.lunge && !a.id && A.t > A.hit - .17 && A.t < A.hit) { const v = a.lunge / .17; vx = sin(this.yaw) * v; vz = cos(this.yaw) * v }
    if (a.whirl) { vx = sin(y) * D.speed * .75; vz = cos(y) * D.speed * .75; while (A.pulses.length && A.t > A.pulses[0]) { A.pulses.shift(); G.audio.play('swingHeavy', this.pos); this.reach(a) } }
    else if (!A.fired && A.t >= A.hit) { A.fired = true; if (a.ranged === 'soul' || a.ranged === 'web' || a.ranged === 'summon') this.sorcery(a, A.f); else if (a.ranged) this.fire(a, A.f); else { if (!a.id) G.audio.play('swingHeavy', this.pos, .8); this.reach(a); if (a.shock) { const p = a.shock === true || a.leap ? this.pos : V(this.pos.x + sin(this.yaw) * a.reach * .75, 0, this.pos.z + cos(this.yaw) * a.reach * .75); G.fx.shock(V(p.x, height(p.x, p.z), p.z), a.shock === true ? a.reach : a.shock); G.audio.play(this.boss || a.shock === true ? 'boom' : 'thunk', this.pos, .8); const d = dist(this.pos, G.player.pos); if (this.weight > 2) G.shake = max(G.shake, clamp(.5 - d * .03)) } } }
    if (A.t >= A.dur) { this.cds[a.clip ?? a.id] = a.cd * range(.85, 1.25); this.wait = range(.25, .8) * (this.boss ? .7 : 1); this.atk = null; const n = a.chain && random() < .6 && D.attacks.find(q => q.clip === a.chain); if (n && dist(this.pos, f.pos) < n.range + 2) this.begin(n, f) }
    return [vx, vz, fx]
  }
  reach(a) {
    const k = (this.st.rage > 0 ? 1.2 : 1) * this.force; let hits = 0
    for (const f of [...G.fighters]) { const d = dist(f.pos, this.pos); if (!f.alive || d > a.reach + f.r || abs(angle(heading(this.pos, f.pos) - this.yaw)) > a.half && d > .9 || f.pos.y - this.pos.y > (a.jumpable ? 1 : 2.4)) continue; if (f.hurt(a.dmg * k * range(.9, 1.1), { src: this, kb: a.kb, stun: a.dmg > 40 ? .45 : 0 }) === 'hit') { hits++; if (f === G.player) landed() } }
    if (this.wit > 1 && this.focus && dist(this.focus.pos, this.pos) < 12) teach(this.type, a.clip ?? a.id, hits)
  }
  fire(a, f) {
    const y = this.yaw, o = V(this.pos.x + sin(y) * .8, this.pos.y + this.height * .75, this.pos.z + cos(y) * .8), d = dist(o, f.pos), t = clamp(d / (a.ranged === 'spear' ? 24 : a.ranged === 'arrow' ? 36 : 15), .15, 1.3), to = V(f.pos.x + (f.vx ?? 0) * t * .7, f.pos.y + .9, f.pos.z + (f.vz ?? 0) * t * .7), dart = a.ranged === 'spear' || a.ranged === 'arrow', g = dart ? 9 : 17, src = this; G.audio.play('swing', this.pos)
    const m = a.ranged === 'rock' ? new T.Mesh(new T.DodecahedronGeometry(.5), toon({ color: '#77707f' })) : a.ranged === 'flask' ? new T.Mesh(new T.SphereGeometry(.16, 8, 6), flat('#b7d14f')) : a.ranged === 'arrow' ? shaft() : spear(); if (a.ranged === 'arrow') G.audio.play('arrow', this.pos)
    const land = p => { const q = V(p.x, height(p.x, p.z), p.z); if (a.ranged === 'rock') { G.audio.play('stone', q, 1.3); G.fx.shock(q, 2.6); G.fx.chunk(q, '#77707f', { n: 10, size: .2 }) } else if (a.ranged === 'flask') { G.audio.play('glass', q); G.fx.puff(V(q.x, q.y + .5, q.z), ['#b7d14f', '#7f9a3a'], { n: 14, size: .5, speed: 3 }) } if (!dart) for (const h of [...G.fighters]) if (dist(h.pos, q) < 2.4 && h.pos.y - q.y < 1.6) h.hurt(a.dmg * src.force, { from: q, src, kb: 5, elem: a.ranged === 'flask' ? 'poison' : null }) }
    shoot({ team: 'e', pos: o, vel: lob(o, to, t, g), g, r: .25, life: 4, mesh: m, spin: dart ? 0 : 9, stick: dart, onHit(h, p) { if (dart) h.hurt(a.dmg * src.force, { src, from: p.pos.clone().sub(p.vel), kb: 5 }); else land(p.pos) }, onGround(p) { dart ? G.audio.play('thunk', p.pos, .6) : land(p.pos) } })
  }

  /** Själar, nät och de som kallas upp ur golvet. */
  sorcery(a, f) {
    const y = this.yaw, o = V(this.pos.x + sin(y) * this.r, this.pos.y + this.height * .62, this.pos.z + cos(y) * this.r), src = this
    if (a.ranged === 'summon') { const [type, n] = a.brood, kin = G.enemies.filter(e => e.born === this && !e.dead).length; G.audio.play('horn', this.pos, .6); G.fx.shock(this.pos, 7, '#b48aff', .8); for (let i = 0; i < n && kin + i < n + 2; i++) { const b = this.yaw + (i - (n - 1) / 2) * .8, x = this.pos.x + sin(b) * (this.r + 3.4), z = this.pos.z + cos(b) * (this.r + 3.4); if (blocked(x, z, .6)) continue; const e = new Enemy(type, x, z, { tier: max(0, (this.tier ?? 0) - 1), deep: this.deep, born: this }); e.respawn = 1e9; e.xp = Math.round(e.xp * .25); e.gold = 0; G.enemies.push(e); G.fx.pillar(e.pos, .8, 4, '#b48aff', .7); e.show(true); e.alert(f, true) } return }
    const web = a.ranged === 'web', fan = a.fan ?? 1, col = web ? '#e6e0f0' : this.blood; G.audio.play(web ? 'swing' : 'ice', this.pos, .8); for (let i = 0; i < fan; i++) { const d = dist(o, f.pos), sp = web ? 15 : 13.5, t = d / sp, q = heading(o, { x: f.pos.x + (f.vx ?? 0) * t * .5, z: f.pos.z + (f.vz ?? 0) * t * .5 }) + (i - (fan - 1) / 2) * .2, m = new T.Mesh(web ? new T.IcosahedronGeometry(.3, 1) : new T.OctahedronGeometry(.26), flat(col)); shoot({ team: 'e', pos: o.clone(), vel: V(sin(q) * sp, (f.pos.y + 1 - o.y) / max(.3, t), cos(q) * sp), g: 0, r: .34, life: 3.2, mesh: m, spin: 7, onHit(h, p) { h.hurt(a.dmg * src.force, { src, from: p.pos.clone().sub(p.vel), kb: web ? 0 : 4 }); if (web) { h.slow = max(h.slow, 2.6); G.fx.puff(p.pos, '#e6e0f0', { n: 10, size: .3 }) } else G.fx.explode(p.pos, 1, [col, '#ffffff']) }, onGround(p) { G.fx.puff(p.pos, col, { n: 6, size: .25 }) } }) }
  }
  /** Generaler styr sina trupper. */
  leaderTick(dt, f, d) { if (!this.leader || !this.camp) return false; this.rallyT = (this.rallyT ?? 14) - dt; if (this.rallyT <= 0 && d > 3) { this.rally(); return true } return false }
  rally(first) {
    if (this.dead || first && this.rallied) return; this.rallied = true; this.rallyT = 21; this.state = 'fight'; this.lost = 0; if (this.anim.name === 'sit') this.anim.stop(); this.atk = null; this.anim.play('roar', { speed: .75 }); this.wait = 1.5
    G.audio.play('horn', this.pos, 1.5); G.audio.voice(this.voice, 'alert', this.pos, this.size); G.fx.shock(this.pos, 14, '#e2694c', .8); G.shake = max(G.shake, .25)
    G.hud.shout(this.name, first ? this.type === 'banditking' ? '“A guest! Relieve them of everything.”' : pick(['“INTRUDERS! To arms!”', '“Meat has walked into the camp!”']) : this.type === 'banditking' ? pick(['“Redscarves! Earn your share!”', '“Cut their purse strings first!”']) : pick(['“ALL OF YOU! CHARGE!”', '“Surround them, you slugs!”', '“No one eats until they are dead!”']))
    for (const a of G.enemies) if (a.camp === this.camp && a !== this && !a.dead && a.state !== 'flee') { a.alert(this.focus ?? G.player, true); if (!first) { a.apply('rage', 8); a.hp = min(a.max, a.hp + a.max * .15) } }
  }
  onDie() {
    this.atk = null; this.fly = null; this.trail?.update(.5, false); if (this.anim) { this.anim.play(random() < .5 ? 'die' : 'die2'); this.anim.express(1, 99) } this.squash = .2; this.corpseT = this.boss ? 90 : 50; this.respawn = this.camp || this.deep || this.born ? 1e9 : 95; if (this.deep) G.deepDeath?.(this)
    if (this.leader && this.camp) { this.camp.fallen = G.time; s.camps[this.camp.id] = (s.camps[this.camp.id] ?? 0) + 1; for (const a of G.enemies) if (a.camp === this.camp && !a.dead) { a.interrupt(); a.state = 'flee'; a.t = range(3, 7); a.hp = min(a.hp, a.max * .55); a.anim?.express(3, 5) } G.hud.tell('Their leader has fallen. The rest are panicking!') }
  }
  deadTick(dt, far) {
    this.respawn -= dt; if (this.corpseT > 0) { if (this.corpseTick(dt)) { if (this.anim) this.anim.update(dt); else this.rig.animate(dt, { dead: true }); this.physics(dt); this.trail?.update(dt, false) } }
    else if (this.respawn <= 0 && far > 34) this.revive()
  }
  revive() { this.dead = false; this.carved = false; this.hp = this.max; this.state = 'idle'; this.st = {}; this.rallied = false; this.rallyT = 14; this.anim?.stop(); this.anim && (this.anim.moodT = 0); this.push.set(0, 0, 0); this.pos.set(this.home.x, height(this.home.x, this.home.z), this.home.z); this.rig.root.rotation.set(0, this.yaw, 0); this.show(false) }

  draw(dt, speed) {
    const A = this.atk
    if (this.anim && this.st.stun <= 0 && this.state === 'fight' && this.anim.name && ['sit', 'cheer', 'laugh', 'look', 'stretch', 'talk1'].includes(this.anim.name)) this.anim.stop()
    if (this.anim) { if (this.st.stun > 0 && this.anim.name !== 'stun' && this.anim.name !== 'hurt') this.anim.play('stun'); if (!(this.st.stun > 0) && this.anim.name === 'stun') this.anim.stop(); this.anim.update(dt, { idle: this.state === 'idle' && !this.post, speed: speed / (this.rig.scale > 1.4 ? this.rig.scale * .75 : 1), stride: this.def.stride ?? 1, air: this.air > .6 && !A, still: !!A }); if (this.trail) this.trail.update(dt, this.anim.trailing, this.rig.bones.wpn, ...this.def.blade); return }
    if (this.rig.kind === 'slime') { const p = A ? A.t / A.hit : 0; this.rig.animate(dt, { speed, squash: A ? p < .55 ? 1 - p * .75 : A.t < A.hit ? 1.55 : .5 : 1 }) }
    else { const p = A ? A.t / A.hit : 0, q = A?.a.id === 'pounce'; this.rig.animate(dt, { speed: A ? 0 : speed, crouch: A && p < .5 ? (q ? 1 : .35) : 0, bite: A ? p > .3 && A.t < A.hit + .06 ? 1 : 0 : this.state === 'fight' ? .18 : 0, up: this.fly ? 1 : 0, hurt: this.st.stun > 0 ? 1 : 0, howl: (this.howlT = (this.howlT ?? 0) - dt) > 0 ? 1 : 0 }) }
  }
}
function shaft() { const g = new T.Group(); g.add(new T.Mesh(new T.CylinderGeometry(.022, .022, .9, 5).rotateX(PI / 2), toon({ color: '#6d4634' })), new T.Mesh(new T.ConeGeometry(.06, .2, 5).rotateX(PI / 2).translate(0, 0, .5), flat('#d9dde0')), new T.Mesh(new T.BoxGeometry(.13, .012, .18).translate(0, 0, -.38), flat('#c0453f'))); return g }
function spear() { const g = new T.Group(); g.add(new T.Mesh(new T.CylinderGeometry(.03, .03, 1.9, 5).rotateX(PI / 2), toon({ color: '#6d4634' })), new T.Mesh(new T.OctahedronGeometry(.12).scale(.7, .4, 2.4).translate(0, 0, 1.05), toon({ color: '#8e939c' }))); return g }

useEnemy(Enemy)
/** Anteckningar om alla monster i världen. Kroppen kommer först när någon är nära. */
export const lairs = new Dens({ near: 135, far: 185, per: 2,
  make(r) { const e = new Enemy(r.type, r.x, r.z, r.extra); if (r.extra?.camp) { e.yaw = r.yaw; if (r.boss) r.extra.camp.leader = e } G.enemies.push(e); return e },
  drop(r) { const e = r.e; if (e.state === 'fight' && !e.dead) return false; if (e.dead) { if (r.extra?.camp) r.gone = true; else r.until = G.time + max(0, e.respawn) } e.trail?.remove(); if (e.hare) discard(e.hare); discard(e.rig); const i = G.enemies.indexOf(e); if (i >= 0) G.enemies.splice(i, 1) },
})
/** Hur farlig trakten är: 0 kring huvudstaden, 2 längst bort. */
export const tierAt = (x, z) => { const r = hypot(x, z); return r < 620 ? 0 : r < 1150 ? 1 : 2 }
/** Allt som hamnar för nära en stad flyttas utåt. */
export function populate() {
  const R = rng(4242)
  const put = (type, x, z) => { const q = sanctuary(x, z); if (q.d < 9) { x += q.nx * (9 - q.d); z += q.nz * (9 - q.d) } if (peaks.some(p => hypot(p.x - x, p.z - z) < p.flat + 10) || camps.some(c => hypot(c.x - x, c.z - z) < c.r + 10)) return; lairs.add({ type, x, z, extra: { tier: tierAt(x, z) } }) }
  // slemmisar nära stadens portar, farligare saker längre bort
  for (const [x, z] of [[-122, 24], [-126, -4], [-118, 40], [-136, 6], [124, 26], [120, -6], [134, 40], [-24, 126], [22, 128], [-40, 134], [38, 138], [8, 146], [-140, 60], [142, 58], [-160, 20], [156, 20]]) put('slime', x, z)
  const spread = (type, n, lo, hi, size, mix, ok) => { for (let i = 0, k = 0; i < n * 30 && k < n; i++) { const a = R() * TAU, r = Math.sqrt(R.range(lo * lo, hi * hi)), x = sin(a) * r, z = cos(a) * r, h = height(x, z); if (shore(x, z) < 20 || h < -1.6 || h > 24 || sanctuary(x, z).d < 22 || camps.some(c => hypot(c.x - x, c.z - z) < c.r + 26) || [...peaks, ...ranges].some(p => hypot(p.x - x, p.z - z) < p.flat + 30) || ok && !ok(realmAt(x, z), biome(x, z))) continue; k++; for (let j = 0; j < size; j++) put(mix && j >= size - 1 ? mix : type, x + R.range(-6, 6), z + R.range(-6, 6)) } }
  spread('slime', 9, 130, 240, 3); spread('wolf', 15, 150, 520, 4); spread('goblin', 10, 180, 520, 4, 'goblinthrower'); spread('golem', 10, 200, 520, 1); spread('orc', 11, 230, 530, 3, 'orcspear'); spread('bandit', 7, 200, 520, 3, 'banditarcher')
  // resten av kontinenten, med olika faror i olika länder
  spread('slime', 45, 560, 1760, 3, null, r => r !== 'beast'); spread('wolf', 95, 560, 1760, 4, null, (r, b) => r !== 'beast' && b !== 'savanna'); spread('goblin', 70, 560, 1760, 4, 'goblinthrower', r => r !== 'human'); spread('golem', 75, 560, 1760, 1); spread('orc', 80, 560, 1760, 3, 'orcspear', r => r !== 'human'); spread('bandit', 70, 560, 1760, 3, 'banditarcher', r => r !== 'elf')
  for (const [x, z] of [[122, -118], [140, -96], [106, -112]]) put('golem', x, z)
  for (const c of camps) fill(c, R)
}
function fill(c, R) {
  const orc = c.kind === 'orc', tier = tierAt(c.x, c.z), add = (type, a, r, extra, boss) => lairs.add({ type, x: c.x + sin(a) * r, z: c.z + cos(a) * r, yaw: a + PI, boss, near: 175, far: 235, extra: { camp: c, tier, ...extra } })
  let left = c.count; const melee = { orc: 'orc', goblin: 'goblin', bandit: 'bandit' }[c.kind], far = { orc: 'orcspear', goblin: 'goblinthrower', bandit: 'banditarcher' }[c.kind]
  add(c.boss, c.gate + PI, 4.6, { post: 'guard', facing: c.gate, name: c.bossName }, true).yaw = c.gate
  for (const s2 of [-1, 1]) for (const q of [0, 1]) { add(q ? far : melee, c.gate + s2 * (.14 + q * .1), c.r + (q ? -2 : 2), { post: 'guard', facing: c.gate }); left-- }
  const ring = orc ? 8 : 4; for (let i = 0; i < ring; i++) { add(melee, c.gate + (i + .5) / ring * TAU, orc ? 3.9 : 2.8, { post: 'fire' }); left-- }
  for (let i = 0; i < left; i++) add(i % 4 === 3 ? far : melee, c.gate + R.range(.5, TAU - .5), R.range(6.5, c.r - 6), { post: 'camp' })
}
export function updateEnemies(dt) {
  study(dt); lairs.update(dt); tokens.clear(); for (const e of G.enemies) if (e.atk && !e.boss && e.atk.f && !e.atk.a?.ranged) tokens.set(e.atk.f, (tokens.get(e.atk.f) ?? 0) + 1)
  for (const e of [...G.enemies]) e.update(dt)
  for (const c of camps) if (c.fallen && G.time - c.fallen > 420 && dist(c, G.player.pos) > 130) { c.fallen = 0; for (const r of lairs.list) if (r.extra?.camp === c) { r.gone = false; if (r.e?.dead) r.e.revive() } }
}
