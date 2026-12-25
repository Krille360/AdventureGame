/** Moves the numbers of the first game over to Rust: the map, and the key poses of every movement.
 *  Run from the root of the repository: node tools/export.mjs */
import { readFileSync, writeFileSync } from 'node:fs'
import * as M from '../src/world/map.js'

const f = v => { const s = String(+(+v).toFixed(4)); return /[.e]/.test(s) ? s : s + '.' }, s = v => JSON.stringify(v), c = v => '0x' + v.slice(1)
const list = (name, type, L, row) => `pub static ${name}: [${type}; ${L.length}] = [\n${L.map(o => '    ' + row(o)).join(',\n')},\n];\n`
const quarter = r => ((Math.round(r / (Math.PI / 2)) % 4) + 4) % 4
let out = `// Written by tools/export.mjs. Change the numbers there, not here.
use crate::places::{Camp, Hall, Hill, Seat, Stop};
use crate::places::Realm::*;

`
const realm = r => ({ empire: 'Empire', elf: 'Elf', beast: 'Beast', human: 'Human', dwarf: 'Dwarf' })[r ?? 'empire']
out += list('PEAKS', 'Hill', M.peaks, p => `Hill { x: ${f(p.x)}, z: ${f(p.z)}, h: ${f(p.h)}, flat: ${f(p.flat)}, slope: ${f(p.slope)} }`)
out += list('RANGES', 'Hill', [...M.ranges,
  ...[[-1920,1280,98],[-1750,1390,75],[-1370,1280,80],[-1310,1510,65],[-1900,1730,96],[-1730,1890,80],[-1520,1980,90],[-1170,1880,75],[-2100,1620,112],[-2240,1400,94],[-1460,2310,105]].map(([x,z,h]) => ({x,z,h,flat:18,slope:149}))
], p => `Hill { x: ${f(p.x)}, z: ${f(p.z)}, h: ${f(p.h)}, flat: ${f(p.flat)}, slope: ${f(p.slope)} }`)
out += list('SEATS', 'Seat', [...M.seats, {name:'Khazrun', realm:'dwarf', x:-1570, z:1570, r:92, core:24}], p => `Seat { name: ${s(p.name)}, realm: ${realm(p.realm)}, x: ${f(p.x)}, z: ${f(p.z)}, r: ${f(p.r)}, core: ${f(p.core)} }`)
out += list('STOPS', 'Stop', M.stops, p => `Stop { name: ${s(p.name)}, realm: ${realm(p.realm)}, x: ${f(p[0])}, z: ${f(p[1])} }`)
out += list('CAMPS', 'Camp', M.camps, p => `Camp { id: ${s(p.id)}, name: ${s(p.name)}, kind: ${s(p.kind)}, boss: ${s(p.bossName)}, x: ${f(p.x)}, z: ${f(p.z)}, r: ${f(p.r)}, count: ${p.count} }`)
out += list('HALLS', 'Hall', M.halls, p => `Hall { id: ${s(p.id)}, name: ${s(p.name)}, sub: ${s(p.sub ?? '')}, x: ${f(p.x)}, z: ${f(p.z)}, w: ${f(p.w)}, d: ${f(p.d)}, h: ${f(p.h)}, up: ${f(p.up ?? 0)}, turn: ${quarter(p.ry)}, roof: ${c(p.roof)}, wall: ${c(p.wall)} }`)
out += list('STREETS', '[f32; 5]', M.streets, p => `[${p.map(f).join(', ')}]`)
out += list('ROADS', '[f64; 4]', [...M.roads, [-558,991,-875,1110],[-875,1110,-1110,1290],[-1110,1290,-1220,1400],[-1220,1400,-1320,1570],[-1320,1570,-1480,1570],[-1570,1660,-1570,1790],[-1570,1790,-1400,1950],[-1400,1950,-1340,2110]], p => `[${p.map(v => String(+v).includes('.') ? v : v + '.').join(', ')}]`)
out += list('SHRINES', '(&str, f32, f32)', [...M.shrines, ['Khazrun',-1561,1579],['Cinder Pass',-1100,1280],['Copper Vale',-1340,2110]], p => `(${s(p[0])}, ${f(p[1])}, ${f(p[2])})`)
out += list('CHESTS', '[f32; 2]', M.chests, p => `[${p.map(f).join(', ')}]`)
writeFileSync('lore/src/lands.rs', out)

// the ground at many places, so that a test can tell whether the continent is still the same
const pts = []; let seed = 7; const r = () => (seed = seed * 16807 % 2147483647) / 2147483647
for (let i = 0; i < 900; i++) { const near = i % 3 === 0, x = (r() - .5) * (near ? 700 : 3700), z = (r() - .5) * (near ? 700 : 3700); pts.push([x, z, M.soil(x, z), M.road(x, z), M.biome(x, z)]) }
writeFileSync('game/src/world/samples.txt', pts.map(p => p.join(' ')).join('\n') + '\n')

// movements
const src = readFileSync('src/actors/animator.js', 'utf8'), a = src.indexOf('export const clips = {') + 'export const clips = '.length
let depth = 0, b = a; for (; b < src.length; b++) { const ch = src[b]; if (ch === '{') depth++; if (ch === '}' && --depth === 0) break }
const snap = t => 1 - (1 - t) ** 4, pull = t => t * t
const clips = new Function('snap', 'pull', 'sin', 'cos', 'PI', 'clamp', 'lerp', 'return ' + src.slice(a, b + 1))(snap, pull, Math.sin, Math.cos, Math.PI, (n, a = 0, b = 1) => Math.max(a, Math.min(b, n)), (a, b, t) => a + (b - a) * t)
const J = { hips: 'HIPS', chest: 'CHEST', head: 'HEAD', armL: 'ARM_L', foreL: 'FORE_L', armR: 'ARM_R', foreR: 'FORE_R', legL: 'LEG_L', shinL: 'SHIN_L', legR: 'LEG_R', shinR: 'SHIN_R', wpn: 'WEAPON', neck: 'NECK' }
let o = `// Written by tools/export.mjs from the key poses of the first game.
use super::anim::{Clip, Ease::*, Key};
use super::rig::*;

`, names = [], missing = new Set()
for (const [name, q] of Object.entries(clips)) {
  if (!q.keys) continue
  const keys = q.keys.map(([t, p, e]) => `        Key { t: ${f(t)}, ease: ${e === snap ? 'Snap' : e === pull ? 'Pull' : 'Smooth'}, drop: ${f(p._y ?? 0)}, set: ${'_y' in p}, pose: &[${Object.entries(p).filter(([k, v]) => { if (k[0] === '_') return false; if (!J[k] || !Array.isArray(v)) { missing.add(k); return false } return true }).map(([k, v]) => `(${J[k]}, [${v.map(f).join(', ')}])`).join(', ')}] }`)
  const id = name.replace(/[A-Z]/g, m => '_' + m).toUpperCase(); names.push(id)
  o += `pub static ${id}: Clip = Clip {\n    dur: ${f(q.dur)}, hit: ${f(q.hit ?? -1)}, trail: [${(q.trail ?? [0, 0]).map(f).join(', ')}], hold: ${!!q.hold}, repeat: ${!!q.loop}, flip: ${f(q.flip ?? 0)}, fall: ${f(q.fall ?? 0)},\n    spin: [${(q.spin ?? [0, 0, 0]).map(f).join(', ')}],\n    keys: &[\n${keys.join(',\n')},\n    ],\n};\n`
}
writeFileSync('game/src/actors/clips.rs', o)
console.log(names.join(' '), '| left out:', [...missing].join(' '))
