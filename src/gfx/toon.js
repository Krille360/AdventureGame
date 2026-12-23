import * as T from 'three'

/** Tre toner räcker: skugga, halvton, ljus. */
const tones = new Uint8Array(16).map((_, i) => (i < 7 ? 92 : i < 9 ? 168 : 250))
export const ramp = new T.DataTexture(tones, 16, 1, T.RedFormat)
ramp.minFilter = ramp.magFilter = T.NearestFilter
ramp.needsUpdate = true

export const uniforms = { time: { value: 0 }, dark: { value: 0 }, shade: { value: new T.Color(.36, .35, .5) }, wind: { value: 1 }, gust: { value: new T.Vector2() }, push: { value: new T.Vector3() } }

const NOISE = /* glsl */`
float ph(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float pn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(ph(i),ph(i+vec2(1,0)),f.x),mix(ph(i+vec2(0,1)),ph(i+vec2(1,1)),f.x),f.y);}`

/**
 * Lägger på det handmålade: skuggkanten vinglar lite, som en pensel som inte
 * riktigt följer linjen. Valfritt: vind, självlysande delar, träffblixt.
 */
export function paint(mat, { wind = 0, glow = false, flash = false, grass = false, ground = false, lit = false, fabric = null, skin = false } = {}) {
  mat.userData.u = { flash: { value: 0 }, tint: { value: new T.Color(1, 1, 1) } }
  mat.onBeforeCompile = sh => {
    Object.assign(sh.uniforms, { uTime: uniforms.time, uPush: uniforms.push, uWind: uniforms.wind, uGust: uniforms.gust, uDark: uniforms.dark, uShade: uniforms.shade, uFlash: mat.userData.u.flash, uTint: mat.userData.u.tint, ...fabric ? { uFab: { value: fabric } } : {} })
    sh.vertexShader = sh.vertexShader
      .replace('#include <common>', `#include <common>
        varying vec3 vW; uniform float uTime; uniform vec3 uPush; uniform float uWind; uniform vec2 uGust;
        ${glow ? 'attribute float glow; varying float vGlow;' : ''}${fabric ? 'attribute vec3 fab; varying vec3 vFab;' : ''}`)
      .replace('#include <begin_vertex>', `#include <begin_vertex>
        ${glow ? 'vGlow=glow;' : ''}${fabric ? 'vFab=fab;' : ''}
        ${wind ? `{ vec3 o=vec3(0.);
          #ifdef USE_INSTANCING
            o=vec3(instanceMatrix[3]);
          #endif
          float k=${grass ? 'position.y' : 'max(0.,position.y-.4)'}*${wind.toFixed(3)}; transformed.xz+=uGust*k*(1.+.5*sin(uTime*2.3+o.x*.11+o.z*.09))*${grass ? '2.6' : '1.'}; k*=uWind;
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
        varying vec3 vW; uniform float uFlash,uTime,uDark; uniform vec3 uTint,uShade; ${glow ? 'varying float vGlow;' : ''}${fabric ? 'varying vec3 vFab; uniform highp sampler2DArray uFab; float vGloss; float skinny(vec3 c){float a=max(c.r,max(c.g,c.b)),b=min(c.r,min(c.g,c.b));return smoothstep(.03,.12,c.r-c.b)*smoothstep(.0,.03,c.r-c.g)*(1.-smoothstep(.55,.75,(a-b)/max(a,.01)))*smoothstep(.16,.45,a);}' : ''}${NOISE}`)
      .replace('#include <gradientmap_pars_fragment>', `
        uniform sampler2D gradientMap;
        vec3 getGradientIrradiance(vec3 n, vec3 l){
          float w=(pn(vW.xz*3.1+vW.y*2.7)-.5)*.16+(pn(vW.zx*9.+vW.y*7.)-.5)*.07;
          float d=dot(n,l)*.5+.5+w*.8;
          // kall skugga, varm övergång som genom hud och tyg, ljus med mjuk kant
          ${fabric ? `float sk=vFab.z<.5?skinny(vColor.rgb):0.; w*=1.-sk; d=dot(n,l)*.5+.5+w*.12;
          vec3 lo=mix(mix(uShade,vec3(.62,.56,.72),.35),vec3(.80,.56,.55),sk*(1.-.55*uDark)), mi=mix(vec3(.80,.68,.70),vec3(.94,.76,.71),sk);
          vec3 c=mix(lo,mi,smoothstep(mix(.36,.30,sk),mix(.47,.46,sk),d)); return mix(c,vec3(1.,.985,.96),smoothstep(mix(.49,.44,sk),mix(.62,.66,sk),d));}` : `
          ${skin ? 'd=dot(n,l)*.5+.5; vec3 s0=mix(mix(uShade,vec3(.62,.56,.72),.35),vec3(.80,.56,.55),1.-.55*uDark); return mix(mix(s0,vec3(.94,.76,.71),smoothstep(.30,.46,d)),vec3(1.,.985,.96),smoothstep(.44,.66,d));' : ''}
          vec3 c=mix(uShade,vec3(.80,.63,.60),smoothstep(.405,.455,d));
          return mix(c,vec3(1.,.985,.95),smoothstep(.535,.60,d));}`}`)
      .replace('#include <color_fragment>', `#include <color_fragment>
        ${wind && !grass ? '{ float dz=length(vViewPosition); if(dz<4.6 && ph(floor(gl_FragCoord.xy))>(dz-1.4)/3.2) discard; }' : ''}
        ${fabric ? `{ vec4 fb=vFab.z<.5?vec4(.5,0.,0.,0.):texture(uFab,vec3(vFab.xy,floor(vFab.z+.5))); float k=fb.r*2.; vec3 base=diffuseColor.rgb;
          base=mix(base,base*.3+vec3(.68,.66,.64),fb.b); base=mix(base,vec3(.80,.52,.17),fb.g); diffuseColor.rgb=base*mix(vec3(k*k*.35+k*.65),vec3(k),.5); if(k<1.) diffuseColor.rgb=mix(diffuseColor.rgb,diffuseColor.rgb*vec3(.93,.92,1.1),1.-k); vGloss=fb.a; }` : ''}
        diffuseColor.rgb*=uTint;
        { vec2 cp=vW.xz*.011+uTime*.006; float cs=pn(cp)*.6+pn(cp*2.3+3.)*.4; diffuseColor.rgb*=1.-.17*smoothstep(.55,.62,cs)*(1.-uDark); }
        ${ground || fabric ? '' : 'diffuseColor.rgb*=.95+.09*step(.52,pn(vW.xz*vec2(1.9,1.1)+vW.y*1.7));'}`)
      .replace('#include <normal_fragment_begin>', wind ? '#include <normal_fragment_begin>\n normal=normalize(vNormal); // blad ska lysas lika från båda håll' : '#include <normal_fragment_begin>')
      .replace('#include <opaque_fragment>', `
        ${lit ? 'outgoingLight=mix(outgoingLight,diffuseColor.rgb*1.35,.25+.7*uDark);' : ''}
        ${glow ? 'outgoingLight=mix(outgoingLight,diffuseColor.rgb*1.25,vGlow);' : ''}
        ${fabric ? `{ vec3 gn=normalize(vNormal)*(gl_FrontFacing?1.:-1.),gv=normalize(vViewPosition); float sp=pow(max(dot(gn,normalize(gv+normalize(vec3(.35,.85,.55)))),0.),26.); outgoingLight+=vGloss*(smoothstep(.22,.5,sp)*.55+pow(1.-max(dot(gn,gv),0.),3.)*.18)*(diffuseColor.rgb*.8+.35)*(1.-.5*uDark);
          // hud: varm genomlysning i kanten och en mjuk, fuktig dager
          float sk=vFab.z<.5?skinny(vColor.rgb):0., nv=max(dot(gn,gv),0.); outgoingLight*=mix(vec3(1.),vec3(1.0,.80,.77),sk*pow(1.-nv,2.4)*.8); outgoingLight+=sk*smoothstep(.2,1.,pow(max(dot(gn,normalize(gv+normalize(vec3(.4,.9,.6)))),0.),14.))*vec3(.075,.06,.052)*(1.-.6*uDark);
          // hår: den tecknade ljusringen, uppbruten av slingorna
          if(vFab.z>16.5&&vFab.z<17.5){ float j=pn(vec2(vFab.x*46.,2.))*.6+pn(vec2(vFab.x*140.,9.))*.4; j=mix(j,.5,smoothstep(.25,.9,fwidth(vFab.x)*46.)); float r=gn.y+(j-.5)*.34; float ring=smoothstep(.10,.03,abs(r-.46))*step(.30,j)+.45*smoothstep(.07,.02,abs(r-.20))*step(.55,j); outgoingLight+=ring*smoothstep(.15,.6,nv)*(diffuseColor.rgb*1.5+vec3(.10,.095,.12))*(1.-.6*uDark); } }` : ''}
        ${flash ? 'vec3 rn=normalize(vNormal); float rim=1.-abs(dot(rn,normalize(vViewPosition))); outgoingLight+=(diffuseColor.rgb*.75+vec3(.22,.21,.2))*smoothstep(.62,.92,rim)*(.34-.16*uDark)' + (fabric ? '*(1.-.8*(vFab.z<.5?skinny(vColor.rgb):0.))' : '') + '*smoothstep(-.35,.25,rn.y+rn.x*.3);' : ''}
        ${flash ? 'outgoingLight=mix(outgoingLight,vec3(1.,.90,.78),uFlash*.72);' : ''}
        ${skin ? 'float nv=max(dot(normalize(vNormal),normalize(vViewPosition)),0.); outgoingLight*=mix(vec3(1.),vec3(1.,.80,.77),pow(1.-nv,2.4)*.8);' : ''}
        #include <opaque_fragment>`)
  }
  mat.customProgramCacheKey = () => [wind, glow, flash, grass, ground, lit, !!fabric, skin].join('|')
  return mat
}

export const toon = (opts = {}, painting) => paint(new T.MeshToonMaterial({ color: '#ffffff', gradientMap: ramp, ...opts }), painting)

/** Tuschlinje: samma modell, baksidorna utåt, uppblåst längs normalen. */
export const inkMaterial = new T.MeshBasicMaterial({ color: '#ffffff', side: T.BackSide, vertexColors: true })
inkMaterial.onBeforeCompile = sh => {
  sh.vertexShader = sh.vertexShader
    .replace('#include <common>', '#include <common>\nattribute vec3 inkNormal; attribute vec3 fab; varying float vLock;')
    .replace('#include <beginnormal_vertex>', 'vec3 objectNormal=inkNormal;')
    .replace('#include <project_vertex>', `#include <project_vertex>
      { vec3 n=-normalize(transformedNormal); // baksidor får vänd normal, vänd tillbaka
        float w=.0019*clamp(gl_Position.w,1.2,14.); vLock=step(16.5,fab.z)*step(fab.z,17.5); w*=1.-.72*vLock*smoothstep(1.6,4.5,gl_Position.w); // på håll skulle varje hårslinga annars bli ett svart streck
        w*=.72+.5*fract(sin(dot(floor(position*5.),vec3(12.9,78.2,37.7)))*4375.5);
        gl_Position=projectionMatrix*(mvPosition+vec4(n*w,0.)); }`)
  // linjen är en mörk ton av ytan den ramar in, inte svart: varm kring hud, djup kring tyg
  sh.fragmentShader = sh.fragmentShader.replace('#include <common>', '#include <common>\nvarying float vLock;').replace('#include <color_fragment>', `diffuseColor.rgb = mix(vec3(.020,.013,.030) + vColor.rgb * vec3(.15,.11,.13), vColor.rgb * .42, vLock);`)
}

/** Enkel självlysande färg för effekter. */
const flats = {}
export const flat = (color, opts) => opts
  ? new T.MeshBasicMaterial({ color, ...opts })
  : (flats[color] ??= new T.MeshBasicMaterial({ color }))
