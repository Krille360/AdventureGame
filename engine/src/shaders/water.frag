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
  float depth=max(0.,vCol.r*6.+vSwell);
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
      float radius=length(off), edge=radius-.085-1.42*w.z;
      float amplitude=w.w*(1.-smoothstep(.05,1.5,w.z))*(1.-smoothstep(.025,.35,abs(edge)));
      slope+=off/max(radius,.015)*sin(24.*edge)*amplitude*.25;
      wake+=amplitude*(1.-smoothstep(.02,.09,abs(edge)));
    }
  }
  vec3 v=normalize(uEye-vPos), n=normalize(vec3(slope.x,1.,slope.y));
  vec3 reflection=reflect(-v,n);
  float fr=pow(1.-clamp(mix(v.y,dot(n,v),near),0.,1.),4.);
  vec3 c=mix(vec3(.32,.76,.70),vec3(.055,.242,.395),1.-exp(-.65*depth));
  float caustic=1.-smoothstep(.012,.065,abs(a-b));
  if(uWater>2.5) caustic+=.7*(1.-smoothstep(.01,.07,abs(noise(p*2.8+t*.3)-a)));
  c+=vec3(.17,.24,.21)*caustic*near*exp(-depth*.64);
  c*=mix(uShade,uSunCol,.77);
  // The finest wave normals would alias to white flecks on the horizon.
  float fade=1.-smoothstep(48.,190.,d);
  reflection=normalize(mix(reflect(-v,vec3(0.,1.,0.)),reflection,fade));
  c=mix(c,sky(reflection),.13+.73*fr);
  float wave=noise(p*2.2+t*.4)+.44*sin(9.*depth-t*2.+3.*a);
  float foam=1.-smoothstep(.06,.48,depth+(wave-.5)*.34);
  if(uWater>1.5) foam+=.38*(1.-smoothstep(.015,.072,abs(depth-.54-.19*wave)))*near;
  if(uWater>2.5 && near>0.){
    // Translucent crests catch the sun above the darker troughs.
    float crest=smoothstep(.04,.21,vSwell);
    c+=vec3(.07,.28,.22)*crest*(.27+.73*max(dot(-v,uSun),0.))*(1.-uNight);
    foam+=smoothstep(.125,.24,vSwell)*smoothstep(.43,.88,wave)*.67;
  }
  foam+=wake*.66;
  c=mix(c,vec3(.95)*mix(uShade,vec3(1.),.8),clamp(foam*.8+rings*.22,0.,1.));
  float sun=clamp(dot(reflection,uSun),0.,1.);
  c+=uSunCol*(.21*pow(sun,40.)+1.15*pow(sun,450.))*(1.-uNight)*(1.-.7*uCloud);
  c=mix(c,uSkyLow,1.-exp(-pow(d*uFog,1.6)));
  oCol=vec4(c,min(1.,mix(.54,.96,smoothstep(0.,2.4,depth))+foam*.26+.26*fr));
  oNorm=vec4(n*.5+.5,.31);
}
