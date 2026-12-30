in vec3 vPos, vNorm, vLocal;
uniform float uShadows, uGrain, uMirror; // uLighting, uSurfaces and uWater are constants: each level of quality has shaders of its own
in vec4 vCol;
in vec2 vUv, vAt;
flat in float vMat, vPart;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
uniform sampler2DShadow uShadow;
uniform sampler2D uFace;
uniform mat4 uShadowMat;
uniform vec4 uFlash;
uniform vec3 uDoor, uInward;
uniform float uThreshold;
// For what stands in two places and has to look the same in both: how it is turned, as cosine and sine. Joints and grain
// then follow the thing itself, and not where in the world it is.
uniform vec2 uSpun;
// Every lamp that shines: where it is and how far it reaches, and the room it hangs in, if any. `uGlow` says which of them
// shine on each square of ground, the strongest first, so that a point only asks those.
const int LAMPS=80, SQUARES=128;
uniform vec4 uLamp[LAMPS], uRoom[LAMPS];
uniform sampler2D uGlow;
uniform vec2 uGlowAt;
uniform float uDusk;
vec4 glowing[2];
void lamps(){
  ivec2 q=ivec2(floor((vPos.xz-uGlowAt)*.25));
  bool on=all(greaterThanEqual(q,ivec2(0)))&&all(lessThan(q,ivec2(SQUARES)));
  glowing[0]=on?texelFetch(uGlow,q,0):vec4(0.);
  glowing[1]=on&&glowing[0].w>0.?texelFetch(uGlow,q+ivec2(0,SQUARES),0):vec4(0.);
}
// Lamp number i on this spot, or -1 when there are no more.
int lampAt(int i){ return int((i<4?glowing[0][i]:glowing[1][i-4])*255.+.5)-1; }
// Light stays in its room.
bool open(int k){
  vec4 r=uRoom[k];
  vec2 q=vPos.xz-r.xy;
  return r.w<=0.||q.x>=0.&&q.y>=0.&&q.x<=floor(r.z)*.25&&q.y<=r.w*.25&&vPos.y<=uLamp[k].y+fract(r.z)*16.;
}
uniform float uFog, uWet, uGlass, uRain, uSea;
uniform vec4 uMood, uEyes;
uniform vec4 uMouth; // where it is in the face, and half as wide and high as all that moves around it
uniform vec3 uLips; // how far they are apart, how wide the mouth is, and whether anything is said at all
uniform vec2 uSpoken; // where the open mouth is in the picture
uniform vec2 uGaze;
uniform vec4 uCutA, uCutB, uShow;
float lit(vec3 n){
  if(uShadows<.5) return 1.;
  float slope=1.-clamp(dot(n,uSun),0.,1.);
  vec4 s=uShadowMat*vec4(vPos+n*(.011+.032*slope)*uGrain,1.);
  vec3 q=s.xyz*.5+.5;
  float e=max(abs(s.x),abs(s.y));
  if(e>.98||q.z>1.||q.z<0.) return 1.;
  q.z-=(.00017+.00030*slope)*uGrain;
  if(uShadows<1.5) return mix(texture(uShadow,q),1.,smoothstep(.85,.98,e));
  vec2 texel=1./vec2(textureSize(uShadow,0));
  // Hardware bilinear comparison combines four neighbouring depths per tap.
  // A separable tent uses nine filtered taps for the wide Ultra penumbra.
  float sum=0.;
  if(uShadows>2.5){
    for(int x=-1;x<=1;x++) for(int y=-1;y<=1;y++){
      float weight=(x==0?2.:1.)*(y==0?2.:1.);
      sum+=weight*texture(uShadow,vec3(q.xy+vec2(x,y)*1.48*texel,q.z));
    }
    sum*=.0625;
  } else {
    vec2 h=texel*.63;
    sum=.25*(texture(uShadow,vec3(q.xy+h,q.z))+texture(uShadow,vec3(q.xy-h,q.z))+
             texture(uShadow,vec3(q.xy+vec2(h.x,-h.y),q.z))+texture(uShadow,vec3(q.xy+vec2(-h.x,h.y),q.z)));
  }
  return mix(sum,1.,smoothstep(.85,.98,e));
}
// Filter the fine motifs before they shrink to less than one pixel.
float visible(vec2 uv){
  vec2 width=fwidth(uv);
  return 1.-smoothstep(.26,.85,max(width.x,width.y));
}
vec2 projectPlane(vec3 p,vec3 n){
  return abs(n.y)>.75?p.xz:vec2(abs(n.x)>abs(n.z)?p.z:p.x,p.y);
}
// Which way something grows across a surface, per metre, from how it changes on the screen.
vec3 slope(vec3 n,float h){
  vec3 a=dFdx(vPos),b=dFdy(vPos),r=cross(b,n),q=cross(n,a);
  float d=dot(a,r);
  return sign(d)*(dFdx(h)*r+dFdy(h)*q)/max(abs(d),1e-12);
}
// The light sees hollows and bumps of so many metres that the shape itself does not have.
vec3 dent(vec3 n,float h,float k){
  vec3 g=slope(n,h)*k; float l=length(g);
  return normalize(n-g*min(1.,1.6/max(l,1e-4)));
}
// The top of a street, from 0 between the stones to 1: each is worn round and set a little differently.
float paving(vec2 q,out vec2 id,out vec2 f){
  q.x+=.5*mod(floor(q.y),2.); id=floor(q); f=fract(q)-.5;
  float r=hash(id),s=hash(id+19.7),round_=.05+.09*s;
  vec2 d=abs(f)-(.487-.009*r-round_);
  float e=length(max(d,0.))+min(max(d.x,d.y),0.)-round_+.034*(noise(q*5.3+id)-.5);
  float h=1.-smoothstep(-.082,.010,e);
  h*=.90+.10*r+dot(f,vec2(r,s)-.5)*.20-.14*dot(f,f);
  // one in five has split
  if(s>.80) h-=.40*h*(1.-smoothstep(0.,.018,abs(dot(f,normalize(vec2(r-.9,.7)))+.13*(noise(q*4.+r*9.)-.5))));
  return h;
}
void main(){
  // Project the doorway onto each view ray. Only replace pixels behind it.
  if(uThreshold>0.5){
    vec3 ray=vPos-uEye;
    float depth=dot(ray,uInward);
    float t=dot(uDoor-uEye,uInward)/max(depth,.0001);
    vec3 hit=uEye+ray*t-uDoor;
    bool through=depth>0. && t>0. && t<=1. && hit.y>-.025 && hit.y<3.35
        && abs(dot(hit.xz,vec2(-uInward.z,uInward.x)))<1.44;
    if(through != (uThreshold>1.5)) discard;
  }
  if(dot(vPos,uCutA.xyz)+uCutA.w<0.||dot(vPos,uCutB.xyz)+uCutB.w<0.) discard;
  // leaves right in front of the camera step aside
  if(vMat==6.){
    float q=length(vPos-uEye); if(q<1.9+.5*noise(vPos.xz*5.+vPos.y*3.)) discard;
    if(uShow.w>0.){ vec3 a=uShow.xyz-uEye; float l=length(a), t=dot(vPos-uEye,a)/(l*l); if(t<.93){ float r=length(vPos-uEye-a*t); if(r<uShow.w*(.35+.65*max(t,0.))*(.80+.45*noise(vPos.xz*4.+vPos.y*5.))) discard; } }
  }
  vec3 n=dot(vNorm,vNorm)>1e-8?normalize(vNorm):vec3(0.,1.,0.); vec3 v=normalize(uEye-vPos); if(!gl_FrontFacing&&vMat!=6.&&vMat!=3.) n=-n; // a lock of hair is round, and nobody looks into it
  float see=uGlass>0.?clamp(vCol.a,0.,1.):1.; vec3 c=vCol.rgb; if(uFlash.a<0.){ c*=mix(vec3(1.),uFlash.rgb,step(.97,min(c.r,min(c.g,c.b)))); see=-uFlash.a; } float gloss=0., glow=0., part=vPart, pavement=0., meadow=0.;
  float range=length(vPos-uEye);
  float quality=min(uSurfaces/3.,1.);
  float detail=quality*(1.-smoothstep(12.,56.+14.*uSurfaces,range));
  // From High up, what is close by has grain and wear of its own. Ultra and Extreme look further, and into the hollows.
  float fine=clamp(uSurfaces-4.,0.,2.);
  float close=uSurfaces>3.5?1.-smoothstep(5.+6.*fine,12.+9.*fine,range):0.;
  float inset=1.,wax=0.,polish=60.;
  bool own=vAt.x>-127.;
  bool spun=dot(uSpun,uSpun)>.5;
  vec3 ln=spun?vec3(uSpun.x*n.x-uSpun.y*n.z,n.y,uSpun.y*n.x+uSpun.x*n.z):n;
  vec2 wall=projectPlane(spun?vLocal:vPos,ln);
  vec3 across=abs(ln.y)>.75||abs(ln.x)<=abs(ln.z)?vec3(1.,0.,0.):vec3(0.,0.,1.), along=abs(ln.y)>.75?vec3(0.,0.,1.):vec3(0.,1.,0.);
  if(spun){
    across=vec3(uSpun.x*across.x+uSpun.y*across.z,0.,uSpun.x*across.z-uSpun.y*across.x);
    along=vec3(uSpun.x*along.x+uSpun.y*along.z,along.y,uSpun.x*along.z-uSpun.y*along.x);
  }
  float paint=0.;
  bool skin=vMat==1.||vMat==19.||vMat==25.||vMat==28.;
  if(vMat==19.||vMat==25.){
    // the pattern repeats, so whole steps of 64 and 256 can carry the colour of the thread
    float k=floor((vUv.x+32.)/64.), b=floor((vUv.y+64.)/256.); vec3 th=vec3(floor(k/16.),mod(k,16.),b)/15.; th*=th;
    if(vMat==19.){
      vec2 p=vec2(vUv.x-k*64.,vUv.y-b*256.), q=vec2(p.x+p.y,p.x-p.y)*.5, w=max(fwidth(q),vec2(1e-4)), d=.5-abs(fract(q)-.5);
      // a thread is never drawn thinner than a pixel, only paler
      const float T=.038; vec2 e=max(vec2(T),w*.55), a=clamp((e+w*.5-d)/w,0.,1.)*min(T/e,1.);
      float knot=1.-smoothstep(.03,.075,length(d)); c=mix(c,th,max(1.-(1.-a.x)*(1.-a.y),knot*.9*(1.-smoothstep(.08,.25,w.x))));
    } else {
      // denser where the leg turns away from the eye, thinner over the knee
      float e=1.-abs(dot(normalize(vNorm),normalize(uEye-vPos))); c=mix(c,th,.50+.42*smoothstep(.15,.95,e));
    }
  }
  if(vMat==1.||vMat==28.){
    if(vMat==28.){
      // Short coat in rest space follows the figure through animation.
      vec2 fur=vec2(vLocal.x+vLocal.z*.71,vLocal.y);
      float fw=max(fwidth(fur.x)*440., fwidth(fur.y)*95.);
      float fine=1.-smoothstep(.45,1.8,fw);
      float coarse=1.-smoothstep(.45,1.8,fw*.22);
      float strands=noise(fur*vec2(440.,95.));
      float tufts=noise(fur*vec2(96.,21.)+vec2(8.,3.));
      c*=1.+fine*(strands-.5)*.32+coarse*(tufts-.5)*.24;
    }
    if(vUv.x>0.&&vUv.x<1.&&vUv.y>0.&&vUv.y<1.){
      // The eyes turn: what is painted in the middle of each is moved, less and less out towards the lids, which stay.
      vec2 at=vUv;
      if(uEyes.z>0.){
        vec2 q=vec2(abs(at.x-.5)-uEyes.x,at.y-.5-uEyes.y)/uEyes.zw;
        at-=uGaze*(1.-smoothstep(.50,1.04,length(q)));
      }
      float sharp=clamp((4.-uSurfaces)*.35,-.35,.8);
      vec4 f=texture(uFace,at*uMood.xy+uMood.zw,sharp);
      if(uLips.z>0.){
        // whoever speaks: the open mouth lies over the shut one, pulled together or apart the way the lips are
        vec2 d=vec2(vUv.x-.5,vUv.y-uMouth.x),q=d/uMouth.yz;
        float k=1.-smoothstep(.70,1.,length(q));
        d.x*=1.+k*(1./uLips.y-1.); if(d.y>0.) d.y*=1.+k*(1./max(uLips.x*1.35,.12)-1.);
        vec4 open=texture(uFace,(d+vec2(.5,uMouth.x))*uMood.xy+uSpoken,sharp);
        f=mix(f,open,(1.-smoothstep(.86,1.,length(q)))*smoothstep(.05,.16,uLips.x));
      }
      paint=f.a; c=mix(c,f.rgb,f.a); }
  } else if(vMat==13.) c=texture(uFace,vUv).rgb;
  else if(vMat==4.){ float t=n.y*.55+dot(n,v)*.45; c*=.62+.62*smoothstep(-.1,.75,t)+.25*(1.-smoothstep(.02,.10,abs(t-.55))); gloss=.35; }
  else if(vMat==7.||vMat==8.||vMat>15.5&&vMat<18.5){
    // painted ground: broad matt strokes, short ones close by, bare earth where it slopes, and roads whose edges fray
    vec2 p=vPos.xz, bw=vec2(noise(p*1.7),noise(p.yx*1.7+31.))-.5; part=0.; float up0=n.y; float n2=noise(p*.6+vec2(9.,0.)), n1=noise(p*.11), l=length(vPos-uEye);
    bool town=vMat!=8., city=abs(p.x)<158.&&p.y>-276.&&p.y<166.;
    vec3 soil=c;
    bool laid=(town||city)&&vMat!=18.;
    // Keep the paving under the lip of the kerb. Dirt breaks into the
    // grass over a much wider band, with stones showing through the soil.
    float grainEdge=noise(p*5.7+bw);
    float d=vCol.a*12.+dot(bw,vec2(laid?.10:.55)), at=0.;
    float coverage=1.;
    if(laid){
      float feather=clamp(fwidth(d),.045,.24);
      coverage=1.-smoothstep(-.09-feather,.14+feather,d+.08*(grainEdge-.5));
      float verge=1.-smoothstep(.10,1.05,d+.64*(n2-.5)+.39*(grainEdge-.5));
      vec3 loam=mix(vec3(.47,.37,.26),vec3(.69,.58,.40),n2);
      loam=mix(loam,soil,.42*smoothstep(.35,.68,n1+dot(bw,vec2(.5))));
      soil=mix(soil,loam,verge);
      soil*=1.-.26*(1.-smoothstep(.16,.42,d));
      if(coverage>.001){
        at=1.;
        c=vMat==16.?vec3(.80,.83,.81):vMat==17.?vec3(.63,.65,.68):vec3(.74,.69,.61);
        c*=.93+.09*n2+.048*n1;
      } else c=soil;
    } else {
      float edge=town?0.:2.8;
      d+=(n2-.5)*.9;
      vec3 path=mix(vec3(.70,.51,.34),vec3(.81,.66,.46),n2);
      c=mix(path,c,smoothstep(edge-.44,edge+1.12,d+.27*(grainEdge-.5)));
    }
    float st=noise(vec2(p.x*.55+p.y*.35,p.y*1.9-p.x*.8)); c*=.965+.07*smoothstep(.54,.58,st)-.05*smoothstep(.76,.8,noise(p*.42+4.));
    float near=1.-smoothstep(9.,30.,l), pale=smoothstep(.62,.8,dot(c,vec3(.333)));
    if(at<.5){
      if(uSurfaces>2.5){
        // Rotated octaves avoid the square lattice of world-space value noise.
        mat2 turn=mat2(.8,.6,-.6,.8);
        vec2 uv=turn*p+bw*.09;
        float footprint=max(length(dFdx(p)),length(dFdy(p)));
        float fine=1.-smoothstep(.006,.026,footprint);
        float mid=1.-smoothstep(.018,.075,footprint);
        float fade=1.-smoothstep(15.,52.,l);
        float mottling=noise(uv*1.35)*.6+noise(turn*uv*4.9)*.4;
        float grains=(noise(uv*37.)-.5)*fine;
        float ridges=abs(noise(turn*uv*12.)-.5)-.24;
        c*=1.+fade*(.22*(mottling-.5)+.31*grains+.24*ridges*mid);
        vec2 cell=turn*uv*5.4;
        vec2 id=floor(cell);
        float seed=hash(id);
        vec2 local=fract(cell)-.5+(vec2(hash(id+31.),hash(id+17.))-.5)*.44;
        float width=clamp(footprint*4.,.012,.15);
        float dist=length(local*vec2(.88,1.32));
        float rock=smoothstep(.72,.93,seed)*(1.-smoothstep(.14-width,.14+width,dist))*mid*fade;
        c=mix(c,vec3(.48,.43,.35)*(.85+.28*seed),rock*.75*(1.-pale));
        if(uSurfaces>3.5){
          vec2 bed=turn*uv*17.;
          vec2 drift=vec2(noise(bed),noise(bed+37.))-.5;
          float grit=noise(uv*86.+drift*2.)-.5;
          float close=fade*mid*(1.-pale*.7);
          float seam=smoothstep(.15,.43,abs(noise(bed*.21+drift*.28)-.5));
          c*=1.+close*(grit*.28*visible(uv*86.)-.16*seam);
          c+=close*vec3(.034,.024,-.016)*drift.x;
          n=normalize(n+close*(.16+.14*seam)*vec3(drift.x,0.,drift.y));
        }
        vec2 slope=vec2(dFdx(ridges),dFdy(ridges))*mid;
        vec3 dx=dFdx(vPos),dy=dFdy(vPos);
        vec3 grainNormal=dx*inversesqrt(max(dot(dx,dx),1e-9))*slope.x+dy*inversesqrt(max(dot(dy,dy),1e-9))*slope.y;
        n=normalize(n+vec3(local.x,0.,local.y)*rock*2.1-grainNormal*.48*fade);
      }
      c*=1.+near*(1.-pale*.7)*(.10*smoothstep(.62,.68,noise(vec2(p.x*7.+p.y*2.,p.y*2.3)))-.10*smoothstep(.66,.72,noise(vec2(p.x*2.1-p.y*.7,p.y*8.))));
      vec2 pf=fract(p*3.3)-.5; c*=1.-near*.16*step(.955,hash(floor(p*3.3)))*(1.-smoothstep(.18,.24,length(pf*vec2(1.,1.5))))*visible(p*3.3);
      c=mix(c,mix(vec3(.40,.30,.23),vec3(.55,.60,.70),pale)*(.85+.3*st),(1.-smoothstep(.80,.93,up0))*.62);
      c+=pale*near*visible(p*26.)*step(.9965,hash(floor(p*26.)))*.28*(1.-uNight*.5);
    } else { // laid stones, each with its own shade
      vec2 q=p*vec2(.88,1.14)+bw*.047; q.x+=.5*mod(floor(q.y),2.); vec2 id=floor(q),f=fract(q)-.5; float far=smoothstep(14.,46.,l),e=max(abs(f.x),abs(f.y));
      vec2 bevelDist=abs(f)-vec2(.385);
      float corner=length(max(bevelDist,0.))+min(max(bevelDist.x,bevelDist.y),0.)+.385;
      float edge=mix(corner,e,far)+.029*(noise(p*8.)-.44);

      float aa=clamp(max(length(dFdx(p)),length(dFdy(p)))*.80,.022,.13);
      float grout=smoothstep(.455-aa,.455+aa,edge);
      c*=mix(.88+.2*hash(id),1.,far)*mix(1.-.34*grout,.95,far);
      float moss=smoothstep(.57,.84,n2+.36*(grainEdge-.5));
      c=mix(c,vec3(.32,.36,.19),moss*grout*(1.-far)*.62);
      if(detail>0.){
        vec2 bevel=sign(f)*smoothstep(vec2(.365),vec2(.48),abs(f));
        n=normalize(n+detail*vec3(bevel.x,0.,bevel.y)*.65*(1.-grout));
        c*=1.+detail*(.12*((noise(p*16.)-.5)*visible(p*16.))+.07*dot(bevel,uSun.xz));
      }
      if(close>0.&&fine>0.&&up0>.7){
        // Follow the look down between the stones until it meets something.
        vec3 flat_=c; vec3 whole=normalize(vNorm);
        vec2 q0=p*vec2(.88,1.14)+bw*.047; float deep=(.020+.009*fine)*close;
        int steps=fine>1.5?16:9; float s=1./float(steps),t=0.,was=1.,h=1.;
        vec2 dq=-v.xz/max(v.y,.16)*deep*1.25; dq*=min(1.,.55/max(length(dq),1e-5));
        for(int i=0;i<steps;i++){ h=paving(q0+dq*t,id,f); if(1.-t<=h) break; was=1.-t-h; t+=s; }
        float over=max(h-(1.-t),0.); t=max(0.,t-s*over/max(over+was,1e-4));
        vec2 qh=q0+dq*t; h=paving(qh,id,f);
        vec2 a_,b_; const float e_=.016;
        vec2 g=vec2(paving(qh+vec2(e_,0.),a_,b_)-h,paving(qh+vec2(0.,e_),a_,b_)-h)/e_*deep*1.25;
        float tone=hash(id+3.1),grain=noise(qh*23.),dust=noise(qh*61.)-.5,pit=smoothstep(.70,.86,noise(qh*31.+7.));
        vec3 stone=(vMat==16.?vec3(.80,.835,.82):vMat==17.?vec3(.63,.65,.68):vec3(.735,.685,.605))*(.80+.30*tone);
        stone=mix(stone,stone*vec3(1.07,.98,.88),smoothstep(.3,.9,hash(id+8.)));
        stone*=1.+.20*(noise(qh*3.1+id)-.5)+.16*(grain-.5)+.12*dust-.20*pit;
        // earth and moss lie between them
        vec3 earth=mix(vec3(.45,.365,.265),vec3(.375,.425,.20),smoothstep(.47,.66,noise(p*.9+3.)))*(.76+.55*noise(qh*37.));
        if(vMat==16.) earth=mix(earth,vec3(.45,.50,.49),.6);
        float gap=1.-smoothstep(.16,.52,h+.10*dust);
        vec3 done=mix(stone,earth,gap)*mix(.60,1.,smoothstep(.02,.80,h));
        g+=(vec2(noise(qh*40.),noise(qh*40.+31.))-.5)*(.16+.20*gap);
        n=normalize(mix(n,normalize(whole-vec3(g.x,0.,g.y)*.95),close));
        c=mix(flat_,done,close);
        if(fine>1.5&&uSun.y>.06){
          // and the sun does not reach the bottom of every gap
          vec2 ds=uSun.xz/max(uSun.y,.22)*deep*1.25; float shut=0.;
          for(int i=1;i<=5;i++){ float k=float(i)*.17; shut=max(shut,paving(qh+ds*k,a_,b_)-h-k); }
          inset=1.-.85*close*smoothstep(.02,.22,shut);
        }
      }
    }
    if(detail>0.){
      float grit=(noise(p*32.)-.5)*visible(p*32.);
      float spot=noise(p*.92+9.)-.5;
      c*=1.+detail*(.16*grit+.18*spot);
      c=mix(c,c*vec3(.69,.78,.85),uWet*smoothstep(.46,.79,n2)*detail);
    }
    if(laid && at>.5){
      c=mix(soil,c,coverage);
      n=normalize(mix(normalize(vNorm),n,coverage));
      inset=mix(1.,inset,coverage);
    }
    pavement=at*coverage*smoothstep(.70,.97,up0);
    if(at<.5 && l<48. && (city||town?d>.5:d>3.)){
      float sod=noise(p*2.7)*.29+n2*.46+n1*.25;
      float turf=smoothstep(.02,.12,c.g-c.r)*(1.-smoothstep(24.,48.,l));
      float relief=smoothstep(.3,.72,sod);
      n=dent(n,.068*relief+.012*noise(p*6.),turf*detail);
      c*=1.+turf*(relief-.5)*.37;
      meadow=turf*smoothstep(.955,.997,up0)*(1.-smoothstep(.32,.465,sod))*smoothstep(.26,.9,uWet);
      c*=mix(vec3(1.),vec3(.43,.56,.63),meadow);
      n=normalize(mix(n,vec3(0.,1.,0.),meadow*.86));
    }
    float film=mix(.38,.95,smoothstep(.17,.72,n2+.16*n1));
    gloss=uWet*mix(.19,film,pavement);
    c*=mix(vec3(1.),vec3(.31,.41,.61),uWet*pavement);
    // WATER is -2.5 m. Fine ripples and a darker tide mark on exposed sand.
    if(vMat==8. && vPos.y < -1.35){
      float height=vPos.y+2.5;
      float wet=1.-smoothstep(.04,.69,height+.24*bw.x+.08*(grainEdge-.5));
      float sand=1.-smoothstep(.45,1.13,height);
      float ribs=sin(dot(p,vec2(11.,23.))+5.*n2+1.8*st);
      c*=mix(vec3(1.),vec3(.62,.69,.74),wet);
      c*=1.+sand*near*(.09*ribs*visible(p*5.)+.19*(grainEdge-.5));
      gloss=max(gloss,.51*wet);
    }
  } else if(vMat==9.){
    if(close<1.) c*=mix(.94+.10*noise(vec2(vPos.y*9.+vPos.x*2.,vPos.z*2.+vPos.x*7.)),1.,close);
    if(close>0.){
      vec2 g=own?vAt:vec2(wall.y,wall.x)+8.; float sort=own?g.y:0.;
      bool boards=sort>50.,laid=sort>100.,sawn=sort<-33.;
      float seed=fract(vPart*7.31)*9.; g.y-=laid?110.:boards?64.:sawn?-64.:0.;
      float h=0.,seam=0.; vec3 w=c;
      if(sawn){
        // the rings of the tree, and the cracks it got while drying
        vec2 m=vec2(fract(g.x)-.5,g.y); m*=1.+.10*noise(m*9.+seed); float r=length(m);
        float rings=sin((r+.006*noise(m*31.+seed))*330.);
        w*=.90+.10*rings*visible(vec2(r*52.))+.10*(noise(g*61.)-.5);
        h=.0004*rings-.004*(1.-smoothstep(0.,.10,abs(fract(atan(m.y,m.x)*.95+seed)-.5)))*smoothstep(.0,.05,r);
      } else {
        float row=0.,y=0.;
        if(boards){
          row=floor(g.y/.19); y=(fract(g.y/.19)-.5)*.19; seed+=hash(vec2(row,seed))*17.;
          float gap=.095-abs(y)-.0012*noise(vec2(g.x*7.,row));
          if(laid){ float at=(g.x+hash(vec2(row,3.7))*3.)/2.7; seed+=floor(at)*3.3; gap=min(gap,.5*2.7-abs(fract(at)-.5)*2.7);
            // two nails at each end
            vec2 nail=vec2(1.35-abs(fract(at)-.5)*2.7-.045,abs(y)-.055); float d=length(nail);
            w=mix(w,vec3(.16,.14,.14),1.-smoothstep(.0050,.0075,d)); h+=.0015*(1.-smoothstep(.004,.012,d)); }
          float px=max(length(vec2(dFdx(g.y),dFdy(g.y))),.0004);
          float width=laid?.0048:.0032;
          seam=1.-smoothstep(width-px*.7,width+px*.7,gap);
          if(seam>0.&&laid){
            // how far down one sees: the far edge of the gap is in the way when looking across it
            vec3 across=slope(n,g.y); float look=abs(dot(v,across))/max(dot(v,n),.12);
            seam*=.55+.45*exp(-look*.9);
          }
          h-=.0026*(1.-smoothstep(0.,.013,gap));
          w*=.83+.34*hash(vec2(row+seed,floor(seed*3.)));
          w=mix(w,w*vec3(1.06,.98,.86),hash(vec2(seed,row+4.)));
        } else y=g.y;
        // knots push the grain aside
        vec2 cell=vec2(g.x/1.15+seed,floor(seed)+floor(g.y/.24)); vec2 k=vec2(fract(cell.x)*1.15,fract(g.y/.24)*.24);
        float has=step(.62,hash(floor(cell))); vec2 kn=k-vec2(.3+.5*hash(floor(cell)+5.),.07+.10*hash(floor(cell)+9.)); kn.x*=.42; float kd=length(kn);
        float yy=g.y+.030*(noise(vec2(g.x*.9+seed*5.,g.y*7.))-.5)+has*.020*exp(-kd*42.)*sign(kn.y);
        vec2 r=vec2(yy*31.+2.6*noise(vec2(g.x*.55+seed*3.,g.y*4.)),g.x*.35);
        float ring=abs(fract(r.x)-.5)*2.; ring=smoothstep(.10,.95,ring);
        float fibre=noise(vec2(g.x*5.+seed*7.,yy*230.)),fibre2=noise(vec2(g.x*2.2+seed,yy*88.));
        float vr=visible(vec2(r.x)),vf=visible(vec2(yy*150.)),vm=visible(vec2(yy*60.));
        w*=1.+vr*(.23*(ring-.55))+vf*.17*(fibre-.5)+vm*.20*(fibre2-.5)+.14*(noise(vec2(g.x*.8+seed*2.,yy*6.))-.5);
        float knot=has*(1.-smoothstep(.007,.016,kd)); w=mix(w,w*vec3(.42,.36,.33),knot*.85);
        w*=1.-.30*has*(1.-smoothstep(.0,.020,abs(kd-.017)))*vr;
        // checks: long thin cracks along old beams
        float split=boards?1.:abs(noise(vec2(g.x*.9+seed*11.,yy*17.))-.5)+.6*smoothstep(.45,.25,noise(vec2(g.x*.7+seed,yy*3.)));
        float crack=(1.-smoothstep(.0,.045,split))*vm;
        h+=vf*.00050*(fibre-.5)+vr*.00045*ring+vm*.0004*fibre2;
        w*=1.-.45*crack; h-=.0018*crack;
      }
      w*=1.-.80*seam;
      c=mix(c,w,close); n=normalize(mix(n,dent(n,h,1.),close));
      // feet have polished the floor
      if(laid||boards&&n.y>.6){ wax=.16*close*(1.-seam); polish=26.; }
    }
  }
  else if(vMat==11.||vMat==12.){
    // Filter the continuous coordinates before staggering rows. Differentiating
    // fract() or the shifted UVs produces false edges at every tile boundary.
    vec2 grid=wall*(vMat==11.?vec2(2.6,3.1):vec2(.9,1.5));
    vec2 width=clamp(fwidth(grid)*.65,vec2(.009),vec2(.23));
    float vis=visible(grid);
    grid.x+=.5*mod(floor(grid.y),2.);
    vec2 cell=fract(grid);
    vec2 border=min(cell,1.-cell);
    vec2 seams=smoothstep(vec2(.032)-width,vec2(.032)+width,border);
    float tile=hash(floor(grid))-.5;
    float shade=vMat==11.?(.96+.19*tile)*(.83+.17*seams.x)*(.70+.30*smoothstep(-width.y,.16+width.y,cell.y))
                           :(1.+.14*tile)*(.78+.22*seams.x*seams.y);
    c*=mix(1.,shade,vis*(1.-smoothstep(32.,90.,range)));
  }
  else if(vMat==3.){
    // combed strands, finer than any corner of the shape, that fade out when they get narrower than a pixel
    vec2 fw=fwidth(vUv); float x=vUv.x, y=vUv.y;
    if(uSurfaces>4.5){
      float strand=noise(vec2(x*6.4,y*1.2));
      c*=1.+(strand-.5)*.19*(uSurfaces-4.)*(1.-smoothstep(.04,.16,fw.x));
    }
    float a=noise(vec2(x*1.0,y*.35)), b=noise(vec2(x*2.6+17.,y*.55+3.));
    float ka=1.-smoothstep(.35,1.1,fw.x), kb=1.-smoothstep(.14,.45,fw.x);
    c*=1.+(a-.5)*.24*ka+(b-.5)*.16*kb; c*=1.-.26*kb*smoothstep(.76,.88,noise(vec2(x*1.1+41.,y*.16)));
  }
  else if(vMat==21.){
    // short hairs that lie one way, and tufts of them
    vec2 u=vUv; float w=fwidth(u.x)*340., k=1.-smoothstep(.5,1.6,w), k2=1.-smoothstep(.5,1.6,w*.28);
    float a=noise(vec2(u.x*340.,u.y*26.)), b=noise(vec2(u.x*95.+9.,u.y*11.));
    c*=1.+(a-.5)*.26*k+(b-.5)*.22*k2; c*=1.-.20*k*smoothstep(.72,.90,noise(vec2(u.x*210.+31.,u.y*15.)));
  }
  else if(vMat==22.){
    // rows of rounded scales, every other row shifted by half
    vec2 q=vec2(vUv.x*5.2,vUv.y*4.2); float w=max(fwidth(q.x),fwidth(q.y)), k=1.-smoothstep(.12,.45,w);
    float r=floor(q.y); q.x+=mod(r,2.)*.5; vec2 f=vec2(fract(q.x)-.5,fract(q.y)); float e=length(vec2(f.x*1.05,f.y-.10));
    float ridge=1.-smoothstep(.015,.095,abs(e-.62));
    c+=k*ridge*vec3(.092,.069,.035);
    gloss+=k*(.08+.14*ridge);
    c*=1.+k*(.10*(f.y-.4)-.34*smoothstep(.70-.08,.70,e)+.10*(noise(vec2(floor(q.x),r)*1.7)-.5));
  }
  else if(vMat==24.){ c*=1.+(noise(vPos.xy*3.)-.5)*.05; }
  else if(vMat==26.){ float w=fwidth(vUv.x), f=fract(vUv.x); c*=.95+.09*f-.34*smoothstep(.90-w,.97,f)*(1.-smoothstep(.3,.8,w)); }
  else if(vMat==20.){ float w=fwidth(vUv.x), r=abs(fract(vUv.x)-.5)*2.; c*=1.+(smoothstep(.15,.55,r)-.72)*.42*(1.-smoothstep(.20,.60,w)); }
  else if(vMat>28.5&&vMat<35.5){
    vec3 w=mod(vPos,64.); float near=1.-smoothstep(4.,14.,range),more=near*step(2.5,uSurfaces);
    if(vMat==29.){ // waxed skin, with a bloom on it and small pale dots
      wax=.42; polish=70.;
      if(uSurfaces>2.5&&more>0.){ c*=1.+more*.16*(fieldNoise(w*34.)-.5);
        if(fine>0.) c=mix(c,c*1.18+.05,close*.55*smoothstep(.74,.84,fieldNoise(w*330.))*visible(w.xy*200.)); }
    } else if(vMat==30.){ // pores
      wax=.10; polish=18.;
      if(uSurfaces>2.5&&more>0.){ float h=fieldNoise(w*260.),a=visible(w.xy*170.); c*=1.+more*(.16*(h-.5)*a+.14*(fieldNoise(w*41.)-.5)); if(fine>0.) n=dent(n,h*.0011,close*a); }
    } else if(vMat==31.){ // wet scales
      wax=.80; polish=44.;
      if(uSurfaces>2.5&&more>0.){ float h=fieldNoise(w*210.),a=visible(w.xy*140.); c*=1.+more*.20*(h-.5)*a; if(fine>0.){ c+=close*.05*sin(h*9.+vec3(0.,2.1,4.2)); n=dent(n,h*.0010,close*a); } }
    } else if(vMat==32.){ // crust, with flour left on it
      if(uSurfaces>2.5&&more>0.){ float h=fieldNoise(w*46.),m=fieldNoise(w*120.); c*=1.+more*(.26*(h-.5)+.14*(m-.5));
        if(fine>0.){ c=mix(c,vec3(.93,.88,.78),close*.34*smoothstep(.56,.78,fieldNoise(w*27.+5.))*smoothstep(-.1,.7,n.y)); n=dent(n,h*.0050+m*.0014,close); } }
      wax=.05; polish=9.;
    } else if(vMat==33.){ // glaze that ran a little
      wax=.70; polish=90.; if(uSurfaces>2.5&&more>0.) c*=1.+more*.16*(fieldNoise(w*vec3(29.,9.,29.))-.5);
    } else if(vMat==34.&&uSurfaces<2.5) c*=.90+.20*noise(vec2((w.x+w.z)*9.,w.y*1.7));
    else if(vMat==35.&&uSurfaces<2.5) c*=.92+.16*noise(w.xz*1.7+w.y);
    else if(vMat==34.){ // bark
      vec2 a=abs(vNorm.xz); a/=max(a.x+a.y,1e-4); float weight=smoothstep(.35,.65,a.x);
      vec2 px=vec2(w.x+.6*w.z,w.y),pz=vec2(w.z-.6*w.x,w.y);
      float birch=smoothstep(.62,.78,min(c.r,min(c.g,c.b)));
      #define FURROW(q) (abs(noise(vec2(q.x*13.+1.4*noise(q*vec2(3.,2.1)),q.y*2.3))-.5)*2.)
      #define CHIP(q) noise(vec2(q.x*37.,q.y*11.))
      float ridge=mix(FURROW(px),FURROW(pz),weight),chip=mix(CHIP(px),CHIP(pz),weight),dash=mix(noise(vec2(px.x*2.6,px.y*17.)),noise(vec2(pz.x*2.6,pz.y*17.)),weight);
      float k=1.-smoothstep(18.,46.,range); float r=smoothstep(.0,.42,ridge);
      c*=1.+k*(1.-birch)*(.42*(r-.72)+.20*(chip-.5));
      c=mix(c,vec3(.20,.18,.18),birch*k*.82*smoothstep(.71,.77,dash)); c*=1.+birch*k*.10*(chip-.5);
      if(close>0.) n=dent(n,mix(.011*r+.0035*chip,.0022*chip-.003*smoothstep(.70,.78,dash),birch),close);
    } else { // weathered stone
      float l=fieldNoise(w*vec3(2.3,3.1,2.3)),m=fieldNoise(w*11.),k=1.-smoothstep(20.,60.,range);
      c*=1.+k*(.20*(l-.5)+.16*(m-.5));
      if(fine>0.&&close>0.){
        float s=fieldNoise(w*43.),crack=0.;
        if(own){
          // cut stone: blocks as long as an arm, set in courses
          vec2 q=vAt/vec2(1.14,.46); q.x+=.5*mod(floor(q.y),2.); vec2 e=(.5-abs(fract(q)-.5))*vec2(1.14,.46);
          float gap=min(e.x,e.y)-.0016*(noise(vAt*23.)-.5);
          crack=1.-smoothstep(.0035,.0085,gap); c*=1.+close*(.15*(hash(floor(q)+vPart*41.)-.5));
          c*=1.-close*.10*(1.-smoothstep(.0,.05,gap));
        } else {
          crack=1.-smoothstep(.0,.013,abs(fieldNoise(w*vec3(1.7,4.1,1.7)+3.)-.5));
          crack*=smoothstep(.55,.70,fieldNoise(w*.9+7.));
        }
        c*=1.+close*(.20*(s-.5)-.42*crack);
        // lichen where the rain falls
        float grow=smoothstep(.60,.72,fieldNoise(w*3.3+11.)+.12*(s-.5))*smoothstep(.1,.7,n.y);
        c=mix(c,mix(vec3(.60,.61,.42),vec3(.72,.70,.62),step(.5,m)),close*.42*grow);
        n=dent(n,.0052*m+.0024*s-.012*crack+.0012*grow,close);
      }
    }
  }
  else if(vMat==5.){
    glow=.62+.38*uNight; c=mix(c*.98,c*1.15,uNight);
    if(close>0.&&own&&vCol.b>.35){
      // small panes in lead, none of them quite level with its neighbour
      vec2 q=mat2(.707,.707,-.707,.707)*vAt*vec2(1.,.72)*7.6; vec2 id=floor(q),f=abs(fract(q)-.5);
      float px=max(length(fwidth(q))*.6,.004),lead=smoothstep(.462-px,.462+px,max(f.x,f.y)),r=hash(id);
      vec3 tilt=normalize(n+.10*vec3(r-.5,hash(id+3.)-.5,hash(id+9.)-.5)); vec3 m=reflect(-v,tilt);
      float e=pow(1.-clamp(dot(tilt,v),0.,1.),3.),wave=noise(vAt*9.);
      vec3 pane=mix(c*(.80+.24*r+.10*wave),mix(uSkyLow,uSkyTop,smoothstep(-.1,.6,m.y))*(.75+.5*wave),(1.-uNight*.8)*(.16+.5*e)*step(-.25,m.y));
      c=mix(c,mix(pane,vec3(.17,.16,.18),lead),close); glow=mix(glow,glow*(1.-lead*.8),close);
      n=normalize(mix(n,tilt,close)); wax=.5*close*(1.-lead); polish=120.;
    }
  }
  else if(vMat==10.) glow=1.;
  else if(vMat==36.){
    // the glass of a street lamp: dull by day, and all of them are lit at once
    glow=uDusk;
    float edge=pow(1.-min(abs(dot(n,v)),1.),2.);
    c=mix(mix(c*vec3(.50,.53,.60),uSkyTop*.85+.10,.35+.35*edge),c*1.10,uDusk);
  }
  if(detail>0.){
    // Unlike screen-space grain, the weave follows the animated rest pose.
    vec2 local=vec2(vLocal.x+.47*vLocal.z,vLocal.y-.33*vLocal.z);
    if(vMat==27.){
      // Embroidered rosettes sit on the same rest-space mesh as the lining.
      vec2 uv=local*31.;
      float fade=visible(uv*1.35);
      uv.x+=.5*mod(floor(uv.y),2.);
      vec2 cell=fract(uv)-.5;
      float radius=length(cell);
      float rose=abs(radius-.27-.097*cos(5.*atan(cell.y,cell.x)));
      float border=abs(abs(cell.x)+abs(cell.y)-.49);
      float stitch=1.-smoothstep(.012,.065,min(rose,min(border,abs(radius-.072))));
      c=mix(c,c*1.23+vec3(.18,.125,.11),fade*stitch);
      gloss=.12+.08*stitch*fade;
    } else if(vMat==2.){
      bool border=vAt.y>=31.99 && vAt.x>=0. && vAt.x<=8.01;
      bool cape=vAt.y>=63.99;
      vec2 panel=vec2(vAt.x,vAt.y-(cape?64.:32.));
      if(border) local=panel*vec2(.078,cape?.062:.026);
      vec2 thread=local*185.;
      float silk=sin(thread.x*6.283)*sin(thread.y*6.283)*visible(thread);
      c*=1.+detail*(.075*silk+.06*(noise(local*45.)-.5));
      // Two colours of thread woven in diamonds in the undeformed garment.
      vec2 loom=vec2(vLocal.x+.38*vLocal.z,vLocal.y)*vec2(23.,17.);
      vec2 cell=abs(fract(loom)-.5);
      float diamond=cell.x+cell.y;
      float motif=1.-smoothstep(.016,.052,abs(diamond-.46));
      motif+=1.-smoothstep(.04,.12,diamond);
      c+=detail*visible(loom*2.)*motif*(.10*c+vec3(.018,.012,.007));
      float rib=sin(6.283*(thread.x+thread.y)*.5)*visible(thread*.5);
      c*=1.+detail*.048*rib;
      gloss=detail*(.064+.026*rib);
      if(border){
        // A scalloped double border with pendant diamonds. Derivatives
        // fade fine stitches before they can shimmer in a walking shot.
        vec2 p=panel*vec2(cape?.75:1.,cape?1.36:.77);
        float x=abs(fract(p.x)-.5);
        float arc=.32+.23*cos(6.283*p.x);
        float threadDist=min(abs(p.y-.105),abs(p.y-.26-arc));
        float drop=x+abs(p.y-.62)*.72;
        float stitch=1.-smoothstep(.018,.053,threadDist);
        stitch=max(stitch,1.-smoothstep(.03,.065,abs(drop-.155)));
        if(cape) stitch=max(stitch,1.-smoothstep(.025,.055,abs(panel.x-7.81)));
        stitch*=visible(p)*detail;
        c=mix(c,vec3(.99,.76,.35),.92*stitch);
        gloss+=.29*stitch;
      }
    } else if(vMat==1.){
      float warm=(noise(local*17.)-.5)*.032*visible(local*17.);
      float micro=(noise(local*265.)-.5)*.025*visible(local*265.);
      c*=1.+detail*(micro+vec3(1.,.28,.12)*warm);
    } else if(vMat==6.){
      vec2 leaves=local*vec2(4.,6.);
      float speckle=noise(leaves)*.7+noise(leaves*2.5)*.3;
      c*=mix(vec3(.74,.82,.86),vec3(1.22,1.15,.85),speckle);
      if(vPart<0.) c*=mix(vec3(.66,.75,.66),vec3(1.13,1.12,.91),smoothstep(.02,.39,vLocal.y));
    } else if(vMat==9.&&close<1.){
      float detail=detail*(1.-close);
      vec2 wood=wall*vec2(12.,1.4);
      float rings=sin((wood.x+.82*noise(wood*.65))*4.);
      c*=1.+detail*(.10*rings*visible(wood)+.2*(noise(wood)-.5));
      gloss=.1*detail;
    } else if(vMat==11.||vMat==12.||vMat==0.){
      vec2 q=wall*(vMat==11.?vec2(2.6,3.1):vec2(.9,1.5));
      float tileDetail=detail*visible(q);
      q.x+=.5*mod(floor(q.y),2.);
      vec2 f=fract(q)-.5;
      if(vMat!=0.){
        vec2 lip=sign(f)*smoothstep(vec2(.38),vec2(.49),abs(f));
        n=normalize(n+tileDetail*.25*(lip.x*across+lip.y*along));
        c*=1.+detail*.13*(noise(wall*6.)-.5);
        if(vMat==11.){
          float lipShade=smoothstep(.22,.46,f.y);
          c*=1.+tileDetail*(.19*lipShade-.10*(1.-smoothstep(-.45,-.29,f.y)));
        }
      }
      c*=1.+detail*(.11*(noise(wall*18.)-.5)*visible(wall*18.)+.13*(noise(wall*1.7)-.5));
      gloss=detail*uWet*.26;
    } else if(vMat==22.){
      vec2 scale=vUv*vec2(5.2,4.2);
      scale.x+=.5*mod(floor(scale.y),2.);
      vec2 cell=fract(scale)-vec2(.5,.10);
      float ridge=1.-smoothstep(.015,.08,abs(length(cell)-.54));
      c*=1.+detail*visible(scale)*(.24*ridge+.12*(noise(scale*5.)-.5));
      gloss=.18*detail;
    } else if(vMat==21.||vMat==24.){
      vec2 grain=local*vec2(96.,53.);
      c*=1.+.18*detail*visible(grain)*(noise(grain)-.5);
    }
  }
  if(close>0.&&(vMat==11.||vMat==12.||vMat==0.&&uFlash.a==0.)){
    // Measured on the wall itself, so that courses follow a house however it is turned.
    vec2 g=own?vAt:wall;
    if(vMat==12.){
      vec2 q=wall*vec2(.9,1.5); q.x+=.5*mod(floor(q.y),2.); vec2 id=floor(q),f=(fract(q)-.5)/vec2(.9,1.5);
      float a=hash(id),b=hash(id+7.);
      vec2 d=abs(f)-(.5/vec2(.9,1.5)-.030-.012*a); float e=length(max(d,0.))+min(max(d.x,d.y),0.)+.016*(noise(wall*13.)-.5);
      float body=1.-smoothstep(-.020,.018,e),rough=noise(wall*9.+id*3.),pit=noise(wall*43.),coarse=noise(wall*3.1+id);
      vec3 w=vCol.rgb*(.84+.26*a)*(1.+.22*(coarse-.5)+.16*(rough-.5)+.16*(pit-.5));
      w=mix(w,w*vec3(1.05,.99,.90),b);
      vec3 lime=vCol.rgb*vec3(.60,.57,.53)*(.88+.24*pit);
      w=mix(lime,w,body)*mix(.80,1.,smoothstep(.05,-.05,e+.02));
      c=mix(c,w,close*.92);
      n=normalize(mix(n,dent(normalize(vNorm)*(gl_FrontFacing?1.:-1.),.017*body+.0075*rough+.0022*pit+.006*coarse+.010*dot(f,vec2(a,b)-.5),1.),close));
    } else if(vMat==11.){
      vec2 q=wall*vec2(2.6,3.1); q.x+=.5*mod(floor(q.y),2.); vec2 id=floor(q),f=fract(q);
      float a=hash(id),x=(f.x-.5),lip=smoothstep(.0,.09+.03*a,f.y);
      float curve=1.-4.*x*x,side=smoothstep(.49,.445,abs(x));
      float grain=noise(wall*37.+id),stain=noise(wall*2.2);
      c*=1.+close*(.24*(a-.5)+.20*(grain-.5)*visible(wall*37.)+.20*(stain-.5)); c*=1.-close*.34*(1.-side*lip);
      n=dent(n,(.013*curve+.020*(1.-f.y))*side*lip+.0016*grain,close*.9);
    } else {
      // plaster put on by hand, and dust in its hollows
      float a=noise(g*2.7+vPart*31.),b=noise(vec2(g.x*9.+4.*a,g.y*13.)),d=noise(g*61.),f=noise(g*23.+5.);
      float big=visible(g*61.),mid=visible(g*23.);
      c*=1.+close*(.085*(a-.5)+.075*(b-.5)+.085*(d-.5)*big+.07*(f-.5)*mid);
      n=dent(n,.0045*b+.0016*f*mid+.0007*d*big,close*(own?1.:.45));
    }
  }
  if(vMat==1. && range<11.){
    // the navel, in metres from its middle: a pit with a soft edge, darkest under the fold at the top
    vec2 q=(vUv+5.)*.25/vec2(.0052,.0080);
    if(dot(q,q)<16.){
      float close=1.-smoothstep(6.,11.,range), r=length(q);
      float pit=exp(-r*r*1.15), under=smoothstep(1.55,.20,length((q-vec2(0.,.16))*vec2(.92,1.)));
      n=dent(n,-.0034*pit+.0009*exp(-(r-1.5)*(r-1.5)*3.),close);
      c*=mix(vec3(1.),vec3(.60,.46,.41),close*under*(.72+.28*clamp(q.y,-1.,1.)));
    }
  }
  if(vMat==1. && range<12.){
    vec2 uv=vec2(vLocal.x+.48*vLocal.z,vLocal.y-.27*vLocal.z);
    float fade=(1.-smoothstep(4.,12.,range))*visible(uv*83.);
    float grain=noise(uv*83.)-.5;
    c*=1.+fade*grain*.016;
    if(uSurfaces>2.5){
      vec2 pores=uv*370.;
      float amp=visible(pores)*fade;
      if(uSurfaces>3.5){
        vec2 fibres=uv*vec2(180.,250.);
        float dye=(noise(fibres)-.5)*visible(fibres);
        c*=1.+fade*(.022*dye+.015*(noise(uv*35.)-.5));
      }
      vec2 micro=vec2(noise(pores),noise(pores+19.))-.5;
      vec3 tangent=normalize(cross(n,abs(n.y)<.9?vec3(0,1,0):vec3(1,0,0)));
      n=normalize(n+amp*.023*(micro.x*tangent+micro.y*cross(n,tangent)));
    }
  }
  float ndl=dot(n,uSun); if(vMat==6.) ndl=ndl*.5+.35;
  float shadow=ndl<-.3 && uLighting>=1.?0.:lit(n);
  shadow*=inset;
  float sh=smoothstep(-.02,.10,ndl)*shadow;
  if(uLighting>1.5){
    float diffuse=clamp(.24+.87*ndl,0.,1.);
    float soft=smoothstep(-.24,.42,ndl);
    sh=mix(soft,diffuse,skin?.76:.53)*shadow;
  } else if(uLighting<.5) sh=shadow*clamp(.54+.46*ndl,0.,1.);
  if(skin) sh=mix(sh,shadow*clamp(.19+.81*ndl,0.,1.),.38);
  float up=n.y*.5+.5;
  // on snow and other pale things the shade is greyer, or it looks painted blue
  vec3 dusk=mix(uShade,vec3(dot(uShade,vec3(.3,.5,.2))),.55*smoothstep(.62,.88,min(c.r,min(c.g,c.b))));
  vec3 amb=mix(dusk*.92,mix(dusk,uSkyTop,.25)+.06,up);
  // Strong sunshine deepens outdoor shade. Keep a little sky blue in it.
  float clearDay=(1.-uNight)*(1.-uMoon)*smoothstep(.18,.70,uSun.y)
                *(1.-smoothstep(.08,.75,max(uCloud,uRain)));
  if(uShow.w>0.){
    float grey=dot(amb,vec3(.2126,.7152,.0722));
    amb=mix(amb,.78*mix(amb,vec3(grey),.32),clearDay);
  }
  vec3 sun=uSunCol;
  vec3 light=mix(amb,sun,sh);
  if(uLighting>1.5){
    // Cooler skylight, warm reflected light on downward-facing surfaces.
    light*=mix(vec3(.85,.79,.78),vec3(1.04,1.04,1.06),up);
    light+=vec3(.092,.055,.034)*(1.-up)*(1.-uNight);
    if(uLighting>2.5){
      float cloud=noise(vPos.xz*.021-uTime*.005);
      float air=(1.-uNight)*(1.-uCloud);
      light*=1.-.17*sh*smoothstep(.54,.91,cloud)*uCloud;
      light*=mix(vec3(1.),mix(vec3(.86,.91,.98),vec3(1.055,1.024,.995),sh),air);
      // Sky bounce and grazing warm backlight separate foliage and hair.
      float back=max(0.,dot(-v,uSun));
      float rim=1.-clamp(dot(n,v),0.,1.);
      if(vMat==6.||vMat==3.||vMat==21.||skin)
        light+=uSunCol*air*rim*rim*(.065+.42*back*back)*(.4+.6*shadow);
      light+=uSkyTop*.085*pow(1.-clamp(dot(n,v),0.,1.),3.)*up;
    }
  }
  if(vPos.y<uSea && uGlass<=0.){
    // under water: the red goes first, and the waves gather the sun into a net of light on the bed
    float under=uSea-vPos.y;
    bool alive=vMat>36.5&&vMat<38.5;
    light*=exp(-under*vec3(.62,.13,.015)*(alive?.35:1.))*(alive?1.22:1.-.10*smoothstep(0.,.25,under));
    if(range<46.&&uWater>.5){
      vec2 q=vPos.xz*1.15;
      float s1=noise(q+vec2(uTime*.42,uTime*.19)),s2=noise(q*1.07+7.-vec2(uTime*.31,-uTime*.36));
      float net=1.-smoothstep(.0,.16,abs(s1-s2));
      light+=uSunCol*net*net*(.10+.34*sh)*smoothstep(0.,.35,under)*exp(-under*.34)*(1.-smoothstep(24.,46.,range))*max(n.y,0.);
    }
  }
  vec3 lamp=vec3(0.);
  vec3 reflected=vec3(0.);
  vec2 ripple=vec2(0.);
  if(pavement*uWet>.01){
    vec2 p=vPos.xz;
    ripple=vec2(noise(p*vec2(4.,12.)+uTime*.19),noise(p*vec2(7.,17.)-uTime*.23))-.5;
  }
  lamps();
  bool more=true;
  for(int i=0;i<(uLighting<.5?4:8)&&more;i++){
    int k=lampAt(i);
    more=k>=0;
    k=max(k,0);
    if(!more||!open(k)) continue;
    vec3 d=uLamp[k].xyz-vPos;
    float l=max(length(d),.001), radius=max(abs(uLamp[k].w),.01);
    bool jewel=uLamp[k].w < -32.;
    if(jewel) radius-=32.;
    bool blue=uLamp[k].w<0. && !jewel;
    vec3 tint=jewel?vec3(.57,1.19,1.06):blue?vec3(.11,.88,1.26):vec3(1.34,.69,.27);
    float a=1.-smoothstep(0.,radius,l);
    lamp+=tint*a*a*(.45+.55*max(dot(n,d/l),0.))*1.52;
    // The projected light footprint broadens along the viewing direction.
    if(max(pavement*uWet,meadow)>.01 && d.y>0. && l<36.){
      vec2 ray=normalize(-v.xz+vec2(.0001));
      float side=dot(d.xz,vec2(-ray.y,ray.x))+ripple.x*(.24+.055*l);
      float along=dot(d.xz,ray);
      float err=(along*v.y-d.y*length(v.xz))+ripple.y*.47;
      float width=(blue?.85:.28)+l*.019;
      if(jewel){
        // Narrow jewel lanterns taper above and below their luminous centre.
        width=.09+.19*max(0.,1.-abs(err)*1.8)+l*.009;
        err*=3.2;
      }
      float streak=exp(-side*side/(width*width)-err*err*.27);
      float halo=exp(-side*side/(width*width*9.)-err*err*.12);
      if(jewel){
        float ring=length(vec2(side,err*.31))-.4;
        reflected+=vec3(.92,.63,.24)*exp(-ring*ring*220.)*.48*smoothstep(0.,.5,along)*(1.-smoothstep(6.,22.,l));
      }
      reflected+=tint*(streak*1.65+halo*.32)*smoothstep(-.4,.4,along)*(1.-smoothstep(12.,36.,l));
    }
  }
  // many lamps in one room add up, but not without end
  light+=lamp/(1.+.36*max(lamp.r,0.));
  vec3 o=c*light;
  if((pavement>.5 || meadow>.01) && uWet>.02 && n.y>.68 && range<48.
     && (vMat==7. || vMat==8. || (vMat>=16. && vMat<=18.))){
    float pool=(pavement>.5?gloss:meadow*.86)*smoothstep(.68,.95,n.y)*(1.-smoothstep(24.,48.,range));
    vec2 cell=vPos.xz*1.6;
    float seed=hash(floor(cell));
    vec2 delta=fract(cell)-.5+.23*vec2(seed-.5,fract(seed*17.)-.5);
    float age=fract(uTime*1.75+seed);
    float rim=length(delta)-age*.38;
    float drops=(1.-smoothstep(.01,.062,abs(rim)))*(1.-age)*uRain;
    vec3 mirrored=reflect(-v,normalize(vec3(delta.x*drops,1.,delta.y*drops)));
    vec3 skyLight=mix(uSkyLow,uSkyTop,smoothstep(.0,.63,mirrored.y));
    float angle=1.-clamp(dot(n,v),0.,1.);
    o=mix(o,skyLight,pool*(.16+.46*angle*angle));
    o+=pool*(mix(1.,.26,meadow)*reflected*(.86+.58*ripple.y)+.22*drops+uSunCol*sh*pow(max(dot(mirrored,uSun),0.),110.));
  }
  if(skin){
    // Wide, soft planes of colour, with a thin warmer band at the terminator.
    // Ink and the eye reflections retain their contrast in the shade.
    float turn=smoothstep(-.26,.04,ndl);
    float day=1.-uNight;
    float key=turn*(.33+.67*shadow);
    float facing=clamp(dot(n,v),0.,1.);
    vec3 fill=mix(vec3(.81,.65,.71),vec3(1.,.98,.97),.25+.46*key+.29*up);
    fill+=vec3(.09,.01,-.015)*turn*(1.-turn)*4.;
    // muscles show because one side of each looks more towards the light than the other
    fill*=mix(.835+.205*smoothstep(-.05,.95,ndl),1.,paint);
    fill=mix(fill,vec3(1.),.58*paint);
    vec3 tone=mix(.75*amb+.07,fill,day);
    tone+=uSunCol*(.15*sh+.035*up);
    tone+=lamp/(1.+.65*max(lamp.r,0.));
    o=c*tone;
    o+=day*(1.-paint)*vec3(.123,.078,.048)*smoothstep(.19,.62,c.r)*(.6+.4*facing);
    o+=uSunCol*(.045+.15*up)*pow(1.-facing,3.)*(1.-paint);
  }
  if(vMat==4.){
    vec3 ray=reflect(-v,n);
    float horizon=ray.y+.09*ray.x;
    float line=1.-smoothstep(.02,.13,abs(horizon-.08));
    float sweep=1.-smoothstep(.03,.24,abs(ray.x+.35*ray.y-.55*ray.z));
    vec3 sky=mix(uSkyLow,uSkyTop,smoothstep(.04,.82,horizon));
    o*=.78+.21*smoothstep(-.15,.06,horizon);
    o+=(.19+.81*c)*(sky*(.06+.24*smoothstep(-.13,.14,horizon))+
             uSunCol*(line*.31+sweep*.27)*(.36+.64*shadow));
  }
  if(vMat==2. || vMat==21.){
    float seam=pow(1.-clamp(dot(v,n),0.,1.),3.);
    o+=seam*mix(uSkyLow,vec3(.70,.75,1.),.3)*.17;
  }
  vec3 h=normalize(v+uSun);
  if(uLighting>1.5){
    float fresnel=pow(1.-clamp(dot(n,v),0.,1.),3.);
    if(vMat==24.){
      float gleam=pow(max(0.,dot(n,h)),29.)*.107+pow(max(0.,dot(n,h)),85.)*.032;
      o+=uSunCol*(sh*gleam+.065*fresnel*up);
      o+=c*vec3(.095,.026,.014)*shadow*(1.-smoothstep(.04,.44,abs(ndl)));
    }
    if(vMat==6.) o+=c*vec3(.37,.28,.085)*pow(max(dot(-v,uSun),0.),3.)*(1.-uNight);
    if(vMat==21.) o+=c*(.12+.34*up)*fresnel;
    if(vMat==5.) o+=vec3(.27,.12,.02)*uNight;
  }
  if(vMat==3.){
    // Two satin bands follow the locks. Soften individual glints at a distance.
    float far=smoothstep(.22,.86,fwidth(vUv.x));
    float strand=mix(noise(vec2(vUv.x*.56,vUv.y*.23)),.5,far);
    float arc=n.y+.075*n.x+(strand-.5)*.11;
    float broad=1.-smoothstep(.025,.205,abs(arc-.47));
    float fleck=(1.-smoothstep(.015,.057,abs(arc-.42)))*smoothstep(.45,.74,strand);
    float edge=pow(1.-clamp(dot(n,v),0.,1.),3.);
    o=mix(o,c*(.64+.43*up)*vec3(.92,.9,1.08),.26*(1.-uNight));
    o+=mix(c,vec3(.94,.88,1.),.29)*(.28*broad+.36*fleck)*(.22+.78*sh);
    o+=mix(c,vec3(1.),.15)*uSkyTop*.48*edge;
  }
  if(vMat==23.){
    // light goes in at the top, wanders about and comes out along the edges
    float e=1.-clamp(dot(n,v),0.,1.); o=mix(o,c*1.25*light+.05,.55); o=mix(o,(c*.55+.45)*mix(uShade,uSunCol,.75),.62*pow(e,2.4)); o*=1.-.16*smoothstep(.5,1.,dot(n,v))*(1.-up);
    o+=smoothstep(.988,.993,dot(n,h))*.85+smoothstep(.86,.98,dot(n,normalize(vec3(-.35,.75,.55)+v)))*.16; }
  if(vMat==24.) o+=uSunCol*.14*smoothstep(.72,.98,dot(n,h))*sh;
  if(vMat==22.) o+=uSunCol*.16*smoothstep(.62,.98,dot(n,h))*sh;
  if(gloss>0.) o+=uSunCol*gloss*(smoothstep(.88,.985,dot(n,h))*sh+.25*pow(1.-clamp(dot(n,v),0.,1.),3.));
  if(wax>0.){
    vec3 back=reflect(-v,n); float e=pow(1.-clamp(dot(n,v),0.,1.),4.);
    o+=uSunCol*wax*sh*(pow(max(dot(n,h),0.),polish)+.18*pow(max(dot(n,h),0.),polish*.2));
    o+=wax*mix(uSkyLow,uSkyTop,smoothstep(-.1,.7,back.y))*(.045+.40*e)*(.35+.65*up);
    for(int i=0;i<4;i++){ int k=lampAt(i); if(k<0||uLamp[max(k,0)].w<=0.||!open(max(k,0))) continue; vec3 d=uLamp[k].xyz-vPos; float l=length(d),a=1.-smoothstep(0.,uLamp[k].w,l); o+=vec3(1.,.73,.46)*wax*a*pow(max(dot(back,d/l),0.),polish*.35)*.7; }
  }
  float rim=smoothstep(.70,.84,1.-clamp(dot(n,v),0.,1.))*(vMat==8.||vMat==7.||vMat>15.5||vMat==6.?0.:skin?.25:1.);
  o+=c*uSkyTop*rim*.35*smoothstep(-.3,.4,n.y+n.x*.3);
  // the brightest parts bend over instead of burning out
  vec3 bent=mix(o,.80+.22*(1.-exp(-(o-.80)/.22)),step(.80,o));
  if(skin){
    // Skin bends over sooner, and half of the way with all its colour: bent one channel at a time, everybody fair turned
    // white, and what shows the shape of a face went with it. The whites of the eyes stay as bright as they are.
    float most=max(o.r,max(o.g,o.b));
    vec3 kept=most>.68?o*((.68+.31*(1.-exp(-(most-.68)/.31)))/most):o;
    vec3 each=mix(o,.70+.29*(1.-exp(-(o-.70)/.29)),step(.70,o));
    kept=mix(kept,each,.5);
    // what the last pass adds to every colour is too much for a face
    kept=mix(vec3(dot(kept,vec3(.3,.59,.11))),kept,.90);
    bent=mix(kept,bent,smoothstep(.55,.95,paint));
  }
  o=bent;
  if(vMat==5.){
    vec3 glass=reflect(-v,n);
    float stripe=1.-smoothstep(.0,.11,abs(fract(wall.x*.86+wall.y*.39)-.55));
    c=mix(c,vec3(.47,.68,.82)+.17*glass.y,.38*(1.-uNight)*detail);
    c+=detail*(.1*stripe+.12*pow(1.-min(abs(dot(n,v)),1.),3.));
    c+=vec3(.25,.11,.015)*uNight;
  }
  if(vMat==5.) c=mix(c,vec3(1.25,.68,.21),.55*uRain);
  if(vMat==5.) {
    // The lead remains dark while the glass picks up the lamplight.
    float litWindow=smoothstep(.23,.82,uNight+.31*uRain)*glow;
    c+=vec3(.39,.17,.028)*litWindow*smoothstep(.20,.65,c.r);
  }
  o=mix(o,c*1.12,glow);
  o=mix(o,uFlash.rgb,max(uFlash.a,0.));
  if(vMat==14.){
    // The stone beneath a falling sheet remains visible between the
    // white threads. Jets are narrower, with a bright core and glassy rim.
    bool jet=vCol.r>.86;
    vec2 flow=vec2(vPos.x*10.+vPos.z*13.,vPos.y*1.65+uTime*4.8);
    float streak=noise(flow)+.36*noise(flow*vec2(3.2,1.9));
    float edge=pow(1.-min(1.,abs(dot(n,v))),2.);
    float foam=smoothstep(.82,1.14,streak);
    float spark=pow(max(0.,dot(n,h)),48.);
    o=mix(vec3(.08,.75,.86),vec3(.78,1.15,1.36),foam+.31*edge);
    o+=spark*.38+vec3(.12,.22,.21)*(jet?1.:.15);
    see=(jet?.65:.27)+.23*foam+.22*edge;
  }
  if(vMat==15.){ vec2 p=vPos.xz; float a=noise(p*1.9+vec2(uTime*.5,uTime*.2)),b=noise(p*2.6-vec2(uTime*.4,-uTime*.3)); vec3 w=normalize(vec3((a-.5)*.4,1.,(b-.5)*.4)); float fr=pow(1.-max(dot(w,v),0.),3.);
    if(uWater>1.5) w=normalize(w+vec3(sin(9.*p.x+uTime*2.+b*4.),0.,cos(p.y*8.-uTime+a*3.))*.045);
    float rim=smoothstep(.52,.9,vCol.r);
    float shimmer=sin(21.*a+15.*b-uTime*2.);
    o=mix(vec3(.015,.51,.73),vec3(.28,.92,.89),clamp(.24+.54*rim+.18*shimmer,0.,1.))*mix(uShade,uSunCol,.74);
    o=mix(o,sky(reflect(-v,w)),.14+.51*fr);
    o+=vec3(.28,.37,.36)*rim*smoothstep(.28,.84,b)+uSunCol*.62*pow(max(0.,dot(reflect(-v,w),uSun)),88.);
    o+=(1.-smoothstep(.014,.069,abs(a-b)))*vec3(.40,.73,.85);
    o+=vec3(.08,.31,.40)*fr; see=.94; }
  float d=length(vPos-uEye); float f=1.-exp(-pow(d*uFog,1.6));
  vec3 fd=normalize(vPos-uEye); fd.y=max(fd.y,.0)*.5+.02;
  if(range>160. && length(vPos.xz)>1870.) {
    // At sea level distant ridges recede into haze.
    f=max(f,.42*(1.-smoothstep(0.,90.,vPos.y)));
  }
  // Atmospheric perspective needs the horizon colour, not a second cloud march.
  vec3 fogDir=normalize(fd);
  vec3 haze=mix(uSkyLow,uSkyTop,1.-exp(-max(fogDir.y,0.)*3.2));
  haze+=uSunCol*(.18*pow(max(dot(fogDir,uSun),0.),18.))*(1.-uNight);
  if(uLighting>2.5){
    float facing=max(dot(fogDir,uSun),0.);
    float mist=(.045+.085*uCloud)*smoothstep(8.,128.,range)*exp(-.027*max(vPos.y,0.));
    f+=mist*(1.-f);
    haze+=uSunCol*.33*pow(facing,7.)*(1.-uNight)*(1.-uCloud);
  }
  o=mix(o,haze+uBolt*vec3(.35,.36,.42),clamp(f,0.,1.));
  oCol=vec4(o,uGlass>0.?see*uGlass:1.);
  oNorm=vec4(n*.5+.5,part<0.&&vMat!=8.&&vMat!=7.?0.:vMat==6.?.012:.02+.98*fract(abs(part)*.618+(skin?1.:vMat)*.137));
  // Keep two IDs above all outline groups for the reflection pass.
  oNorm.a=pavement>.5 && gloss>.045 && n.y>.76 ? 1. : vMat==4. && uMirror>.5 ? .988 : min(.98,oNorm.a);
}
