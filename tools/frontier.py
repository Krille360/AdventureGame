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
def save(name,offset,pivot=0):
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
                f.write(struct.pack('<3h',round(x*1000),round((z-pivot)*1000),round(-y*1000)))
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

# Other forests, the world tree and the city kit use this same binary format.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import architecture
architecture.build(save, face, rod, ring)
import sylvanor
sylvanor.build(save, face, rod, ring)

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
# Folded leaf sprays. Neutral values take the biome dye on the GPU.
for i in range(7):
    a=i*2.4
    foot=up*(i*.041)
    tip=foot+ring(a,.22-.012*i)+up*(.115+.013*i)
    ridge=foot.lerp(tip,.53)+up*.044
    for s,c in [(1,0x899277),(-1,0xa9ad88)]:
        edge=ridge+ring(a+s*tau/4,.061)-up*.038
        face([foot,edge,ridge],0x686f59,leaf)
        face([ridge,edge,tip],c,leaf)
    if i<6:
        face([foot,foot+ring(a,.014),up*((i+1)*.041)],0x615842,leaf)
save('spray',46)

# Bent awns, each pair of seeds points further up towards the tip.
def stem(t): return Vector((.13*t*t,.54*t,.043*t))
for i in range(3):
    a,b=stem(i/3),stem((i+1)/3)
    face([a+ring(1,.007),a-ring(1,.007),b-ring(1,.005),b+ring(1,.005)],0x8e8952,leaf)
for i in range(8):
    a=stem(.76+i*.031)
    d=ring(i*2.4,.026-.001*i)
    tip=a+d+up*.068
    w=ring(i*2.4+1.57,.013)
    face([a,a+d+w+up*.026,tip,a+d-w+up*.026],0xd4ac62 if i%2 else 0xb7a262,leaf)
save('awns',47)

# A pointed arch with paired lancets and a quatrefoil in the spandrel.
def xy(x,y,z=0): return Vector((x,y,z))
def hoop(x,y,z,r,w,n,c):
    def point(i): return xy(x+r*cos(tau*i/n),y+r*sin(tau*i/n),z)
    for i in range(n):
        rod(point(i),point(i+1),w,w,c,bronze,5)
for s in [-1,1]:
    def arch(t): return xy(s*(.48-.48*t*t),-.44+.9*t)
    for j in range(5):
        rod(arch(j/5),arch((j+1)/5),.028,.028,0x59372c,wood,5)
    if s>0: rod(xy(0,-.52),xy(0,.15),.018,.018,0x573736,wood,5)
    rod(xy(s*.48,-.31),xy(0,.14),.014,.014,0x885029,bronze,5)
for i in range(4):
    hoop(.075*sin(i*tau/4),.165+.075*cos(i*tau/4),.022,.066,.012,8,honey)
save('tracery',49)

# Cast bronze lift ring with a hammered shield backplate.
for r,t,a,b,c in [(.148,.126,0,.033,0x48302a),(.128,.102,.033,.049,honey),(.1,.065,.049,.075,0x875133)]:
    rod(xy(0,0,a),xy(0,0,b),r,t,c,bronze,8)
hoop(0,-.121,.097,.127,.022,16,0xd18d42)
rod(xy(0,0,.061),xy(0,0,.145),.052,.036,0xe5a44c,bronze)
save('knocker',51)

# Eight pointed foliate setting around the garment's coloured stone.
for i in range(8):
    a=i*tau/8
    def jewel(r,z,t=0): return xy(sin(a+t)*r,cos(a+t)*r*1.25,z)
    root=jewel(.019,.007)
    tip=jewel(.044 if i%2==0 else .034,.008)
    ridge=jewel(.029,.015)
    for s,c in [(1,0xffdb83),(-1,0xb66a32)]:
        side=jewel(.028,.008,s*.25)
        face([root,side,ridge],c,bronze)
        face([ridge,side,tip],c,bronze)
save('sunpin',52)

# Paired fan-shaped cheek fins, in the dragon's head space.
for s in [-1,1]:
    root=xy(.26*s,.08,.04)
    for i in range(5):
        tip=xy(s*(.58+.21*sin(i*.75)),.55-.172*i,-.56+.04*i)
        rod(root,tip,.052,.007,0xdba866,bronze,6)
        if i:
            mid=root.lerp((last+tip)*.5,.77)+xy(.04*s,0)
            face([root,last,mid],0x763344,cloth)
            face([root,mid,tip],0xb94f36,cloth)
        last=tip
save('frill',54)

# Water-worn beach flint. The lower ring sinks into sloping sand.
for i in range(8):
    def pebble(j):
        a=j*tau/8
        edge=xy(.15*sin(a),.018*cos(3*a),.095*cos(a))
        return (edge-up*.098, edge+up*.028, edge*.69+up*.076)
    a,b,c=pebble(i)
    d,e,f=pebble(i+1)
    face([a,d,e,b],0x575250,35)
    face([b,e,f,c],0x888684,35)
    face([c,f,xy(.016,.093)],0xa69f94,35)
save('flint',56)

if '--' in sys.argv:
    bpy.ops.wm.save_as_mainfile(filepath=str(Path(sys.argv[-1]).resolve()), compress=True)
