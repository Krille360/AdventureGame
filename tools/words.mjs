/** Carries what people and dragons say over to Rust: opinions, greetings, names, riddles.
 *  Writes game/src/play/words.rs.
 *
 *    JS=/path/to/a/checkout/of/eldoria-3 node tools/words.mjs */
import { writeFileSync, readFileSync } from 'node:fs'
const JS = process.env.JS ?? '../adventuregame', O = await import(JS + '/src/systems/opinions.js')
const q = v => JSON.stringify(v ?? ''), L = a => `&[${a.map(q).join(', ')}]`
// the dragons live in a file that needs the whole game, but the table itself is only words
const w = readFileSync(JS + '/src/systems/wyrms.js', 'utf8'), cut = (a, b) => { const i = w.indexOf(a); return w.slice(i + a.length, w.indexOf(b, i)) }
const souls = new Function('return [' + cut('export const souls = [', '\n]\n') + ']')(), riddles = new Function('return [' + cut('export const riddles = [', '\n]') + ']')()
const KIN = ['human', 'elf', 'beast', 'orc', 'demon']
let o = `//! What people and dragons say. Made by tools/words.mjs.\n\npub struct Topic {\n    pub id: &'static str,\n    pub name: &'static str,\n    /// For, neither, against.\n    pub says: [&'static [&'static str]; 3],\n}\npub struct Soul {\n    pub base: f32,\n    pub spread: f32,\n    pub likes: &'static [(&'static str, f32)],\n    pub who: &'static str,\n    pub why: &'static str,\n    pub humans: &'static str,\n    pub proud: &'static str,\n    pub gift: &'static str,\n    pub woken: &'static str,\n    pub calm: &'static [&'static str],\n    pub warm: &'static [&'static str],\n    pub angry: &'static str,\n}\n`
const T = Object.entries(O.topics); o += `pub static TOPICS: [Topic; ${T.length}] = [\n${T.map(([k, t]) => `    Topic { id: ${q(k)}, name: ${q(t.name)}, says: [${L(t.plus)}, ${L(t.zero)}, ${L(t.minus)}] },`).join('\n')}\n];\n`
o += `/// Human, elf, beastfolk, orc, demon.\npub static NAMES: [&[&str]; 5] = [\n${KIN.map(k => '    ' + L(O.firstNames[k]) + ',').join('\n')}\n];\npub static QUIRKS: &[&str] = ${L(O.quirks)};\n`
o += `/// By how much they like you: hate, cold, even, warm. Then by people.\npub static HELLO: [[&[&str]; 5]; 4] = [\n${['hate', 'cold', 'even', 'warm'].map(m => `    [${KIN.map(k => L(O.hello[m][k])).join(', ')}],`).join('\n')}\n];\n`
o += `pub static SOULS: [Soul; ${souls.length}] = [\n${souls.map(s => `    Soul { base: ${s.base}., spread: ${s.spread}., likes: &[${Object.entries(s.likes).map(([k, v]) => `(${q(k)}, ${v}.)`).join(', ')}], who: ${q(s.who)}, why: ${q(s.why)}, humans: ${q(s.humans)}, proud: ${q(s.proud)}, gift: ${q(s.gift)}, woken: ${q(s.woken)}, calm: ${L(s.calm)}, warm: ${L(s.warm)}, angry: ${q(s.angry)} },`).join('\n')}\n];\n`
o += `pub static RIDDLES: [(&str, [&str; 3], usize); ${riddles.length}] = [\n${riddles.map(r => `    (${q(r[0])}, [${r[1].map(q).join(', ')}], ${r[2]}),`).join('\n')}\n];\n`
writeFileSync('game/src/play/words.rs', o); console.log(T.length, 'topics,', souls.length, 'dragons')
