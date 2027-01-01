"""Rasterize the project's existing chip/PCB geometry; no third-party artwork."""
from pathlib import Path
from PIL import Image, ImageDraw
import shutil
root=Path(__file__).resolve().parents[2];icons=root/'desktop/icons';web=root/'frontend/public';web.mkdir(exist_ok=True)
s=8;im=Image.new('RGBA',(128*s,128*s));d=ImageDraw.Draw(im)
def rect(box,r,fill,outline=None,width=1):d.rounded_rectangle(tuple(int(v*s) for v in box),radius=r*s,fill=fill,outline=outline,width=width*s)
rect((4,4,124,124),28,'#176252');rect((39,39,89,89),8,None,'#edf7f2',6)
for coords in [(51,27,51,39),(77,27,77,39),(51,89,51,101),(77,89,77,101),(27,51,39,51),(27,77,39,77),(89,51,101,51),(89,77,101,77)]:
 d.line(tuple(v*s for v in coords),fill='#edf7f2',width=6*s)
 for x,y in [coords[:2],coords[2:]]:d.ellipse(((x-3)*s,(y-3)*s,(x+3)*s,(y+3)*s),fill='#edf7f2')
d.ellipse((55*s,55*s,73*s,73*s),fill='#e9c26e')
for size in [16,32,48,64,128,256,512,1024]:im.resize((size,size),Image.Resampling.LANCZOS).save(icons/f'{size}x{size}.png')
shutil.copy2(icons/'256x256.png',icons/'128x128@2x.png');im.save(icons/'icon.ico',sizes=[(x,x) for x in [16,32,48,64,128,256]]);im.save(icons/'icon.icns')
shutil.copy2(icons/'icon.ico',web/'favicon.ico')
for size in [192,512]:im.resize((size,size),Image.Resampling.LANCZOS).save(web/f'icon-{size}.png')
shutil.copy2(icons/'source.svg',web/'icon.svg')
shutil.copy2(icons/'512x512.png',root/'PCB_Architect_AI_Release/Screenshots/application-icon.png')
print('Generated ICO, ICNS, Linux PNG sizes and web icons from existing chip geometry')
