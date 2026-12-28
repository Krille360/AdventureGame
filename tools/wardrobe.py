"""Eldoria wardrobe. Run in Blender with --build for new cages, or bake the open .blend.

Each garment has a fitted reference and a sculpted Design key. The loom
coordinates are point attributes shared across the left and right sides.
The Design key and thread weights travel with the pattern at any resolution.
"""
from pathlib import Path
import math
import struct
import sys
import bpy

ART = Path(__file__).resolve().parents[1] / "art"
U, V = 48, 32
# Stable slots independent of display order and available dyes.
RACKS = [
    ("Uniform", 0, range(12)), ("Top", 12, range(43)),
    ("Bottom", 55, range(16)), ("Leg", 71, range(1,8)),
    ("Boot", 79, [i for i in range(14) if i!=5]),
    ("Boot", 112, range(14,18)), ("Jacket", 93, range(1,4)), ("Jacket", 126, range(4,8)), ("Bra", 97, range(11)),
    ("Briefs", 108, range(11)), ("Cape", 119, range(3)),
    ("Scarf", 122, range(3)), ("Hat", 125, range(1)),
]
GOLD, IVORY, SILVER, COPPER = 0xe7b764,0xf5dfb6,0xc3d3de,0xd78b59


def line(d, width):
    return math.exp(-(d/width)**2)


def style(slot, i):
    if slot in ("Bra","Briefs"): return 2 if i!=4 else 3
    if slot=="Boot" and i>=14: return (0,1,2,4)[i-14]
    if slot=="Boot": return 1 if i in (1,2,7,10,11) else 3
    if slot=="Uniform": return (0,1,4,3,2,0,1,1,3,2,4,4)[i]
    if slot=="Top":
        if i in (7,8,19,21,32,33,34,39,42): return 1
        if i in (2,3,5,6,14,16,17,25,27,37,40,41): return 2
        if i in (13,28,30,35,36): return 4
    return (i+len(slot))%5


def stitch(style, i, u, v):
    # Near the lower edge the pattern is an actual scalloped or pointed cut.
    a = math.pi*u
    n = 4+2*(i%3)
    r = math.cos(n*a)
    x = abs((u*n/2)%1-.5)*2
    valley = .5-.5*r
    if style==0:  # travelling clothes, double braid and running stitch
        edge = .050+.026*valley
        cord = line(v-edge,.019)+.64*line(v-edge-.053,.013)*(.6+.4*math.cos(36*a))
        panel = .65*line(u-.38,.025)+.29*line(u-.64,.045)
        drop = .007*valley
    elif style==1:  # plate and leather, overlapping chevrons and nailheads
        edge = .048+.10*x
        cord = line(v-edge,.021)+.52*line(v-edge-.073,.014)
        panel = line(u-.11-.17*v,.020)+.75*line(u-.45,.018)
        cord += line(x,.16)*line(v-.23,.036)
        drop = .016*x
    elif style==2:  # paired petals with ivory piping
        edge = .052+.082*valley
        cord = line(v-edge,.017)+.72*line(v-.19+.052*valley,.018)
        panel = .67*line(x-.38*math.sin(4*v),.135)*line(v-.27,.16)
        drop = .011*valley
    elif style==3:  # scout, bias-cut binding and darts
        edge = .05+.042*math.sin(2*a)**2
        cord = line(v-edge,.019)+.6*line(v-edge-.047,.013)
        panel = line(u-.74+.31*v,.022)+.43*line(u-.67+.31*v,.012)
        drop = .010*math.sin(2*a)**2
    else:  # court dress, pointed arches with suspended lozenges
        edge = .055+.14*(1-x)**1.6
        cord = line(v-edge,.018)+line(abs(v-.245)+.16*x-.069,.019)
        panel = line(u-.34-.069*math.cos(4*v),.017)+.7*line(u-.07,.014)
        drop = .020*(1-x)**1.6
    thread = min(1.,cord+.71*panel+.8*line(v-.965,.016))
    contrast = .14*(1-r)*(.6+.4*math.cos(v*5.))+.38*panel+.28*line(v-edge+.029,.025)
    raised = .00135*thread + .00075*valley*(1-v)
    return raised, drop*(1-v)**6, thread, min(1.,contrast)


