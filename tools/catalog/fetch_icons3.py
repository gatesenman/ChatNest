import io, os, urllib.request
from PIL import Image
OUT='/workspace/chatnest/src/src/assets/brands'
UA='Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36'
T={'douban':['douban.com','www.douban.com'],'linkedin':['linkedin.com'],'zoho-mail':['zoho.com','mail.zoho.com'],'zoho-cliq':['cliq.zoho.com','zoho.com'],'zoho-desk':['desk.zoho.com','zoho.com'],'mailru':['mail.ru'],'exmail':['exmail.qq.com'],'aliyun-mail':['aliyun.com','qiye.aliyun.com'],'webex':['webex.com'],'airtable':['airtable.com'],'bitbucket':['bitbucket.org'],'google-keep':['keep.google.com'],'m365':['microsoft365.com','office.com'],'dropbox':['dropbox.com'],'tencent-docs':['docs.qq.com'],'shimo':['shimo.im'],'kdocs':['kdocs.cn','wps.cn'],'poe':['poe.com'],'tongyi':['tongyi.com','tongyi.aliyun.com'],'xinghuo':['xfyun.cn','xinghuo.xfyun.cn'],'hailuo':['hailuoai.com'],'amazon-seller':['amazon.com','sellercentral.amazon.com'],'ebay':['ebay.com'],'etsy':['etsy.com'],'pdd-seller':['pinduoduo.com'],'ali1688':['1688.com'],'salesforce':['salesforce.com'],'google-translate':['translate.google.com'],'spotify':['spotify.com','open.spotify.com']}
def get(u):
    with urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':UA}),timeout=12) as r: return r.read()
def biggest(data):
    im=Image.open(io.BytesIO(data))
    if im.format=='ICO':
        im.size=max(im.info.get('sizes',[im.size])); 
    im.load(); return im.convert('RGBA')
for id_,doms in T.items():
    cur=Image.open(f'{OUT}/{id_}.png').size[0]
    best=None
    for d in doms:
        for u in [f'https://icons.duckduckgo.com/ip3/{d}.ico', f'https://www.google.com/s2/favicons?domain={d}&sz=256', f'https://{d}/favicon.ico']:
            try:
                im=biggest(get(u))
                if im.getbbox() and (best is None or im.size[0]>best.size[0]): best=im
            except Exception: pass
    if best and best.size[0]>cur:
        best.save(f'{OUT}/{id_}.png'); print(id_,cur,'->',best.size[0])
    else: print(id_,cur,'kept',best.size[0] if best else None)
