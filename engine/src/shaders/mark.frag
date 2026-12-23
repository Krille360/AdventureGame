in vec3 vPos; in vec2 vK; in vec4 vCol; flat in vec4 vPar;
uniform sampler2D uRune;
uniform float uFog;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
// par: mode, time from 0 to 1, a number of its own, one more setting
void main(){
  int mode=int(vPar.x+.5); float t=vPar.y, seed=vPar.z, set=vPar.w, a=0.; vec3 c=vCol.rgb; vec2 v=vK; vec3 w=vPos;
  float hatch=step(.62,fract((w.x+w.z)*1.6+noise(w.xz*2.)*.35));
  if(mode==0){ float q=mix(.32,.02,t), r=v.x+(noise(vec2(v.y*9.+seed,t*3.))-.5)*.05; a=step(1.-q,r)*step(r,1.); a*=step(t*.9,noise(vec2(v.y*14.+seed,r*9.))+.25); c=mix(c,vec3(1.),step(.985-q*.4,r)*.6); }
  else if(mode==1){ float e=step(.955,v.x), f=step(v.x,t); a=max(e,max(f*.42+f*step(t-.05,v.x)*.4,hatch*.26)); }
  else if(mode==2){ float an=abs(v.y); if(an>set) discard; float e=max(step(.965,v.x),step(set-.035/max(v.x,.15),an)), f=step(v.x,t); a=max(e,max(f*.42,hatch*.26)); }
  else if(mode==3){ float e=max(step(.94,abs(v.x*2.-1.)),step(.975,v.y)), f=step(v.y,t); a=max(e,max(f*.42,hatch*.26)); }
  else if(mode==4||mode==5){ vec2 p=v.x*vec2(sin(v.y+set),cos(v.y+set))*.5+.5; p.x=p.x*.5+(mode==5?.5:0.); float k=texture(uRune,p).r; a=(k+.10)*step(v.x,t*1.05); c=mix(c,vec3(1.),.35*k); }
  else if(mode==6){ float r=v.x+(noise(vec2(cos(v.y),sin(v.y))*2.5+seed)-.5)*.35; if(r>.88*smoothstep(0.,.12,t)) discard; float b=noise(w.xz*1.8+uTime*vec2(.3,.5)); a=.82; c=mix(c*(r>.78?.6:1.),vec3(1.),step(.8,b)*.45); }
  else if(mode==10){ float k=noise(vec2(v.x*22.+seed,v.y*3.-t*5.)); if(k<.42+t*.6+v.y*.35) discard; c=mix(c,vec3(1.),step(.8,k)*.8); a=.72; }
  else if(mode==11){ float x=v.x, l=v.y, head=t*1.9; float body=smoothstep(head-.75,head-.05,x)*step(x,head); float edge=1.-pow(abs(x*2.-1.),2.2)*.9; if(l<1.-body*edge*(.75+.35*noise(vec2(x*16.+seed,l*2.)))) discard; c=l>.72?vec3(1.):c; a=.95; }
  else { a=1.; }
  a*=vCol.a; if(a<.01) discard;
  float d=length(vPos-uEye), f=1.-exp(-pow(d*uFog,1.6)); oCol=vec4(c,a*(1.-f)); oNorm=vec4(.5,1.,.5,.31);
}