def create(slot, i, key, collection):
    shape = style(slot,i)
    accent = (IVORY, SILVER if i%2==0 else GOLD, IVORY, COPPER, GOLD)[shape]
    name = f"{slot}.{i:02d}"
    mesh = bpy.data.meshes.new(name)
    layers = []
    if slot == "Hat":
        points,faces,uv = [],[],[]
        # Editable rolled brim and swept crown, in units of head radius.
        profile = [(0.99,-.004,0),(2.02,-.026,0),(2.06,-.018,0),(2.02,-.012,0),
                   (1.02,.014,0),(.98,.060,0),(.8,.13,-.004),(.58,.195,-.016),
                   (.37,.25,-.044),(.20,.285,-.086),(.02,.292,-.138)]
        layers=[[0,0,0,0,U*2,1,0]]
        for row,(radius,height,back) in enumerate(profile):
            v = row/(len(profile)-1)
            for col in range(U*2):
                a = col*math.pi/U
                wave = .013*math.sin(2*a+.8)+.006*math.cos(3*a) if 1<=row<=3 else 0
                r=.12*radius*(1+.05*math.sin(3*a+row) if row>5 else 1)
                points.append((r*math.sin(a),-r*math.cos(a)-back,height+wave))
                uv.append((min(col,2*U-col)/U,v))
                if row:
                    j = len(points)-1
                    k = j+1 if col<2*U-1 else j+1-2*U
                    faces.append((j-2*U,k-2*U,k,j))
        mesh.from_pydata(points,[],faces)
    else:
        root=Path(sys.argv[sys.argv.index("--build")+1])
        layers=[[float(v) for v in line.split()] for line in (root/f"{key}.layers").read_text().splitlines()]
        raw = (root/f"{key}.bin").read_bytes()
        count, = struct.unpack_from("<I",raw)
        vertices = list(struct.iter_unpack("<5f",raw[4:4+count*20]))
        faces = list(struct.iter_unpack("<3I",raw[4+count*20:]))
        mesh.from_pydata([q[:3] for q in vertices],[],faces)
        uv = [q[3:] for q in vertices]
    for j,label in enumerate(("Around","Height")):
        attr=mesh.attributes.new(label,"FLOAT","POINT")
        attr.data.foreach_set("value",[v[j] for v in uv])
    labels=[]
    for j,(start,layer,mat,trim,cols,closed,origin) in enumerate(layers):
        end=int(layers[j+1][0]) if j+1<len(layers) else len(uv)
        labels.extend([int(layer)]*(end-int(start)))
    mesh.attributes.new("Piece","INT","POINT").data.foreach_set("value",labels)
    mesh.update()
    obj = bpy.data.objects.new(name,mesh)
    collection.objects.link(obj)
    for _,layer,mat,trim,cols,closed,origin in layers:
        obj[f"Piece{int(layer)}"]=[mat,trim,cols,closed,origin]
    if len(uv)>2300 and slot!="Hat":
        bpy.context.view_layer.objects.active=obj
        mod=obj.modifiers.new("Fitting resolution","DECIMATE")
        mod.ratio=max(.28,2300/len(uv))
        first=next((int(row[0]) for row in layers if row[4]),len(uv))
        if first<len(uv):
            group=obj.vertex_groups.new(name="Rigid")
            group.add(list(range(first)),1.,"REPLACE")
            mod.vertex_group=group.name
            mod.vertex_group_factor=1000.
        bpy.ops.object.modifier_apply(modifier=mod.name)
        mesh=obj.data
        for start,layer,mat,trim,cols,closed,origin in layers:
            if cols:
                assert sum(p.value==layer for p in mesh.attributes["Piece"].data)==labels.count(layer),name
    mask,sculpt,cut=[],[],[]
    labels=mesh.attributes["Piece"].data
    for p,(u,v) in zip(mesh.vertices,coordinates(mesh)):
        dx,dy,thread,contrast=stitch(shape,i,u,v)
        angle=math.pi*u
        side=1 if p.co.x>=0 else -1
        layer=labels[p.index].value
        # Broader hems with a centre point on capes, bias-cut scarf ends,
        # and a gathered bell below the fitted seam of each skirt.
        x,y,z=p.co
        fall=(1-v)**2
        if layer==110:
            x*=1+.075*fall
            y+=.012*fall
            z-=.045*(1-u*u)*fall
        elif layer==120:
            z-=.029*u*fall
            y-=.005*fall
        elif layer>=100:
            flare=(.009+.003*(key%4))*fall
            x+=flare*math.sin(math.atan2(x,-y))
            y-=flare*math.cos(math.atan2(p.co.x,-p.co.y))
            z-=.006*fall*math.cos(4*angle)
        elif slot!="Hat":
            # Room for the lining along the lower edge, taper at the collar.
            room=(.001+.0015*(i%3))*fall
            if slot in ("Bra","Briefs","Leg"): room*=.18
            if slot=="Boot": room*=v*v
            x+=side*room*math.sin(angle)
            y-=room*math.cos(angle)
        cut.append((x,y,z))
        sculpt.append((p.co.x+side*dx*math.sin(angle),p.co.y-dx*math.cos(angle),p.co.z-dy))
        mask.append((thread,contrast))
    obj.location = ((key%12)*1.58,0,-(key//12)*1.86)
    obj["slot"] = key
    obj["accent"] = accent
    obj.shape_key_add(name="Fit")
    design = obj.shape_key_add(name="Design")
    for p,co in zip(design.data,sculpt):
        p.co = co
    design.value = 1.
    silhouette=obj.shape_key_add(name="Cut",from_mix=False)
    for p,co in zip(silhouette.data,cut):
        p.co=co
    silhouette.value=1.
    for j,label in enumerate(("Braid","Inset")):
        group = obj.vertex_groups.new(name=label)
        for ix,w in enumerate(mask):
            if w[j]>.001: group.add([ix],w[j],"REPLACE")
    colors = mesh.color_attributes.new(name="Preview",type="FLOAT_COLOR",domain="POINT")
    dye = [(.15,.26,.4),(.16,.18,.27),(.51,.13,.28),(.09,.29,.26),(.26,.13,.39)][shape]
    for entry,(thread,contrast) in zip(colors.data,mask):
        entry.color = [c*(1-.4*contrast)*(1-thread)+((accent>>s)&255)/255*thread for c,s in zip(dye,(16,8,0))]+[1.]
    for p in mesh.polygons: p.use_smooth=True

def coordinates(mesh):
    return zip(*([max(0.,min(1.,q.value)) for q in mesh.attributes[n].data]
                 for n in ("Around","Height")))



def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for slot,base,ids in RACKS:
        rack = bpy.data.collections.new(slot)
        bpy.context.collection.children.link(rack)
        for i in ids:
            create(slot,i,base+i,rack)
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.shading.color_type='VERTEX'
            space.overlay.show_floor=False
            space.region_3d.view_location=(8.7,0.,-8.5)
            space.region_3d.view_distance=23
            space.region_3d.view_rotation=(.7071068,.7071068,0,0)
            space.region_3d.view_perspective='ORTHO'
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"Wardrobe.blend"),compress=True)


