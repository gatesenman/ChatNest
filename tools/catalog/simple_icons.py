import json, subprocess, io, sys
from PIL import Image
SI='/workspace/chatnest/src/node_modules/simple-icons'
OUT='/workspace/chatnest/src/src/assets/brands'
data=json.load(open(SI+'/data/simple-icons.json')) if __import__('os').path.exists(SI+'/data/simple-icons.json') else None
import glob,re
def color(slug):
    # simple-icons index.mjs exports si<Slug> objects with hex; parse from icons json in package
    for f in glob.glob(SI+'/*.json')+glob.glob(SI+'/data/*.json'):
        try:
            j=json.load(open(f)); arr=j if isinstance(j,list) else j.get('icons',[])
            for it in arr:
                t=it.get('title',''); s=it.get('slug') or re.sub(r'[^a-z0-9]','',t.lower().replace('+','plus').replace('.','dot').replace('&','and'))
                if s==slug: return it['hex']
        except Exception: pass
MAP={'ebay':'ebay','dropbox':'dropbox','salesforce':'salesforce','douban':'douban','airtable':'airtable','zoho-mail':'zoho','zoho-cliq':'zoho','zoho-desk':'zoho','mailru':'maildotru','poe':'poe','aliyun-mail':'alibabacloud','spotify':'spotify'}
for id_,slug in MAP.items():
    hexc=color(slug)
    svg=open(f'{SI}/icons/{slug}.svg').read()
    svg=svg.replace('<svg ','<svg fill="#%s" '%hexc,1)
    png=subprocess.run(['rsvg-convert','-w','208','-h','208','--keep-aspect-ratio'],input=svg.encode(),capture_output=True).stdout
    im=Image.open(io.BytesIO(png)).convert('RGBA')
    canvas=Image.new('RGBA',(256,256),(0,0,0,0)); canvas.paste(im,((256-im.size[0])//2,(256-im.size[1])//2),im)
    canvas.save(f'{OUT}/{id_}.png'); print(id_,slug,hexc)
