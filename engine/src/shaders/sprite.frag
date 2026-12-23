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
  } else m=k==1.?smoothstep(.5,.0,abs(vUv.x)*abs(vUv.y)*9.+l*.5):smoothstep(1.,.2,abs(vUv.y))*(1.-abs(vUv.x));
  if(m*a<.01) discard; oCol=vec4(c,a*m); oNorm=vec4(0.);
}
