in vec2 vUv;
out vec4 oCol;
uniform sampler2D uCol;
uniform vec2 uPx;
uniform float uAA;
uniform vec4 uGrade; // exponent, contrast, colour, sharpness
float lum(vec3 c){ return dot(c,vec3(.299,.587,.114)); }
vec3 resolve(){
  vec3 m=texture(uCol,vUv).rgb;
  // Resolve the actual output pixel footprint, including split views and photos.
  vec2 footprint=fwidth(vUv);
  if(footprint.y>1.08*uPx.y){
    vec2 a=footprint*.25, b=a*vec2(1.,-1.);
    m=.25*(texture(uCol,vUv+a).rgb+texture(uCol,vUv-a).rgb+
           texture(uCol,vUv+b).rgb+texture(uCol,vUv-b).rgb);
  }
  float M=lum(m);
  if(uAA<.5){ return m; }
  vec3 sharp=m,avg=m; float span=0.;
  if(uAA>1.5){
    vec2 x=vec2(uPx.x,0.), y=vec2(0.,uPx.y);
    vec3 n=texture(uCol,vUv+y).rgb, s=texture(uCol,vUv-y).rgb;
    vec3 e=texture(uCol,vUv+x).rgb, w=texture(uCol,vUv-x).rgb;
    vec3 mn=min(m,min(min(n,s),min(e,w))), mx=max(m,max(max(n,s),max(e,w)));
    avg=(n+s+e+w)*.25;
    span=lum(mx-mn);
    if(span<max(.016,M*.045) && abs(M-lum(avg))<.008){ return m; }
    vec3 residual=m-avg;
    sharp=clamp(m+clamp((.32*(1.-smoothstep(.10,.36,span)))*residual,vec3(-.045),vec3(.045)),mn,mx);
  }
  float a=lum(texture(uCol,vUv+uPx*vec2(-1,-1)).rgb),b=lum(texture(uCol,vUv+uPx*vec2(1,-1)).rgb),c=lum(texture(uCol,vUv+uPx*vec2(-1,1)).rgb),d=lum(texture(uCol,vUv+uPx*vec2(1,1)).rgb);
  float lo=min(M,min(min(a,b),min(c,d))),hi=max(M,max(max(a,b),max(c,d)));
  if(max(hi-lo,span)<max(.021,hi*.072)){ return sharp; }
  vec2 dir=vec2(-((a+b)-(c+d)),(a+c)-(b+d)); // A symmetric corner or isolated pixel has no stable direction.
  if(dot(dir,dir)<.0001 && uAA>1.5){
    return mix(m,avg,uAA>2.5?.32:.18);
  }
  float r=max((a+b+c+d)*.03,.008); dir=clamp(dir/(min(abs(dir.x),abs(dir.y))+r),-6.,6.)*uPx;
  vec3 A=.5*(texture(uCol,vUv+dir*(-1./6.)).rgb+texture(uCol,vUv+dir*(1./6.)).rgb), B=A*.5+.25*(texture(uCol,vUv-dir*.5).rgb+texture(uCol,vUv+dir*.5).rgb);
  float l=lum(B);
  vec3 aa=l<lo||l>hi?A:B;
  float edge=smoothstep(.03,.24,max(hi-lo,span));
  if(uAA>2.5){
    vec3 wide=.5*(texture(uCol,vUv-dir*.33).rgb+texture(uCol,vUv+dir*.33).rgb);
    if(lum(wide)>=lo && lum(wide)<=hi) aa=mix(aa,wide,.24);
    float isolated=abs(lum(avg)-M)/max(.025,span);
    aa=mix(aa,avg,.34*smoothstep(.32,.93,isolated));
  }
  return uAA>1.5?mix(sharp,aa,.57+.41*edge):aa;
}
void main(){
  vec2 px=max(uPx,fwidth(vUv));
  vec3 c=resolve();
  if(uGrade.w>0.){
    vec3 n=texture(uCol,vUv+vec2(0.,px.y)).rgb, s=texture(uCol,vUv-vec2(0.,px.y)).rgb;
    vec3 e=texture(uCol,vUv+vec2(px.x,0.)).rgb, w=texture(uCol,vUv-vec2(px.x,0.)).rgb;
    // Stay close to what is around, or every ink line gets a pale halo.
    c=clamp(c+uGrade.w*1.1*(c-(n+s+e+w)*.25),min(c,min(min(n,s),min(e,w)))-.035,max(c,max(max(n,s),max(e,w)))+.035);
  }
  if(uGrade.xyz!=vec3(1.)){
    c=pow(max(c,0.),vec3(uGrade.x));
    c=(c-.5)*uGrade.y+.5;
    c=mix(vec3(lum(c)),c,uGrade.z);
  }
  oCol=vec4(c,1.);
}
