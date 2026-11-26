# Second pass: improve icons smaller than 96 px using alternate domains, manifests and SVG.
import io, os, re, json, subprocess, urllib.request, urllib.parse, concurrent.futures as cf
from PIL import Image
exec(open('/workspace/chatnest/tools/catalog_src.py').read())
exec(open('/workspace/chatnest/tools/fetch_icons.py').read().split("rows=[r.split")[0].split("def one(row)")[0])
ALT = {
 'chatwork':['go.chatwork.com','www.chatwork.com','chatwork.com'], 'ebay':['www.ebay.com','ebay.co.uk','pages.ebay.com'], 'line-oa':['line.me','www.linebiz.com','manager.line.biz'],
 'dropbox':['www.dropbox.com'], 'salesforce':['www.salesforce.com'], 'spotify':['open.spotify.com','www.spotify.com'],
 'youtube-studio':['studio.youtube.com','www.youtube.com'], 'google-docs':['docs.google.com/document','www.google.com/docs/about'], 'google-drive':['www.google.com/drive','drive.google.com'],
 'weibo':['weibo.com','m.weibo.cn','www.weibo.com'], 'douban':['www.douban.com','m.douban.com'], 'kuaishou':['www.kuaishou.com','kuaishou.com'], 'tiktok-shop':['seller-us.tiktok.com','shop.tiktok.com','www.tiktok.com'],
 'shimo':['shimo.im','www.shimo.im'], 'tencent-docs':['docs.qq.com'], 'exmail':['exmail.qq.com','work.weixin.qq.com'], 'xinghuo':['xinghuo.xfyun.cn','www.xfyun.cn'],
 'douyin-creator':['www.douyin.com'], 'weixin-store':['weixin.qq.com','store.weixin.qq.com'], 'netease-qiye':['qiye.163.com','mail.163.com'],
 'airtable':['www.airtable.com'], 'amazon-seller':['sellercentral.amazon.com','www.amazon.com','sell.amazon.com'], 'copilot':['copilot.microsoft.com','www.microsoft.com'],
 'm365':['www.microsoft365.com','www.office.com','m365.cloud.microsoft'], 'mailru':['mail.ru','e.mail.ru'], 'meiqia':['www.meiqia.com'], 'poe':['poe.com'], 'zhipu':['chatglm.cn','www.zhipuai.cn'],
 'zoho-desk':['www.zoho.com/desk','www.zoho.com'], 'zoho-mail':['www.zoho.com/mail','www.zoho.com'], 'zoho-cliq':['www.zoho.com/cliq','www.zoho.com'], 'etsy':['www.etsy.com'],
 'ali1688':['www.1688.com'], 'bitbucket':['bitbucket.org'], 'google-translate':['translate.google.com'], 'hailuo':['hailuoai.com','www.minimaxi.com'], 'kdocs':['www.kdocs.cn','www.wps.cn'],
 'linkedin':['www.linkedin.com'], 'webex':['www.webex.com'], 'wenxin':['yiyan.baidu.com','www.baidu.com'], 'qwen':['chat.qwen.ai','qwenlm.github.io'], 'qq-mail':['mail.qq.com','www.qq.com'],
 'yandex-mail':['mail.yandex.com','yandex.com'], 'aliyun-mail':['www.aliyun.com','qiye.aliyun.com'], 'google-voice':['voice.google.com'], 'walmart-seller':['www.walmart.com','marketplace.walmart.com'],
 'kwaixiaodian':['www.kwaixiaodian.com','www.kuaishou.com'], 'pdd-seller':['www.pinduoduo.com','mobile.yangkeduo.com'], 'yahoo-mail':['mail.yahoo.com','www.yahoo.com'], 'doudian':['www.jinritemai.com','fxg.jinritemai.com'],
 'tongyi':['www.tongyi.com','tongyi.aliyun.com'], 'zoom':['zoom.us','www.zoom.com'], 'shopee':['shopee.sg','shopee.com'], 'qq-channel':['pd.qq.com','im.qq.com'],
 'sina-mail':['mail.sina.com.cn','www.sina.com.cn'], 'gmx':['www.gmx.com','gmx.net'], 'google-calendar':['calendar.google.com'], 'miro':['miro.com'], 'onedrive':['onedrive.live.com','www.microsoft.com/microsoft-365/onedrive'],
 'outlook-work':['outlook.office.com','outlook.live.com'], 'tencent-meeting':['meeting.tencent.com','voovmeeting.com'], 'kakao-channel':['www.kakaocorp.com','kakao.com'],
 'intercom':['www.intercom.com'],
}
def svg_png(data, size=256):
    try:
        p=subprocess.run(['rsvg-convert','-w',str(size),'-h',str(size),'--keep-aspect-ratio'],input=data,capture_output=True,timeout=20)
        if p.returncode==0: return Image.open(io.BytesIO(p.stdout)).convert('RGBA')
    except Exception: pass
def candidates(page):
    out=[]
    try:
        s,html,final=get(page)
        html=html.decode('utf8','ignore')
        for tag in re.findall(r'<link[^>]+>', html, re.I):
            low=tag.lower()
            m=re.search(r'href=["\']([^"\']+)', tag, re.I)
            if not m: continue
            href=urllib.parse.urljoin(final, m.group(1).replace('&amp;','&'))
            if 'manifest' in low:
                try:
                    _,md,mf=get(href); mj=json.loads(md)
                    for ic in mj.get('icons',[]): out.append(urllib.parse.urljoin(mf, ic['src']))
                except Exception: pass
            elif 'icon' in low: out.append(href)
        for m in re.findall(r'<meta[^>]+(?:msapplication-TileImage|og:image)[^>]*>', html, re.I)[:0]: pass
        out += [urllib.parse.urljoin(final,'/apple-touch-icon.png'), urllib.parse.urljoin(final,'/apple-touch-icon-precomposed.png')]
    except Exception: pass
    return out
def load(url):
    try:
        s,d,_=get(url)
        if url.split('?')[0].endswith('.svg') or d[:200].lstrip().startswith(b'<svg') or b'<svg' in d[:400]:
            return svg_png(d)
        return img(d)
    except Exception: return None
def better(id_, url, dom):
    path=f'{OUT}/{id_}.png'
    cur=Image.open(path).size[0] if os.path.exists(path) else 0
    best=None
    doms=ALT.get(id_,[])+[dom]
    for d in doms:
        g=gstatic(d.split('/')[0] if '/' not in d else d)
        if trim_ok(g) and (best is None or g.size[0]>best.size[0]): best=g
        if best and best.size[0]>=128: break
        for c in candidates('https://'+d+('/' if '/' not in d else '')):
            im=load(c)
            if trim_ok(im) and (best is None or im.size[0]>best.size[0]): best=im
            if best and best.size[0]>=180: break
        if best and best.size[0]>=128: break
    if best and best.size[0]>cur:
        if best.size[0]>256: best=best.resize((256,256),Image.LANCZOS)
        best.save(path); return id_,cur,'->',best.size[0]
    return id_,cur,'(kept)',best.size[0] if best else 0
rows=[r.split('|') for r in ROWS.strip().splitlines()]
todo=[r for r in rows if not os.path.exists(f'{OUT}/{r[0]}.png') or Image.open(f'{OUT}/{r[0]}.png').size[0]<96]
with cf.ThreadPoolExecutor(16) as ex:
    for r in ex.map(lambda r: better(r[0], r[3], r[9]), todo): print(*r)
