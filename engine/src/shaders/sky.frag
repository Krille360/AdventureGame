in vec2 vUv;
uniform mat4 uInv;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oNorm;
void main(){ vec4 p=uInv*vec4(vUv*2.-1.,1.,1.); oCol=vec4(sky(normalize(p.xyz/p.w-uEye)),1.); oNorm=vec4(.5,.5,.5,0.); }
