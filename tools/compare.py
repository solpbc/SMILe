# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Compare fixed native crops with paused browser SMIL."""
import hashlib
from pathlib import Path
import sys
import numpy as np
from PIL import Image
from playwright.sync_api import sync_playwright

dest = Path("captures")
trace = Path("art/input.txt").read_text()
script = """([trace,ms])=>{
const svg=document.querySelector('svg');
svg.pauseAnimations();svg.setCurrentTime(0);
for (const line of trace.trim().split('\\n')){
 const [t,id,k,value]=line.split(' ');
 if (+t>ms) break;
 svg.setCurrentTime(+t/1000);
 const target=document.getElementById(id);
 if (+k===0) target.beginElement();
 else target.setAttribute('transform','rotate('+value+' 100 100)');
}
svg.setCurrentTime(ms/1000);
return document.getElementById('ping').parentNode.r.animVal.value;
}"""


def errors(scene, crop, original):
    diff=np.abs(np.asarray(crop,dtype=float)-np.asarray(original))
    x,z=(234,108) if scene=="gauge" else (256,191) if scene=="trail" else (180,180)
    return diff.mean(),diff[z-22:z+22,x-22:x+22].mean()


def accepted(mean, local):
    return mean<8 and local<20


def check(browser, scene):
    xml = Path('art',scene+'.svg').read_text()
    key = hashlib.sha256((xml+trace).encode()).hexdigest()
    sheet = Image.new('RGB',(3*360,4*360))
    for y,ms in enumerate((0,1060,1090,1271)):
        page=browser.new_page(viewport={"width":360,"height":360})
        page.set_content('<style>body{margin:0;background:black}svg{width:100%;height:100%}</style>'+xml)
        radius=page.evaluate(script,[trace,ms])
        if scene=="trail":
            assert abs(radius-[2,12,6,2][y])<0.01,(ms,radius)
        if scene=="gauge":
            assert abs(radius-[1,8,4,12][y])<0.01, (ms,radius)
        ref=dest/f"{scene}-{ms}-browser.png"
        page.screenshot(path=str(ref))
        page.close()
        original=Image.open(ref).convert("RGB")
        sheet.paste(original,(0,y*360))
        for col,side in enumerate(("apple","wear"),1):
            path=dest/f"{scene}-{ms}-{side}.png"
            assert path.with_suffix(".sha").read_text()==key
            image=Image.open(path).convert("RGB")
            w,h=image.size
            s=(min(w,h)*4//5) if side=="wear" else min(w,h)//2*4//5*2
            a,b=(w-s)//2,(h-s)//2
            crop=image.crop((a,b,a+s,b+s)).resize((360,360),Image.Resampling.LANCZOS)
            sheet.paste(crop,(col*360,y*360))
            mean,local=errors(scene,crop,original)
            print(scene,ms,side,round(mean,3),round(local,3),radius)
            assert accepted(mean, local),(path,mean,local)
            if scene=="gauge" and ms==1090:
                stale=sheet.crop((col*360,360,(col+1)*360,720))
                assert not accepted(*errors(scene,stale,original)), "stale child escaped"
    sheet.save(dest/f"{scene}-pair.png")


with sync_playwright() as p:
    browser=p.chromium.launch(executable_path=__import__("os").environ.get("CHROME"))
    assert sys.argv[1:]
    for scene in sys.argv[1:]:
        check(browser,scene)
    browser.close()
