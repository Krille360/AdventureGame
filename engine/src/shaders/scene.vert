layout(location=0) in vec3 aPos;
layout(location=1) in vec4 aNorm;
layout(location=2) in vec4 aCol;
#ifdef SKIN
layout(location=3) in uvec4 aBone;
layout(location=4) in vec4 aWeight;
layout(location=5) in vec2 aUv;
uniform mat4 uBones[96];
uniform vec4 uContact[4];
uniform float uSurfaces;
uniform float uHair;
uniform vec4 uJaw; // how high up the mouth is on whoever stands still, where the middle of the skull is, how large it is, and how far the jaw hangs
uniform float uBeard;
#else
uniform mat4 uModel;
layout(location=9) in vec2 aAt;
#endif
#ifdef INST
layout(location=6) in vec4 iPos;
layout(location=8) in float iYaw;
layout(location=7) in vec4 iTint;
uniform vec4 uPush;
#endif
#ifdef SEA
uniform vec3 uEye;
uniform vec4 uWaves[3];
out float vSwell;
#endif
uniform mat4 uView;
uniform vec2 uWind;
uniform float uClock;
out vec3 vPos, vNorm, vLocal;
out vec4 vCol;
out vec2 vUv, vAt;
flat out float vMat, vPart;
void main(){
  vLocal=aPos;
  vMat=floor(aCol.a*255.+.5); vPart=aNorm.w; vCol=vec4(aCol.rgb,aNorm.w); vUv=vec2(-9.); vAt=vec2(-999.);
#ifdef SKIN
  mat4 m=uBones[aBone.x]*aWeight.x+uBones[aBone.y]*aWeight.y+uBones[aBone.z]*aWeight.z+uBones[aBone.w]*aWeight.w;
  vUv=aUv;
  vec4 p=m*vec4(aPos,1.); vNorm=mat3(m)*aNorm.xyz;
  // Ribbon phase is constant across the cross section, keeping each
  // strand intact. Arc length pins the root and limits short beard hairs.
  if(vMat==3. && aUv.y>=1024.){
    float phase=floor((aUv.y-1024.)/16.);
    float arc=aUv.y-1024.-phase*16.;
    vUv.y=phase+arc;
    if(uHair>.5){
      float speed=length(uWind);
      float wave=sin(uClock*2.7-arc*.78+phase*1.73);
      float flutter=uHair>2.5?sin(uClock*6.1+phase*3.4-arc*1.2)*.22:0.;
      float sway=.55+(uHair>1.5?.38*wave:0.)+flutter;
      float bend=smoothstep(.12,1.8,arc)*.0034;
      p.xz+=uWind*(bend*sway/(1.+speed*.23));
    }
  }
  // Face coordinates are in a 170 mm square. Keep the silhouette and
  // painted features registered, adding relief along the skull's forward axis.
  if(uSurfaces>0.5 && vMat==1. && all(lessThan(abs(aUv-.5),vec2(.5)))){
    vec2 q=vec2(abs(aUv.x-.5),aUv.y-.5)*170.;
    vec2 cheek=(q-vec2(36.,37.))/vec2(19.,14.);
    vec2 socket=(q-vec2(33.,19.))/vec2(18.,12.);
    vec2 nose=(q-vec2(0.,35.))/vec2(8.,17.);
    float relief=1.65*exp(-dot(cheek,cheek))-1.35*exp(-dot(socket,socket))
                 +2.15*exp(-dot(nose,nose));
    p.xyz+=mat3(m)[2]*relief*clamp(.24*uSurfaces,.35,1.6)*.001;
  }
  // The jaw comes along when somebody opens their mouth, and a beard with it: most at the chin, and nothing at the ears
  // or down by the throat. The head is the fourth bone.
  if(uJaw.w>0.&&aBone.x==3u&&(vMat==1.||vMat==3.&&uBeard>0.)){
    vec3 q=vec3(abs(aPos.x),uJaw.x-aPos.y,aPos.z-uJaw.y)/uJaw.z;
    float d=smoothstep(.001,.014,q.y)*(1.-smoothstep(.024,.062,q.x))*smoothstep(.022,.074,q.z);
    p.xyz-=(mat3(m)[1]+mat3(m)[2]*.30)*uJaw.w*uJaw.z*d;
  }
  // Only palm, phalanges and thumb can contact the handle. Apply after
  // blending bones so transitional poses and shadow meshes use the same limit.
  uint joint=aBone.x;
  if((joint>=12u&&joint<=15u)||(joint>=6u&&joint<=9u)){
    int j=joint>=12u?0:2;
    vec4 grip=uContact[j];
    if(grip.w>0.){
      vec3 axis=uContact[j+1].xyz;
      float t=clamp(dot(p.xyz-grip.xyz,axis)/max(dot(axis,axis),1e-8),-.055,.055);
      vec3 offset=p.xyz-grip.xyz-t*axis;
      float d=length(offset);
      if(d<grip.w && d>1e-6) p.xyz+=offset*((grip.w-d)/d);
    }
  }
#elif defined(INST)
  float c=cos(iYaw),s=sin(iYaw); mat3 r=mat3(c,0,-s,0,1,0,s,0,c);
  vec4 p=vec4(r*aPos*iPos.w+iPos.xyz,1.); vNorm=r*aNorm.xyz; if(vMat==6.||vMat==0.||vMat==35.||vMat==37.||vMat==38.) vCol.rgb*=iTint.rgb*2.;
  float a=uClock*1.7+iPos.x*.35+iPos.z*.27, k=aPos.y;
  if(iTint.a<.5&&vMat!=38.) vPart=-1.; // grass and flowers get no ink
  if(vMat==37.){ // what grows in water goes slowly to and fro with it, the tip after the root
    float w=uClock*.95+iPos.x*.62+iPos.z*.47-k*1.9;
    p.xz+=vec2(sin(w)+.4*sin(w*1.7+iYaw),cos(w*.83+iYaw))*(.17*k*k*iPos.w);
  }
  if(vMat==38.){ // fish: the body goes in waves, most at the tail. How fast is in the tint
    float w=uClock*(7.+9.*iTint.a)+iPos.w*40.+iYaw*.0;
    float side=sin(w+aPos.z*5.2)*(.045+.15*max(.22-aPos.z,0.));
    p.xyz+=r*vec3(side*iPos.w,0.,0.);
  }
  if(vMat==6.){ // leaves and grass bend with the wind, grass also away from feet
    // Keep roots fixed and bound tip deflection in a storm.
    bool blade=iTint.a<.5;
    float gust=sin(.91*uClock+dot(iPos.xz,vec2(.31,.18)));
    float flutter=sin(a*2.7+aPos.y*3.1+aPos.x*4.);
    float bend=(blade?.155:.021)*(.79+.36*gust+.23*sin(a))+(blade?.048:.007)*flutter;
    vec2 lean=uWind*(bend/(1.+.19*length(uWind)))*smoothstep(0.,blade?.25:2.3,k);
    p.xz+=lean*k*iPos.w;
    if(blade) p.y-=.40*dot(lean,lean)*k*iPos.w;
    vec2 d=p.xz-uPush.xz; float l=length(d);
    if(iTint.a<.5&&l<uPush.w) p.xz+=d/max(l,.05)*(uPush.w-l)*k*.9;
  }
#else
  vec4 p=uModel*vec4(aPos,1.); vNorm=mat3(uModel)*aNorm.xyz; vAt=aAt*127.99609;
#endif
#ifdef SEA
  float fade=smoothstep(0.,1.2,aCol.r*6.)*(1.-smoothstep(40.,61.,length(p.xz-uEye.xz)));
  vec2 slope=vec2(0.);
  vSwell=0.;
  for(int i=0;i<3;i++){
    vec4 w=uWaves[i];
    float theta=dot(p.xz,w.xy)+w.z;
    vSwell+=w.w*sin(theta);
    slope+=w.xy*w.w*cos(theta);
  }
  vSwell*=fade;
  p.y+=vSwell;
  vNorm=normalize(vec3(-slope.x*fade,1.,-slope.y*fade));
#endif
  vPos=p.xyz; gl_Position=uView*p;
}
