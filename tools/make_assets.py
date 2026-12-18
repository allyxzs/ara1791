#!/usr/bin/env python3
"""Deterministic assets for ARA 1791 (PIL only)."""
from PIL import Image, ImageDraw, ImageFont
import os
ACC="#38bdf8"; ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(s):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(t):
    img=Image.new("RGB",(1200,750),(11,16,32)); d=ImageDraw.Draw(img,"RGBA"); acc=rgb(ACC)
    for i in range(28): d.ellipse([820-i*22,-260+i*8,1420-i*22,340-i*8],fill=acc+(6,))
    d.rounded_rectangle([48,44,1152,706],28,fill=(255,255,255,16),outline=(255,255,255,44),width=2)
    d.rounded_rectangle([80,76,430,118],21,fill=acc)
    d.text((104,86),"ARA 1791 · RUST",fill=(11,16,32),font=font(24))
    d.text((80,140),"Ticket and Matchday Planner",fill=(255,255,255),font=font(44))
    d.text((80,200),"Leave on time, enter calm, stay on budget.",fill=acc,font=font(27))
    d.text((80,242),"turnstile ticket stub · 127.0.0.1:17910",fill=(148,163,184),font=font(23))
    names=['Metro + walk', 'Bus direct', 'Taxi to Gate C', 'Bike + park']; scores=[66.83, 56.83, 65.5, 69.25]
    for i,(nm,sc) in enumerate(zip(names,scores)):
        y=320+i*88; d.text((80,y),nm,fill=(229,231,235),font=font(26))
        d.rounded_rectangle([80,y+38,980,y+62],12,fill=(255,255,255,28))
        d.rounded_rectangle([80,y+38,80+int(900*sc/100*t),y+62],12,fill=acc)
        d.text((1000,y+34),f"{sc:.1f}",fill=acc,font=font(28))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame((i+1)/12) for i in range(12)]+[frame(1.0)]*4
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
logo='<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240"><rect width="240" height="240" rx="48" fill="#0b1020"/><circle cx="120" cy="104" r="62" fill="none" stroke="#38bdf8" stroke-width="12"/><path d="M40 196 Q120 140 200 196" fill="none" stroke="#38bdf8" stroke-width="12" stroke-linecap="round"/><text x="120" y="122" fill="#ffffff" font-size="40" font-weight="800" text-anchor="middle">1791</text></svg>\n'
open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
print("assets ok")
