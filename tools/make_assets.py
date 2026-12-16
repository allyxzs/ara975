#!/usr/bin/env python3
"""Gera print.png e demo.gif com PIL (desenho procedural, sem navegador)."""
import math, os, random
from PIL import Image, ImageDraw, ImageFont
RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def fonte(tam):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, tam)
    return ImageFont.load_default()
def salvar(img, nome): img.save(os.path.join(RAIZ,"assets",nome))
def salvar_gif(frames):
    frames[0].save(os.path.join(RAIZ,"assets","demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)

def cena(fase=0.5, curva_ate=1.0):
    W,H=1200,760; img=Image.new("RGB",(W,H),(7,11,30)); d=ImageDraw.Draw(img); rng=random.Random(975)
    for _ in range(220): x,y=rng.randrange(W),rng.randrange(520); d.ellipse([x,y,x+2,y+2],fill=(205,215,255))
    d.text((48,36),"ARA 975 — Exoplanetas",font=fonte(44),fill=(243,233,200))
    d.text((48,92),"telescópio, trânsito e curva de luz (simulação rotulada)",font=fonte(24),fill=(170,182,232))
    # estrela + planeta em trânsito
    cx,cy,r=880,240,110; d.ellipse([cx-r,cy-r,cx+r,cy+r],fill=(232,179,75)); d.ellipse([cx-r+18,cy-r+14,cx+r-30,cy+r-36],fill=(255,224,140))
    px=cx-260+520*fase; d.ellipse([px-30,cy-30,px+30,cy+30],fill=(24,32,66),outline=(127,212,255),width=3)
    # telescópio
    d.polygon([(150,560),(430,300),(478,338),(230,600)],fill=(205,215,255))
    d.polygon([(430,300),(478,338),(452,368),(404,330)],fill=(58,74,138))
    d.line([(260,580),(190,720)],fill=(139,151,201),width=14); d.line([(300,560),(390,720)],fill=(139,151,201),width=14)
    d.rectangle([0,712,W,H],fill=(16,23,54))
    # painel da curva
    x0,y0,x1,y1=560,470,1150,700; d.rectangle([x0,y0,x1,y1],fill=(17,26,61),outline=(58,74,138),width=3)
    pts=[]
    for i in range(160):
        t=i/159; merg=0
        for c in (0.22,0.55,0.88):
            if abs(t-c)<0.035: merg=62*(1-abs(t-c)/0.035)
        pts.append((x0+18+t*(x1-x0-36), y0+52+merg+6*math.sin(i*2.7)))
    n=max(2,int(len(pts)*curva_ate)); d.line(pts[:n],fill=(127,212,255),width=4)
    d.text((x0+18,y0+14),"fluxo (ppm) — mergulhos = trânsitos",font=fonte(21),fill=(243,233,200))
    return img
if __name__=="__main__":
    salvar(cena(0.5,1.0),"print.png")
    salvar_gif([cena(i/23, (i+1)/24) for i in range(24)])
    print("assets 975 ok")
