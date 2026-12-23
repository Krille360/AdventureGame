in vec3 vPos, vNorm;
in vec4 vCol;
in vec2 vUv;
flat in float vMat, vPart;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
uniform sampler2DShadow uShadow;
uniform sampler2D uFace;
uniform mat4 uShadowMat;
uniform vec4 uFlash;
uniform vec4 uLamp[8];
uniform float uFog, uWet, uGlass;
uniform vec4 uMood;
float lit(vec3 n){
  vec4 s=uShadowMat*vec4(vPos+n*.05,1.); vec3 q=s.xyz*.5+.5;
  float e=max(abs(s.x),abs(s.y)); if(e>.98||q.z>1.) return 1.;
  float o=0.; for(int x=-1;x<=1;x++) for(int y=-1;y<=1;y++) o+=texture(uShadow,vec3(q.xy+vec2(x,y)/3400.,q.z-.0012));
  return mix(o/9.,1.,smoothstep(.85,.98,e));
}
void main(){
  // leaves right in front of the camera step aside
  if(vMat==6.){ float q=length(vPos-uEye); if(q<2.6&&hash(gl_FragCoord.xy*.37)>smoothstep(1.2,2.6,q)) discard; }
  vec3 n=normalize(vNorm); vec3 v=normalize(uEye-vPos); if(!gl_FrontFacing&&vMat!=6.) n=-n;
  vec3 c=vCol.rgb; float gloss=0., glow=0., part=vPart;
  if(vMat==1.){
    if(vUv.x>0.&&vUv.x<1.&&vUv.y>0.&&vUv.y<1.){ vec4 f=texture(uFace,vUv*uMood.xy+uMood.zw); c=mix(c,f.rgb,f.a); }
  } else if(vMat==4.){ float t=n.y*.55+dot(n,v)*.45; c*=.62+.62*smoothstep(-.1,.75,t)+.25*smoothstep(.10,.02,abs(t-.55)); gloss=.35; }
  else if(vMat==7.||vMat==8.){
    vec2 p=vPos.xz; float g=noise(p*.9)*.5+noise(p*3.7)*.5; bool paved=vMat==7.; part=0.;
    c*=.90+.20*g;
    if(vMat==8.){ // how near a road is comes with every corner, so the edge stays sharp
      float d=vCol.a*12.+(noise(p*1.7)-.5)*.9+(noise(p*6.)-.5)*.25; bool city=abs(p.x)<154.&&p.y>-272.&&p.y<162.;
      vec3 dirt=vec3(.80,.63,.43)*(.88+.22*g);
      if(city){ float e=vCol.a*12.+(noise(p*3.)-.5)*.10; if(e<0.){ paved=true; c=vec3(.76,.71,.64); } else c=mix(vec3(.60,.54,.47),c,smoothstep(.30,.36,e)); }
      else c=mix(dirt,mix(dirt,c,.62),smoothstep(2.0,2.15,d)*.8+.2*smoothstep(1.4,1.5,d)), c=mix(c,vCol.rgb*(.90+.20*g),smoothstep(3.1,3.5,d));
    }
    if(paved){ // laid stones, each with its own shade
      vec2 q=p*1.35; q.x+=step(1.,mod(floor(q.y),2.))*.5; vec2 id=floor(q),f=fract(q); float w=noise(p*2.)*.05+.06;
      float e=min(min(f.x,1.-f.x),min(f.y,1.-f.y)); float far=smoothstep(60.,18.,length(vPos-uEye)); c*=mix(1.,mix(.72,1.,smoothstep(w*.4,w,e))*(.90+.18*hash(id)),.25+.75*far);
    }
    gloss=uWet*.35;
  } else if(vMat==9.) c*=.94+.10*noise(vec2(vPos.y*9.+vPos.x*2.,vPos.z*2.+vPos.x*7.));
  else if(vMat==11.){ // rows of tiles, every other row shifted
    float along=abs(n.x)>abs(n.z)?vPos.z:vPos.x; vec2 q=vec2(along*2.6,vPos.y*3.1); q.x+=step(1.,mod(floor(q.y),2.))*.5; vec2 f=fract(q),id=floor(q); float far=smoothstep(75.,25.,length(vPos-uEye));
    c*=mix(1.,(.86+.24*hash(id))*mix(.62,1.,smoothstep(.0,.16,f.y))*mix(.80,1.,smoothstep(.0,.07,min(f.x,1.-f.x))),far); }
  else if(vMat==12.){ float along=abs(n.x)>abs(n.z)?vPos.z:vPos.x; vec2 q=n.y>.7?vPos.xz*1.1:vec2(along*.9,vPos.y*1.5); q.x+=step(1.,mod(floor(q.y),2.))*.5; vec2 f=fract(q),id=floor(q); float far=smoothstep(90.,30.,length(vPos-uEye));
    c*=mix(1.,(.90+.16*hash(id))*mix(.78,1.,smoothstep(.01,.06,min(min(f.x,1.-f.x)*1.5,min(f.y,1.-f.y)))),far); }
  else if(vMat==5.){ glow=.25+.9*uNight; c=mix(c*.55,c*1.15,uNight); }
  else if(vMat==10.) glow=1.;
  float ndl=dot(n,uSun); if(vMat==6.) ndl=ndl*.5+.35;
  float sh=smoothstep(-.02,.10,ndl)*lit(n);
  float up=n.y*.5+.5;
  vec3 amb=mix(uShade*.92,mix(uShade,uSkyTop,.25)+.06,up);
  vec3 light=mix(amb,uSunCol,sh);
  for(int i=0;i<8;i++) if(uLamp[i].w>0.){ vec3 d=uLamp[i].xyz-vPos; float l=length(d); float a=smoothstep(uLamp[i].w,0.,l); light+=vec3(1.,.73,.46)*a*a*(.45+.55*max(dot(n,d/l),0.))*1.25; }
  vec3 o=c*light;
  if(vMat==1.){ float nv=max(dot(n,v),0.); o*=mix(vec3(1.),vec3(1.,.82,.79),pow(1.-nv,3.)*.4); o+=c*vec3(.10,.03,.02)*(1.-sh); }
  vec3 h=normalize(v+uSun);
  if(vMat==3.){ float r=n.y+(noise(vec2(atan(n.x,n.z)*14.,vPos.y*3.))-.5)*.35; o+=(c*.62+.06)*smoothstep(.12,.04,abs(r-.42))*sh+.05*smoothstep(.12,.05,abs(r-.42)); }
  if(gloss>0.) o+=uSunCol*gloss*(smoothstep(.88,.985,dot(n,h))*sh+.25*pow(1.-max(dot(n,v),0.),3.));
  float rim=smoothstep(.70,.84,1.-max(dot(n,v),0.))*(vMat==8.||vMat==7.||vMat==6.?0.:vMat==1.?.25:1.);
  o+=c*uSkyTop*rim*.35*smoothstep(-.3,.4,n.y+n.x*.3);
  o=mix(o,c*1.12,glow);
  o=mix(o,uFlash.rgb,uFlash.a);
  float d=length(vPos-uEye); float f=1.-exp(-pow(d*uFog,1.6));
  vec3 fd=normalize(vPos-uEye); fd.y=max(fd.y,.0)*.5+.02;
  o=mix(o,sky(normalize(fd)),clamp(f,0.,1.));
  oCol=vec4(o,uGlass>0.?clamp(vCol.a,0.,1.)*uGlass:1.);
  oNorm=vec4(n*.5+.5,part<0.&&vMat!=8.&&vMat!=7.?0.:vMat==6.?.012:.02+.98*fract(abs(part)*.618+vMat*.137));
}
