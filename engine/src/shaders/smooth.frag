in vec2 vUv;
out vec4 oCol;
uniform sampler2D uCol;
uniform vec2 uPx;
uniform float uAA;
float lum(vec3 c){ return dot(c,vec3(.299,.587,.114)); }
void main(){
  vec3 m=texture(uCol,vUv).rgb; float M=lum(m);
  if(uAA<.5){ oCol=vec4(m,1.); return; }
  vec3 sharp=m;
  if(uAA>1.5){
    vec2 x=vec2(uPx.x,0.), y=vec2(0.,uPx.y);
    vec3 n=texture(uCol,vUv+y).rgb, s=texture(uCol,vUv-y).rgb;
    vec3 e=texture(uCol,vUv+x).rgb, w=texture(uCol,vUv-x).rgb;
    vec3 mn=min(m,min(min(n,s),min(e,w))), mx=max(m,max(max(n,s),max(e,w)));
    vec3 residual=m-(n+s+e+w)*.25;
    sharp=clamp(m+clamp(.52*residual,vec3(-.045),vec3(.045)),mn,mx);
  }
  float a=lum(texture(uCol,vUv+uPx*vec2(-1,-1)).rgb),b=lum(texture(uCol,vUv+uPx*vec2(1,-1)).rgb),c=lum(texture(uCol,vUv+uPx*vec2(-1,1)).rgb),d=lum(texture(uCol,vUv+uPx*vec2(1,1)).rgb);
  float lo=min(M,min(min(a,b),min(c,d))),hi=max(M,max(max(a,b),max(c,d)));
  if(hi-lo<max(.03,hi*.09)){ oCol=vec4(sharp,1.); return; }
  vec2 dir=vec2(-((a+b)-(c+d)),(a+c)-(b+d)); float r=max((a+b+c+d)*.03,.008); dir=clamp(dir/(min(abs(dir.x),abs(dir.y))+r),-6.,6.)*uPx;
  vec3 A=.5*(texture(uCol,vUv+dir*(-1./6.)).rgb+texture(uCol,vUv+dir*(1./6.)).rgb), B=A*.5+.25*(texture(uCol,vUv-dir*.5).rgb+texture(uCol,vUv+dir*.5).rgb);
  float l=lum(B);
  vec3 aa=l<lo||l>hi?A:B;
  float edge=smoothstep(.045,.32,hi-lo);
  oCol=vec4(uAA>1.5?mix(sharp,aa,.26+.61*edge):aa,1.);
}
