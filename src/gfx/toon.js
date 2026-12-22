import * as T from 'three'

/** Tre toner räcker: skugga, halvton, ljus. */
const tones = new Uint8Array(16).map((_, i) => (i < 7 ? 92 : i < 9 ? 168 : 250))
export const ramp = new T.DataTexture(tones, 16, 1, T.RedFormat)
ramp.minFilter = ramp.magFilter = T.NearestFilter
ramp.needsUpdate = true

export const uniforms = { time: { value: 0 }, wind: { value: 1 }, push: { value: new T.Vector3() } }

const NOISE = /* glsl */`
float ph(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float pn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(ph(i),ph(i+vec2(1,0)),f.x),mix(ph(i+vec2(0,1)),ph(i+vec2(1,1)),f.x),f.y);}`

/**
 * Lägger på det handmålade: skuggkanten vinglar lite, som en pensel som inte
 * riktigt följer linjen. Valfritt: vind, självlysande delar, träffblixt.
 */
export function paint(mat, { wind = 0, glow = false, flash = false, grass = false, ground = false } = {}) {
  mat.userData.u = { flash: { value: 0 }, tint: { value: new T.Color(1, 1, 1) } }
  mat.onBeforeCompile = sh => {
    Object.assign(sh.uniforms, { uTime: uniforms.time, uPush: uniforms.push, uFlash: mat.userData.u.flash, uTint: mat.userData.u.tint })
    sh.vertexShader = sh.vertexShader
      .replace('#include <common>', `#include <common>
        varying vec3 vW; uniform float uTime; uniform vec3 uPush;
        ${glow ? 'attribute float glow; varying float vGlow;' : ''}`)
      .replace('#include <begin_vertex>', `#include <begin_vertex>
        ${glow ? 'vGlow=glow;' : ''}
        ${wind ? `{ vec3 o=vec3(0.);
          #ifdef USE_INSTANCING
            o=vec3(instanceMatrix[3]);
          #endif
          float k=${grass ? 'position.y' : 'max(0.,position.y-.4)'}*${wind.toFixed(3)};
          transformed.x+=sin(uTime*1.7+o.x*.21+o.z*.17+position.y)*k;
          transformed.z+=cos(uTime*1.3+o.z*.23+position.x)*k*.7;
          ${grass ? 'vec2 a=o.xz-uPush.xz; float n=length(a); float q=position.y*max(0.,1.-n/1.5); transformed.xz+=a/max(n,.1)*q*1.1; transformed.y*=1.-q*.45;' : ''} }` : ''}`)
      .replace('#include <project_vertex>', `#include <project_vertex>
        { vec4 w4=vec4(transformed,1.);
          #ifdef USE_INSTANCING
            w4=instanceMatrix*w4;
          #endif
          vW=(modelMatrix*w4).xyz; }`)
    sh.fragmentShader = sh.fragmentShader
      .replace('#include <common>', `#include <common>
        varying vec3 vW; uniform float uFlash; uniform vec3 uTint; ${glow ? 'varying float vGlow;' : ''}${NOISE}`)
      .replace('#include <gradientmap_pars_fragment>', `
        uniform sampler2D gradientMap;
        vec3 getGradientIrradiance(vec3 n, vec3 l){
          float w=(pn(vW.xz*3.1+vW.y*2.7)-.5)*.16+(pn(vW.zx*9.+vW.y*7.)-.5)*.07;
          return vec3(texture2D(gradientMap, vec2(clamp(dot(n,l)*.5+.5+w,.01,.99),.5)).r);}`)
      .replace('#include <color_fragment>', `#include <color_fragment>
        diffuseColor.rgb*=uTint;
        ${ground ? '' : 'diffuseColor.rgb*=.95+.09*step(.52,pn(vW.xz*vec2(1.9,1.1)+vW.y*1.7));'}`)
      .replace('#include <normal_fragment_begin>', wind ? '#include <normal_fragment_begin>\n normal=normalize(vNormal); // blad ska lysas lika från båda håll' : '#include <normal_fragment_begin>')
      .replace('#include <opaque_fragment>', `
        ${glow ? 'outgoingLight=mix(outgoingLight,diffuseColor.rgb*1.25,vGlow);' : ''}
        ${flash ? 'outgoingLight=mix(outgoingLight,vec3(1.,.90,.78),uFlash*.72);' : ''}
        #include <opaque_fragment>`)
  }
  mat.customProgramCacheKey = () => [wind, glow, flash, grass, ground].join('|')
  return mat
}

export const toon = (opts = {}, painting) => paint(new T.MeshToonMaterial({ color: '#ffffff', gradientMap: ramp, ...opts }), painting)

/** Tuschlinje: samma modell, baksidorna utåt, uppblåst längs normalen. */
export const inkMaterial = new T.MeshBasicMaterial({ color: '#1d1626', side: T.BackSide })
inkMaterial.onBeforeCompile = sh => {
  sh.vertexShader = sh.vertexShader
    .replace('#include <common>', '#include <common>\nattribute vec3 inkNormal;')
    .replace('#include <beginnormal_vertex>', 'vec3 objectNormal=inkNormal;')
    .replace('#include <project_vertex>', `#include <project_vertex>
      { vec3 n=-normalize(transformedNormal); // baksidor får vänd normal, vänd tillbaka
        float w=.0042*clamp(gl_Position.w,2.2,11.);
        w*=.72+.5*fract(sin(dot(floor(position*5.),vec3(12.9,78.2,37.7)))*4375.5);
        gl_Position=projectionMatrix*(mvPosition+vec4(n*w,0.)); }`)
}

/** Enkel självlysande färg för effekter. */
const flats = {}
export const flat = (color, opts) => opts
  ? new T.MeshBasicMaterial({ color, ...opts })
  : (flats[color] ??= new T.MeshBasicMaterial({ color }))
