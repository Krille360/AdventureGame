/** Startsidan: logga in eller skapa konto, välj hjälte, skapa sitt utseende. */
import * as T from 'three'
import { G } from '../core/game.js'
import { Kit, discard } from '../gfx/kit.js'
import { toon } from '../gfx/toon.js'
import { person } from '../actors/humanoid.js'
import { STYLES as HAIRS } from '../actors/hair.js'
import { Animator } from '../actors/animator.js'
import { classes, order } from '../combat/classes.js'
import { translate } from '../core/state.js'
import * as A from '../core/account.js'
import { bust, dressed, portrait } from './portrait.js'
import { icon } from './icons.js'
import { sin, cos, TAU, pick, random, clamp } from '../core/math.js'

const $ = q => document.querySelector(q), esc = t => String(t).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

// ---------- Vad man kan välja ----------
const SKIN = ['#fae0c8', '#f2c7a0', '#e3b088', '#c98f64', '#9a6844', '#6b4630', '#d9d2e0', '#f6d5c8'], GREEN = ['#7f9a5c', '#6b8a4f', '#8fa86a', '#9aa05c', '#6f8f7a', '#a08a62', '#5f7a6a', '#b0a070'], HAIR = ['#2a2434', '#5a3a2a', '#8a4a30', '#c98a5a', '#e0bb5c', '#efe6c8', '#dfe6ea', '#b0403d', '#d98a9b', '#7a5ac0', '#4f86b8', '#4c8f7a'], EYES = ['#4f86b8', '#5a8a5a', '#7a5a3a', '#d9a441', '#c0453f', '#8a62b0', '#4fb0a8', '#8a8790']
const CLOTH = ['#2d4468', '#7c2f38', '#3f6b48', '#4a4377', '#7a5a3d', '#c08a3a', '#3a3547', '#d8dcd4', '#8f6f9a', '#2f7f84'], FUR = ['#8a8790', '#d89a55', '#c8662f', '#6b4a34', '#3a3540', '#efe4d2', '#d3a45a', '#b99a78']
/** Egen garderob: varje del väljs för sig. */
const TOPS = { f: [['blouse', 'Blouse'], ['vest', 'Embroidered vest'], ['corset', 'Corset'], ['shoulder', 'Off the shoulder'], ['crop', 'Crop top'], ['bikini', 'Bustier'], ['halter', 'Plunging halter'], ['plate', 'Battle bustier'], ['jacket', 'Short jacket'], ['coat', 'Long coat'], ['shirt', 'Shirt']], m: [['shirt', 'Shirt'], ['vest', 'Embroidered vest'], ['jacket', 'Short jacket'], ['coat', 'Long coat']] }
const BOTTOMS = { f: [['mini', 'Pleated miniskirt'], ['plaid', 'Tartan miniskirt'], ['skater', 'Swinging miniskirt'], ['leather', 'Leather miniskirt'], ['layers', 'Layered miniskirt'], ['long', 'Long skirt with slit'], ['shorts', 'Shorts'], ['cheeky', 'High-cut shorts'], ['sarong', 'Sarong'], ['brief', 'Ribbon briefs'], ['battle', 'Battle skirt'], ['trousers', 'Trousers']], m: [['trousers', 'Trousers'], ['shorts', 'Shorts']] }
const LEGS = [['bare', 'Bare'], ['thigh', 'Thigh-highs'], ['garter', 'Garter straps'], ['stocking', 'Stockings'], ['net', 'Fishnet'], ['straps', 'Leather straps']], SHOES = { f: [['ankle', 'Ankle boots'], ['boots', 'Knee boots'], ['long', 'Thigh boots'], ['heels', 'Heels'], ['sandals', 'Sandals'], ['bare', 'Barefoot']], m: [['boots', 'Boots'], ['ankle', 'Short boots'], ['sandals', 'Sandals'], ['bare', 'Barefoot']] }
const SHOW = { f: [[0, 'Covered'], [1, 'Fitted'], [2, 'Daring'], [3, 'Bold']], m: [[0, 'Buttoned'], [1, 'Open collar'], [2, 'Open shirt'], [3, 'Bare chest']] }, KIN = [['cat', 'Cat'], ['wolf', 'Wolf'], ['fox', 'Fox'], ['hare', 'Hare'], ['bear', 'Bear'], ['lion', 'Lion']]
const FIRST = { human: { f: ['Mira', 'Runa', 'Sable', 'Tamsin', 'Elin'], m: ['Kai', 'Alden', 'Ivo', 'Leif', 'Soren'] }, elf: { f: ['Aerin', 'Nimue', 'Thessaly', 'Lirien'], m: ['Lorien', 'Sylas', 'Caelum', 'Ilphas'] }, beast: { f: ['Tikka', 'Saffi', 'Nyx', 'Zuri'], m: ['Ruk', 'Brann', 'Grove', 'Hask'] }, orc: { f: ['Ushka', 'Shara', 'Zelga', 'Varka'], m: ['Gorrak', 'Drogh', 'Thokk', 'Rendar'] } }
const blank = () => ({ people: 'human', name: '', cls: 'swordsman', sex: 'f', attire: 'class', top: 'corset', bottom: 'mini', legs: 'thigh', shoes: 'ankle', accent: '#7c2f38', legColor: '#2a2434', shoeColor: '#6d4634', bust: .7, hips: .55, butt: .7, muscle: .3, show: 1, makeup: false, scar: false, hat: true, skin: SKIN[1], hair: 'long', hairColor: HAIR[1], eyes: EYES[0], beard: false, glasses: false, kin: 'cat', fur: FUR[0], full: false, coat: CLOTH[0], cape: CLOTH[0], scarf: '#a93a3f', helm: false, tall: 1, wide: 1 })
/** Från valen i skaparen till det modellen förstår. */
export function lookOf(c) {
  const o = { butt: c.butt, hair: c.hair, hairColor: c.hairColor, skin: c.skin, eyes: c.eyes, sex: c.sex, muscle: c.muscle, show: c.show, build: [c.wide, c.tall * (c.people === 'elf' ? 1.04 : c.people === 'orc' ? 1.07 : 1)], kit: { coat: c.coat, cape: c.cape ?? null, scarf: c.scarf ?? null, helm: c.helm, hat: c.hat, ...c.attire === 'regalia' ? { outfit: 'regalia' } : c.attire === 'own' ? { outfit: 'own', top: c.top, bottom: c.bottom, legs: c.legs, shoes: c.shoes, accent: c.accent, legColor: c.legColor, shoeColor: c.shoeColor } : {} } }; if (c.sex === 'f') Object.assign(o, { bust: c.bust, hips: c.hips })
  if (c.beard && c.sex === 'm') o.beard = true; if (c.makeup) o.makeup = '#8a4a6a'; if (c.scar) o.scar = true; if (c.people === 'orc') o.orc = true; if (c.glasses) o.glasses = true; if (c.people === 'elf') o.elf = true; if (c.people === 'beast') Object.assign(o, { beast: c.kin, fur: c.fur, full: c.full }); return o
}

