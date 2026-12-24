in vec3 vPos, vNorm, vLocal;
uniform float uLighting, uShadows, uSurfaces, uWater;
in vec4 vCol;
in vec2 vUv;
flat in float vMat, vPart;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
uniform sampler2DShadow uShadow;
uniform sampler2D uFace;
uniform mat4 uShadowMat;
uniform vec4 uFlash;
uniform vec3 uDoor, uInward;
uniform float uThreshold;
uniform vec4 uLamp[8];
uniform float uFog, uWet, uGlass, uRain;
uniform vec4 uMood;
uniform vec4 uCutA, uCutB, uShow;
float lit(vec3 n){
  if(uShadows<.5) return 1.;
  float slope=1.-clamp(dot(n,uSun),0.,1.);
  vec4 s=uShadowMat*vec4(vPos+n*(.011+.032*slope),1.);
  vec3 q=s.xyz*.5+.5;
  float e=max(abs(s.x),abs(s.y));
  if(e>.98||q.z>1.||q.z<0.) return 1.;
  q.z-=.00017+.00030*slope;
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
  vec3 n=dot(vNorm,vNorm)>1e-8?normalize(vNorm):vec3(0.,1.,0.); vec3 v=normalize(uEye-vPos); if(!gl_FrontFacing&&vMat!=6.) n=-n;
  float see=uGlass>0.?clamp(vCol.a,0.,1.):1.; vec3 c=vCol.rgb; if(uFlash.a<0.){ c*=mix(vec3(1.),uFlash.rgb,step(.97,min(c.r,min(c.g,c.b)))); see=-uFlash.a; } float gloss=0., glow=0., part=vPart;
  float range=length(vPos-uEye);
  float quality=min(uSurfaces/3.,1.);
  float detail=quality*(1.-smoothstep(12.,56.+14.*uSurfaces,range));
  vec2 wall=projectPlane(vPos,n);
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
    if(uSurfaces>4.5 && vMat==1.){
      vec3 geometric=cross(dFdx(vPos),dFdy(vPos));
      if(dot(geometric,geometric)>1e-18 && all(lessThan(abs(vUv-.5),vec2(.5))))
        n=normalize(mix(n,normalize(geometric),.17*(uSurfaces-4.)*(1.-smoothstep(2.,6.,range))));
    }
    if(vUv.x>0.&&vUv.x<1.&&vUv.y>0.&&vUv.y<1.){ vec4 f=texture(uFace,vUv*uMood.xy+uMood.zw,clamp((4.-uSurfaces)*.35,-.35,.8)); c=mix(c,f.rgb,f.a); }
  } else if(vMat==13.) c=texture(uFace,vUv).rgb;
  else if(vMat==4.){ float t=n.y*.55+dot(n,v)*.45; c*=.62+.62*smoothstep(-.1,.75,t)+.25*(1.-smoothstep(.02,.10,abs(t-.55))); gloss=.35; }
  else if(vMat==7.||vMat==8.||vMat>15.5&&vMat<18.5){
    // painted ground: broad matt strokes, short ones close by, bare earth where it slopes, and roads whose edges fray
    vec2 p=vPos.xz, bw=vec2(noise(p*1.7),noise(p.yx*1.7+31.))-.5; part=0.; float up0=n.y; float n2=noise(p*.6+vec2(9.,0.)), n1=noise(p*.11), l=length(vPos-uEye);
    bool town=vMat!=8., city=abs(p.x)<158.&&p.y>-276.&&p.y<166.;
    float d=vCol.a*12.+dot(bw,vec2(.55)), at=0.;
    if(town){ if(d<0.){ bool alt=n2+n1*.5>.85; at=vMat==18.?0.:1.;
        c=vMat==16.?(alt?vec3(.737,.788,.784):vec3(.839,.855,.839)):vMat==17.?(alt?vec3(.580,.604,.639):vec3(.663,.678,.702)):vMat==18.?(alt?vec3(.659,.451,.290):vec3(.753,.541,.353)):(alt?vec3(.682,.631,.557):vec3(.761,.714,.635)); } }
    else if(city){ d+=(n2-.5)*.4; if(d<0.){ at=1.; c=n2+n1*.5>.85?vec3(.682,.631,.557):vec3(.761,.714,.635); } else if(d<1.4) c=vec3(.725,.561,.384); }
    else { d+=(n2-.5)*.9; if(d<3.) c=d>2.3||n2>.7?vec3(.725,.561,.384):vec3(.804,.651,.451); else if(d<6.5) c=mix(c,vec3(.725,.561,.384),.34*(1.-(d-3.)/3.5)*(.5+n2)); }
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
      vec2 q=p*1.25+bw*.25; q.x+=.5*mod(floor(q.y),2.); vec2 id=floor(q),f=fract(q)-.5; float far=smoothstep(14.,46.,l),e=max(abs(f.x),abs(f.y));
      float edge=e+.038*noise(p*8.);
      float aa=clamp(max(length(dFdx(p)),length(dFdy(p)))*.80,.022,.13);
      float grout=smoothstep(.455-aa,.455+aa,edge);
      c*=mix(.88+.2*hash(id),1.,far)*mix(1.-.34*grout,.95,far);
      if(detail>0.){
        vec2 bevel=sign(f)*smoothstep(vec2(.365),vec2(.48),abs(f));
        n=normalize(n+detail*vec3(bevel.x,0.,bevel.y)*.65*(1.-grout));
        c*=1.+detail*(.12*((noise(p*16.)-.5)*visible(p*16.))+.07*dot(bevel,uSun.xz));
      }
    }
    if(detail>0.){
      float grit=(noise(p*32.)-.5)*visible(p*32.);
      float patch=noise(p*.92+9.)-.5;
      c*=1.+detail*(.16*grit+.18*patch);
      c=mix(c,c*vec3(.69,.78,.85),uWet*smoothstep(.46,.79,n2)*detail);
    }
    gloss=uWet*(.22+.56*smoothstep(.46,.79,n2));
  } else if(vMat==9.) c*=.94+.10*noise(vec2(vPos.y*9.+vPos.x*2.,vPos.z*2.+vPos.x*7.));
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
    c*=1.+k*(.10*(f.y-.4)-.34*smoothstep(.70-.08,.70,e)+.10*(noise(vec2(floor(q.x),r)*1.7)-.5));
  }
  else if(vMat==24.){ c*=1.+(noise(vPos.xy*3.)-.5)*.05; }
  else if(vMat==26.){ float w=fwidth(vUv.x), f=fract(vUv.x); c*=.95+.09*f-.34*smoothstep(.90-w,.97,f)*(1.-smoothstep(.3,.8,w)); }
  else if(vMat==20.){ float w=fwidth(vUv.x), r=abs(fract(vUv.x)-.5)*2.; c*=1.+(smoothstep(.15,.55,r)-.72)*.42*(1.-smoothstep(.20,.60,w)); }
  else if(vMat==5.){ glow=.62+.38*uNight; c=mix(c*.98,c*1.15,uNight); }
  else if(vMat==10.) glow=1.;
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
      vec2 thread=local*185.;
      float silk=sin(thread.x*6.283)*sin(thread.y*6.283)*visible(thread);
      c*=1.+detail*(.075*silk+.06*(noise(local*45.)-.5));
      gloss=.055*detail;
    } else if(vMat==1.){
      float warm=(noise(local*17.)-.5)*.032*visible(local*17.);
      float micro=(noise(local*265.)-.5)*.025*visible(local*265.);
      c*=1.+detail*(micro+vec3(1.,.28,.12)*warm);
    } else if(vMat==6.){
      vec2 leaves=local*vec2(4.,6.);
      float speckle=noise(leaves)*.7+noise(leaves*2.5)*.3;
      c*=mix(vec3(.74,.82,.86),vec3(1.22,1.15,.85),speckle);
      if(vPart<0.) c*=mix(vec3(.66,.75,.66),vec3(1.13,1.12,.91),smoothstep(.02,.39,vLocal.y));
    } else if(vMat==9.){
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
        vec3 tangent=abs(n.x)>abs(n.z)?vec3(0,0,1):vec3(1,0,0);
        n=normalize(n+tileDetail*.25*(lip.x*tangent+lip.y*(abs(n.y)>.75?vec3(0,0,1):vec3(0,1,0))));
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
  if(vMat==1. && range<12.){
    vec2 uv=vec2(vLocal.x+.48*vLocal.z,vLocal.y-.27*vLocal.z);
    float fade=(1.-smoothstep(4.,12.,range))*visible(uv*83.);
    float grain=noise(uv*83.)-.5;
    c*=1.+fade*grain*.045;
    if(uSurfaces>2.5){
      vec2 pores=uv*370.;
      float amp=visible(pores)*fade;
      if(uSurfaces>3.5){
        vec2 fibres=uv*vec2(180.,250.);
        float dye=(noise(fibres)-.5)*visible(fibres);
        c*=1.+fade*(.065*dye+.045*(noise(uv*35.)-.5));
      }
      vec2 micro=vec2(noise(pores),noise(pores+19.))-.5;
      vec3 tangent=normalize(cross(n,abs(n.y)<.9?vec3(0,1,0):vec3(1,0,0)));
      n=normalize(n+amp*.085*(micro.x*tangent+micro.y*cross(n,tangent)));
    }
  }
  float ndl=dot(n,uSun); if(vMat==6.) ndl=ndl*.5+.35;
  float shadow=ndl<-.3 && uLighting>=1.?0.:lit(n);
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
  // shade on skin is warm, as if light came through it
  if(skin) amb=mix(amb,dot(amb,vec3(.3,.5,.2))*vec3(1.30,.98,.95),.72);
  vec3 sun=uSunCol; if(skin) sun=mix(sun,vec3(dot(sun,vec3(.35,.5,.15)))*vec3(1.05,1.01,1.0),.65);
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
  vec3 lamp=vec3(0.);
  for(int i=0;i<(uLighting<.5?3:8);i++) if(uLamp[i].w>0.){ vec3 d=uLamp[i].xyz-vPos; float l=length(d); float a=1.-smoothstep(0.,uLamp[i].w,l); lamp+=vec3(1.,.73,.46)*a*a*(.45+.55*max(dot(n,d/l),0.))*1.25; }
  // many lamps in one room add up, but not without end
  light+=lamp/(1.+.36*max(lamp.r,0.));
  vec3 o=c*light;
  if(skin){ float nv=clamp(dot(n,v),0.,1.); o*=mix(vec3(1.),vec3(1.,.82,.79),pow(1.-nv,3.)*.4); o+=c*vec3(.10,.03,.02)*(1.-sh); }
  if(uSurfaces>2.5 && uWet>.02 && gloss>.08 && n.y>.78 && range<48.
     && (vMat==7. || vMat==8. || (vMat>=16. && vMat<=18.))){
    float pool=smoothstep(.27,.73,gloss)*smoothstep(.78,.97,n.y)*(1.-smoothstep(24.,48.,range));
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
    o+=pool*(.16*drops+uSunCol*sh*pow(max(dot(mirrored,uSun),0.),110.));
  }
  vec3 h=normalize(v+uSun);
  if(uLighting>1.5){
    float fresnel=pow(1.-clamp(dot(n,v),0.,1.),3.);
    if(skin||vMat==24.){
      float gleam=pow(max(0.,dot(n,h)),29.)*.107+pow(max(0.,dot(n,h)),85.)*.032;
      o+=uSunCol*(sh*gleam+.065*fresnel*up);
      o+=c*vec3(.095,.026,.014)*shadow*(1.-smoothstep(.04,.44,abs(ndl)));
    }
    if(vMat==6.) o+=c*vec3(.37,.28,.085)*pow(max(dot(-v,uSun),0.),3.)*(1.-uNight);
    if(vMat==21.) o+=c*(.12+.34*up)*fresnel;
    if(vMat==5.) o+=vec3(.27,.12,.02)*uNight;
  }
  if(vMat==3.){
    // the ring of light around the head, frayed where the strands part
    float far=smoothstep(.35,1.1,fwidth(vUv.x)), q=mix(noise(vec2(vUv.x*.9,vUv.y*.2)),.5,far), r=n.y+(q-.5)*.26;
    float ring=smoothstep(.15,.03,abs(r-.46)); o+=(c*.95+.10)*ring*(.30+.70*sh)*(.55+.45*smoothstep(.35,.65,q));
    o+=(c*.30+.03)*smoothstep(.10,.02,abs(r-.22))*sh;
    o+=c*uSkyTop*.30*pow(1.-clamp(dot(n,v),0.,1.),3.); }
  if(vMat==23.){
    // light goes in at the top, wanders about and comes out along the edges
    float e=1.-clamp(dot(n,v),0.,1.); o=mix(o,c*1.25*light+.05,.55); o=mix(o,(c*.55+.45)*mix(uShade,uSunCol,.75),.62*pow(e,2.4)); o*=1.-.16*smoothstep(.5,1.,dot(n,v))*(1.-up);
    o+=smoothstep(.988,.993,dot(n,h))*.85+smoothstep(.86,.98,dot(n,normalize(vec3(-.35,.75,.55)+v)))*.16; }
  if(vMat==24.) o+=uSunCol*.14*smoothstep(.72,.98,dot(n,h))*sh;
  if(vMat==22.) o+=uSunCol*.16*smoothstep(.62,.98,dot(n,h))*sh;
  if(gloss>0.) o+=uSunCol*gloss*(smoothstep(.88,.985,dot(n,h))*sh+.25*pow(1.-clamp(dot(n,v),0.,1.),3.));
  float rim=smoothstep(.70,.84,1.-clamp(dot(n,v),0.,1.))*(vMat==8.||vMat==7.||vMat>15.5||vMat==6.?0.:skin?.25:1.);
  o+=c*uSkyTop*rim*.35*smoothstep(-.3,.4,n.y+n.x*.3);
  // the brightest parts bend over instead of burning out
  o=mix(o,.80+.22*(1.-exp(-(o-.80)/.22)),step(.80,o));
  if(vMat==5.){
    vec3 glass=reflect(-v,n);
    float stripe=1.-smoothstep(.0,.11,abs(fract(wall.x*.86+wall.y*.39)-.55));
    c=mix(c,vec3(.47,.68,.82)+.17*glass.y,.38*(1.-uNight)*detail);
    c+=detail*(.1*stripe+.12*pow(1.-min(abs(dot(n,v)),1.),3.));
    c+=vec3(.19,.072,.012)*uNight;
  }
  o=mix(o,c*1.12,glow);
  o=mix(o,uFlash.rgb,max(uFlash.a,0.));
  if(vMat==14.){ float s=noise(vec2(vPos.x*5.+vPos.z*7.,vPos.y*2.6+uTime*6.)),t=noise(vec2(vPos.x*9.-vPos.z*5.,vPos.y*1.5+uTime*8.)); o=mix(vec3(.55,.80,.88),vec3(1.),step(.55,s)*.6+.35*step(.62,t))*mix(uShade,uSunCol,.6); see=mix(.45,.85,step(.5,s)); if(s*.6+t*.5<.28) discard; }
  if(vMat==15.){ vec2 p=vPos.xz; float a=noise(p*1.9+vec2(uTime*.5,uTime*.2)),b=noise(p*2.6-vec2(uTime*.4,-uTime*.3)); vec3 w=normalize(vec3((a-.5)*.4,1.,(b-.5)*.4)); float fr=pow(1.-max(dot(w,v),0.),3.);
    if(uWater>1.5) w=normalize(w+vec3(sin(9.*p.x+uTime*2.+b*4.),0.,cos(p.y*8.-uTime+a*3.))*.045);
    o=mix(vec3(.30,.62,.70),vec3(.88,.97,1.),vCol.r*vCol.r*vCol.r*.0)*mix(uShade,uSunCol,.7); o=mix(o,sky(reflect(-v,w)),.22+.5*fr); o+=smoothstep(.07,.02,abs(a-b))*.22; see=.90; }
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
}
