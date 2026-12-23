layout(location=0) in vec3 aPos;
layout(location=6) in vec4 iPos;
layout(location=8) in float iTurn;
layout(location=7) in vec4 iCol;
uniform mat4 uView;
uniform vec3 uRight, uUp;
out vec2 vUv;
out vec4 vCol;
void main(){ float k=floor(iTurn/10.), a=iTurn-k*10.; float c=cos(a),s=sin(a); vec2 q=mat2(c,s,-s,c)*aPos.xy; if(k==2.) q=vec2(aPos.x*.045,aPos.y);
  vUv=aPos.xy+vec2(0.,0.); vCol=vec4(iCol.rgb,iCol.a+k*2.); gl_Position=uView*vec4(iPos.xyz+(uRight*q.x+uUp*q.y)*iPos.w,1.); }
