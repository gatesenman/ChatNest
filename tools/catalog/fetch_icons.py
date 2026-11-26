import io, os, re, sys, urllib.request, urllib.parse, concurrent.futures as cf
from PIL import Image
exec(open('/workspace/chatnest/tools/catalog_src.py').read())
OUT='/workspace/chatnest/src/src/assets/brands'
UA='Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36'
def get(url, t=12):
    req=urllib.request.Request(url, headers={'User-Agent':UA,'Accept':'*/*'})
    with urllib.request.urlopen(req, timeout=t) as r: return r.status, r.read(), r.geturl()
def img(data):
    try:
        im=Image.open(io.BytesIO(data))
        if getattr(im,'n_frames',1)>1 or im.format=='ICO':
            # pick largest ico frame
            if im.format=='ICO':
                sizes=sorted(im.info.get('sizes',[im.size]))
                im.size=sizes[-1]
        im.load(); return im.convert('RGBA')
    except Exception: return None
def gstatic(domain, size=256):
    u='https://t1.gstatic.com/faviconV2?client=SOCIAL&type=FAVICON&fallback_opts=TYPE,SIZE,URL&url='+urllib.parse.quote('https://'+domain,safe='')+'&size=%d'%size
    try:
        s,d,_=get(u); return img(d) if s==200 else None
    except Exception: return None
def scrape(url):
    best=None
    try:
        s,html,final=get(url)
        html=html.decode('utf8','ignore')
        cands=[]
        for tag in re.findall(r'<link[^>]+>', html, re.I):
            if 'icon' not in tag.lower(): continue
            m=re.search(r'href=["\']([^"\']+)', tag, re.I)
            if not m: continue
            href=urllib.parse.urljoin(final, m.group(1).replace('&amp;','&'))
            rank=0 if 'apple-touch' in tag.lower() else 1
            cands.append((rank,href))
        for p in ['/apple-touch-icon.png','/favicon.ico']: cands.append((2,urllib.parse.urljoin(final,p)))
        for _,h in sorted(cands):
            if h.endswith('.svg'): continue
            try:
                s,d,_=get(h); im=img(d)
                if im and (best is None or im.size[0]>best.size[0]): best=im
                if best and best.size[0]>=128: break
            except Exception: pass
    except Exception: pass
    return best
def trim_ok(im):
    # reject fully transparent / tiny
    return im is not None and im.size[0]>=16 and im.getbbox() is not None
def one(row):
    id_,name,zh,url,color,group,aw,qu,kw,dom,hint=row
    path=f'{OUT}/{id_}.png'
    if os.path.exists(path) and Image.open(path).size[0]>=128 and '--force' not in sys.argv: return id_,'keep',Image.open(path).size[0]
    cands=[]
    g=gstatic(dom)
    if trim_ok(g): cands.append(('gstatic',g))
    if not cands or cands[0][1].size[0]<128:
        sc=scrape(url) if url.startswith('http') else None
        if trim_ok(sc): cands.append(('scrape',sc))
        sc2=scrape('https://'+dom+'/')
        if trim_ok(sc2): cands.append(('scrape-root',sc2))
    if os.path.exists(path): cands.append(('old',Image.open(path).convert('RGBA')))
    if not cands: return id_,'MISSING',0
    src,im=max(cands,key=lambda c:c[1].size[0])
    if src=='old': return id_,'keep-old',im.size[0]
    if im.size[0]>256: im=im.resize((256,256),Image.LANCZOS)
    im.save(path); return id_,src,im.size[0]
rows=[r.split('|') for r in ROWS.strip().splitlines()]
with cf.ThreadPoolExecutor(16) as ex:
    for r in ex.map(one, rows): print(*r)