def geometry(obj, key, out):
    mesh=obj.data
    basis=mesh.shape_keys.key_blocks["Fit"].data
    cut=mesh.shape_keys.key_blocks["Cut"].data
    groups={}
    for j,label in enumerate(mesh.attributes["Piece"].data):
        groups.setdefault(label.value,[]).append(j)
    triangles={layer:[] for layer in groups}
    for face in mesh.loop_triangles:
        a,b,c=face.vertices
        triangles[mesh.attributes["Piece"].data[a].value].extend((a,b,c))
    for layer,ids in groups.items():
        mat,trim,cols,closed,origin=obj[f"Piece{layer}"]
        indices=triangles[layer] if not cols else []
        local={index:j for j,index in enumerate(ids)}
        out.extend(struct.pack("<6BHI",key,layer,int(mat),int(trim),int(cols),int(closed),len(ids),len(indices)))
        for j in ids:
            p=basis[j].co
            d=cut[j].co-p
            out.extend(struct.pack("<6h",*(round(x*16000) for x in (p.x,p.z-origin,-p.y)),
                                    *(round(x*32000) for x in (d.x,d.z,-d.y))))
        out.extend(struct.pack(f"<{len(indices)}H",*(local[ix] for ix in indices)))


def bake():
    shapes=bytearray()
    stride = 4+4*(U+1)*(V+1)
    data = bytearray(stride*134)
    for slot,base,ids in RACKS:
        for i in ids:
            obj = bpy.data.objects[f"{slot}.{i:02d}"]
            mesh = obj.data
            geometry(obj,base+i,shapes)
            assert obj["slot"] == base+i
            offset = stride*(base+i)
            struct.pack_into("<I",data,offset,obj["accent"])
            fit,design = mesh.shape_keys.key_blocks[:2]
            groups = [obj.vertex_groups[n].index for n in ("Braid","Inset")]
            # Project the sculpt onto the regular loom. Start with the original
            # embroidery in gaps between vertices and transfer artists' edits
            # independently of the topology of the target lining.
            edits = [[0.]*5 for _ in range((U+1)*(V+1))]
            shape = style(slot,i)
            for j,(u,v) in enumerate(coordinates(mesh)):
                point=mesh.vertices[j]
                delta = design.data[j].co-fit.data[j].co
                angle = math.pi*u
                side=1 if point.co.x>=0 else -1
                relief = side*delta.x*math.sin(angle)-delta.y*math.cos(angle)
                weights = {g.group:g.weight for g in point.groups}
                sample=(relief,-delta.z,*(weights.get(g,0) for g in groups))
                x,y=u*U,v*V
                for a in range(int(x),min(U,int(x)+1)+1):
                    for b in range(int(y),min(V,int(y)+1)+1):
                        weight=(1-abs(x-a))*(1-abs(y-b))
                        edit=edits[b*(U+1)+a]
                        for k in range(4):
                            edit[k]+=weight*sample[k]
                        edit[4]+=weight
            for j,edit in enumerate(edits):
                source=stitch(shape,i,(j%(U+1))/U,(j//(U+1))/V)
                dx,dy,braid,inset=[(.24*value+edit[k])/(.24+edit[4]) for k,value in enumerate(source)]
                pack = lambda x: max(-127,min(127,round(x)))
                dye = lambda x: max(0,min(255,round(255*x)))
                struct.pack_into("<bbBB",data,offset+4+j*4,pack(dx*40000),pack(-dy*4000),
                                 dye(braid),dye(inset))
    (ART/"wardrobe.mesh").write_bytes(data)
    (ART/"cuts.mesh").write_bytes(shapes)


if "--build" in sys.argv:
    build()
bake()
