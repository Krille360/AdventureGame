"""Town and vault meshes. Built in metres by frontier.py, Y up."""
from math import sin, cos, tau
from mathutils import Vector


def build(save, face, rod, ring):
    up = Vector((0,1,0))
    gold, stone, copper = 0xe9ba69, 0x484659, 0xc57949

    def collar(y, radius, height, colour, sides=8):
        rod(up*y,up*(y+height),radius,radius,colour,4,sides)

    # Leaf vault with a scalloped edge and overlapping oxidised copper scales.
    for i in range(12):
        def rib(t, r, y):
            return ring((i+t)*tau/12,r)+up*(y+.075*(1-t*2)**2*r)
        for k,(y,r,h,s) in enumerate([(0,.99,.14,.72),(.13,.76,.35,.44),(.34,.48,.60,.21),(.58,.24,.92,.026)]):
            for j in range(4):
                a,b=j/4,(j+1)/4
                face([rib(a,r,y),rib(b,r,y),rib(b,s,h),rib(a,s,h)],
                     [0x166d70,0x208586,0x35a498,0x6dc1a2][k],11)
                rod(rib(a,r,y),rib(b,r,y),.009,.009,gold,4,4)
            rod(rib(0,r,y),rib(0,s,h),.014,.009,gold,4,5)
    rod(up*.88,up*1.12,.049,.004,gold,4)
    collar(.96,.042,.054,0x8cfada)
    save('leaf_vault',201)

    # Dwarven forge hall. The stepped roof carries twin flues.
    def box(x,y,z,w,h,d,c,m=12):
        p=Vector((x,y,z))
        points=[p+Vector((a*w/2,b*h/2,t*d/2)) for b in (-1,1) for a,t in [(-1,-1),(-1,1),(1,1),(1,-1)]]
        for j in range(4):
            k=(j+1)%4
            face([points[j],points[k],points[k+4],points[j+4]],c,m)
        face(points[4:],c,m)
        face(points[:4][::-1],c,m)
    box(0,2.4,0,8.5,5.3,7.8,stone)
    for y,w,h,c in [(.22,8.9,.45,0x766c69),(.52,8.85,.13,copper),(4.78,8.95,.22,copper),
                    (5.09,9.5,.4,0x78696a),(5.4,9.1,.22,copper),(5.82,7.6,.64,stone),
                    (6.25,7.75,.22,copper),(6.67,6.1,.65,0x383641),(7.05,6.3,.16,copper)]:
        box(0,y,0,w,h,w-.7,c)
    box(0,1.63,4.01,2.36,3.26,.24,0x46262a,9)
    for side in (-1,1):
        for x in (1.42,4.03):
            box(side*x,2.47,4,.46,4.85,.59,0x938280)
            for y in (.8,4.34):
                box(side*x,y,4,.66,.29,.76,copper,4)
        for x in (.12,.93):
            box(side*x,1.59,4.15,.095,3.17,.09,copper,4)
        for z in (-4,4):
            for i in (-1,0,1):
                box(side*2.7+i*.37,2.74,z,.21,1.73-abs(i)*.56,.16,0xffb54c,10)
        rod((0,4.35,4.2),(side*1.47,3.03,4.2),.18,.18,copper,4,4)
        for y,h,r,c in [(4.6,8.1,.72,stone),(7.52,7.74,.81,copper),(8,8.38,.88,copper),(8.38,8.41,.63,0x271f2d)]:
            rod((side*3.1,y,-1.7),(side*3.1,h,-1.7),r,r,c,12,8)
    save('copper_hall',213)

    # A ribbed iron harness for the open-front hide halls of Cinderhollow.
    for j in range(8):
        d=ring(j*tau/8,1)
        if j:
            rod(d*3.05-up*.14,d*3.09+up*2.58,.17,.126,0x352932,9)
            rod(d*3.09+up*2.58,d*3.68+up*3.55,.18,.01,0xe6c79c,12)
        rod(d*3.48+up*2.5,d*1.48+up*3.77,.103,.071,0x482f38,4)
        rod(d*1.48+up*3.77,up*5.12,.071,.036,copper,4)
    for s in (-1,1):
        a,b,c=(s*1.16,.08,2.94),(s*1.43,2.37,3.04),(s*.68,3.55,3.05)
        rod(a,b,.19,.16,0x40323a,4)
        rod(b,c,.22,.006,0xf2d9b3,12)
        rod((s*1.36,1.93,3.05),(s*1.43,2.18,3.05),.19,.21,copper,4)
    save('tusk_frame',226)

    # Split basalt archivolt with a suspended crystal.
    for sign in (-1,1):
        for j in range(3):
            x=sign*(2.14+j*.48)
            height=4.32-j*.63
            rod((x,-.55,-.16),(x,height,-.16),.42,.34,stone,12,6)
            for y in (.38,height-.36):
                rod((x,y,-.16),(x,y+.16,-.16),.45,.44,copper,4,6)
            rod((x,height,-.16),(sign*.18,5.52-j*.5,-.16),.36,.27,stone,12,6)
            rod((x,height,-.48),(sign*.18,5.52-j*.5,-.48),.06,.04,gold,4,5)
    rod((0,4.05,-.65),(0,4.91,-.65),.01,.44,0x8af5ff,10,6)
    rod((0,4.91,-.65),(0,5.84,-.65),.44,.01,0x8af5ff,10,6)
    save('vault_gate',237)
