in vec2 vUv;
in vec4 vCol;
out vec4 oCol;
uniform sampler2D uFont, uImage;
void main(){ oCol=vCol; if(vUv.x>=2.) oCol*=texture(uImage,vUv-2.); else if(vUv.x>=0.) oCol.a*=texture(uFont,vUv).r; }