// ---------- Scenen bakom ----------
let stage = null
function theatre() {
  if (stage) return stage; const S = new T.Scene(), cam = new T.PerspectiveCamera(30, 1, .1, 60), c = document.createElement('canvas'); c.width = 512; c.height = 512; const g = c.getContext('2d'), d = g.createLinearGradient(0, 0, 0, 512); d.addColorStop(0, '#2b4a7a'); d.addColorStop(.55, '#8fb0c8'); d.addColorStop(.8, '#f0d2a8'); g.fillStyle = d; g.fillRect(0, 0, 512, 512)
  g.fillStyle = '#fff6e0'; for (let i = 0; i < 60; i++) { g.globalAlpha = .5 * random(); g.fillRect(random() * 512, random() * 200, 2, 2) } g.globalAlpha = 1; for (const [y, a, col] of [[350, 60, '#7c93b0'], [385, 46, '#5f7a94'], [420, 30, '#47607a']]) { g.fillStyle = col; g.beginPath(); g.moveTo(0, 512); for (let x = 0; x <= 512; x += 32) g.lineTo(x, y - random() * a); g.lineTo(512, 512); g.fill() }
  const tex = new T.CanvasTexture(c); tex.colorSpace = T.SRGBColorSpace; S.background = tex; S.add(new T.HemisphereLight('#dfeaff', '#7a6788', 1.8)); const l = new T.DirectionalLight('#fff0dc', 2.4); l.position.set(4, 7, 6); S.add(l)
  const k = new Kit(); k.bone('b', null, 0, 0, 0).add('b', 'cyl', '#8f869a', [0, -.12, 0], [2.8, .24, 2.8]).add('b', 'cyl', '#c9c0b4', [0, .01, 0], [2.4, .06, 2.4]); for (let i = 0; i < 12; i++) { const a = i / 12 * TAU; k.add('b', 'gem', i % 3 ? '#d9a441' : '#8fd0ea', [sin(a) * 1.28, .02, cos(a) * 1.28], [.12, .12, .12], [0, a, 0], i % 3 ? 0 : 1) } const M = k.bake(2), base = new T.Mesh(M.geometry, toon({ vertexColors: true })); S.add(base)
  const motes = Array.from({ length: 26 }, () => { const m = new T.Mesh(new T.OctahedronGeometry(.03), new T.MeshBasicMaterial({ color: pick(['#ffe9a8', '#8fd0ea', '#fff']) })); m.userData = { a: random() * TAU, r: 1 + random() * 1.8, y: random() * 3, s: .2 + random() * .4 }; S.add(m); return m })
  return stage = { S, cam, base, motes, yaw: .35, spin: 0, rig: null, zoom: 0, z: 0 }
}
function wear(c) { const t = theatre(), look = lookOf(c), sig = JSON.stringify([look, c.cls]); if (t.sig === sig) return; t.sig = sig; const fresh = t.cls !== c.cls; if (t.rig) discard(t.rig); t.rig = person(dressed(look, c.cls)); t.rig.root.position.y = .04; t.S.add(t.rig.root); t.anim = new Animator(t.rig, classes[c.cls].stance); for (let i = 0; i < 12; i++) t.anim.update(.05); if (fresh) { t.cls = c.cls; t.anim.play({ swordsman: 'twirl', knight: 'look', hunter: 'look', mage: 'inspect', alchemist: 'inspect' }[c.cls]) } }
function play(dt) {
  const t = theatre(), W = innerWidth, H = innerHeight, wide = W > 900; if (t.rig?.bones.wpn) t.rig.bones.wpn.scale.setScalar(t.armed ? 1 : .001); // vapnet syns bara när man väljer yrke
  t.cam.aspect = W / H; t.z += (t.zoom - t.z) * Math.min(1, dt * 6); if (!t.hold) t.yaw += dt * t.spin
  const k = t.rig?.root.scale.y ?? 1, d = 6 - t.z * 4.35, y = 1.08 + t.z * .84 * k; t.cam.position.set(0, y + .25 * (1 - t.z * .8), d); t.cam.lookAt(0, y, 0); t.cam.setViewOffset(W, H, wide ? -W * .13 : 0, wide ? 0 : H * .2, W, H); t.cam.updateProjectionMatrix(); t.cam.updateMatrixWorld()
  if (t.rig) { t.rig.root.rotation.y = t.yaw; t.anim.update(dt, { idle: true }) } t.base.rotation.y = t.yaw * .3; for (const m of t.motes) { const u = m.userData; u.y += dt * u.s; if (u.y > 3.2) u.y = 0; m.position.set(sin(u.a + u.y) * u.r, u.y, cos(u.a + u.y) * u.r - .4); m.rotation.y += dt * 2 }
  G.time += dt; G.post.render([{ cam: t.cam, x: 0, w: 1, before() {} }], t.S)
}

