in vec2 vUv;
out vec4 oCol;
uniform sampler2D uCol;
uniform vec2 uPx;
float lum(vec3 c){ return dot(c,vec3(.299,.587,.114)); }
void main(){
  vec3 m=texture(uCol,vUv).rgb; float M=lum(m);
  float a=lum(texture(uCol,vUv+uPx*vec2(-1,-1)).rgb),b=lum(texture(uCol,vUv+uPx*vec2(1,-1)).rgb),c=lum(texture(uCol,vUv+uPx*vec2(-1,1)).rgb),d=lum(texture(uCol,vUv+uPx*vec2(1,1)).rgb);
  float lo=min(M,min(min(a,b),min(c,d))),hi=max(M,max(max(a,b),max(c,d)));
  if(hi-lo<max(.03,hi*.09)){ oCol=vec4(m,1.); return; }
  vec2 dir=vec2(-((a+b)-(c+d)),(a+c)-(b+d)); float r=max((a+b+c+d)*.03,.008); dir=clamp(dir/(min(abs(dir.x),abs(dir.y))+r),-6.,6.)*uPx;
  vec3 A=.5*(texture(uCol,vUv+dir*(-1./6.)).rgb+texture(uCol,vUv+dir*(1./6.)).rgb), B=A*.5+.25*(texture(uCol,vUv-dir*.5).rgb+texture(uCol,vUv+dir*.5).rgb);
  float l=lum(B); oCol=vec4(l<lo||l>hi?A:B,1.);
}
