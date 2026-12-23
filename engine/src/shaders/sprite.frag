in vec2 vUv;
in vec4 vCol;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
// kinds: 0 soft puff, 1 spark, 2 streak
void main(){ float k=floor(vCol.a/2.), a=vCol.a-k*2.; float l=length(vUv);
  float m=k==0.?smoothstep(1.,.75,l):k==1.?smoothstep(.5,.0,abs(vUv.x)*abs(vUv.y)*9.+l*.5):smoothstep(1.,.2,abs(vUv.y))*(1.-abs(vUv.x));
  if(m*a<.01) discard; oCol=vec4(vCol.rgb,a*m); oNorm=vec4(0.); }
