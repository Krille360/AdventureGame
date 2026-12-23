in vec2 vUv;
in vec4 vCol;
out vec4 oCol;
uniform sampler2D uImage;
void main(){ oCol=vCol; if(vUv.x>=0.) oCol*=texture(uImage,vUv); }
