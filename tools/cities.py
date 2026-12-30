"""Draw four original riverfronts. Geometry uses a 1000-unit-high artboard."""
import math
import random

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

# Sky stops, skyline, stone highlight, shadow, window light, waterline
CITIES = {
    "lichun": (("242549", "995884", "ed8c97", "ffcfaa"), "#482b4d", "#bd776f", "#241f3c", "#ffe5a9", 472),
    "lixia": (("154263", "3689ac", "99c5c1", "ffe097"), "#975961", "#ecc18e", "#28465b", "#fff6c5", 488),
    "qiufen": (("293752", "a46263", "ef995b", "f5dbb5"), "#66374b", "#e79656", "#29223e", "#ffeb9c", 515),
    "lidong": (("0a1732", "173965", "225584", "c9a18a"), "#222740", "#53609c", "#101735", "#ffda8d", 480),
}


def city(season, w, h):
    colors, stone, gold, ink, lamp, shore = CITIES[season]
    rng = random.Random(904 + shore)
    noise = np.random.default_rng(shore)
    scale = h * 2 / 1000
    width = w * 1000 / h
    center = width * (.535 if w < h else .405)
    x, y = np.meshgrid(np.arange(w)/w, np.arange(h)/h)
    stops = (0, .174, .31, .51)
    rgb = np.stack([np.interp(y, stops, [int(c[i:i+2], 16) for c in colors])
                    for i in (0, 2, 4)], axis=-1)
    def texture(cols, rows):
        field = Image.fromarray(noise.normal(size=(rows, cols)).astype('f'))
        return np.asarray(field.resize((w,h), Image.Resampling.BICUBIC))

    if season == 'lidong':
        # Brass-edged fan motifs from the crown of the skyscraper.
        angle = np.arctan2((x-center/width)*w/h, .285-y)
        fan = angle * 15 / math.pi
        mask = np.clip((.316-y)*8,0,1)
        rgb += (mask*(np.cos(fan*math.pi)>0))[...,None]*[7,17,23]
        rgb += (mask*(abs((fan%1)-.50)<.012))[...,None]*[84,64,22]
    elif season == 'lixia':
        # Ochre Venetian plaster and an azure sky built from broad cloud shapes.
        cloud = texture(5,9)+texture(15,25)*.48+texture(44,89)*.13
        sunlit = np.clip((cloud+.35)*.65,0,1)*np.clip((y-.02)*4,0,.83)
        rgb += sunlit[...,None]*[98,71,42]
        rgb += texture(83,172)[...,None]*3
    elif season == 'qiufen':
        # Watercolour blooms and thin pigment-darkened boundaries.
        wash = texture(4,9)*.5+texture(13,27)*.39+texture(39,82)*.12+texture(85,173)*.045
        rgb += wash[...,None]*[19,15,21]
        rgb -= np.exp(-((wash-.42)/.079)**2)[...,None]*[9,7,8]
    else:
        for cols, rows, gain in ((7, 48, 12), (23, 128, 5), (64, 480, 2)):
            rgb += texture(cols,rows)[...,None]*gain
    sx = .78 if w > h else (.245 if season == "lidong" else .85)
    sy = .195 if w > h else .272
    dist = np.hypot((x-sx)*w/h, y-sy)
    rgb += np.exp(-dist*10)[..., None]*[95, 80, 41]
    rgb[dist < (.022 if season == "lidong" else .034)] = (255, 249, 221)
    image = Image.fromarray(np.clip(rgb,0,255).astype('uint8')).resize((2*w,2*h))
    draw = ImageDraw.Draw(image, 'RGBA')

    def line(points, color, weight=1):
        draw.line([(a*scale, b*scale) for a,b in points], color, max(1, round(weight*scale)))

    def box(a,b,c,d,color):
        draw.rectangle((a*scale,b*scale,c*scale,d*scale), color)

    def polygon(points, color):
        draw.polygon([(a*scale, b*scale) for a,b in points], color)

    def disc(a,b,r,color):
        draw.ellipse(((a-r)*scale,(b-r)*scale,(a+r)*scale,(b+r)*scale),color)

    def block(cx,top,half,bottom,color):
        box(cx-half,top,cx+half,bottom,color)

    if season == 'lixia':
        for a,b,r in ((center-48,92,11),(center-69,75,7),(center+85,141,10),
                      (center+106,128,7),(center+65,114,6)):
            line([(a-r,b-4),(a-r*.4,b-3),(a,b),(a+r*.42,b-5),(a+r,b-7)],'#ffe9bb',1.5)
    for _ in range(int(width*(.45 if season in ('lichun','lidong') else .055))):
        disc(rng.uniform(0,width),rng.uniform(0,168),rng.uniform(.22,.86),'#fff6df9e')

    # Atmospheric perspective, stepped rooftops and scattered window lights.
    for layer, fill in enumerate((stone+'68',stone+'bd',stone)):
        a = -10
        while a < width:
            span = rng.uniform(13, 39)
            height = rng.uniform(45, 140) + (2-layer)*29
            if season == "lidong":
                height *= rng.uniform(1.1, 2.05)
            elif season == "lixia":
                height *= .73
            b = max(165, shore-height)
            box(a,b,a+span,shore,fill)
            if season == "lidong":
                box(a+3,b-9,a+span-3,b,fill)
                line([(a+5,b),(a+5,b-23)],fill,.8)
            else:
                polygon([(a-1,b),(a+5,b-9),(a+span-3,b-9),(a+span+1,b)],fill)
                box(a+5,b-13,a+8,b,fill)
            if layer > 0:
                box(a,b,a+span*.22,shore,ink+'52')
                for row in range(int(b+4),shore,7):
                    for col in range(int(a+3),int(a+span-2),5):
                        if rng.random() < .39:
                            box(col,row,col+1.6,row+3,rng.choice((lamp+'b9',gold+'99',ink+'77')))
            a += span+.4

    c = center
    if season == "lichun":
        # Eiffel Tower. Two tapering lattice legs joined by a parabolic arch.
        def half(t):
            return 3 + 78*t**2.95 + 6*t
        for sign in (-1,1):
            def leg(t, inside=0):
                return (c+sign*(half(t)-inside*(3+18*t*t)), 74+t*312)
            for i in range(38):
                a,b = i/38,(i+1)/38
                polygon([leg(a),leg(b),leg(b,1),leg(a,1)],stone+'cc')
                for j in (0,1):
                    line([leg(a,j),leg(b,j)],ink,1.7+2*a)
                    line([leg(a,j),leg(b,1-j)],gold,.94)
                disc(*leg(a),.85,lamp)
            line([(c,74),(c,45)],ink,2)
        for r in (0,5):
            line([(c+j,322+r+53*(j/68)**2) for j in range(-68,69)],ink,3)
        for b,half_width in ((75,8),(230,21),(310,50)):
            block(c,b,half_width,b+9,ink)
            block(c,b+2,half_width,b+3,lamp)
            for j in range(-half_width+1,half_width,4):
                disc(c+j,b+6,.73,lamp)
        disc(c,45,1.6,lamp)
    elif season == "qiufen":
        # Westminster clock, gilt belfry, spires and the riverside facade.
        block(c,145,32,shore,ink)
        block(c,145,26,shore,stone)
        for j in range(-27,30,6):
            line([(c+j,199),(c+j,shore)],gold,1.7)
        polygon([(c-36,136),(c-17,95),(c,35),(c+17,95),(c+36,136)],ink)
        polygon([(c,35),(c+17,95),(c+36,136),(c+18,136)],gold)
        for b,r in ((96,19),(116,28),(133,39),(192,37),(204,35),(276,35)):
            block(c,b,r,b+5,ink)
            block(c,b,r,b+1.4,lamp)
        for j in (-32,32):
            polygon([(c+j-4,136),(c+j,104),(c+j+4,136)],ink)
            line([(c+j,134),(c+j,395)],gold,2)
        for j in range(-21,22,5):
            box(c+j,120,c+j+2,131,lamp)
        for r,fill in ((27,ink),(24,gold),(22,lamp)):
            disc(c,165,r,fill)
        for i in range(12):
            theta = i*math.pi/6
            line([(c+math.cos(theta)*r,165+math.sin(theta)*r) for r in (17,21)],ink,1.4)
        # Hands are animated in the calendar using the device clock.
        disc(c,165,2,ink)
        for j in range(-8,9):
            p = c+j*65
            block(p,343,32,shore,stone)
            for a in range(-30,31,6):
                box(p+a,351,p+a+2,418,lamp+'b5')
            block(p,311,6,shore,ink)
            polygon([(p-8,312),(p,277),(p+8,312)],ink)
            for a in (-22,-16,16,22):
                line([(p+a,328),(p+a,344)],ink,1)
    elif season == "lixia":
        # Venice: San Marco campanile, copper cupolas and arcaded palazzi.
        block(c,146,24,shore,stone)
        block(c,146,10,shore,gold)
        for j in range(-20,22,8):
            line([(c+j,192),(c+j,410)],ink+'87',2)
        # Warm terracotta piers and a thin band of gilded tracery.
        for offset in (-21,-13,-5,3,11,19):
            line([(c+offset,187),(c+offset,346)],'#ffc27b',1.8)
        polygon([(c-26,121),(c,46),(c+26,121)],'#15465b')
        polygon([(c,46),(c+26,121),(c+4,121)],'#4e998a')
        block(c,118,26,187,'#ffe4af')
        for j in range(-20,21,10):
            disc(c+j,143,3.4,ink)
            block(c+j,143,3.4,166,ink)
        for b in (117,130,168,185):
            block(c,b,29,b+4,ink)
        line([(c,46),(c,35)],lamp,2)
        disc(c,38,3.2,lamp)
        for j,r in ((-158,37),(-90,51),(155,41),(88,62)):
            a,b = c+j,337-r
            disc(a,b,r,'#295768')
            for f in (-.8,-.44,0,.44,.8):
                line([(a+r*f*math.sin(t),b-r*math.cos(t)) for t in np.linspace(0,1.57,30)],'#8eb0a0',1.3)
            block(a,b-r-12,4,b-r+5,ink)
            line([(a,b-r-18),(a,b-r)],ink,1.5)
            block(a,b,r,shore,gold)
            for k in range(-r+5,r,8):
                block(a+k,b+6,1.6,shore,stone)
        box(0,341,width,shore,'#91524c')
        for j in range(0,int(width)+30,24):
            polygon([(j-10,343),(j,333),(j+10,343)],'#f6d29e')
            disc(j,350,4,'#ffc493')
        box(0,358,width,shore,'#edaf81')
        for j in range(0,int(width),14):
            polygon([(j,362),(j+6,357),(j+12,362),(j+6,368)],'#974c42')
        for j in range(0,int(width)+10,12):
            for b in (377,407,436):
                disc(j,b,4,ink)
                block(j,b,4,b+16,ink)
                block(j+6,b-2,1.5,b+16,'#ffe6b6')
        for b in (395,425):
            box(0,b,width,b+4,'#a36152')
            box(0,b,width,b+.8,lamp)
    else:
        # Midtown Manhattan: stepped Art Deco crown with a glowing mast.
        for b,r in ((329,72),(285,55),(198,43),(157,34),(126,25),(112,18),(103,10)):
            block(c,b,r,shore,ink)
            for j in range(-r+2,r,4):
                line([(c+j,b+2),(c+j,shore)],gold,1)
                for row in range(b+3,shore,6):
                    if rng.random()<.44:
                        block(c+j,row,.72,row+2,lamp)
            block(c,b,r,b+1.2,'#f4ba66')
            for sign in (-1,1):
                line([(c+sign*r,b),(c+sign*r,shore-32)],'#fcc374aa',1.3)
                line([(c+sign*(r-3),b+2),(c+sign*(r-3),shore-50)],'#a16a3e99',1.1)
        for b,r,color in ((94,9,'#fcaa6c'),(82,6,'#fff2ca'),(67,3,'#94a4ff'),(44,1,lamp)):
            block(c,b,r,104,color)
        disc(c,43,1.9,'#ff856c')
        # Suspension bridge with individually hung cables.
        for p in (c-166,c+166):
            block(p,266,16,shore,ink)
            for j in (-6,6):
                block(p+j,285,4,369,gold)
                disc(p+j,284,4,gold)
            for j in range(-13,14,5):
                disc(p+j,265,1.4,lamp)
        for i in range(-3,4):
            def cable(j):
                return c+i*332+j,266+125*(1-(j/166)**2)
            line([cable(j) for j in range(-166,167)],ink,2.4)
            for j in range(-166,167,7):
                a,b = cable(j)
                line([(a,b),(a,409)],ink,1)
                disc(a,b,.88,lamp)

    # A foreground bridge and lamps cast elongated reflections.
    base = shore-(64 if season != "lixia" else 28)
    box(0,base,width,base+13,ink)
    for j in range(0,int(width)+120,116):
        if season not in ("lidong","lixia"):
            line([(j+a,base+15+49*(a/58)**2) for a in range(-58,59)],ink,8)
        for a in range(j,j+116,29):
            line([(a,base),(a,base-12)],ink,1.5)
            disc(a,base-13,1.9,lamp)
    box(0,shore-8,width,shore,ink)
    image = image.resize((w,h),Image.Resampling.LANCZOS)
    rgb = np.asarray(image,dtype='f')
    blur = np.asarray(image.filter(ImageFilter.GaussianBlur(6)),dtype='f')
    return rgb*.93+blur*.07, sx, shore/1000


