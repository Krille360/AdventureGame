layout(location=0) in vec2 aPos;
layout(location=1) in vec2 aUv;
layout(location=2) in vec4 aCol;
uniform vec2 uSize;
out vec2 vUv;
out vec4 vCol;
void main(){ vUv=aUv; vCol=aCol; vec2 p=aPos/uSize*2.-1.; gl_Position=vec4(p.x,-p.y,0.,1.); }
