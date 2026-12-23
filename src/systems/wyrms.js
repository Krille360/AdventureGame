/**
 * Drakarnas sinne. Var och en har sin smak, så samma drake kan tåla en hjälte
 * och avsky nästa. Det som händer på berget minns den för alltid.
 */
import { G } from '../core/game.js'
import { s } from '../core/state.js'
import { habits } from '../combat/habits.js'
import { clamp, pick, rng } from '../core/math.js'

export const souls = [
  { base: 4, spread: 38, likes: { elf: 24, mage: 12, hunter: 6, beast: -4 }, who: 'I am Isryn. I was old when this ice was rain. I keep the winter in, so that you may have summers.', why: 'It is quiet up here. Snow does not ask questions. You do.', humans: 'You melt things. Then you are surprised that it is wet.', proud: 'Patience', gift: 'frost',
    woken: '“You climbed my mountain. How brave. How short.”', calm: ['“Stay where you are. Good. Now breathe, and tell me why you climbed.”', '“You did not draw. Interesting. Sit, small warm thing.”'], warm: ['“You again. The snow told me an hour ago.”'], angry: '“I offered you silence and you brought steel.”' },
  { base: -30, spread: 45, likes: { beast: 26, knight: 14, swordsman: 10, human: -8, elf: -8 }, who: 'RAUK! First fire, last word! Every forge in your valley is a spark I sneezed.', why: 'The mountain is warm. The view is good. The goats are slow. What else is there?', humans: 'You taste of worry. But some of you hit hard. I respect hitting hard.', proud: 'Courage', gift: 'fire',
    woken: '“Another snack with a sword.”', calm: ['“HA! It walks up to my nose and does not wet itself! Speak, snack.”', '“I am full. You are lucky. Be funny, or be gone.”'], warm: ['“MY FRIEND WITH THE TINY WEAPON! Come, come, lie about something!”'], angry: '“FINALLY! I was getting bored of talking!”' },
  { base: 26, spread: 34, likes: { hunter: 8, alchemist: 10, mage: 6, elf: 6 }, who: 'Lumi, they call me. I count the nights so that none gets lost. You would be surprised how many try.', why: 'From here I can see all your lamps go out, one by one. It is the best part of the day.', humans: 'You are so brief, and still you plant trees. I could watch that for a thousand years. I have.', proud: 'Kindness', gift: 'moon',
    woken: '“You woke me. At this hour.”', calm: ['“Hush. You will wake the moon. Come closer, I do not bite before midnight.”', '“A visitor. How lovely. Mind the crystals, they are ticklish.”'], warm: ['“I saved you a piece of last Tuesday. It was a good one.”'], angry: '“Oh, child. What a pity.”' },
  { base: -26, spread: 30, likes: { beast: 6, elf: 4, alchemist: 4 }, who: 'I am Vesper. I was a queen’s friend once. Now I am a mother with an empty nest. Choose your next word well.', why: 'I sleep on ash because someone took what kept me warm.', humans: 'A human took my child. A human may bring my child back. I have not decided what you are.', proud: 'Honesty', gift: 'ash',
    woken: '“WHERE IS MY CHILD?”', calm: ['“You smell of the city. The city smells of my child. Talk.”'], warm: ['“You keep your word. Do you know how rare that is?”'], angry: '“THEN BURN WITH THE REST OF THEM!”' },
  { base: 34, spread: 14, likes: { human: 6, knight: 6 }, who: 'Aurelion. When your first king was a boy with a stick, he shared his bread with me. I gave him my word in return. Your city stands because I keep it.', why: 'From here I can see every road into Lightholm. Four hundred years, and not one army has reached the gate. They think it is the walls.', humans: 'You forget everything. It is almost a gift. But a promise is not a memory. It is a thing you do again every morning.', proud: 'Loyalty', gift: 'gold',
    woken: '“You strike ME? Then hear this, little oath-breaker. I am released.”', calm: ['“Come up. Mind the ledge. Kings used to visit, before they had chairs.”', '“You may sit. You may ask. You may not draw that sword. Not here.”'], warm: ['“Ah. The one who asks questions. The mountain has been dull without you.”'], angry: '“FOUR HUNDRED YEARS I KEPT YOU SAFE!”' },
  { base: 6, spread: 40, likes: { human: 10, hunter: 8, beast: 4 }, who: 'Thalassa! I am quite small, for a dragon. We do not talk about it. I sank a ship once. It was a small ship.', why: 'The sea brings me things. Boots, mostly. Only ever the left one.', humans: 'You drop everything. Anchors, songs, each other. I keep it all, in order of size.', proud: 'Collection', gift: 'tide',
    woken: '“That was my good scale! I only have nine hundred!”', calm: ['“Is that a boot? Is it a LEFT boot? … Never mind. Hello.”', '“Do not touch the third pile from the left. It is alphabetical.”'], warm: ['“You came back! I put your footprint in the collection!”'], angry: '“Then I will add YOU to the collection!”' },
  { base: -34, spread: 40, likes: { alchemist: 14, orc: 18, beast: 6, elf: -12 }, who: 'Brack. Brack is what I say. Brack is what you hear. Then it is quiet. It saves time.', why: 'Mud is warm. Mud is soft. Mud never asks who you are.', humans: 'Crunchy outside. Worried inside.', proud: 'Mud', gift: 'mire',
    woken: '“BRACK!”', calm: ['“Hm. Not food? Say something that is not food.”', '“You stand in my mud. It is good mud. Say so.”'], warm: ['“Mud friend.”'], angry: '“BRACK! BRAAACK!”' },
  { base: -12, spread: 46, likes: { mage: 14, swordsman: 8, elf: 6 }, who: 'Zephyrine. I am the reason your hats fly away. You are welcome.', why: 'Up here the weather is made, not suffered. That cloud? Mine. That one is borrowed.', humans: 'You build roofs. You could have had wings, and you chose roofs.', proud: 'Speed', gift: 'storm',
    woken: '“Oh, THANK you. I was so bored I had started naming raindrops.”', calm: ['“Quick! Say something interesting before the wind changes!”', '“You climbed. Everyone always climbs. Has nobody thought of falling upwards?”'], warm: ['“There you are! I moved a storm for you. Did you notice? You did not notice.”'], angry: '“Then let us see how well you fly!”' },
]
const mem = i => (s.wyrms ??= {})[i] ??= { r: 0, met: 0 }
/** Vad drake i tycker om just den här hjälten, -100 till 100. */
export function standing(i) {
  const k = souls[i], who = (s.hero.name ?? '') + (s.hero.people ?? '') + (s.hero.look?.eyes ?? ''), h = [...who].reduce((a, c) => (a * 31 + c.charCodeAt(0)) % 99991, 17 + i * 1013), r = rng(h || 1); r(); const roll = (r() - .5) * 2 * k.spread
  const dead = Object.entries(s.slain ?? {}).filter(([j]) => +j !== i && +j !== 3).length; return clamp(k.base + roll + (k.likes[s.hero.people ?? 'human'] ?? 0) + (k.likes[G.player.clsId] ?? 0) - dead * 22 - (s.slain?.[i] && i !== 3 ? 60 : 0) + (i === 3 && s.quest >= 4 ? 75 : 0) + mem(i).r, -100, 100)
}
export const attitude = i => { const r = standing(i); return r < -24 ? 'hostile' : r < 28 ? 'wary' : 'friend' }
export const move_ = (i, d) => { const M = mem(i); M.r = clamp(M.r + d, -100, 100); return standing(i) }
export const meetWyrm = i => { mem(i).met++ }
export const wyrmMemory = mem
/** Mitt i striden säger den vad den lagt märke till. */
export function observe() {
  const H = habits(), L = []; if (H.dodge > .3 && Math.abs(H.side) > .35) L.push(`“You always roll ${H.side > 0 ? 'left' : 'right'}, ${s.hero.name}. Always.”`); if (H.guard > .35) L.push('“Come out from behind your door!”'); if (H.far > .7) L.push('“Pebbles. From over there. How brave.”'); if (H.dodge < .1) L.push('“You do not move. Do you know that I can breathe FIRE?”'); L.push('“Better. The last one cried.”'); return pick(L)
}
export const riddles = [
  ['“I have a bed but never sleep, a mouth but never eat. What am I?”', ['A river', 'A dragon', 'An inn'], 0], ['“The more you take, the more you leave behind. What are they?”', ['Coins', 'Footsteps', 'Enemies'], 1], ['“I speak every tongue and have never been born. What am I?”', ['A king', 'A book', 'An echo'], 2],
  ['“Feed me and I live. Give me drink and I die. What am I?”', ['Fire', 'A goat', 'A guard'], 0], ['“What can you hold in your right hand, but never in your left?”', ['A sword', 'Your left elbow', 'A grudge'], 1], ['“I am light as a feather, yet no hero holds me for ten minutes. What am I?”', ['A crown', 'A promise', 'Your breath'], 2],
  ['“Poor men have it. Rich men need it. Eat it and you die. What is it?”', ['Nothing', 'Soup', 'Magic'], 0], ['“I have cities without houses and rivers without water. What am I?”', ['A dream', 'A map', 'Winter'], 1],
]
