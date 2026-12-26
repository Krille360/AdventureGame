"""blender -b --factory-startup --python tools/frontier.py
Optional argument after -- is a Blender project to save for further modelling.
Coordinates below are in metres, Y up. Export triangulated Blender meshes.
"""
import bpy, random, struct, sys
from pathlib import Path
from mathutils import Vector
from math import sin, cos, tau
out = Path(__file__).resolve().parents[1] / 'game/assets'
bpy.ops.wm.read_factory_settings(use_empty=True)
wood, bronze, cloth, leaf, glow, stone = 9,4,2,6,10,12
honey=0xdb9f50
bark=0x594032
vertices,faces,colors=[],[],[]
rng=random.Random(67)
def face(points,c,m):
    start=len(vertices)
    vertices.extend((x,-z,y) for x,y,z in points)
    faces.append(list(range(start,len(vertices))))
    colors.append((c,m))
def ring(p,r):
    return Vector((r*sin(p),0,r*cos(p)))
up=Vector((0,1,0))
def rod(a,b,r,t,c,m,n=7):
    a,b=Vector(a),Vector(b)
    axis=(b-a).normalized()
    x=axis.orthogonal().normalized()
    z=x.cross(axis)
    d=[x*sin(tau*i/n)+z*cos(tau*i/n) for i in range(n)]
    for i,v in enumerate(d):
        w=d[(i+1)%n]
        face([a+r*v,a+r*w,b+t*w,b+t*v],c,m)
    face([b+t*v for v in d],c,m)
    face([a+r*v for v in reversed(d)],c,m)
def save(name,offset):
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(vertices,[],faces)
    mesh.update()
    palette=list(dict.fromkeys(colors))
    for c,m in palette:
        mat=bpy.data.materials.new(f'{m}-{c:06x}')
        mat.diffuse_color=tuple(((c>>i&255)/255)**2.2 for i in (16,8,0))+(1,)
        mesh.materials.append(mat)
    for p,key in zip(mesh.polygons,colors):
        p.material_index=palette.index(key)
    obj=bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    obj.location.x=offset
    mesh.calc_loop_triangles()
    with (out/(name+'.mesh')).open('wb') as f:
        for tri in mesh.loop_triangles:
            c,m=palette[tri.material_index]
            if tri.area<1e-7: continue
            f.write(bytes([m,c>>16,c>>8&255,c&255]))
            for v in tri.vertices:
                x,y,z=mesh.vertices[v].co
                f.write(struct.pack('<3h',round(x*1000),round(z*1000),round(-y*1000)))
    vertices.clear(); faces.clear(); colors.clear()

# Pavilion in eight bays with a two-metre opening, folded valance and ridge cap.
for i in range(16):
    a,b=(i-1)*tau/16,i*tau/16
    def panel(r,y,s,h,c,m):
        face([ring(a,r)+up*y,ring(b,r)+up*y,ring(b,s)+up*h,ring(a,s)+up*h],c,m)
    if i not in (0,1):
        for y,h,c in [(-.22,.19,0x542634),(.19,.28,honey),(.28,2.52,0xa44236)]:
            panel(3,y,3,h,c,cloth)
    if i != 1: rod(ring(a,3)-up*.14,ring(a,3)+up*2.7,.085,.065,bark,wood)
    for r,y,s,h in [(3.46,2.52,2.7,2.85),(2.7,2.85,1.3,3.8),(1.3,3.8,.26,4.91)]:
        panel(r,y,s,h,0x992d38 if i%2 else 0xc14f35,cloth)
        rod(ring(a,r)+up*y,ring(a,s)+up*h,.035,.025,honey,cloth,4)
    panel(3.46,2.43,3.46,2.52,honey,cloth)
    face([ring(a,3.46)+up*2.44,ring((a+b)/2,3.46)+up*2.14,ring(b,3.46)+up*2.44],0x592439,cloth)
    rod(ring(a,3)+up*2.45,ring(b,3)+up*2.45,.065,.065,bark,wood)
    if i%4==0:
        q=ring(a,3.15)
        rod(q+up*2.5,q+up*2.09,.025,.025,0x483524,bronze)
        rod(q+up*1.72,q+up*2.1,.12,.17,0xffac44,glow)
        rod(q+up*2.08,q+up*2.23,.22,.04,honey,bronze)
rod((0,4.84,0),(0,5.48,0),.32,.01,honey,bronze)
save('pavilion',0)

# Buttressed emergent tree. Two meshes share the same crown silhouette.
for near in (False,True):
    rng.seed(991)
    def crown(origin,r):
        for i in range(7):
            a,b=i*tau/7,(i+1)*tau/7
            p=origin+ring(a,r)
            q=origin+ring(b,r)
            face([p,q,origin+up*r*.48],0x829576,leaf)
            face([q,p,origin-up*r*.38],0x475f55,leaf)
    rod((0,-.8,0),(0,10,0),.52,.31,bark,wood)
    for i in range(7):
        a=i*2.4
        d=ring(a,1)
        tip=d*(2.65-i*.23)+up*(8.1+i*.93)
        rod(up*(5+i*.67),tip,.28,.09,0x765040,wood,5)
        crown(tip,2.35)
        if not near: continue
        for sign in (-1,1):
            crown(tip+ring(a+sign,1.45)+up*rng.random(),1.42)
        rod(d*1.24-up*.35,up*2.55,.16,.28,bark,wood,5)
        # Hanging lianas, orchids and an understory of curved lanceolate leaves
        last=tip
        for j in range(1,8):
            p=tip+ring(j*.85+a,.32)-up*j*(.68+.12*(i%3))
            rod(last,p,.035,.027,0x44643a,wood,4)
            last=p
        base=d*(1.15+.75*(i%3))
        for k in range(9):
            u=ring(k*2.4,1)
            w=ring(k*2.4+1.57,.18)
            mid=base+u*.44+up*(.46+.16*(k%4))
            end=base+u*1.02+up*(.25+.17*(k%4))
            for side in (-1,1):
                face([base,mid+w*side,end,mid][::side],0x769650 if side==1 else 0x518450,leaf)
        for k in range(5):
            rod(base+up*.7,base+up*.88+ring(k*tau/5,.16),.024,.055,0xec6e67,2,4)
    save('rainforest' if near else 'canopy',15 if near else 30)

# Ruined octagonal pillar with a stepped foot and a missing section at its crown.
for y,h,r,t,c in [(-1,.16,1,.95,0x515362),(.16,.42,.85,.82,0x948c86),(.42,.56,.75,.66,0x5e5960),(.56,2.3,.62,.56,0x87837f),(2.3,2.48,.61,.6,honey)]:
    rod(up*y,up*h,r,t,c,stone,8)
for i in range(8):
    a,b=i*tau/8,(i+1)*tau/8
    def top(a): return ring(a,.56)+up*(3.28+.5*cos(a)+.21*sin(3*a))
    face([ring(a,.56)+up*2.48,ring(b,.56)+up*2.48,top(b),top(a)],0x868580,stone)
    face([top(a),top(b),up*3.23],0x617445,stone)
    rod(ring(a,.59)+up*.57,ring(a,.54)+up*2.3,.071,.061,0xb1a497,stone,5)
save('ruin',43)
if '--' in sys.argv:
    bpy.ops.wm.save_as_mainfile(filepath=str(Path(sys.argv[-1]).resolve()))
