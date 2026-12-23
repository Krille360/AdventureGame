/** Slutbearbetning: tuschkanter ur djupbufferten, matt färgskala och pappersstruktur. */
import * as T from 'three'
import { G } from '../core/game.js'

export function createPost() {
  const target = new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType, samples: 4 })
  target.depthTexture = new T.DepthTexture(4, 4)
  const u = { tColor: { value: target.texture }, tDepth: { value: target.depthTexture }, px: { value: new T.Vector2() }, near: { value: .1 }, far: { value: 1 }, ink: { value: 1 }, hurt: { value: 0 }, dim: { value: 0 }, speed: { value: 0 }, time: { value: 0 }, rich: { value: 1 }, tGlow: { value: null }, asp: { value: 1 } }
  const mat = new T.ShaderMaterial({
    uniforms: u, depthTest: false, depthWrite: false,
    vertexShader: 'varying vec2 v; void main(){ v=uv; gl_Position=vec4(position.xy,0.,1.); }',
    fragmentShader: `varying vec2 v; uniform sampler2D tColor,tDepth,tGlow; uniform vec2 px; uniform float near,far,ink,hurt,dim,speed,time,rich,asp;
      float h(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
      float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
      float z(vec2 p){float d=texture2D(tDepth,p).r; return near*far/(far-d*(far-near));}
      void main(){
        vec3 c=texture2D(tColor,v).rgb;
        if(rich>0.){ // mjuk skugga där ytor möts, sedd ur djupet: motstående prov tar ut lutande plan
          float d0=z(v); if(d0<70.){ float r=clamp(.42/d0,.0025,.09), rot=h(gl_FragCoord.xy*.37)*1.57, oc=0.; for(int i=0;i<4;i++){ float a=rot+float(i)*.785, l0=r*(.45+.55*fract(float(i)*.618+.3)); vec2 q=vec2(cos(a),sin(a)*asp)*l0; float dd=d0-(z(v+q)+z(v-q))*.5; oc+=smoothstep(.015,.22,dd)*(1.-smoothstep(.5,1.6,dd)); }
            c*=mix(vec3(1.),vec3(.60,.56,.72),oc*.25*.85*(1.-smoothstep(30.,70.,d0))); } }
        if(ink>0.){
          // linjens bredd vandrar lite, som i en handritad bild
          vec2 o=px*(1.+.45*n(v*90.)), w=(vec2(n(v*60.),n(v*60.+9.))-.5)*px*1.4, p=v+w; float d=z(p);
          float e=max(abs(z(p+vec2(o.x,0.))+z(p-vec2(o.x,0.))-2.*d),abs(z(p+vec2(0.,o.y))+z(p-vec2(0.,o.y))-2.*d))/d;
          float k=smoothstep(.035,.085,e)*ink*(1.-smoothstep(35.,120.,d));
          c=mix(c,c*vec3(.23,.18,.27)+vec3(.008,.005,.014),k*.8);
        }
        float l=dot(c,vec3(.25,.65,.1));
        if(rich>0.) c+=texture2D(tGlow,v).rgb*.5; l=dot(c,vec3(.25,.65,.1));
        c=mix(vec3(l),c,1.06); c=mix(c,c*c*(3.-2.*min(c,vec3(1.))),.16);
        c=mix(c,vec3(.80,.76,.69),smoothstep(.9,1.7,l)*.4);            // inga utfrätta högdagrar
        c+=vec3(.012,.006,.022)*(1.-smoothstep(0.,.25,l));              // blåaktigt svart
        if(speed>.01){ vec2 q=v-.5; float a=atan(q.y,q.x), s=step(.80,n(vec2(a*34.,floor(time*18.))))*smoothstep(.30,.62,length(q)); c=mix(c,vec3(.93,.93,.88),s*speed*.55); }
        c=mix(c,vec3(l*.7,l*.12,l*.13),hurt*smoothstep(.22,.75,length(v-.5)));
        c*=1.-dim*.45;
        gl_FragColor=vec4(c,1.);
        #include <colorspace_fragment>
        vec2 g=gl_FragCoord.xy;
        gl_FragColor.rgb*=1.-(.045*h(g)+.05*n(g*.33)+.03*n(g*vec2(.03,.5)))*.55; }`,
  })
  const scene = new T.Scene(), cam = new T.OrthographicCamera(-1, 1, 1, -1, 0, 1)
  const quad = new T.Mesh(new T.PlaneGeometry(2, 2), mat); quad.frustumCulled = false; scene.add(quad)
  // glöd: ljusa partier i låg upplösning, suddade i två steg
  const half = () => new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType }), A = half(), B = half(), vert = 'varying vec2 v; void main(){ v=uv; gl_Position=vec4(position.xy,0.,1.); }'
  const bright = new T.ShaderMaterial({ uniforms: { t: { value: target.texture } }, depthTest: false, depthWrite: false, vertexShader: vert, fragmentShader: 'varying vec2 v; uniform sampler2D t; void main(){ vec3 c=min(texture2D(t,v).rgb,vec3(3.)); float l=max(c.r,max(c.g,c.b)); gl_FragColor=vec4(c*smoothstep(.82,1.35,l),1.); }' })
  const blur = new T.ShaderMaterial({ uniforms: { t: { value: null }, o: { value: new T.Vector2() } }, depthTest: false, depthWrite: false, vertexShader: vert, fragmentShader: 'varying vec2 v; uniform sampler2D t; uniform vec2 o; void main(){ vec3 c=texture2D(t,v).rgb*.2; for(int i=1;i<6;i++){ float w=.2*exp(-float(i*i)*.09); c+=(texture2D(t,v+o*float(i)).rgb+texture2D(t,v-o*float(i)).rgb)*w; } gl_FragColor=vec4(c*.62,1.); }' })
  u.tGlow.value = A.texture; const pass = (r, m, to) => { quad.material = m; r.setRenderTarget(to); r.render(scene, cam) }
  return {
    u,
    resize(w, h) { target.setSize(w, h); u.px.value.set(1 / w, 1 / h); u.asp.value = w / h; const a = Math.max(2, w >> 2), b = Math.max(2, h >> 2); A.setSize(a, b); B.setSize(a, b) },
    /** views: [{ cam, x, w, before }] där x och w är andelar av bredden */
    render(views, stage = G.scene) {
      const r = G.renderer
      u.near.value = views[0].cam.near; u.far.value = views[0].cam.far; u.time.value = G.time
      const W = target.width, H = target.height; for (const v of views) { v.before(); target.viewport.set(v.x * W, 0, v.w * W, H); target.scissor.set(v.x * W, 0, v.w * W, H); target.scissorTest = views.length > 1; r.setRenderTarget(target); r.render(stage, v.cam) }
      if (u.rich.value > 0) { pass(r, bright, A); for (const s of [1, 2]) { blur.uniforms.t.value = A.texture; blur.uniforms.o.value.set(s / A.width, 0); pass(r, blur, B); blur.uniforms.t.value = B.texture; blur.uniforms.o.value.set(0, s / A.height); pass(r, blur, A) } quad.material = mat }
      r.setRenderTarget(null); r.render(scene, cam)
    },
  }
}