def impression(image, shore):
    """Build broken colour with short impasto marks and long river strokes."""
    rng = random.Random(874)
    w,h = image.size
    source = image.load()
    canvas = image.copy()
    draw = ImageDraw.Draw(canvas,'RGBA')
    for i in range(w*h//14):
        x,y = rng.randrange(w),rng.randrange(h)
        water = y > h*shore
        r = rng.uniform(2,12 if water else 9)
        angle = rng.uniform(-.17,.17) if water else math.sin(9*x/w+4*y/h)*.38+rng.uniform(-.32,.32)
        a,b = r*math.cos(angle),r*math.sin(angle)
        px = min(w-1,max(0, x+rng.randint(-4,4)))
        py = min(h-1,max(0, y+rng.randint(-5,5)))
        tone = source[px,py]
        warmth = rng.uniform(-29,31)
        value = rng.uniform(-19,28)
        channels = (warmth+value,value,value-warmth*.7)
        color = tuple(round(max(0,min(255,v+inc))) for v,inc in zip(tone,channels))
        alpha = rng.randrange(39,117)
        draw.line([(x-a,y-b),(x+a,y+b)], color+(alpha,),rng.randrange(2,6))
        if i%5 == 0:
            draw.line([(x-a,y-b-1),(x,y-1)], color+(158,),1)
    return canvas


def watercolor(rgb, rng, w, h):
    """Soften the Thames skyline and let the ink bleed along paper fibres."""
    def grain(columns,rows):
        return np.asarray(Image.fromarray(rng.normal(size=(rows,columns)).astype('f'))
                          .resize((w,h), Image.Resampling.BICUBIC))
    im = Image.fromarray(np.clip(rgb,0,255).astype('uint8'))
    diffuse = np.asarray(im.filter(ImageFilter.GaussianBlur(3.8)))
    y,x = np.indices((h,w))
    dx = 1.14*grain(w//6,h//6)+.59*grain(w//2,h//2)
    dy = .95*grain(w//7,h//7)
    ink = rgb[np.clip((y+dy).round().astype(int),0,h-1),np.clip((x+dx).round().astype(int),0,w-1)]
    bloom = grain(12,20)*.5+grain(43,58)*.2
    weight = (.28+np.clip(bloom,-.12,.3))[...,None]
    paper = (grain(w,h)*3.2+grain(w//3,h//3)*3+bloom*13)[...,None]
    return ink*(1-weight)+diffuse*weight+paper


def paint_city(name, w, h, season):
    rng = np.random.default_rng(44)
    rgb, sx, shore = city(season,w,h)
    y, x = np.meshgrid(np.arange(h)/h,np.arange(w)/w,indexing='ij')
    off = np.maximum(0,y-shore)
    def noise(cols,rows):
        field = Image.fromarray(rng.normal(size=(rows,cols)).astype('f'))
        return np.asarray(field.resize((w,h),Image.Resampling.BICUBIC))
    wave = noise(6,430)+noise(17,920)*.5+noise(78,1080)*.25
    water = rgb[np.clip(((shore-off*.82+.009*wave)*h).astype(int),0,h-1),
                np.clip(((x+.014*wave)*w).astype(int),0,w-1)]
    depth = np.clip(.26+off*1.17,0,.87)[...,None]
    water = water*(1-depth)+np.array([11,33,63])*depth
    water += wave[...,None]*[5,13,18]
    glint = np.exp(-((x-sx+.038*wave)/(.04+off*.18))**2)*np.exp(-off*4)
    water += (glint*np.clip(wave+.32,0,1))[...,None]*[255,193,117]
    rgb = np.where((off>0)[...,None],water,rgb)
    if season == "qiufen":
        rgb = watercolor(rgb,rng,w,h)
    elif season == "lixia":
        # Woven canvas and an amber glaze over the sunlit stone.
        rgb += rng.normal(0,3.1,(h,w,1)) + (noise(80,113)*3.8)[...,None]
        rgb += (np.sin(x*math.pi*w*.73) * np.cos(y*math.pi*h*.84))[...,None]*3.4
    else:
        rgb += rng.normal(0,1.1,(h,w,1))
    image = Image.fromarray(np.clip(rgb,0,255).astype('uint8'))
    if season == 'lichun':
        image = impression(image, shore)
    image.save('ui/'+name+'.jpg',quality=85,optimize=True)
    # Suppress fine colonnades and tiny window highlights behind the date grid.
    blur = 4.5 if season in ("lixia","qiufen") else 3.0
    image.resize((w//3,h//3)).filter(ImageFilter.GaussianBlur(blur)).save('ui/'+name+'-soft.jpg',quality=94)
