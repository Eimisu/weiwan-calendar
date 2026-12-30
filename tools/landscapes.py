"""Original seasonal artwork. All coordinates use a 1000-unit high plate."""
import math
import random

import numpy as np
from PIL import Image, ImageDraw


class Plate:
    """Draw above the fold in both orientations and supersample fine linework."""

    def __init__(self, width, height, stops, seed):
        self.size = width, height
        self.s = height * 2 / 1000
        self.w = width * 1000 / height
        self.wide = width > height
        self.rand = random.Random(seed)
        self.noise = np.random.default_rng(seed)
        y = np.arange(2 * height) / (2 * height)
        heights, colors = zip(*stops)
        rgb = np.array([list(bytes.fromhex(c)) for c in colors])
        sky = np.column_stack([np.interp(y, heights, c) for c in rgb.T])
        self.image = Image.fromarray(sky.astype('uint8')[:, None, :]).resize((2*width, 2*height))
        self.brush = ImageDraw.Draw(self.image, 'RGBA')

    def stroke(self, points, color, weight=1):
        self.brush.line([(x*self.s, y*self.s) for x, y in points], color,
                        max(1, round(weight*self.s)), joint='curve')

    def shape(self, points, fill, ink=None, width=1):
        self.brush.polygon([(x*self.s, y*self.s) for x, y in points], fill)
        if ink:
            self.stroke([*points, points[0]], ink, width)

    def oval(self, x, y, rx, ry, fill):
        self.brush.ellipse(((x-rx)*self.s, (y-ry)*self.s, (x+rx)*self.s, (y+ry)*self.s), fill)

    def bird(self, x, y, r, color):
        self.stroke([(x-r, y-.34*r), (x-.55*r, y-.30*r), (x, y), (x+.29*r, y-.41*r),
                     (x+.9*r, y-.58*r)], color, max(.8, .12*r))

    def finish(self, grain):
        im = self.image.resize(self.size, Image.Resampling.LANCZOS)
        rgb = np.array(im, dtype='f')
        w, h = self.size
        for cols, rows, intensity in ((w, h, 1), (w//3, h//7, .56), (26, 52, .43)):
            field = self.noise.normal(size=(rows, cols)).astype('f')
            texture = np.array(Image.fromarray(field).resize((w, h), Image.Resampling.BICUBIC))
            rgb += texture[:, :, None] * grain * intensity
        return Image.fromarray(np.clip(rgb, 0, 255).astype('uint8'))


def fuji(width, height):
    """Woodblock winter. Bokashi sky, unprinted snow and indigo key lines."""
    p = Plate(width, height, [
        (0, '112141'), (.066, '1b4262'), (.159, '477996'), (.24, '9ab6b3'),
        (.34, 'edd3ad'), (.56, 'f8e8ce'), (.62, '83b0be'), (1, '12426b')], 1222)
    w, rng = p.w, p.rand
    peak = w * (.38 if p.wide else .52)
    sun = peak + (113 if p.wide else -47)
    ink, snow = '#173652', '#f9eed5'
    p.oval(sun, 110, 30, 30, '#fb9672')
    # Narrow lengths of uninked paper between fading sky bands.
    for cx, cy, span in ((.23, 117, 148), (.67, 156, 133), (.85, 94, 106), (.08, 204, 127)):
        for j in range(6):
            x, y = cx*w + rng.uniform(-30, 30), cy + rng.uniform(-6, 6)
            p.oval(x, y, span*rng.uniform(.18, .58), rng.uniform(.3, 1.65), '#fce6ca68')

    def face(points):
        return [(peak+a, b+(0 if p.wide else 15)) for a,b in points]

    mountain = face([(-510,367),(-267,284),(-148,226),(-82,187),(-25,142),(-15,142),
                     (-7,139),(7,141),(15,138),(23,142),(63,177),(147,234),(260,284),(532,381)])
    p.shape(mountain, '#386089', ink, 1.7)
    p.shape(face([(-22,143),(0,141),(16,139),(23,142),(63,177),(147,234),(260,284),
                  (458,356),(82,296),(13,205)]), '#305278')
    p.shape(mountain[2:12] + face([(109,214),(80,200),(86,211),(39,177),(55,201),(33,181),
            (19,174),(28,201),(9,177),(8,194),(-4,170),(-30,208),(-25,188),(-43,201),
            (-33,180),(-86,217),(-73,199),(-101,214)]), snow)
    # Fractured veins on the snow cap radiate from an uneven crater rim.
    for i in range(54):
        x = rng.uniform(-27,25)
        y = rng.uniform(147,159)
        dx = x*rng.uniform(.25,1.25)
        p.stroke(face([(x,y), (x+dx*.45,y+8), (x+dx*.72,y+12), (x+dx,y+18)]),
                 '#33628d88', rng.uniform(.35,1))
    for side in (-1,1):
        for j in range(37):
            x = side*rng.uniform(5,76)
            y = 201 + abs(x)*.5 + rng.uniform(-11,13)
            p.stroke(face([(x,y),(x*1.4,y+30),(x*2.4,y+68)]), '#b5dae051', .84)
    p.stroke(mountain, ink, 1.55)
    for i, fill in enumerate(('#7496ac','#527a92','#255574','#183e5d')):
        ridge = [(x, 315+i*53+36*math.sin(x/72+i*1.3)+6*math.sin(x/13+i)+rng.uniform(-2,2))
                 for x in range(-2, int(w)+5, 3)]
        p.shape(ridge+[(w,590),(0,590)], fill)
        p.stroke(ridge, '#f5ead3ad', 2)
        for x, y in ridge[::2]:
            h = rng.uniform(3,10+i*4)
            p.shape([(x-h*.23,y+3),(x,y-h),(x+h*.23,y+3)], fill)
    # Low white roofs along the far bank.
    p.shape([(0,571),(w,571),(w,607),(0,590)], '#d9e8e2')
    p.stroke([(0,590),(w,607)], ink, 2)
    for a in range(-15, int(w)+20, 29):
        if math.cos(a/48) > .56:
            continue
        y = rng.uniform(553,570)
        p.shape([(a,y),(a+26,y),(a+26,y+19),(a,y+19)], '#754735', ink)
        p.shape([(a-7,y+2),(a+3,y-12),(a+25,y-12),(a+33,y+2)], snow, ink, 1.6)
        for j in (3,11,19):
            p.stroke([(a+j,y+5),(a+j,y+14)], '#ffc47a', 4)
    tower = .76*w
    p.stroke([(tower,568),(tower,389)], ink, 2.8)
    for level in range(4):
        y = 572-34*level
        r = (36-level*4)
        p.shape([(tower-r,y),(tower-r,y-28),(tower+r,y-28),(tower+r,y)], '#ab4932', ink)
        for j in range(-r+5,r,10):
            p.stroke([(tower+j,y-19),(tower+j,y-5)], '#ffd289', 5)
        roof = [(tower+t*r*1.56,y-24-23*(1-abs(t))**1.8-8*t**8) for t in np.linspace(-1,1,45)]
        p.stroke(roof, ink, 10)
        p.stroke([(a,b-4) for a,b in roof],snow,4)
    for i in range(183):
        x, y = rng.uniform(0,w), rng.uniform(606,1000)
        p.stroke([(x,y),(x+rng.uniform(6,68),y)], rng.choice(('#193b6077','#d9ece19d')), rng.uniform(.4,1.5))

    # Snow banks frame a tapering, gently curving channel.
    for side in (-1,1):
        def bank(y):
            return w*(.50+.14*math.sin(y/66)) + side*(.065*w+(y-600)*.26)
        points = [(bank(y),y) for y in range(600,1008,3)]
        edge = w if side > 0 else 0
        p.shape([(edge,585),*points,(edge,1005)], '#e4ece1', ink, 2)
        for i in range(4):
            start = 630+i*96+rng.uniform(-14,10)
            bend = rng.uniform(-35,35)
            shade = [(edge+(bank(start)-edge)*t, start+bend*(1-t)-24*math.sin(t*3.14)) for t in np.linspace(0,1,52)]
            p.shape([*shade, (bank(start+16),start+16),
                     *((x,y+16+8*math.cos(x/46)) for x,y in reversed(shade))], '#a0c3d0')
            p.stroke(shade, snow, 4.5)
    # Vermilion footbridge, with a curved balustrade and snow on the rail.
    mid = w*(.50+.14*math.sin(690/66))
    span = .15*w+39
    def arch(d):
        return [(mid+t*span, 667+48*t*t+d) for t in np.linspace(-1,1,85)]
    p.stroke(arch(3), ink, 12)
    p.stroke(arch(0), '#b34132', 7)
    for j,(a,b) in enumerate(arch(0)[::6]):
        p.stroke([(a,b),(a,b-20)], ink, 3.9)
        p.stroke([(a,b),(a,b-20)], '#ca5336', 2.1)
        p.oval(a,b-20,2.5,1.9,snow)
    p.stroke(arch(-16), ink, 5)
    p.stroke(arch(-16), '#ce5035', 3.1)
    p.stroke(arch(-19), snow, 2.8)
    # Snow-laden black pine boughs. Build sprays around crooked branches.
    for side, start, scale in ((1, 320, 1), (-1, 412, .7), (-1, 875, 1.16), (1, 985, .76)):
        origin = w if side == 1 else 0
        def pine(x,y):
            return origin-side*x*scale, start+y*scale
        p.stroke([pine(-10,100),pine(10,47),pine(22,7),pine(57,-39)], ink, 16*scale)
        for j in range(6):
            end = 46+rng.random()*63
            y = j*23-88
            p.stroke([pine(7,35),pine(31,y+15),pine(end*.85,y+6),pine(end,y-6)], ink, 4*scale)
            for k in range(10):
                x = end + rng.uniform(-35,12)
                c = y + (end-x)*.22 + rng.uniform(-6,8)
                a,b = pine(x,c)
                for tone, offset, size in ((ink,1,19),('#316060',-2,16),(snow,-7,15)):
                    for m in range(6):
                        u = rng.uniform(-.66,.66)
                        p.oval(a+u*size*scale,b+(offset+u*u*4)*scale,
                               size*rng.uniform(.25,.61)*scale,rng.uniform(3,6)*scale,tone)
    for i in range(285):
        r = rng.uniform(.3,1.65)
        p.oval(rng.uniform(0,w),rng.uniform(0,660),r,r,'#fffcdbb9')
    return p.finish(3.6)


def guilin(width, height):
    """Blue-and-green mountains. Mineral washes, gold contours and river mist."""
    p = Plate(width, height, [
        (0,'0c3342'),(.091,'215b65'),(.18,'7aa99d'),(.29,'f4dbac'),
        (.45,'bad4b3'),(.63,'efd6a7'),(.73,'78afa3'),(1,'0b3c51')], 321)
    w, rng = p.w, p.rand
    sun = w * (.395 if p.wide else .54)
    gold = '#f2d59e'
    # Restrained gold cloud strands on a silk-green sky.
    for j in range(13):
        a, b = rng.uniform(-180, w), rng.uniform(4,205)
        for i in range(rng.randint(2,6)):
            line = [(a+x,b+i*3+11*math.sin(x/88)) for x in range(0,rng.randint(100,300),4)]
            p.stroke(line, '#f1d59844', rng.uniform(.38,1.15))
    p.oval(sun,138,29,29,'#ffa673')
    p.oval(sun,137,27,27,'#ef9064')
    p.stroke([(sun-25,125),(sun-17,116),(sun-5,110)], '#ffcc82',1.8)
    for i in range(5):
        p.bird(sun-93+i*22, 113+3.7*abs(i-3)+rng.uniform(-4,5),rng.uniform(5,10), '#f6e9c4')

    def peak(cx, base, top, radius, outline, dark, light):
        # An asymmetric eroded dome, widening to a foot at the water's edge.
        lean = rng.uniform(-.37,.37)
        def wall(side):
            result = []
            phase = rng.uniform(0,6)
            for y in np.linspace(0,1,118):
                distance = (.045+.56*(1-(1-y)**5)**.60+.54*y**5
                            +.059*math.sin(y*13+phase)+.021*math.cos(y*34+phase))
                x = cx + radius*(side*distance+lean*y) + rng.uniform(-1.6,1.6)
                result.append((x,top+y*(base-top)))
            return result
        left,right = wall(-1),wall(1)
        ridge = left[::-1] + right
        p.shape(ridge, dark)
        # Streak the pigment down the face in long, uneven ribbons.
        for col in range(30):
            fraction = rng.uniform(.02,.93)
            line = []
            for i in range(rng.randint(0,45),rng.randint(60,117),2):
                x,y = left[i]
                x += (right[i][0]-x)*(fraction+.045*math.cos(i/23)) + rng.uniform(-1,1)
                line.append((x,y))
            p.stroke(line,light+rng.choice(('22','4a','19','50')),rng.uniform(.7,3.1))
        p.shape(left+[(cx+radius*lean,base),(cx-4,top+(base-top)*.44),(cx-1,top)],light+'4f')
        p.stroke(ridge,outline,1.2)
        for x,y in ridge[82:155:2]:
            if rng.random() < .6:
                p.oval(x,y-2,rng.uniform(1.5,4.1),rng.uniform(1.3,3.3),dark)
                p.stroke([(x-1,y-4),(x+1.5,y-3.2)],gold+'ce',.7)

    def mist(y, paper):
        # Let the paper show through at the foot of each range.
        rows = np.linspace(0, 1000, 2*height)
        fog = np.clip((rows - y + 122)/125,0,1)
        fog = fog*fog*(3-2*fog)
        mask = Image.fromarray((fog*255).astype('uint8')[:,None]).resize(p.image.size)
        p.image.paste(paper, (0,0), mask)
        for _ in range(12):
            x,b = rng.uniform(0,w), y-rng.uniform(5,89)
            p.oval(x,b,rng.uniform(24,111),rng.uniform(.8,3.3),'#f4e4bc75')

    for j,(color, bright, base) in enumerate((
            ('#709f92','#cdd699',357),('#32877e','#b7df9d',466),
            ('#176977','#6cdcac',566),('#115076','#43a298',653))):
        paper = p.image.copy()
        step = 68+j*20
        for x in range(-10,int(w)+step,step):
            distance = abs(x-sun)
            if j >= 1 and distance < (48+21*j):
                continue
            top = rng.uniform(156,256) + j*51
            if distance < 70:
                top += 60
            peak(x,base+21,top,rng.uniform(.66,1.1)*step,gold+'af',color,bright)
        mist(base,paper)
    # A few unbroken strokes of light across the distant water.
    for i in range(24):
        x,y = rng.uniform(0,w),rng.uniform(647,708)
        p.oval(x,y,rng.uniform(20,89),rng.uniform(.4,2),'#fff0cdb7')
    # Closer, deeper blue promontories framing the gold river.
    paper = p.image.copy()
    for cx,top,rad in ((-.03*w,270,118),(.09*w,406,83),(.96*w,214,109),(1.04*w,371,139)):
        peak(cx,704,top,rad,gold,'#0c4860','#4bc39d')
    mist(700,paper)
    for i in range(870):
        x,y = rng.uniform(0,w),rng.uniform(661,1000)
        if abs(x-sun+rng.uniform(-37,37)) < 9+(y-660)*.16:
            c = rng.choice(('#f4d081b3','#ffdf9a9a'))
        else:
            c = rng.choice(('#71cdb485','#89c7ae5e','#123f5679'))
        p.stroke([(x,y),(x+rng.uniform(4,42),y+rng.uniform(-1.3,1.3))],c,rng.uniform(.4,1.75))
    # A bamboo raft and the fisherman's pole are visible between the panes.
    for a,b,k in ((sun-16,690,.96),(.75*w,762,.5),(.36*w,957,.88)):
        def raft(points):
            return [(a+k*x,b+k*y) for x,y in points]
        p.shape(raft([(-41,-6),(39,-5),(31,0),(-31,0)]),'#173746',gold,.85)
        p.oval(a-11*k,b-7*k,12*k,7*k,'#be7c4d')
        p.stroke(raft([(17,-5),(15,-15),(13,-22)]),'#163a44',4*k)
        p.shape(raft([(6,-20),(13,-25),(20,-21)]),'#f7d88b')
        p.stroke(raft([(28,-32),(8,7)]),'#433f32',1.35*k)
        p.stroke(raft([(-21,4),(26,4)]),'#efd19d',1.4)
    return p.finish(4)


def alps(width, height):
    """Swiss travel poster. Flat lithographic planes and crisp banks of stars."""
    p = Plate(width,height,[
        (0,'080f31'),(.17,'26346e'),(.33,'7963a1'),(.57,'ffa080'),
        (.65,'8890bd'),(.71,'375481'),(1,'101739')],621)
    w,rng = p.w,p.rand
    center = w*(.414 if p.wide else .485)
    for i in range(430):
        x,y = rng.uniform(0,w),rng.uniform(0,306)
        r = rng.uniform(.33,1.1)
        p.oval(x,y,r,r,'#ffeede9c')
    moon = center + (56 if p.wide else 7)
    p.oval(moon,83,26,26,'#fff1d0')
    p.oval(moon+10,75,25,25,'#182455')
    for x in (center-85,center+121,center-46):
        y = rng.uniform(26,127)
        p.shape([(x-5,y),(x-1,y-1),(x,y-7),(x+1,y-1),(x+5,y),(x+1,y+1),(x,y+7),(x-1,y+1)],'#fef5ca')

    def massif(x,y,size,rock,rim,shade,light):
        def face(points,fill):
            p.shape([(x+a*size,y+b*size) for a,b in points],fill)
        face([(-280,310),(-112,151),(-80,100),(-55,93),(-35,51),(-24,48),(0,0),
              (26,79),(69,137),(95,143),(160,231),(269,301)],rock)
        face([(0,0),(26,79),(69,137),(95,143),(160,231),(269,301),(60,249),
              (39,160),(6,117),(17,103)],shade)
        face([(0,0),(-24,48),(-35,51),(-55,93),(-80,100),(-112,151),(-158,194),
              (-87,149),(-38,86),(-57,131),(-32,103),(-16,74),(-6,97),(0,81),(-7,39)],light)
        face([(0,0),(-5,47),(-28,62),(-20,49)],rim)
        face([(0,0),(17,60),(9,52),(15,87),(4,64)],light)
        face([(-13,100),(-42,157),(-99,220),(-77,170),(-99,177),(-63,144),(-56,151)],rim)
        face([(17,100),(64,174),(115,222),(65,148),(46,135)],rock)

    lake = p.image.crop((0,round(671*p.s),width*2,height*2))
    for x in range(-130,int(w)+200,204):
        massif(x,rng.uniform(208,296),rng.uniform(.7,1.25),'#6a6496','#d2aad3','#524d82','#f3c7b9')
    massif(center,128,1.43,'#4758a1','#a9caf5','#253978','#fde1c7')
    for x in (center-234,center+285):
        massif(x,256,1.38,'#35478c','#9dadf6','#192f62','#bddefb')
    for j,col in enumerate(('#3b5286','#213663','#132855')):
        base = 484+j*72
        pts = [(a,base+42*math.sin(a/123+j*2.6)+rng.uniform(-13,13)) for a in range(-30,int(w)+60,41)]
        p.shape(pts+[(w,671),(0,671)],col)
        for a,y in pts[::3]:
            p.shape([(a,y),(a-98,y+114),(a-74,y+51)],'#162e6055')
    p.image.paste(lake, (0, round(671*p.s)))
    for i in range(274):
        x,y = rng.uniform(0,w),rng.uniform(670,1000)
        color = '#efbcae9a' if abs(x-moon+rng.uniform(-34,34))<53 else '#8cace568'
        p.stroke([(x,y),(x+rng.uniform(5,81),y)],color,rng.uniform(.42,2.34))
    # Dark firs and islets in the foreground.
    for side, base in ((1,718),(-1,832),(1,1001)):
        length = w*rng.uniform(.27,.49)
        x0 = 0 if side==1 else w
        for i in range(53):
            t=rng.random()
            x=x0+side*t*length
            h=(1-t)*rng.uniform(52,208)+13
            p.shape([(x-h*.12,base),(x,base-h),(x+h*.04,base-h*.61),(x+h*.015,base-h*.68),
                     (x+h*.13,base)],'#0a1d3c')
        p.oval(x0,base,length*1.09,14,'#0a1d3c')
    return p.finish(2.7)
