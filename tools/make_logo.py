"""The logo: a sound wave made of five crystals in watercolour. Writes assets/glosslens.png and assets/glosslens.ico.   make_logo.py
Each wash swallows light from white paper, gathers at its edges and runs a little, as paint does."""
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy.ndimage import gaussian_filter as G, distance_transform_edt as DT, map_coordinates as MC, zoom
N=1536; S=N/1000
def fbm(rng,lo,octs,p=.55):
    o=np.zeros((N,N)); a=1
    for k in range(octs):
        n=lo*2**k+3; g=zoom(rng.standard_normal((n,n)),N/(n-2)+.01,order=3)[:N,:N]; o+=a*g; a*=p
    return (o-o.mean())/o.std()
R=np.random.default_rng(5); PAPER=G(R.standard_normal((N,N)),1.6)*4+G(R.standard_normal((N,N)),4)*5; PAPER/=PAPER.std()
Y,X=np.mgrid[0:N,0:N].astype(float)
def poly(pts,rng,rough=1.0):
    im=Image.new('L',(N,N)); ImageDraw.Draw(im).polygon([(x*S,y*S) for x,y in pts],fill=255); m=np.asarray(im)/255.
    dx,dy=fbm(rng,14,4)*rough*S,fbm(rng,14,4)*rough*S; return np.clip(MC(G(m,1.0),[Y+dy,X+dx],order=1),0,1)
# how much red, green, blue each pigment swallows
P=dict(indigo=(2.6,1.75,.55),blue=(2.5,1.0,.12),sky=(1.7,.42,.06),teal=(2.3,.35,.55),mint=(1.35,.12,.55),violet=(1.05,1.75,.25),rose=(.12,1.6,.75),coral=(.05,1.15,1.35),amber=(.03,.55,1.9),ink=(2.9,2.3,1.3))
class Art:
    def __init__(s,seed): s.r=np.random.default_rng(seed); s.d=np.zeros((N,N,3)); s.a=np.zeros((N,N))
    def wash(s,pts,c1,c2=None,ang=60,dens=1.0,alpha=True,rough=1.0,fade=.45):
        m=poly(pts,s.r,rough); c=np.array(pts,float); t=np.deg2rad(ang); u=X/S*np.cos(t)+Y/S*np.sin(t); q=c@[np.cos(t),np.sin(t)]; u=np.clip((u-q.min())/(np.ptp(q)+1e-6),0,1)
        n=fbm(s.r,3,5); b=fbm(s.r,5,4); d=DT(m>.5)/S
        edge=.55*np.exp(-d/5)+.18*np.exp(-d/17)                       # pigment gathers where the wash dries
        bloom=np.exp(-np.abs(b-.9)*7)*.22-np.clip(b-.95,0,1)*.35      # back-runs
        k=np.clip(dens*(1-fade+fade*2*u*.85+.17*n+edge+bloom)+.055*PAPER*dens,.06,3)
        w=np.clip(u+.16*n,0,1)[...,None]; w=w*w*(3-2*w); col=np.array(P[c1])*(1-w)+np.array(P[c2 or c1])*w
        s.d+=col*(k*m)[...,None]
        if alpha: s.a=np.maximum(s.a,m)
        return s
    def lift(s,pts,k=.75):                                              # white kept or lifted with a dry brush
        m=G(poly(pts,s.r,1.5),1.2)*k*np.clip(1+.12*PAPER,0,1.2); s.d*=(1-np.clip(m,0,1))[...,None]; return s
    def image(s):
        rgb=np.exp(-s.d*.92)*np.clip(1+.012*PAPER,0,1.03)[...,None]; return Image.fromarray((np.dstack([np.clip(rgb,0,1),s.a])*255).astype('u1'),'RGBA').resize((1024,1024),Image.LANCZOS)
def wave(seed=31):
    a=Art(seed); B=[(120,215,'indigo','blue',.95),(275,360,'blue','sky',.85),(455,465,'teal','mint',.85),(640,375,'violet','rose',.85),(800,250,'coral','amber',.8)]; W=[118,136,150,136,118]
    for (x,h,p,q,d),w in zip(B,W):
        x+=45; y=500; t=(h-60)*.0+h; P6=[(x-w*.12,y-t),(x+w*.62,y-t+w*.72),(x+w*.60,y+t-w*.95),(x+w*.10,y+t),(x-w*.62,y+t-w*.70),(x-w*.60,y-t+w*.92)]
        a.wash(P6,p,q,ang=80,dens=d*.72); r=(x-w*.02,y-t+w*1.15); s2=(x+w*.02,y+t-w*1.15)
        a.wash([P6[0],P6[1],P6[2],P6[3],s2,r],p,p,ang=70,dens=d*.5,alpha=False); a.wash([P6[0],P6[1],r],q,p,ang=10,dens=.3,alpha=False)
        a.lift([(x-w*.46,y-t+w*1.15),(x-w*.30,y-t+w*1.05),(x-w*.30,y+t-w*1.35),(x-w*.44,y+t-w*1.45)],.6)
    return a.image()
if __name__ == '__main__':
    A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets'); im = wave(); im = im.crop(im.getchannel('A').point(lambda v: 255 * (v > 40)).getbbox())
    def fit(z, stretch=1.0):      # small sizes are made wider and crisper, or the crystals melt together
        w, h = im.size; k = min(z * .985 / h, z * .985 / (w * stretch)); x = im.resize((max(1, round(w * k * stretch)), max(1, round(h * k))), Image.LANCZOS); o = Image.new('RGBA', (z, z)); o.paste(x, ((z - x.width) // 2, (z - x.height) // 2))
        return o.filter(ImageFilter.UnsharpMask(.7, 90, 0)) if z <= 48 else o
    fit(512).save(A + '/glosslens.png', optimize=True); S = (16, 24, 32, 48, 64, 128, 256); I = [fit(z, 1.09 if z <= 32 else 1) for z in S]; I[-1].save(A + '/glosslens.ico', sizes=[(z, z) for z in S], append_images=I[:-1])
