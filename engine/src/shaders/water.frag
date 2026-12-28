in vec3 vPos, vNorm;
in vec4 vCol;
in vec2 vUv;
flat in float vMat, vPart;
uniform float uFog;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
uniform float uWater, uRain;
uniform vec4 uWakes[6];
in float vSwell;
void main(){
  float depth=max(0.,(vCol.r-vCol.g)*6.+vSwell);
  vec2 p=vPos.xz;
  float t=uTime, d=length(vPos-uEye);
  float near=1.-smoothstep(15.,70.+uWater*22.,d);
  float a=noise(p*.55+vec2(t*.28,t*.13)), b=noise(p*.9-vec2(t*.21,-t*.17));
  vec2 slope=vNorm.xz+(vec2(a,b)-.5)*.22;
  // Crossed swells, capillary ripples and small rain rings.
  if(uWater>.5){
    slope+=vec2(.085,.044)*cos(dot(p,vec2(1.7,.86))-t*1.72+b*1.4);
    slope+=vec2(-.024,.058)*cos(dot(p,vec2(-1.3,3.2))-t*2.15+a*1.3);
  }
  float chop=sin(dot(p,vec2(5.1,-3.3))+2.7*a+t*2.35);
  slope+=near*vec2(.043,-.027)*chop;
  float rings=0.;
  if(uWater>1.5&&near>0.){
    vec2 ripple=vec2(noise(p*4.+vec2(t*.72,t*.18)),noise(p*6.-t*.62));
    slope+=near*(ripple-.5)*(.16+.13*uRain);
    if(uRain>.04){
      vec2 q=p*1.9, id=floor(q), f=fract(q)-.5;
      float age=fract(t*1.4+hash(id));
      rings=(1.-smoothstep(.0,.052,abs(length(f)-age*.46)))*(1.-age)*uRain*near;
      slope+=f*rings*.65;
    }
  }
  float wake=0.;
  if(d<48.){
    for(int i=0;i<6;i++){
      vec4 w=uWakes[i];
      if(w.w<=0.) continue;
      vec2 off=p-w.xy;
      float radius=length(off), edge=radius-.075-(1.14+.52*w.w)*w.z+.024*(a-b);
      float amplitude=w.w*(1.-smoothstep(.05,1.5,w.z))*(1.-smoothstep(.025,.35,abs(edge)));
      slope+=off/max(radius,.015)*sin(24.*edge)*amplitude*.25;
      float echo=edge+.23+.14*w.z;
      float trailing=w.w*(1.-smoothstep(.12,1.42,w.z))*(1.-smoothstep(.0,.115,abs(echo)));
      slope-=off/max(radius,.015)*trailing*.13;
      wake+=amplitude*(1.-smoothstep(.018,.084,abs(edge)))+.52*trailing;
    }
  }
  vec3 v=normalize(uEye-vPos), n=normalize(vec3(slope.x,1.,slope.y));
  vec3 reflection=reflect(-v,n);
  float fr=pow(1.-clamp(mix(v.y,dot(n,v),near),0.,1.),4.);
  // Clear blue water. How much of it one looks through decides how blue it is and how much of the bed is left: little
  // straight down by the shore, more far out and at a slant.
  float through_=depth*mix(1.,1./max(abs(v.y),.16),.42);
  vec3 shoal=mix(vec3(.36,.88,1.),vec3(.05,.63,1.),smoothstep(.0,1.3,depth));
  vec3 c=mix(shoal,vec3(.012,.30,.80),1.-exp(-.27*through_));
  c+=vec3(.02,.06,.08)*(a-b)*near;
  float caustic=1.-smoothstep(.012,.065,abs(a-b));
  c+=vec3(.10,.15,.17)*caustic*near*exp(-depth*.64);
  c*=mix(uShade,uSunCol,.77);
  // The finest wave normals would alias to white flecks on the horizon.
  float fade=1.-smoothstep(48.,190.,d);
  reflection=normalize(mix(reflect(-v,vec3(0.,1.,0.)),reflection,fade));
  c=mix(c,sky(reflection),.06+.66*fr);
  // Incoming broken wave fronts follow bottom contours, even in coves.
  float wave=noise(p*2.2+t*.4)+.44*sin(9.*depth+t*2.+3.*a);
  float surge=.16+.096*sin(1.63*t+3.*a)+.064*(b-.5);
  float fringe=depth-surge+.093*(wave-.5);
  float foam=1.-smoothstep(.012,.105,abs(fringe));
  foam+=.39*(1.-smoothstep(.015,.19,depth));
  if(near>0. && depth<1.6){
    float lace=noise(p*8.6+vec2(b,a)*2.+t*.37);
    float run=abs(fract(depth*1.35+t*.28+a*.34+.13*lace)-.5);
    float breaker=1.-smoothstep(.016,.11,run);
    foam*=mix(1.,.34+.91*smoothstep(.19,.75,lace),near);
    foam+=near*breaker*smoothstep(.24,.62,lace)*(1.-smoothstep(.28,1.6,depth))*.7;
  }
  if(uWater>2.5 && near>0.){
    // Translucent crests catch the sun above the darker troughs.
    float crest=smoothstep(.04,.21,vSwell);
    c+=vec3(.07,.28,.22)*crest*(.27+.73*max(dot(-v,uSun),0.))*(1.-uNight);
    foam+=smoothstep(.125,.24,vSwell)*smoothstep(.43,.88,wave)*.67;
  }
  foam+=wake*(.61+.56*a);
  c=mix(c,vec3(.95)*mix(uShade,vec3(1.),.8),clamp(foam*.8+rings*.22,0.,1.));
  float sun=clamp(dot(reflection,uSun),0.,1.);
  c+=uSunCol*(.21*pow(sun,40.)+1.15*pow(sun,450.))*(1.-uNight)*(1.-.7*uCloud);
  c=mix(c,uSkyLow,1.-exp(-pow(d*uFog,1.6)));
  oCol=vec4(c,min(1.,mix(.13,.95,1.-exp(-.46*through_))+foam*.56+.40*fr));
  oNorm=vec4(n*.5+.5,.31);
}
