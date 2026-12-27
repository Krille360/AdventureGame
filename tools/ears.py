"""Blender ear library. --build creates the editable source, otherwise bake the open file."""
import math
import struct
import sys
from pathlib import Path

import bpy
import bmesh

ART = Path(__file__).resolve().parents[1] / "art"
NAMES = ("Human", "Dwarf", "Elf", "Orc", "Goblin", "Demon",
         "Cat", "Wolf", "Fox", "Hare", "Bear", "Lion")


def bell(x):
    return math.exp(-x*x)


def smooth(x):
    t = min(1., max(0., x))
    return t*t*(3-2*t)


# The cage runs along the pinna. X is across the ear, Y along it, Z out
# of the bowl. All measurements here are in millimetres.
def rounded(name, t, u, v):
    y = 62*t-31
    a = (y-3)/31
    w = 17*(4*t*(1-t))**0.48*(1+.18*a-.19*bell((y+21)/7))
    x = 5.2+.16*y+w*u
    r = math.hypot((x-6)/16, (y-5)/25)
    front = smooth(v/.52)
    # Helix curls around the upper two thirds, leaving a soft free lobe.
    rim = bell((r-.855)/.134)*smooth((y+19)/13)
    hollow = bell((x-2)/7.6)*bell((y+2)/10)
    fork = 10-.017*(y+1)**2
    ridge = bell((x-fork)/2.8)*bell((y-1)/15)
    ridge += .88*bell((y-8+.36*(x-6))/2.4)*bell((x-4)/6)
    tragus = bell((x+4.4)/3.2)*bell((y+4)/4.3)
    lobe = bell((y+22)/7)
    z = 3 + v*(6+1.6*lobe)*(4*t*(1-t))**.35
    z += front*(4.4*rim + 3.2*ridge + 5.6*tragus - 4.1*hollow)
    if name == "Dwarf":
        x *= 1.09
        z += 1.8*front*(rim+lobe)
    warmth = front*(.14+.66*hollow+.18*lobe+.12*ridge)
    shade = front*(.29*hollow+.17*bell((r-.65)/.14)*smooth((y+10)/12))
    return (x,y,z), warmth, shade


def pointed(name, t, u, v):
    length, breadth, bow = {"Elf": (92,18,3), "Orc": (62,21,-2),
                            "Goblin": (130,22,5), "Demon": (80,17,6)}[name]
    y = -16+(length+16)*t
    w = breadth*math.sqrt(max(0., 1-(1-min(1,t/.22))**2))*(1-t**1.8)**.76
    x = u*w + bow*math.sin(math.pi*t)
    front = smooth(v/.55)
    taper = smooth(t/.17)*smooth((1-t)/.26)
    rim = bell((abs(u)-.76)/.15)
    fold = bell((u-.24+.42*math.sin(t*5))/ .155)*bell((t-.42)/.26)
    fork = bell((u+.58-1.6*(t-.21))/.15)*bell((t-.28)/.14)
    bowl = bell(u/.50)*bell((t-.37)/.34)
    z = (5.8*v + front*(3.3*rim + 2.8*fold + 2*fork - 4.2*bowl))*(4*t*(1-t))**.44
    z += 2.8*math.sin(math.pi*t)
    return (x,y,z), front*taper*(.22+.58*bowl), front*taper*(.28*bowl+.14*bell((abs(u)-.53)/.17))