// ---------- Sidan ----------
/** Visar startsidan och svarar med { user, hero, data } när spelaren valt vem den är. */
export function front(ready) {
  return new Promise(done => {
    const root = $('#gate'), art = $('#title .art'); let live = false, last = performance.now(), user = null, world = false; ready.then(() => { world = true; $('#loading').hidden = true })
    const tick = now => { if (!live) return; requestAnimationFrame(tick); const dt = Math.min(.05, (now - last) / 1000); last = now; play(dt) }
    const stageOn = on => { art.classList.toggle('off', on); $('#title').classList.toggle('make', on); if (on && !live) { live = true; last = performance.now(); requestAnimationFrame(tick) } if (!on) live = false }
    const put = (html, cls = '') => { root.className = cls; root.innerHTML = html; return root }, on = (q, fn, ev = 'click') => root.querySelectorAll(q).forEach(b => b.addEventListener(ev, e => fn(b, e)))
    const fail = m => { const e = root.querySelector('.err'); e.textContent = m; e.hidden = false }, busy = b => root.querySelectorAll('button,input').forEach(x => { x.disabled = b })

    // ---- konto ----
    function gate(tab = A.users().length ? 'in' : 'new', name = '') {
      stageOn(false); const L = A.users(), neu = tab === 'new'
      put(`<div class="panel"><div class="tabs"><button data-t="in" class="${neu ? '' : 'on'}">Sign in</button><button data-t="new" class="${neu ? 'on' : ''}">Create account</button></div>
        <form autocomplete="on">${!neu && L.length ? `<div class="who">${L.map(u => `<button type="button" data-u="${esc(u.name)}"><b>${esc(u.name[0].toUpperCase())}</b><span>${esc(u.name)}<small>${u.heroes.length} ${u.heroes.length === 1 ? 'hero' : 'heroes'}</small></span></button>`).join('')}</div>` : ''}
        <label>User name<input name="username" autocomplete="username" maxlength="18" spellcheck="false" value="${esc(name)}" required></label><label>Password<input name="password" type="password" autocomplete="${neu ? 'new-password' : 'current-password'}" maxlength="64" required></label>${neu ? '<label>Repeat password<input name="again" type="password" autocomplete="new-password" maxlength="64" required></label>' : ''}
        <label class="tick"><input type="checkbox" name="stay" checked> Keep me signed in on this device</label><p class="err" role="alert" hidden></p><button class="go" type="submit">${neu ? 'Create account' : 'Sign in'}</button></form>
        <p class="fine">Accounts and heroes are saved in this browser on this device, not online. Pick a password you do not use anywhere else. It cannot be recovered.</p></div>`, 'enter')
      on('.tabs button', b => gate(b.dataset.t)); on('.who button', b => { const f = root.querySelector('form'); f.username.value = b.dataset.u; f.password.focus() }); root.querySelector(name ? '[name=password]' : '[name=username]').focus()
      on('form', async (f, e) => { e.preventDefault(); if (neu && f.password.value !== f.again.value) return fail('The two passwords are not the same.'); const [n, p, s] = [f.username.value, f.password.value, f.stay.checked]; busy(true); try { user = await (neu ? A.register : A.signIn)(n, p, s); heroes() } catch (x) { busy(false); fail(x.message); root.querySelector('[name=password]').select() } }, 'submit')
    }

    // ---- hjältar ----
    function heroes() {
      stageOn(false); const L = [...user.heroes].sort((a, b) => b.played - a.played), old = A.legacy()
      put(`<div class="panel roster"><header><h2>Welcome, ${esc(user.name)}</h2><button class="link" data-out>Sign out</button></header><div class="cards">${L.map(h => `<div class="card2" data-h="${h.id}"><img alt="" src="${face(h)}"><div><b>${esc(h.name)}</b><small>Level ${h.level} ${classes[h.cls].name}</small><small>${esc(h.at ?? 'Lightholm')}</small></div><div class="acts"><button class="go" data-play>Play</button><button class="link" data-del>Delete</button></div></div>`).join('')}
        ${old && !A.full(user) ? `<button class="card2 old" data-old><i>★</i><div><b>Your earlier adventure</b><small>Level ${rough(old.data)} ${classes[old.data.cls]?.name ?? ''}. Bring it into this account and give the hero a face.</small></div></button>` : ''}
        ${A.full(user) ? '' : `<button class="card2 new" data-new><i>+</i><div><b>New hero</b><small>${user.heroes.length} of ${A.slots} places used</small></div></button>`}</div></div>`, 'enter')
      on('[data-out]', () => { A.signOut(); user = null; gate('in') }); on('[data-new]', () => create()); on('[data-old]', () => create(old))
      on('[data-play]', b => start(b.closest('.card2').dataset.h)); on('[data-del]', b => { const h = b.closest('.card2'); if (!b.dataset.sure) { b.dataset.sure = 1; b.textContent = 'Really delete?'; return } user = A.dropHero(user, { id: h.dataset.h }); heroes() })
      if (!L.length && !old) create()
    }
    const face = h => { try { return bust(h.look, h.cls) } catch { return '' } }, rough = o => { let l = 1; while (l < 60 && (o.exp ?? 0) >= Math.floor(70 * l ** 1.85)) l++; return l }
    async function start(hid) {
      const h = user.heroes.find(q => q.id === hid), data = JSON.parse(localStorage.getItem(A.heroKey(user, h)) ?? 'null') ?? { cls: h.cls, hero: { name: h.name, look: h.look } }
      stageOn(false); put(`<div class="panel wait"><img alt="" src="${face(h)}"><h2>${esc(h.name)}</h2><p>${world ? 'Entering Eldoria…' : 'The world is still being painted. One moment…'}</p></div>`, 'enter'); $('#loading').hidden = world; await ready; await new Promise(r => setTimeout(r, 30)); const u = user; done({ user: u, hero: h, data, key: A.heroKey(u, h) })
    }

    // ---- skaparen ----
    function create(old) {
      const c = blank(); if (old) { c.cls = old.data.cls; c.name = 'Kai' } let page = 'people'; stageOn(true); wear(c); const t = theatre(); t.yaw = .35
      const sw = (key, list, none) => `<div class="sw" data-k="${key}">${none ? `<button data-v="" class="${c[key] == null ? 'on' : ''}" aria-label="None">∅</button>` : ''}${list.map(v => `<button data-v="${v}" style="--c:${v}" class="${c[key] === v ? 'on' : ''}" aria-label="${v}"></button>`).join('')}<label class="any" title="Any colour"><input type="color" value="${c[key] ?? '#888888'}"></label></div>`
      const seg = (key, list) => `<div class="seg" data-k="${key}">${list.map(([v, n]) => `<button data-v="${v}" class="${String(c[key]) === String(v) ? 'on' : ''}">${n}</button>`).join('')}</div>`, slide = (key, a, b) => `<input type="range" data-r="${key}" min="${a}" max="${b}" step=".01" value="${c[key]}">`
      const pages = {
        people: () => `${seg('sex', [['f', 'Woman'], ['m', 'Man']])}<h3>People</h3>${seg('people', [['human', 'Human'], ['elf', 'Elf'], ['beast', 'Beastfolk'], ['orc', 'Orc']])}<p class="fine">${{ human: 'Everywhere, and always late for something.', elf: 'Long ears, longer opinions. At home in Elowyn.', beast: 'Ears, tail and claws. At home in Rukhara.', orc: 'Tusks, shoulders and a short temper. At home wherever they put the tent.' }[c.people]}</p>${c.people === 'beast' ? `<h3>Kin</h3>${seg('kin', KIN)}<h3>Face</h3>${seg('full', [[false, 'Mostly human'], [true, 'Full beast']])}<h3>Fur</h3>${sw('fur', FUR)}` : ''}<h3>Height</h3>${slide('tall', .92, 1.14)}<h3>Build</h3>${slide('wide', .92, 1.16)}<h3>Muscles</h3>${slide('muscle', 0, 1)}${c.sex === 'f' ? `<h3>Bust</h3>${slide('bust', 0, 1.6)}<h3>Hips</h3>${slide('hips', 0, 1)}` : ''}<h3>Bottom</h3>${slide('butt', 0, 1.5)}`,
        face: () => `<h3>Hair</h3>${seg('hair', HAIRS[c.sex])}<h3>Hair colour</h3>${sw('hairColor', HAIR)}<h3>Skin</h3>${sw('skin', c.people === 'orc' ? GREEN : SKIN)}<h3>Eyes</h3>${sw('eyes', EYES)}<h3>Features</h3><div class="seg multi">${c.sex === 'm' ? `<button data-b="beard" class="${c.beard ? 'on' : ''}">Beard</button>` : ''}<button data-b="makeup" class="${c.makeup ? 'on' : ''}">Make-up</button><button data-b="scar" class="${c.scar ? 'on' : ''}">Scar</button><button data-b="glasses" class="${c.glasses ? 'on' : ''}">Glasses</button></div>`,
        clothes: () => `<h3>Outfit</h3>${seg('attire', [['class', 'Made for my class'], ['regalia', 'Adventurer’s regalia'], ['own', 'My own wardrobe']])}${c.attire === 'own' ? `<h3>Top</h3>${seg('top', TOPS[c.sex])}<h3>Bottom</h3>${seg('bottom', BOTTOMS[c.sex])}<h3>Second colour</h3>${sw('accent', CLOTH)}${c.sex === 'f' ? `<h3>Legs</h3>${seg('legs', LEGS)}<h3>Leg colour</h3>${sw('legColor', ['#2a2434', '#f4efe6', '#7c2f38', '#35507f', '#5b4a3a', '#8f6f9a'])}` : ''}<h3>Shoes</h3>${seg('shoes', SHOES[c.sex])}<h3>Shoe colour</h3>${sw('shoeColor', ['#6d4634', '#2a2434', '#7c2f38', '#d8dcd4', '#35507f', '#c08a3a'])}` : ''}<h3>${c.attire === 'own' ? 'How daring' : 'Style'}</h3>${seg('show', SHOW[c.sex])}<h3>Coat</h3>${sw('coat', CLOTH)}<h3>Cape</h3>${sw('cape', CLOTH, true)}<h3>Scarf</h3>${sw('scarf', CLOTH, true)}<h3>Helmet, for heavy knights</h3>${seg('helm', [[false, 'Show my face'], [true, 'Wear helmet']])}<h3>Hat, for mages</h3>${seg('hat', [[true, 'Pointy hat'], [false, 'No hat']])}<p class="fine">Armour you buy later changes metal and trim. Your colours stay.</p>`,
        class: () => `<div class="crafts">${order.map(k => `<button data-c="${k}" class="${c.cls === k ? 'on' : ''}"><img alt="" src="${portrait(k)}"><b>${classes[k].name}</b><small>${classes[k].role}</small></button>`).join('')}</div><h3>${classes[c.cls].tagline}</h3><p>${classes[c.cls].about}</p><p class="fine">You begin with one attack: ${classes[c.cls].skills.lmb.name}. A class is for life. Choose with care.</p>`,
      }
      const draw = () => {
        const keep = root.querySelector('.opts2')?.scrollTop ?? 0
        put(`<div class="maker"><header><input class="name" maxlength="16" spellcheck="false" placeholder="Name your hero" value="${esc(c.name)}" aria-label="Hero name"><button class="dice" title="Surprise me" aria-label="Surprise me">${icon('dice')}</button></header><nav>${[['people', 'People'], ['face', 'Face'], ['clothes', 'Clothes'], ['class', 'Class']].map(([k, n]) => `<button data-p="${k}" class="${page === k ? 'on' : ''}">${n}</button>`).join('')}</nav><div class="opts2">${pages[page]()}</div><p class="err" role="alert" hidden></p><footer><button class="link" data-back>Back</button><button class="go" data-ok>${old ? 'Continue the adventure' : 'Begin'}</button></footer></div><p class="turn">Drag to turn. Scroll to zoom.</p>`, 'making')
        root.querySelector('.opts2').scrollTop = keep; t.armed = page === 'class'; wear(c); t.zoom = page === 'face' ? 1 : 0
        on('nav button', b => { page = b.dataset.p; draw(); root.querySelector('.opts2').scrollTop = 0 }); const val = v => v === 'true' ? true : v === 'false' ? false : v === '' ? null : v
        on('.sw button, .seg:not(.multi) button', b => { c[b.parentElement.dataset.k] = val(b.dataset.v); if (b.parentElement.dataset.k === 'sex') { c.hair = HAIRS[c.sex].some(h => h[0] === c.hair) ? c.hair : HAIRS[c.sex][0][0]; c.muscle = c.sex === 'f' ? .2 : .55; for (const [k, L] of [['top', TOPS], ['bottom', BOTTOMS], ['shoes', SHOES]]) if (!L[c.sex].some(q => q[0] === c[k])) c[k] = L[c.sex][0][0]; if (c.sex === 'm') c.legs = 'bare' } if (b.parentElement.dataset.k === 'show') c.show = +c.show; if (b.parentElement.dataset.k === 'people') c.skin = b.dataset.v === 'orc' ? GREEN[0] : GREEN.includes(c.skin) ? SKIN[1] : c.skin; if (b.parentElement.dataset.k === 'people' && b.dataset.v === 'beast' && !c.furSet) { c.furSet = true; c.fur = FUR[Math.floor(random() * FUR.length)] } draw() }); on('.multi button', b => { c[b.dataset.b] = !c[b.dataset.b]; draw() }); on('[data-c]', b => { c.cls = b.dataset.c; if (!c.dyed) { const l = classes[c.cls].look({}); c.coat = l.coat; c.cape = l.cape ?? null; c.scarf = l.scarf ?? null } draw() })
        on('.sw .any input', b => { c[b.closest('.sw').dataset.k] = b.value; wear(c) }, 'input'); on('.sw .any input', () => draw(), 'change'); on('[data-r]', b => { c[b.dataset.r] = +b.value; wear(c) }, 'input'); on('.name', b => { c.name = b.value }, 'input')
        on('.sw[data-k=coat] button, .sw[data-k=cape] button, .sw[data-k=scarf] button', () => { c.dyed = true })
        on('.dice', () => { const p = pick(['human', 'elf', 'beast', 'orc']), x = pick(['f', 'm']); Object.assign(c, { people: p, sex: x, name: pick(FIRST[p][x]), skin: pick(p === 'orc' ? GREEN : SKIN.slice(0, 6)), hair: pick(HAIRS[x].slice(0, -1))[0], bust: random() * 1.4, butt: .1 + random() * 1.3, hips: .2 + random() * .7, muscle: x === 'f' ? random() * .6 : .2 + random() * .8, show: Math.floor(random() * 4), makeup: x === 'f' && random() < .4, scar: random() < .15, attire: pick(['class', 'regalia', 'own', 'own']), top: pick(TOPS[x])[0], bottom: pick(BOTTOMS[x])[0], legs: x === 'f' ? pick(LEGS)[0] : 'bare', shoes: pick(SHOES[x])[0], accent: pick(CLOTH), legColor: pick(['#2a2434', '#f4efe6', '#7c2f38']), shoeColor: pick(['#6d4634', '#2a2434', '#7c2f38']), hairColor: pick(HAIR), eyes: pick(EYES), beard: random() < .2, glasses: random() < .14, kin: pick(KIN)[0], fur: pick(FUR), full: x === 'm' && random() < .5, coat: pick(CLOTH), cape: random() < .7 ? pick(CLOTH) : null, scarf: random() < .6 ? pick(CLOTH) : null, tall: .92 + random() * .18, wide: .93 + random() * .16, dyed: true }); draw() })
        on('[data-back]', () => user.heroes.length || old ? heroes() : (A.signOut(), gate('in', user.name)))
        on('[data-ok]', () => { const n = c.name.trim(); if (n.length < 2) { fail('Your hero needs a name of at least two letters.'); return root.querySelector('.name').focus() } let h; const data = old ? translate(old) : {}; try { [user, h] = A.addHero(user, { name: n, cls: c.cls, look: lookOf(c), people: c.people }, data) } catch { return fail('There is no room left to save. Delete a hero first.') } if (old) A.moved(); start(h.id) })
      }
      draw()
    }
    // dra för att vrida, rulla för att zooma
    const v = $('#title'); v.onpointerdown = e => { if (!live || e.target.closest('.maker')) return; theatre().hold = e.clientX; v.setPointerCapture(e.pointerId) }; v.onpointermove = e => { const t = stage; if (t?.hold == null || t.hold === false) return; t.yaw += (e.clientX - t.hold) * .012; t.hold = e.clientX }; v.onpointerup = () => { if (stage) stage.hold = false }; v.onwheel = e => { if (live && !e.target.closest('.maker')) stage.zoom = clamp(stage.zoom - e.deltaY * .0016, 0, 1) }
    user = A.remembered(); user ? heroes() : gate()
  })
}
/** Städar bort scenen när spelet börjar. */
export function curtain() { if (!stage) return; if (stage.rig) discard(stage.rig); stage.S.background.dispose(); stage = null }
