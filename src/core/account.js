/**
 * Konton och hjältar. Spelet är en statisk sida utan server, så allt sparas i
 * den här webbläsaren. Lösenordet lagras aldrig, bara ett saltat PBKDF2-avtryck.
 * Det håller isär spelare på samma dator, men är inget skydd mot den som äger den.
 */
const STORE = 'eldoria-accounts', OLD = ['eldoria-v4', 'eldoria-v3', 'eldoria-world-v2'], SLOTS = 4
const read = () => { try { return JSON.parse(localStorage.getItem(STORE)) ?? { users: [], last: null } } catch { return { users: [], last: null } } }
const write = d => { try { localStorage.setItem(STORE, JSON.stringify(d)); return true } catch { return false } }
const id = () => Date.now().toString(36) + Math.random().toString(36).slice(2, 7), hex = b => [...new Uint8Array(b)].map(v => v.toString(16).padStart(2, '0')).join('')
async function stamp(pass, salt) {
  const text = new TextEncoder().encode(pass), S = new TextEncoder().encode(salt)
  if (globalThis.crypto?.subtle) { const k = await crypto.subtle.importKey('raw', text, 'PBKDF2', false, ['deriveBits']); return hex(await crypto.subtle.deriveBits({ name: 'PBKDF2', salt: S, iterations: 150000, hash: 'SHA-256' }, k, 256)) }
  // osäker sida (till exempel en fil öppnad direkt): enklare avtryck
  let a = 2166136261, b = 5381; for (let r = 0; r < 4000; r++) for (const c of [...S, ...text]) { a = Math.imul(a ^ c, 16777619) >>> 0; b = (Math.imul(b, 33) ^ (a & 255)) >>> 0 } return 'x' + a.toString(16) + b.toString(16)
}
export const heroKey = (u, h) => `eldoria-hero-${u.id}-${h.id}`
export const users = () => read().users
export const lastUser = () => { const d = read(); return d.users.find(u => u.id === d.last) ?? null }
/** Inloggad sedan förra gången och bad om att få förbli det. */
export const remembered = () => { const u = lastUser(); return u?.stay ? u : null }
export async function register(name, pass, stay) {
  name = name.trim(); if (name.length < 2 || name.length > 18) throw new Error('A user name needs 2 to 18 characters.'); if (pass.length < 4) throw new Error('Use at least 4 characters in the password.')
  const d = read(); if (d.users.some(u => u.name.toLowerCase() === name.toLowerCase())) throw new Error('That user already exists on this device. Sign in instead.')
  const salt = id() + id(), u = { id: id(), name, salt, stamp: await stamp(pass, salt), stay: !!stay, made: Date.now(), heroes: [] }; d.users.push(u); d.last = u.id; if (!write(d)) throw new Error('This browser does not allow saving. Turn off private mode and try again.'); return u
}
export async function signIn(name, pass, stay) {
  const d = read(), u = d.users.find(q => q.name.toLowerCase() === name.trim().toLowerCase()); if (!u || await stamp(pass, u.salt) !== u.stamp) throw new Error('Wrong user name or password.')
  u.stay = !!stay; d.last = u.id; write(d); return u
}
export function signOut() { const d = read(); for (const u of d.users) if (u.id === d.last) u.stay = false; write(d) }
const change = (u, fn) => { const d = read(), q = d.users.find(v => v.id === u.id); if (!q) return u; fn(q); write(d); return q }
export const full = u => u.heroes.length >= SLOTS
export const slots = SLOTS
export function addHero(u, hero, progress = {}) { const h = { id: id(), name: hero.name, look: hero.look, cls: hero.cls, level: 1, at: 'Lightholm', played: Date.now() }; localStorage.setItem(heroKey(u, h), JSON.stringify({ ...progress, cls: hero.cls, hero: { name: hero.name, look: hero.look, people: hero.people } })); return [change(u, q => q.heroes.push(h)), h] }
export function dropHero(u, h) { try { localStorage.removeItem(heroKey(u, h)) } catch { /* inget att göra */ } return change(u, q => { q.heroes = q.heroes.filter(v => v.id !== h.id) }) }
/** De som inte finns längre. */
export const fallenHero = (u, stone) => change(u, q => { (q.graves ??= []).push(stone); if (q.graves.length > 40) q.graves.shift() })
/** Uppgifterna som visas på hjältens kort. */
export const note = (u, h, o) => change(u, q => { Object.assign(q.heroes.find(v => v.id === h.id) ?? {}, o, { played: Date.now() }) })
/** Framsteg från tiden före kontona, om de inte redan flyttats. */
export function legacy() { try { if (localStorage.getItem('eldoria-moved')) return null; for (const k of OLD) { const o = JSON.parse(localStorage.getItem(k) || 'null'); if (o?.cls) return { version: k, data: o } } } catch { /* inget sparat */ } return null }
export const moved = () => { try { localStorage.setItem('eldoria-moved', '1') } catch { /* inget att göra */ } }
