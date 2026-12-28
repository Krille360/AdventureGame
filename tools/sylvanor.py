"""Blender models built by frontier.py. Metres, Y up, +Z faces out."""
from math import sin, cos, tau, pi, sqrt
from random import Random
from mathutils import Vector

Y = Vector((0, 1, 0))
X = Vector((1, 0, 0))
Z = Vector((0, 0, 1))
BARK, FOLIAGE, GOLD, GLOW, STONE, ROOF = 34, 6, 4, 10, 12, 11


def tint(rgb, amount):
    return sum(min(255, round(((rgb >> shift) & 255) * amount)) << shift for shift in (0, 8, 16))


def build(save, face, rod, ring):
    def sweep(path, sides, colour, mat=BARK, flute=0):
        """Transport a ridged cross section around a tapering, curved spine."""
        prev = None
        side = (path[1][0] - path[0][0]).orthogonal().normalized()
        for i, (p, r) in enumerate(path):
            tangent = (path[min(len(path)-1, i+1)][0] - path[max(i-1, 0)][0]).normalized()
            side = (side - tangent * side.dot(tangent)).normalized()
            across = side.cross(tangent)
            row = []
            for j in range(sides):
                a = j*tau/sides
                twist = a + i*flute*.53
                v = side*sin(twist) + across*cos(twist)
                row.append(p + v*r*(1+flute*(sin(5*a)+.63*cos(9*a))))
            if prev:
                for j in range(sides):
                    k = (j+1) % sides
                    tone = 1 + flute*(1.4*sin(j*2.7)+.42*cos(i+j))
                    face([prev[j],prev[k],row[k],row[j]], tint(colour,tone), mat)
            prev = row
        face(prev, colour, mat)

    def blade(p, tip, width, colour, lift=0):
        d = tip-p
        w = d.cross(Y).normalized()*width
        mid = p.lerp(tip,.49)+Y*lift
        for sign in (-1,1):
            edge = mid+w*sign-Y*width*.31
            pts = [p,mid,edge] if sign>0 else [p,edge,mid]
            face(pts, tint(colour,.85+.08*sign), FOLIAGE)
            face([tip,pts[2],pts[1]], tint(colour,1.1+.08*sign), FOLIAGE)

    def foliage(p, r, flat, seed, lod, colour, sprays):
        # Scalloped lobes, shaded underneath. Keep the same light and dark
        # masses across detail levels and add folded leaves at the perimeter.
        rng = Random(seed)
        n = (6,9,13)[lod]
        bottom = p-Y*r*flat*.76
        last = [bottom]*n
        levels = [[(-.29,.94),(.58,.78)], [(-.39,.87),(.26,1.),(.78,.56)],
                  [(-.48,.75),(-.08,1.01),(.37,.95),(.76,.64)]][lod]
        for j,(h,w) in enumerate(levels+[(1.,0.)]):
            row = []
            for k in range(n):
                a = seed+k*tau/n
                radius = r*w*(1+.11*sin(a*3+seed)+.09*cos(5*a+j))
                row.append(p+ring(a+.14*j,radius)+Y*r*flat*(h+.13*w*sin(a*4+j)))
            for k in range(n):
                l = (k+1)%n
                points = [last[k],last[l],row[l],row[k]]
                if not j: points.pop(0)
                if w==0: points.pop()
                face(points, tint(colour,(.78+.32*h)*rng.uniform(.86,1.08)), FOLIAGE)
            last=row
        if not lod: return
        for _ in range(sprays*(1 if lod==1 else 3)):
            a = rng.random()*tau
            h = rng.uniform(-.45,.87)
            d = ring(a,1)
            start = p + (d*sqrt(1-h*h)+Y*h*flat)*r*.78
            length = r*rng.uniform(.27,.53)
            for s in (-1,1):
                tip=start+ring(a+s*.37,length)+Y*length*(h-.33)
                blade(start,tip,length*.32,tint(colour,rng.uniform(.82,1.19)+.21*h),length*.19)

    def forest(lod, tropical):
        # A higher open canopy on the rainforest trees, a spreading lower
        # crown on the oaks. All dimensions include the felling pivot at y=0.
        rng = Random(774 if tropical else 245)
        height, radius = (14.3,.51) if tropical else (5.62,.32)
        bark = 0x695048 if tropical else 0x78533b
        def centre(t):
            return Y*height*t+ring(6*t,radius*t*1.04)+X*radius*.64*sin(t*6)*min(t*4,1)
        sweep([(centre(t),radius*w) for t,w in
               [(-.08,1.56),(0,1.45),(.055,1.15),(.12,.98),(.29,.86),(.47,.72),(.67,.58),(.82,.43),(1,.11)]],
              (6,13,22)[lod],bark,flute=.078)
        if lod:
            for i in range(8):
                a=i*2.4
                d=ring(a,radius)
                # Flaring plank buttresses running into the earth.
                root=centre(.19)
                toe=d*(2.5+.81*sin(i))-Y*.19
                sweep([(root,radius*.53),(d*.91+Y*radius*1.5,radius*.52),
                       (d*1.74+Y*radius*.32,radius*.36),(toe,radius*.12)],6,bark,flute=.08)
                if tropical:
                    face([root,d*.89+Y*.1,toe],0x694835,BARK)
                    face([root,toe,d*.89+Y*.1],0x815b42,BARK)
        for i in range(9 if tropical else 7):
            a=i*2.4+.12*rng.random()
            t=i/(9 if tropical else 7)
            r=(3.63 if tropical else 1.65)*(1-.55*t)
            origin=centre(.33+t*.55)
            fork=origin.lerp(centre(.56+t*.46)+ring(a,r),.52)+ring(a-.7,.21*r)
            end=centre(.55+t*.47)+ring(a,r)
            sweep([(origin,radius*.64),(fork,radius*.42),
                   (end.lerp(fork,.34)-Y*.14,radius*.27),(end,.055)],(4,7,10)[lod],bark,flute=.075)
            size=(2.51 if tropical else 1.17)*(.87+.22*rng.random())
            tone=tint(0x788e78 if tropical else 0x89857a,(.90+.18*t)*(.87 if not lod else 1.))
            foliage(end,size,.62 if tropical else .86,21+i,lod,tone,18)
            if not lod: continue
            for sign in [-1,1]:
                bud=end+ring(a+1.66*sign,size*.71)+Y*size*(.15+.31*sin(i+sign))
                sweep([(fork,.19*radius),(bud.lerp(fork,.38)-Y*.18,.12*radius),(bud,.027)],5,bark)
                foliage(bud,size*.63,.68,67+i*2+sign,lod,tone,8)
            if tropical:
                # A looping vine rooted at both ends, with alternating leaves.
                anchor = end.lerp(fork,.29)
                path=[]
                for j in range(13):
                    u=j/12
                    v=anchor.lerp(fork,u)-Y*(sin(pi*u)*(2.2+i%4*.67))+ring(a+u*5,.27*sin(pi*u))
                    path.append((v,.034))
                    if j%2 or lod==2:
                        blade(v,v+ring(a+j*2.4,.33)-Y*.36,.114,0x829453,.03)
                sweep(path,4,0x52632e)
        foliage(centre(1),2.52 if tropical else 1.18,.81,99,lod,0x9a9a82 if lod else 0x868875,24)
        if lod and not tropical:
            # Thin twigs reach below the main boughs and break up the lower edge.
            for j in range(7):
                a=j*2.4
                base=centre(.33+j*.55/7)
                twig=ring(a+.37,1.67)+Y*(2.88+.23*j)
                sweep([(base,.104),(base.lerp(twig,.64)-Y*.14,.072),(twig,.023)],5,bark)
                foliage(twig,.55,.72,531+j,lod,0x767d66,6)
        if tropical and lod:
            for i in range(9):
                a=i*2.4
                base=ring(a,.92+.43*(i%3))-Y*.12 if i<6 else centre(.18*i-.88)+ring(a,.34)
                for j in range(10):
                    u=ring(j*2.4,.48+.14*(j%5))
                    blade(base,base+u+Y*(.37+.24*cos(j)),.169,0x819c47,.37)
                stem=base+Y*.94
                rod(base,stem,.024,.016,0x51653b,BARK,4)
                for j in range(5):
                    tip=stem+ring(j*2.4,.153)+Y*(j*.072-.14)
                    rod(stem-Y*.12,tip,.059,.009,0xf5784e if j%2 else 0xffc258,2,4)

    for tropical,names,x in [(True,('canopy','rainforest','rainforest_close'),14),
                             (False,('oak_far','oak','oak_close'),70)]:
        for lod,name in enumerate(names):
            forest(lod,tropical)
            save(name,x+lod*(12 if tropical else 7))

    # Branches cradle a separate balcony at y=7. Keep its central well clear.
    sweep([(Y*h+ring(h*.53,.23),r) for h,r in
           [(-.55,1.31),(0,1.17),(1.6,.84),(3.4,.74),(5,.65),(6.75,1.13)]],
          14,0x765040,flute=.078)
    for i in range(6):
        a=i*tau/6
        d=ring(a,1)
        sweep([(d*2.35-Y*.32,.16),(d*1.22+Y*.42,.4),(Y*2.17,.48)],6,0x685141)
        end=ring(a+.17,4.35)+Y*(10.3+i%3)
        elbow=d*3.86+Y*6.53
        sweep([(Y*3.6,.52),(ring(a-.31,1.72)+Y*5.56,.46),(elbow,.37),
               (d*4.02+Y*8.6,.28),(end,.11)],8,0x695046,flute=.1)
        colour=[0x398161,0x70a950,0x4c9d81][i%3]
        foliage(end,2.38,.83,i+34,1,colour,12)
        bud=end+ring(a+1.26,1.78)+Y*.91
        sweep([(d*4.02+Y*8.6,.19),(bud,.06)],6,0x6f5842)
        foliage(bud,1.82,.73,i+33,1,colour,7)
    save('balcony_tree',95)

    # Some city trees have no dwelling. Continue their leader above the fork.
    sweep([(Y*6.37,1.08),(Y*8.6+X*.47,.88),(Y*12,.53),(Y*14,.19)],11,0x765040,flute=.14)
    foliage(Y*13.4,4.2,.72,432,1,0x549e79,33)
    for i in range(6):
        end=ring(i*2.4,2.14)+Y*13.8
        sweep([(Y*10,.42),(end,.13)],6,0x765040)
        foliage(end,2.12,.88,i*15,1,0x76b680,19)
    save('balcony_crown',104)

    # Cone-bearing, upswept secondary branches under the pine skirts.
    for i in range(15):
        a=i*2.4
        d=ring(a,1)
        h=1.38+i*.22
        scale=1-i*.035
        origin=Y*h
        end=origin+d*(1.73*scale)-Y*.14
        sweep([(origin,.076),(origin.lerp(end,.66)-Y*.18,.048),(end,.013)],5,0x674537)
        for j in range(7):
            bud=origin.lerp(end,.41+j*.086)-Y*.14
            tip=bud+ring(a+(.58 if j%2 else -.58),.41*scale)+Y*.08
            blade(bud,tip,.11*scale,0x828175,.07)
            if j==3 and i%2==0:
                rod(bud,bud-Y*.092,.025,.062,0xaf7747,BARK,6)
                rod(bud-Y*.092,bud-Y*.211,.062,.015,0x825538,BARK,6)
    save('pine_sprigs',186)

    # Wind-shaped outer forks of the savanna umbrella.
    for i in range(8):
        a=i*tau/8+.15
        end=ring(a,2.47)+Y*(4.51+.16*sin(i*3))
        joint=ring(a-.29,1.3)+Y*(3.74+.21*cos(i))
        sweep([(Y*(2.85+.22*sin(i)),.128),(joint,.082),(end,.041)],6,0x765643)
        foliage(end,.91,.44,81+i,1,0x969174,6)
    save('acacia_forks',192)

    # The silver tree. Strands follow the trunk's twist, then fork into
    # asymmetric limbs. The lower branches carry hanging moon lanterns.
    def centre(t):
        return Y*t+ring(t*.205,t*.085)+X*(1.18*sin(t*.31))
    silver=0xb3a6a4
    jade=0x287a70
    brass=0xe6b962
    sweep([(centre(h),r) for h,r in [(-1,5.1),(0,4.9),(2,4.13),(5,3.54),(8,3.16),
           (12,2.77),(15,2.63),(19,2.17),(22,1.67),(26,1.35),(30,.83),(36,.22)]],
          38,silver,flute=.135)
    for i in range(11):
        a=tau*i/11
        d=ring(a,1)
        toe=ring(a+.15,6.6+.64*sin(i*3))
        sweep([(toe-Y*.56,.33),(d*5.25+Y*.27,.87),(d*4.05+Y*1.45,1.13),
               (centre(5)+ring(a+.42,3.14),.88),(centre(9)+ring(a+.97,2.66),.65),
               (centre(15)+ring(a+1.55,2.39),.52),(centre(19)+ring(a+1.9,1.61),.18)],
              11,tint(silver,1.04+.095*sin(i)),flute=.085)
        # Bronze cambium runs along each buttress, following the same bend
        # as the bark. Split and reunite around a lozenge of moon glass.
        ridge=[(d*6.08+Y*.42,.052),(d*5.19+Y*1.59,.094),
               (centre(5)+ring(a+.42,4.06),.122),
               (centre(9)+ring(a+.97,3.32),.077),
               (centre(15)+ring(a+1.55,2.82),.026)]
        sweep(ridge,6,brass,GOLD)
        point=ridge[2][0]
        rod(point-Y*.61,point,.01,.284,0x39bbaf,GOLD,6)
        rod(point,point+Y*.74,.284,.01,0x96ffde,GLOW,6)
        for side in (-1,1):
            wing=point+ring(a+.42+side*pi*.5,.41)
            sweep([(ridge[1][0],.089),(wing,.072),(ridge[3][0],.037)],5,brass,GOLD)
        # Clusters of sword ferns and star flowers at the base.
        for j in range(3):
            base=ring(a+.17+j*.093,5.04+.63*sin(i+j))-Y*.07
            for k in range(10):
                blade(base,base+ring(k*2.4,.93)+Y*(.3+.19*(k%4)),.146,0x3e9877,.47)
            flower=base+Y*(1.17+.28*cos(i+j))
            rod(base,flower,.031,.023,0x30634e,BARK,5)
            for k in range(5):
                petal=flower+ring(k*tau/5,.31)+Y*.19
                rod(flower,petal,.097,.012,0xf5c49e if j%2 else 0xffe6d9,2,5)
            rod(flower,flower+Y*.21,.097,.061,0xffd26f,GLOW,6)
    clusters=[]
    for i in range(16):
        a=i*2.4
        high=i/16
        distance=15.1-7.5*high+1.6*sin(i*2)
        h=19+16.8*high+1.5*cos(i*2)
        base=centre(h*.54)
        elbow=base.lerp(ring(a,distance)+Y*h,.43)+ring(a-.9,2.2)
        knuckle=ring(a-.14,distance*.79)+Y*(h-3.85)
        tip=ring(a,distance)+Y*h
        sweep([(base,1.67-high*.77),(elbow,1.19-high*.43),(knuckle,.79-high*.28),
               (tip.lerp(knuckle,.42)+ring(a+.9,1),.43),(tip,.12)],12,silver,flute=.109)
        clusters.append((tip,5.45-.83*high))
        for sign in [-1,1]:
            bud=tip+ring(a+1.96*sign,4.5)+Y*(1.8*sign-.95)
            sweep([(elbow,.69),(knuckle.lerp(bud,.46)-Y*.62,.42),(bud,.1)],8,silver,flute=.09)
            clusters.append((bud,3.78))
        if i<10:
            lamp=knuckle-Y*(4.15+1.4*sin(i))
            rod(knuckle,lamp,.043,.043,brass,GOLD,5)
            for y,r,t,c,m in [(.65,.02,.34,brass,GOLD),(.24,.34,.45,0xa0f9f0,GLOW),
                              (-.17,.45,.21,0x65cecc,GLOW),(-.58,.22,.02,brass,GOLD)]:
                rod(lamp+Y*y,lamp+Y*(y-.41),r,t,c,m,7)
    save('heartwood',125,18)
    clusters.append((centre(36),6.32))
    for i,(p,r) in enumerate(clusters):
        tone=[0x398f83,0x65c6a1,0x77c8ab,0x56b49d,0x89d7aa][i%5]
        foliage(p,r*.95,.54,i+32,2,tone,23)
        # Layered shelves and smaller illuminated tips soften the silhouette.
        for j in range(7):
            a=i*2.39+j*tau/7
            bud=p+ring(a,r*.78)+Y*(r*.21*sin(3*a))
            foliage(bud,r*(.39+.08*cos(a)),.63,720+i*7+j,1,
                    tint(tone,1.05+.19*sin(3*a)),12)
        for j in range(4):
            a=i*3+j*1.57
            start=p+ring(a,r*.79)
            sweep([(start+ring(a+k*.38,.44)-Y*(k*.55),.072-.004*k) for k in range(10)],4,0x32755b)
            for k in range(5+(i+j)%6):
                q=start+ring(a+k*.38,.44)-Y*(k*.55)
                blade(q,q+ring(a+k*2.4,.79)-Y*1.18,.35,tint(tone,1.23-k*.032),.06)
                if k==4+(i+j)%6 and (i+j)%3==0:
                    rod(q,q-Y*.74,.157,.012,0xffd692,GLOW,5)
    save('moon_leaves',125,18)

    # One bay between piers. Build both faces so the city and the road
    # see the same carved arcade. Width scales to match each chord.
    def block(x,y,z,w,h,d,c,m):
        bottom=[Vector((x+u*w*.5,y-h*.5,z+v*d*.5)) for u,v in
                [(-1,-1),(-1,1),(1,1),(1,-1)]]
        top=[p+Y*h for p in bottom]
        face(top,c,m)
        face(bottom[::-1],c,m)
        for j in range(4):
            k=(j+1)%4
            face([bottom[j],bottom[k],top[k],top[j]],c,m)

    ivory=0xdedbc8
    for low,high,depth,col,m in [(-.48,.29,.80,0x939fa1,STONE),(.29,.42,.79,ivory,STONE),
                                  (.42,1.82,.64,0xbecac8,STONE),(1.82,1.92,.76,brass,GOLD),
                                  (1.92,2.13,.8,ivory,STONE),(2.13,2.22,.69,jade,ROOF)]:
        block(0,(low+high)*.5,0,4.18,high-low,depth,col,m)
    for s in [-1,1]:
        for x in [-1.06,0,1.06]:
            z=.336*s
            for sign in (-1,1):
                line=[(Vector((x+sign*u,y,z)),.063)
                      for u,y in [(.467,.39),(.467,1.06),(.37,1.36),(.21,1.55),(0,1.74)]]
                sweep(line,5,ivory,STONE)
            tip=Vector((x,1.43,z))
            foot=Vector((x,.63,z))
            for u in [-.19,.19]:
                side=Vector((x+u,1.07,z))
                mid=Vector((x,1.07,z+s*.068))
                for pts in [[foot,side,mid],[mid,side,tip]]:
                    face(pts if s*u>0 else pts[::-1],jade if u>0 else 0x45988b,GOLD)
    save('sylvan_wall',153)

    for name,height,radius,x in [('sylvan_pier',3.24,.49,157),('sylvan_tower',8.,.71,161)]:
        for a,b,r,t,c,m in [(-.52,.42,1,1,0x919fa4,STONE),(.42,.66,1,.81,ivory,STONE),
                            (.66,height-.56,.81,.72,ivory,STONE),
                            (height-.56,height-.18,.72,1.09,jade,GOLD),
                            (height-.18,height,1.09,1.1,brass,GOLD)]:
            rod(Y*a,Y*b,r*radius,t*radius,c,m,10)
        for i in range(6):
            d=ring(i*tau/6,radius)
            rod(d*.81+Y*.64,d*.73+Y*(height-.43),.036,.025,brass,GOLD,4)
        if height>4:
            for a,b,r,t,c in [(0,.33,1.19,1.4,jade),(.33,.46,1.4,1.38,brass),
                              (.46,1.3,1.38,.71,0x247569),(1.3,3.8,.71,.04,0x389487)]:
                rod(Y*(height+a),Y*(height+b),radius*r,radius*t,c,GOLD,10)
        else:
            rod(Y*height,Y*(height+.52),.47,.05,jade,GOLD,8)
        save(name,x)

    # Two ogive ribs grow from the capitals, with a high suspended keystone.
    for sign in (-1,1):
        for z,r,c,m in [(0,.49,ivory,STONE),(.45,.088,brass,GOLD),(-.45,.088,brass,GOLD)]:
            path=[]
            for j in range(17):
                t=j/16
                path.append((Vector((sign*4.4*(1-t*t),4.75+5.88*t-1.09*t*t,z)),r))
            sweep(path,10,c,m)
        for z in [-.31,.31]:
            sweep([(Vector((sign*x,y,z)),w) for x,y,w in
                   [(4.35,6.85,.21),(3.8,8.28,.192),(2.5,9.37,.155),
                    (1.16,9.99,.1),(0,10.65,.055)]],7,jade,GOLD)
    rod(Y*9.36,Y*10.51,.05,.69,0x5bc8be,GOLD,8)
    rod(Y*10.51,Y*11.87,.69,.01,0x94f8ed,GLOW,8)
    save('sylvan_arch',174)
