"""Rebuild the embedded wallpapers and matching low-resolution refraction maps."""
from pathlib import Path
from PIL import Image, ImageFilter
import numpy as np

if __package__:
    from .cities import CITIES, paint_city
    from .landscapes import alps, fuji, guilin
else:
    from cities import CITIES, paint_city
    from landscapes import alps, fuji, guilin


def paint(name,w,h):
    """Preserve the original sunlit ridges for the start of autumn."""
    rng=np.random.default_rng(20261215)
    y,x=np.mgrid[:h,:w].astype(np.float32)
    y/=h;x/=w
    def glow(cx,cy,rx,ry):
        return np.exp(-((x-cx)/rx)**2-((y-cy)/ry)**2)
    def color(s):
        return np.array(list(bytes.fromhex(s)),dtype=np.float32)
    def mix(c,a):
        nonlocal rgb
        rgb+=(color(c)-rgb)*np.clip(a,0,1)[:,:,None]
    def add(c,a):
        nonlocal rgb
        rgb+=color(c)*a[:,:,None]
    def noise(a,b):
        return np.asarray(Image.fromarray(rng.normal(size=(b,a)).astype('f')).resize((w,h),Image.Resampling.BICUBIC))
    rgb=x[:,:,None]*color('000000')+color('111f41')
    mix('274875',glow(.2,.27,.9,.46))
    mix('4baaad',glow(-.1,.38,.6,.22))
    mix('937aab',glow(1,.3,.75,.32))
    mix('ef9888',glow(.9,.52,.8,.31))
    mix('ffd2a1',glow(.76,.59,.56,.11))
    n=noise(8,9)*.45+noise(14,22)*.26+noise(25,45)*.16+noise(55,80)*.08+noise(125,140)*.05
    # Transparent veils of light, crossing the far peaks.
    for k,(line,c,side,thick,amp) in enumerate([
        (.025+.31*(x-.17)**2+.07*x,'31979e',1,.13,.48),
        (.045+.46*(x-.1)**2+.04*x,'62e6d4',1,.06,.50),
        (.106+.39*(x-.04)**2+.02*x,'88faff',1,.09,.30),
        (.095+.37*(x-1.16)**2,'ffb99c',1,.106,.73),
        (.16+.45*(x-1.1)**2,'ffc88d',-1,.072,.55),
        (.19+.49*(x-1.02)**2,'ffa183',-1,.040,.65)]):
        d=(y-line)*side
        a=np.exp(-np.abs(d)/thick)*np.clip(d/.008+.7,0,1)
        power=amp*.76*(x**1.8 if k>2 else np.exp(-((x-.23)/.36)**2))
        add(c,a*power*(.91+.08*n))
        add(c,np.exp(-(d/.002)**2)*power*.22)
    add('91b5dd',n*.045)
    for _ in range(440):
        sy,sx=rng.integers(int(h*.38)),rng.integers(w)
        rgb[sy:sy+2,sx:sx+2]+=rng.uniform(20,162)
    # Long ridges, with a sun floating in the pass.
    sx,sy=.756,.494
    add('ffa96c',glow(sx,sy,.18,.18*w/h)*.32)
    mix('fff8dc',np.clip((.042-np.hypot(x-sx,(y-sy)*h/w))*w,0,1))
    for i,(base,c) in enumerate([(.58,'a07791'),(.614,'71648a'),(.65,'424e78'),(.70,'284367'),(.736,'132f4b')]):
        t=x[0]
        ridge=base-.14*(t-.66)**2+.037*np.sin(t*5+1.7*i)+.018*np.cos(t*12+2*i)
        for f in [8,16,32,64,128,256,512,1024]:
            ridge+=np.interp(t,np.arange(f+1)/f,rng.normal(0,.014*(f/8)**(-.83),f+1))
        d=y-ridge
        mix(c,d*h)
        add('ffac83',glow(sx,sy,.27,.13)*np.clip(d*h,0,1)*(.54-.09*i))
        add('86b3bd',np.clip(d*4,0,.45)*(.7+.25*n))
    # Broken reflections below the shoreline
    water=.753
    off=y-water
    m=noise(6,420)+noise(22,770)*.5+noise(54,1024)*.3
    reflected=rgb[np.clip(((water-off*.86+.005*m)*h).astype(int),0,h-1),
                   np.clip(((x+.018*m)*w).astype(int),0,w-1)]
    rgb=np.where((off>0)[:,:,None],reflected,rgb)
    mix('10274a',(off>0)*np.clip(.24+off*3.4,0,.97))
    add('ffd499',(off>0)*np.exp(-((x-sx+.038*m)/(.04+np.maximum(0,off)*.32))**2)*np.exp(-np.maximum(off,0)*9)*np.clip(m+.32,0,1))
    add('4498ae',(off>0)*.09*m)
    add('ffffff',rng.normal(0,.004,(h,w)))
    mix('0d1b3e',.5*np.exp(-((y/.18)**2))+.13)
    im=Image.fromarray(np.clip(rgb,0,255).astype('uint8'))
    im.save('ui/'+name+'.jpg',quality=94,subsampling=0)
    im.resize((w//4,h//4)).filter(ImageFilter.GaussianBlur(4)).save('ui/'+name+'-soft.jpg',quality=95)

LANDSCAPES = {"chunfen": guilin, "xiazhi": alps, "dongzhi": fuji}
FORMATS = ((756, 1680, ""), (1440, 1018, "-wide"))


def draw_landscapes():
    for season, draw in LANDSCAPES.items():
        for width, height, orientation in FORMATS:
            image = draw(width, height)
            name = "ui/seasons/" + season + orientation
            image.save(name + ".jpg", quality=86, optimize=True)
            soft = image.resize((width // 4, height // 4)).filter(ImageFilter.GaussianBlur(2.6))
            soft.save(name + "-soft.jpg", quality=94)


if __name__ == "__main__":
    Path("ui/seasons").mkdir(exist_ok=True)
    paint("dusk", 1080, 2400)
    paint("wide", 1920, 1358)
    draw_landscapes()
    for season in CITIES:
        for w, h, suffix in FORMATS:
            paint_city("seasons/" + season + suffix, w, h, season)
