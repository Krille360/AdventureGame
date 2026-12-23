out vec2 vUv;
void main(){ vec2 p=vec2(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.); vUv=p*.5+.5; gl_Position=vec4(p,1.,1.); }
