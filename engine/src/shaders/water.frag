in vec3 vPos, vNorm;
in vec4 vCol;
in vec2 vUv;
flat in float vMat, vPart;
uniform float uFog;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
void main(){
  float depth=vCol.r*6.; vec2 p=vPos.xz; float t=uTime;
  float a=noise(p*.55+vec2(t*.28,t*.13)),b=noise(p*.9-vec2(t*.21,-t*.17));
  float line=smoothstep(.055,.02,abs(a-b));
  vec3 v=normalize(uEye-vPos); vec3 n=normalize(vec3((a-.5)*.35,1.,(b-.5)*.35));
  float fr=pow(1.-max(dot(n,v),0.),3.);
  vec3 c=mix(vec3(.36,.66,.66),vec3(.10,.30,.44),smoothstep(.1,3.2,depth));
  c*=mix(uShade,uSunCol,.75); c=mix(c,sky(reflect(-v,n)),.18+.6*fr);
  c+=line*.16*(1.-uNight*.7);
  float foam=smoothstep(.42,.0,depth+(noise(p*2.2+t*.4)-.5)*.35); c=mix(c,vec3(.95)*mix(uShade,vec3(1.),.8),foam*.75);
  c+=uSunCol*smoothstep(.985,.995,dot(reflect(-v,n),uSun))*(1.-uNight);
  float d=length(vPos-uEye),f=1.-exp(-pow(d*uFog,1.6)); vec3 fd=normalize(vPos-uEye); fd.y=.02;
  c=mix(c,sky(normalize(fd)),clamp(f,0.,1.));
  oCol=vec4(c,mix(.62,.95,smoothstep(0.,2.4,depth))+foam*.2); oNorm=vec4(.5,1.,.5,.31);
}
