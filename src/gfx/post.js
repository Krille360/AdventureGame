/** Slutbearbetning: tuschkanter ur djupbufferten, matt färgskala och pappersstruktur. */
import * as T from 'three'
import { G } from '../core/game.js'

export function createPost() {
  const target = new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType, samples: 4 })
  target.depthTexture = new T.DepthTexture(4, 4)
  const u = { tColor: { value: target.texture }, tDepth: { value: target.depthTexture }, px: { value: new T.Vector2() }, near: { value: .1 }, far: { value: 1 }, ink: { value: 1 }, hurt: { value: 0 }, dim: { value: 0 }, speed: { value: 0 }, time: { value: 0 } }
  const mat = new T.ShaderMaterial({
    uniforms: u, depthTest: false, depthWrite: false,
    vertexShader: 'varying vec2 v; void main(){ v=uv; gl_Position=vec4(position.xy,0.,1.); }',
    fragmentShader: `varying vec2 v; uniform sampler2D tColor,tDepth; uniform vec2 px; uniform float near,far,ink,hurt,dim,speed,time;
      float h(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
      float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
      float z(vec2 p){float d=texture2D(tDepth,p).r; return near*far/(far-d*(far-near));}
      void main(){
        vec3 c=texture2D(tColor,v).rgb;
        if(ink>0.){
          // linjens bredd vandrar lite, som i en handritad bild
          vec2 o=px*(1.+.45*n(v*90.)), w=(vec2(n(v*60.),n(v*60.+9.))-.5)*px*1.4, p=v+w; float d=z(p);
          float e=max(abs(z(p+vec2(o.x,0.))+z(p-vec2(o.x,0.))-2.*d),abs(z(p+vec2(0.,o.y))+z(p-vec2(0.,o.y))-2.*d))/d;
          float k=smoothstep(.035,.085,e)*ink*(1.-smoothstep(35.,120.,d));
          c=mix(c,c*vec3(.23,.18,.27)+vec3(.008,.005,.014),k*.8);
        }
        float l=dot(c,vec3(.25,.65,.1));
        c=mix(vec3(l),c,.93);
        c=mix(c,vec3(.80,.76,.69),smoothstep(.75,1.5,l)*.4);            // inga utfrätta högdagrar
        c+=vec3(.012,.006,.022)*(1.-smoothstep(0.,.25,l));              // blåaktigt svart
        if(speed>.01){ vec2 q=v-.5; float a=atan(q.y,q.x), s=step(.80,n(vec2(a*34.,floor(time*18.))))*smoothstep(.30,.62,length(q)); c=mix(c,vec3(.93,.93,.88),s*speed*.55); }
        c=mix(c,vec3(l*.7,l*.12,l*.13),hurt*smoothstep(.22,.75,length(v-.5)));
        c*=1.-dim*.45;
        gl_FragColor=vec4(c,1.);
        #include <colorspace_fragment>
        vec2 g=gl_FragCoord.xy;
        gl_FragColor.rgb*=1.-(.045*h(g)+.05*n(g*.33)+.03*n(g*vec2(.03,.5)))*.75; }`,
  })
  const scene = new T.Scene(), cam = new T.OrthographicCamera(-1, 1, 1, -1, 0, 1)
  const quad = new T.Mesh(new T.PlaneGeometry(2, 2), mat); quad.frustumCulled = false; scene.add(quad)
  return {
    u,
    resize(w, h) { target.setSize(w, h); u.px.value.set(1 / w, 1 / h) },
    /** views: [{ cam, x, w, before }] där x och w är andelar av bredden */
    render(views, stage = G.scene) {
      const r = G.renderer
      u.near.value = views[0].cam.near; u.far.value = views[0].cam.far; u.time.value = G.time
      const W = target.width, H = target.height; for (const v of views) { v.before(); target.viewport.set(v.x * W, 0, v.w * W, H); target.scissor.set(v.x * W, 0, v.w * W, H); target.scissorTest = views.length > 1; r.setRenderTarget(target); r.render(stage, v.cam) } r.setRenderTarget(null); r.render(scene, cam)
    },
  }
}