def animal(name, t, u, v):
    length, width, bend = {"Cat": (105,52,7), "Wolf": (120,55,5), "Fox": (135,60,8),
                            "Hare": (240,38,4), "Bear": (70,50,5), "Lion": (72,50,7)}[name]
    round_tip = name in ("Bear","Lion","Hare")
    envelope = math.sqrt(1-t**3) if round_tip else (1-t)**.72*(1+.44*t)
    if name == "Hare":
        envelope *= .66+.41*math.sin(math.pi*t)
    width *= envelope * smooth(t/.12)**.45
    x = width*u + bend*t*t
    front = smooth(v/.65)*smooth((t-.08)/.19)*smooth((1-t)/.23)
    lining = front*smooth((.79-abs(u))/.32)
    rim = bell((abs(u)-.72)/.14)
    tuft = bell((t-.27)/.15)*(.5+.5*math.cos(17*u+7*t))**3
    z = width*(.43*v-.41*lining+.115*front*rim+.14*lining*tuft) - .14*length*t*t
    tint = lining*(.82-.4*tuft)
    shade = .31*lining*bell((t-.38)/.3)+.38*smooth((t-.74)/.26)
    return (x, length*t-9, z), tint, shade


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for i, name in enumerate(NAMES):
        form = rounded if i < 2 else pointed if i < 6 else animal
        rows, n = (28,36) if i < 6 else (18,24)
        points, paint, faces = [], [], []
        for row in range(rows+1):
            pole = row in (0,rows)
            for j in range(1 if pole else n):
                angle = math.tau*j/n
                pos, warmth, shade = form(name, row/rows, math.cos(angle), math.sin(angle))
                x,y,z = pos
                points.append((x*.001,-z*.001,y*.001))
                paint.append((min(1,warmth), min(1,shade)))
        for j in range(n):
            a, b = 1+j, 1+(j+1)%n
            faces.append((0,a,b))
            for _ in range(rows-2):
                faces.append((a,a+n,b+n,b))
                a,b = a+n,b+n
            faces.append((a,len(points)-1,b))
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(points,[],faces)
        mesh.update()
        obj = bpy.data.objects.new(name,mesh)
        bpy.context.collection.objects.link(obj)
        obj.location = ((i%6-2.5)*.165,0,.17 if i<6 else -.20)
        for channel, label in enumerate(("Warmth","Shade")):
            group = obj.vertex_groups.new(name=label)
            for j, weights in enumerate(paint):
                group.add([j],weights[channel],'REPLACE')
        col = mesh.color_attributes.new(name="Preview",type="FLOAT_COLOR",domain="POINT")
        for entry,(warm,shade) in zip(col.data,paint):
            base = (.86,.56,.39) if i<6 else (.23,.12,.08)
            entry.color = [((1-warm)*c+warm*p)*(1-shade) for c,p in zip(base,(.91,.32,.28))]+[1.]
        for poly in mesh.polygons:
            poly.use_smooth = True
        mod = obj.modifiers.new("Cartilage smoothing","SUBSURF")
        mod.levels = mod.render_levels = 1
    for area in bpy.context.screen.areas:
        if area.type == 'VIEW_3D':
            view = area.spaces.active
            view.shading.color_type = 'VERTEX'
            view.overlay.show_floor = False
            view.region_3d.view_distance = .87
            view.region_3d.view_rotation = (.7071068,.7071068,0,0)
            view.region_3d.view_perspective = 'ORTHO'
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"Ears.blend"), compress=True)


def bake():
    graph = bpy.context.evaluated_depsgraph_get()
    data = bytearray(b"EAR1")
    for name in NAMES:
        obj = bpy.data.objects[name].evaluated_get(graph)
        mesh = obj.to_mesh()
        bm = bmesh.new()
        bm.from_mesh(mesh)
        assert all(e.is_manifold and e.is_contiguous for e in bm.edges), name
        assert bm.calc_volume(signed=True)>0, name
        bm.free()
        mesh.calc_loop_triangles()
        data.extend(struct.pack("<HH",len(mesh.vertices),len(mesh.loop_triangles)))
        channels = [obj.vertex_groups[k].index for k in ("Warmth","Shade")]
        for vert in mesh.vertices:
            x,y,z = vert.co
            nx,ny,nz = vert.normal
            weights = {g.group:g.weight for g in vert.groups}
            data.extend(struct.pack("<3h3b2B", *(round(c*100000) for c in (x,z,-y)),
                                    *(round(c*127) for c in (nx,nz,-ny)),
                                    *(round(weights.get(k,0)*255) for k in channels)))
        for tri in mesh.loop_triangles:
            data.extend(struct.pack("<3H",*tri.vertices))
        obj.to_mesh_clear()
    (ART/"ears.mesh").write_bytes(data)


if "--build" in sys.argv:
    build()
bake()
