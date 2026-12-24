uniform float uParticles;
in vec2 vUv;
in vec4 vCol;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
float hash(vec2 p){ p=fract(p*vec2(123.34,456.21)); p+=dot(p,p+45.32); return fract(p.x*p.y); }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
// kinds: 0 a puff of cloud, 1 spark, 2 streak
void main(){
  float k=floor(vCol.a/2.), a=vCol.a-k*2.; vec3 c=vCol.rgb; float l=length(vUv), m;
  if(k==0.){ // drawn like a cloud: round lobes, a lit top, and holes that eat it from within
    float w=atan(vUv.y,vUv.x), n=noise(vUv*2.6+c.xy*9.); float e=.80+.10*sin(w*5.+c.r*20.)+.07*sin(w*3.+c.g*30.);
    m=smoothstep(e,e-.10,l)*smoothstep(1.02-a*1.35,1.12-a*1.35,n+.25*(1.-l)); c*=.84+.26*smoothstep(-.15,.05,vUv.y+(n-.5)*.7-.1); m*=.92; a=1.;
  } else if(k==11.){
    float aa=clamp(fwidth(l),.035,.33);
    m=1.-smoothstep(.055,.055+aa,abs(l-.72));
  } else if(k>2.5){
    vec2 v=vUv; float w=atan(v.x,v.y); m=0.;
    if(k==3.||k==4.){ float n=k==3.?4.:9., q=abs(fract(w/6.28318*n+.5)*2.-1.), r=k==3.?mix(.97,.14,pow(q,.32)):mix(.94,.38,q); m=step(l,r); }
    else if(k==5.) m=step(max(min(abs(v.x),abs(v.y))*3.,max(abs(v.x),abs(v.y))),.6);
    else if(k==6.) m=step(abs(l-.8),.08);
    else if(k==7.){ float x=v.x-v.y*.1; m=step(abs(v.y),.7)*step(min(min(abs(x+.45),abs(x)),abs(x-.45)),.09*(1.-abs(v.y)*.8)); }
    else if(k==8.){ vec2 q=vec2(abs(v.x),v.y+.18); m=step(length(q-vec2(.32,.28)),.38)+step(q.x+abs(q.y-.02)*.95,.62)*step(q.y,.12); m=min(m,1.); }
    else if(k==9.) m=step(l,.7);
    else m=step(length(v*vec2(1.,2.6)),.62);
    if(m<.5) discard;
  } else m=k==1.?smoothstep(.5,.0,abs(vUv.x)*abs(vUv.y)*9.+l*.5):smoothstep(1.,.2,abs(vUv.y))*(1.-abs(vUv.x));
  if(uParticles>1.5){
    if(k==0.){
      float wisps=noise(vUv*6.4+c.xy*11.);
      m*=.72+.28*wisps;
      c*=.93+.18*wisps;
    } else if(k==1.){
      float halo=exp(-5.3*l*l);
      m=max(m,.51*halo);
      c+=vec3(.62,.42,.18)*exp(-25.*l*l);
    } else if(k==2.){
      m*=1.-smoothstep(.45,1.,abs(vUv.x));
    }
  }
  if(m*a<.01) discard; oCol=vec4(c,a*m); oNorm=vec4(0.);
}
