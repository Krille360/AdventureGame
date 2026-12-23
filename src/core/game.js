/**
 * Delat speltillstånd. Modulerna hänger på sina delar här i stället för att
 * importera varandra i cirklar.
 */
export const G = {
  time: 0,          // speltid i sekunder, står still när en meny är öppen
  paused: false,
  slowmo: 0,        // kort tidsfördröjning vid tunga träffar
  shake: 0,
  scene: null, camera: null, renderer: null,
  player: null, buddy: null,
  fighters: [],     // spelare, följeslagare och frammanade varelser
  enemies: [],
  animals: [],
  folk: [],         // stadsbor, vakter och namngivna personer
  npcs: {},
  hazards: [],      // ringar på marken som snart gör skada, för följeslagarnas skull
  input: null, hud: null, fx: null, audio: null, music: null,
}
