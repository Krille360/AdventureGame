layout(location=0) in vec3 aPos;
layout(location=1) in vec2 aK;
layout(location=2) in vec4 aCol;
layout(location=3) in vec4 aPar;
uniform mat4 uView;
out vec3 vPos; out vec2 vK; out vec4 vCol; flat out vec4 vPar;
void main(){ vPos=aPos; vK=aK; vCol=aCol; vPar=aPar; gl_Position=uView*vec4(aPos,1.); if(aPar.x<9.5) gl_Position.z-=.0009*gl_Position.w; }
