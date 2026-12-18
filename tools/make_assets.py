#!/usr/bin/env python3
"""Generate print.png and demo.gif with PIL (dark premium UI, own motif)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
PAL="#f472b6"; MOTIF="ramp"; TITLE="Friction and Inclines Lab"; BIG="84.96 N"; N="1615"
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(sz,bold=False):
 for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
  try: return ImageFont.truetype(p,sz)
  except Exception: pass
 return ImageFont.load_default()
def motif(d,cx,cy,scale,t=0):
 c=rgb(PAL); w=(226,232,240)
 if MOTIF=="ripple":
  for i,r in enumerate(range(20,150,26)):
   r=r+6*math.sin(t+i); d.ellipse([cx-r,cy-r*0.62,cx+r,cy+r*0.62],outline=c if i%2==0 else w,width=4)
  d.ellipse([cx-12,cy-12,cx+12,cy+12],fill=c)
 elif MOTIF=="scope":
  for x in range(cx-260,cx+261,52): d.line([x,cy-110,x,cy+110],fill=(40,55,80))
  for y in range(cy-110,cy+111,44): d.line([cx-260,y,cx+260,y],fill=(40,55,80))
  pts=[(cx-260+i*8,cy-78*math.sin(i/4.5+t)) for i in range(66)]; d.line(pts,fill=c,width=6)
 elif MOTIF=="pendulum":
  a=0.5*math.sin(t); x=cx+190*math.sin(a); y=cy-120+190*math.cos(a)
  d.arc([cx-190,cy-130,cx+190,cy+120],15,165,fill=c,width=4); d.line([cx,cy-120,x,y],fill=w,width=5); d.ellipse([x-30,y-30,x+30,y+30],fill=c)
 elif MOTIF=="trajectory":
  pts=[(cx-260+i*5.2,cy+105-(i*2.6-i*i/38)) for i in range(101)]; d.line([cx-280,cy+105,cx+280,cy+105],fill=(148,163,184),width=4); d.line(pts,fill=c,width=6)
  x,y=pts[int(50+40*math.sin(t))]; d.ellipse([x-14,y-14,x+14,y+14],fill=c)
 elif MOTIF=="ramp":
  d.polygon([(cx-270,cy+105),(cx+270,cy+105),(cx+270,cy-105)],outline=c,width=5)
  dx=int(14*math.sin(t)); d.rounded_rectangle([cx-30+dx,cy-78,cx+80+dx,cy+8],14,fill=c); d.line([cx+25,cy-35,cx+150,cy+5],fill=w,width=6)
 elif MOTIF=="lever":
  d.rounded_rectangle([cx-280,cy-18+int(12*math.sin(t*1.7)),cx+280,cy+2+int(12*math.sin(t*1.7))],10,fill=c)
  d.polygon([(cx+55,cy+110),(cx+110,cy),(cx+165,cy+110)],outline=w,width=5); d.rounded_rectangle([cx+195,cy-82,cx+268,cy-20],10,fill=w)
 else:
  for i in range(5): d.rounded_rectangle([cx-260,cy-105+i*44,cx+260,cy-72+i*44],10,fill=tuple(int(v*(0.25+0.15*i)) for v in c))
  d.ellipse([cx-85,cy-85,cx+85,cy+85],fill=(11,18,32),outline=c,width=7)
  a=-0.8+0.5*math.sin(t); d.line([cx,cy,cx+62*math.sin(a),cy-62*math.cos(a)],fill=w,width=7)
def frame(w,h,t=0):
 im=Image.new("RGB",(w,h),(7,11,20)); d=ImageDraw.Draw(im); c=rgb(PAL)
 d.ellipse([w-420,-260,w+180,300],fill=tuple(int(v*0.22) for v in c))
 d.text((48,38),"ARA "+N,font=font(26,True),fill=c); d.text((48,74),TITLE,font=font(40,True),fill=(238,242,255))
 d.rounded_rectangle([48,150,w-48,h-150],26,fill=(16,24,42),outline=(60,75,105),width=2)
 motif(d,w//2,(150+h-150)//2,1,t)
 d.text((48,h-118),BIG,font=font(46,True),fill=c); d.text((48,h-58),"EN · PT · ES   127.0.0.1",font=font(24),fill=(160,175,205))
 return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1200,675).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(800,450,i/2.2) for i in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
