uniform float uMoon, uTime, uNight, uCloud, uBolt;
uniform vec3 uSun, uSunCol, uSkyTop, uSkyLow, uShade, uEye;
// Keeps its spread fifteen hundred metres out, where larger factors run out of digits.
float hash(vec2 p){ vec3 q=fract(p.xyx*vec3(.1031,.1030,.0973)); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
float fieldNoise(vec3 p){ float z=floor(p.z),f=p.z-z; f=f*f*(3.-2.*f); return mix(noise(p.xy+z*vec2(37.,17.)),noise(p.xy+(z+1.)*vec2(37.,17.)),f); }
vec3 sky(vec3 d){
  float h=max(d.y,0.);
  vec3 c=mix(uSkyLow,uSkyTop,1.-exp(-h*3.2));
  float s=max(dot(d,uSun),0.);
  c+=uSunCol*(pow(s,350.)*1.4+pow(s,18.)*.18)*(1.-uMoon);
  // Use the shadow direction for both discs. Clouds pass in front.
  float lunar=uMoon;
  float radius=mix(.022,.038,lunar);
  vec3 axis=normalize(cross(uSun,vec3(0.,1.,0.)));
  vec2 uv=vec2(dot(d,axis),dot(d,cross(axis,uSun)))/radius;
  float r=length(d-uSun)/radius;
  float rise=smoothstep(.115,.21,uSun.y)*step(0.,uCloud);
  c+=vec3(.28,.44,.84)*lunar*rise*exp(-r*.53);
  if(r<1.06){
    float limb=sqrt(max(0.,1.-r*r));
    float maria=smoothstep(.32,.68,noise(uv*3.4)*.7+noise(uv*11.)*.3);
    vec3 moon=vec3(.79,.88,1.)*(.72+.52*limb-.34*maria);
    vec3 sun=vec3(1.65,1.39,1.04)*(.8+.3*limb);
    c=mix(c,mix(sun,moon,lunar),rise*(1.-smoothstep(.94,1.05,r)));
  }
  if(d.y>.015){
    vec2 p=d.xz/(d.y+.12)*1.5+uTime*.006;
    float n=noise(p)*.55+noise(p*2.3+7.)*.3+noise(p*5.1)*.15;
    float feather=noise(p*10.4+uTime*.019);
    n+=(feather-.5)*.047;
    float g=.52-uCloud*.34, k=smoothstep(g-.035,g+.10,n)*smoothstep(.015,.16,d.y);
    vec3 lit=mix(uSkyLow*1.12+.08,vec3(1.),.55*(1.-uNight)), low=mix(uSkyLow,uShade,.35);
    float silver=pow(s,9.)*(1.-smoothstep(.015,.14,abs(n-g)))*(1.-uNight);
    lit+=uSunCol*silver*.53;
    low*=.91+.14*feather;
    // Keep an opening at the horizon below the shaded cloud ceiling.
    float rainLight=smoothstep(.32,.89,uCloud)*smoothstep(.06,.68,uNight);
    low=mix(low,uSkyTop*vec3(.75,.86,1.12),rainLight*.86);
    lit=mix(lit,uSkyTop*1.45+vec3(.042,.046,.09),rainLight*.91);
    c=mix(c,mix(low,lit,smoothstep(g+.04,g+.16+uCloud*.25,n)*(1.-uCloud*.35)),k*mix(.92,.45,uNight));
    if(uNight>.2){ vec2 q=d.xz/(d.y+.3)*90.; float st=step(.9965,hash(floor(q)))*(1.-smoothstep(.1,.5,length(fract(q)-.5))); c+=st*uNight*(1.-k); }
  }
  c+=uBolt*vec3(.5,.52,.6)*.7;
  return c;
}
