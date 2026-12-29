in vec2 vUv;
out vec4 oCol;
uniform sampler2D uCol, uNorm, uDepth;
uniform vec2 uPx;
uniform mat4 uView, uInvView;
uniform float uReflection, uWet;
uniform float uContactRays, uDay, uBloom;
uniform float uAO, uPreview, uVignette;
uniform vec4 uShafts;
uniform float uNear, uFar, uInk, uHurt, uSpeed, uDim;
// Depth is fetched, and never sampled: it is the same point, and NVIDIA's driver is
// reported to give up on RTX 50 cards where a depth picture is read with texture().
ivec2 full_;
float deep(vec2 p){ return texelFetch(uDepth,clamp(ivec2(p*vec2(full_)),ivec2(0),full_-1),0).r; }
float lin(vec2 p){ float z=deep(p)*2.-1.; return 2.*uNear*uFar/(uFar+uNear-z*(uFar-uNear)); }
// March a short world-space ray toward the sun. Clip w equals view depth.
float contact(float d, vec3 normal){
  float facing=dot(normal,uSun);
  if(facing<=.08 || d>=28. || uDay<=.01) return 0.;
  vec4 dir=uView*vec4(uSun,0.);
  vec2 start=(vUv*2.-1.)*d;
  int count=uContactRays>1.5?16:8;
  float reach=clamp(.14*d,.055,.65);
  float bias=.0015+d*uPx.y*1.6;
  float found=0.;
  for(int i=1;i<=count;i++){
    float t=float(i)/float(count), travel=reach*t*(.35+.65*t);
    float z=d+dir.w*travel;
    vec2 uv=.5+.5*(start+dir.xy*travel)/z;
    vec2 edge=min(uv,1.-uv);
    if(min(edge.x,edge.y)<=0. || z<=uNear) break;
    float gap=z-lin(uv);
    if(gap>bias && gap<bias+.22*reach){
      found=smoothstep(0.,.025,min(edge.x,edge.y))*(1.-smoothstep(.62,1.,t));
      break;
    }
  }
  return min(found*smoothstep(.08,.38,facing)*(1.-smoothstep(14.,28.,d))*uDay,1.);
}
vec3 highlights(vec2 uv){
  vec3 c=texture(uCol,uv).rgb;
  return min(c,vec3(3.))*smoothstep(.78,1.45,dot(c,vec3(.25,.65,.1)));
}
// Trace wet paving and nearby metal. Unseen and occluded areas retain the analytic
// skylight and the projected lantern reflections from the material pass.
vec3 reflection(vec3 base, float depth, vec3 normal, bool metal){
  float z=deep(vUv);
  vec4 q=uInvView*vec4(vUv*2.-1.,z*2.-1.,1.);
  vec3 p=q.xyz/q.w;
  vec3 ray=normalize(p-uEye);
  vec2 waves=vec2(0.);
  if(metal){
    ray=reflect(ray,normalize(normal));
  } else {
    ray.y=abs(ray.y);
    waves=vec2(noise(p.xz*vec2(4.,14.)+uTime*.18),noise(p.zx*vec2(11.,6.)-uTime*.12))-.5;
    ray.xz+=waves*.025;
    ray.y+=waves.y*.048;
  }
  vec4 dir=uView*vec4(ray,0.);
  vec2 start=(vUv*2.-1.)*depth;
  int steps=metal?24:uReflection>5.5?32:uReflection>4.5?19:11;
  float previous=0.;
  for(int i=1;i<=steps;i++){
    float u=float(i)/float(steps);
    float t=metal?.028+u*(.21+u*7.8):.18+u*(2.+u*34.);
    float d=depth+dir.w*t;
    vec2 uv=.5+.5*(start+dir.xy*t)/d;
    vec2 edge=min(uv,1.-uv);
    if(min(edge.x,edge.y)<.001 || d<uNear) break;
    float diff=d-lin(uv);
    if(diff>0. && diff<(metal?.055:.36)+(t-previous)*1.3 && (metal || texture(uNorm,uv).a<.995)){
      float a=previous,b=t;
      for(int j=0;j<3;j++){
        float mid=(a+b)*.5;
        float test=depth+dir.w*mid;
        uv=.5+.5*(start+dir.xy*mid)/test;
        if(test>lin(uv)) b=mid; else a=mid;
      }
      uv=.5+.5*(start+dir.xy*b)/(depth+dir.w*b);
      vec3 image=texture(uCol,uv).rgb;
      float fade=smoothstep(.0,.07,min(edge.x,edge.y))*(1.-smoothstep(16.,40.,t));
      if(metal){
        // Keep the sky contribution on misses, silhouettes and self hits.
        float error=abs(depth+dir.w*b-lin(uv));
        float confidence=fade*(1.-smoothstep(.02,.12,error))*smoothstep(.035,.14,b);
        float edgeLight=1.-clamp(dot(normal,normalize(uEye-p)),0.,1.);
        vec3 tint=mix(vec3(.82),base,.62);
        return mix(base,image*tint,confidence*(.20+.31*edgeLight*edgeLight));
      }
      float lamp=smoothstep(.69,.98,max(image.r,image.b));
      vec3 mirror=image*vec3(.83,.93,1.08)*(1.+.44*lamp);
      return mix(base,mirror,uWet*fade*(.61+.22*waves.x));
    }
    previous=t;
  }
  return base;
}
void main(){
  full_=textureSize(uDepth,0);
  vec4 c4=texture(uCol,vUv); vec3 c=c4.rgb; float d=lin(vUv); vec4 n=texture(uNorm,vUv);
  if(uReflection>3.5 && uWet>.03 && n.a>.995 && d<36. && n.y>.87)
    c=reflection(c,d,vec3(0.,1.,0.),false);
  else if(uReflection>5.5 && n.a>.984 && n.a<.993 && d<10.)
    c=reflection(c,d,n.xyz*2.-1.,true);
  if(uContactRays>.5 && n.a>.016 && c4.a>.1)
    c*=1.-.33*contact(d,n.xyz*2.-1.)*c4.a;
  if(uBloom>.5){
    vec3 glow=vec3(0.);
    int taps=uBloom>1.5?12:6;
    for(int i=0;i<taps;i++){
      float a=float(i)*2.399963;
      vec2 offset=vec2(cos(a),sin(a))*(1.5+float(i)*.78);
      glow+=highlights(vUv+offset*uPx*max(1.,.00075/uPx.y));
    }
    c+=glow*(uBloom>1.5?.22:.14)/float(taps);
  }
  // Paired samples cancel first-order depth slope. Reject unrelated
  // silhouettes and the sky instead of putting a halo behind the hero.
  if(uAO>.5 && d<70. && c4.a>.1 && n.a>.016){
    float radius=clamp(.19/(d*uPx.y),3.,32.);
    float obscured=0.;
    const vec2 taps[6]=vec2[6](vec2(1.,0.),vec2(-.737,.675),vec2(.087,-.996),
                               vec2(.608,.794),vec2(-.985,-.174),vec2(.844,-.537));
    int pairs=uAO>2.5?6:(uAO>1.5?4:3);
    for(int i=0;i<pairs;i++){
      float t=(float(i)+.5)/float(pairs);
      vec2 off=taps[i]*uPx*radius*(.18+.82*t);
      float left=d-lin(vUv-off), right=d-lin(vUv+off);
      float reach=.03+.24*t;
      float weight=1.-smoothstep(reach,reach*2.,max(abs(left),abs(right)));
      obscured+=weight*smoothstep(.002+.001*d,.003+reach*.52,left+right);
    }
    c*=1.-vec3(.42,.46,.49)*(1.-.52*uPreview)*obscured/float(pairs)*(1.-smoothstep(23.,70.,d))*c4.a;
  }
  // ink where the depth jumps, the surface folds or one part meets another
  float w=mix(1.25,.7,smoothstep(8.,70.,d))*uInk, e=0., g=0., id=0.;
  bool leaf=n.a>0.&&n.a<.016;
  vec2 o[4]=vec2[4](vec2(1,0),vec2(-1,0),vec2(0,1),vec2(0,-1));
  float near=d, slope=0.;
  for(int i=0;i<4;i++){ vec2 p=vUv+o[i]*uPx*w; float q=lin(p); vec4 m=texture(uNorm,p); if(m.a==0.&&q<d||leaf&&m.a>0.&&m.a<.016&&abs(q-d)<1.4){ q=d; m=n; } near=min(near,q); slope+=q-d;
    g=max(g,1.-dot(n.xyz*2.-1.,m.xyz*2.-1.)); if(m.a>0.&&n.a>0.) id=max(id,smoothstep(.012,.065,abs(m.a-n.a))*smoothstep(.0007,.005,abs(d-q)/max(.3,d))); }
  e=smoothstep(.008,.022,abs(slope)/max(near,.3)/(1.+near*.03));
  // Close-ups expose every strand and trim ID. Keep the silhouette,
  // but use depth and curvature instead of outlining each material seam.
  id*=1.-uPreview;
  g*=1.-.31*uPreview;
  float ink=max(e,max(smoothstep(.75,1.1,g)*.7,id*.85))*(1.-smoothstep(60.,170.,near));
  if(n.a==0.||uInk<=.001) ink=0.; ink*=c4.a;
  vec3 dark=c*.22+vec3(.035,.022,.05);
  c=mix(c,dark,ink*(.88-.28*uPreview));
  float l=dot(c,vec3(.3,.59,.11)); c=mix(vec3(l),c,1.12); c=c*(1.+c*.12)/(1.+c*.10);
  // Integrate light through gaps in foreground silhouettes. Cull this
  // pass altogether when the sun is behind the camera or hidden by cloud.
  if(uShafts.z>.01){
    vec2 ray=uShafts.xy-vUv;
    float radial=1.-smoothstep(.06,.69,length(ray*vec2(uPx.y/uPx.x,1.)));
    if(radial>0.){
      float scatter=0., jitter=hash(floor(gl_FragCoord.xy));
      for(int i=0;i<8;i++){
        float t=(float(i)+jitter)*.125;
        float z=deep(vUv+ray*t);
        scatter+=smoothstep(.99993,.999995,z)*(1.-.7*t);
      }
      c+=uSunCol*radial*scatter*.026*uShafts.z;
    }
  }
  vec2 q=vUv-.5; c*=1.-dot(q,q)*.34*uVignette; c=mix(c,vec3(.55,.05,.06),uHurt*smoothstep(.25,.75,length(q)));
  if(uSpeed>.01){ float a=atan(q.y,q.x)*14.; c+=uSpeed*.35*smoothstep(.62,.95,noise(vec2(a,floor(uTime*18.)*7.)))*smoothstep(.28,.62,length(q)); }
  c*=1.-uDim*.55;
  c+=(noise(gl_FragCoord.xy*.7)-.5)*.007;
  oCol=vec4(c,1.);
}
