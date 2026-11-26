"""Domains that are not something you'd add as a ChatNest tile."""

# Infrastructure, CDNs, ad/tracker networks, raw cloud hostnames.
INFRA_SUFFIXES = (
    "-cdn.net", "-cdn.com", "-dns.net", "-dns.com", "-sdk.com", "-sdk.net",
    "-edge.net", "-relay.com", "-relayaccess.com", "-access.net",
    "-update.com", "-updates.com", "-ocsp.com", "-crl.com",
)
SHORTENERS = {
    "t.co", "goo.gl", "bit.ly", "tinyurl.com", "ow.ly", "buff.ly", "rebrand.ly",
    "short.io", "cutt.ly", "is.gd", "rb.gy", "lnkd.in", "wa.me", "fb.me",
    "youtu.be",  # youtu.be is a shortener; youtube.com is the app
    "aka.ms", "msft.it", "g.co", "qrs.ly", "amzn.to", "amzn.com",
}

EXACT = {
    "cloudflare.com", "cloudflare.net", "cf-ns.com", "cdnjs.com",
    "gstatic.com", "googleapis.com", "googleusercontent.com", "googletagmanager.com",
    "google-analytics.com", "googleadservices.com", "googlesyndication.com",
    "doubleclick.net", "googletagservices.com", "gvt1.com", "gvt2.com", "ggpht.com",
    "youtube-nocookie.com", "ytimg.com", "2mdn.net", "googleadapis.com",
    "fbcdn.net", "facebook.net", "fbsbx.com", "fb.com", "facebook-hardware.com",
    "cdninstagram.com", "instagramstatic-a.akamaihd.net",
    "akamai.net", "akamaihd.net", "akamaized.net", "akamaitech.net", "akamaitechnologies.com",
    "edgekey.net", "edgesuite.net", "akadns.net",
    "cloudfront.net", "amazonaws.com", "awsstatic.com", "amazon-adsystem.com",
    "amazontrust.com", "ssl-images-amazon.com", "media-amazon.com", "images-amazon.com",
    "azurefd.net", "azureedge.net", "windows.net", "azure-dns.com", "trafficmanager.net",
    "msecnd.net", "msedge.net", "microsoftonline-p.com", "office.net", "office365.com",
    "live-msn.com", "msn.com",  # msn.com is a portal — keep? actually include msn as news. Remove from exact.
    "fastly.net", "fastlylb.net", "fastly.com",
    "jsdelivr.net", "jsdelivr.com", "unpkg.com", "bootcss.com", "staticfile.org",
    "bootstrapcdn.com", "cloudinary.com", "imgix.net", "imagekit.io",
    "gravatar.com", "wp.com",
    "scorecardresearch.com", "criteo.com", "criteo.net", "outbrain.com", "taboola.com",
    "adsrvr.org", "advertising.com", "adnxs.com", "ads-twitter.com", "t.co",
    "rubiconproject.com", "pubmatic.com", "openx.net", "casalemedia.com", "indexww.com",
    "moatads.com", "adsafeprotected.com", "serving-sys.com", "2o7.net",
    "hotjar.com", "hotjar.io", "fullstory.com", "mouseflow.com",
    "newrelic.com",  # New Relic is a SaaS product people open — REMOVE from exact, categorize as dev
    "segment.io", "segment.com", "amplitude.com", "mixpanel.com",
    "sentry.io",  # also a product
    "root-servers.net", "gtld-servers.net", "l.root-servers.org",
    "w3.org",  # keep as other? it's a site. not infra.
    "iana.org", "icann.org", "internic.net",
    "cloudflareinsights.com", "cdn-apple.com", "apple-mapkit.com",
    "mzstatic.com", "itunes.com", "icloud-content.com",
    "gvt3.com", "1e100.net", "googlecn.com",
    "doubleverify.com", "adform.net", "smartadserver.com", "lijit.com",
    "bidswitch.net", "contextweb.com", "rlcdn.com", "bluekai.com", "exelator.com",
    "krxd.net", "demdex.net", "omtrdc.net", "everesttech.net",
    "quantserve.com", "quantcount.com", "chartbeat.net", "chartbeat.com",
    "nr-data.net", "browser-intake-datadoghq.com",
    "googlevideo.com", "video-ak.cdn.spotify.com",
    "fbcdn.net", "scontent.xx.fbcdn.net",
    "twimg.com", "pscp.tv",
    "giphy.com",  # giphy is a site people use — keep
    "tenor.com",
    "recaptcha.net", "hcaptcha.com", "funcaptcha.com",
    "cookiebot.com", "onetrust.com", "cookielaw.org",
    "trustarc.com", "evidon.com",
    "ubuntu.com",  # keep — product site
}

# Re-allow product sites accidentally listed above.
EXTRA_INFRA = {
    "a-msedge.net", "msedge.net", "usgovtrafficmanager.net", "trafficmanager.net",
    "mynetname.net", "mozilla.net", "eu-1-id5-sync.com", "id5-sync.com",
    "stripe-terminal-local-reader.net", "aws.dev",

    "whatsapp.net", "telegram.me", "telegram.im", "t.me",

    "akamaiedge.net", "akamaitechnologies.com", "apple-dns.net", "apple-dns.com",
    "domaincontrol.com", "googledomains.com", "windowsupdate.com", "windowsupdate.microsoft.com",
    "pv-cdn.net", "lsrelayaccess.com", "myfritz.net", "appsflyersdk.com",
    "ms-acdc.office.com", "officeapps.live.com",
    "w2rt6byl5nf1opmc-a.com", "a2z.com", "amazon-adsystem.com",
    "trafficmanager.net", "cloudapp.net", "core.windows.net",
    "googleapis.cn", "gvt1.com", "gvt2.com",
    "digicert.com",  # CA infrastructure; the company site is rarely a "app"
    "letsencrypt.org", "identrust.com", "sectigo.com", "godaddy.com",  # godaddy IS a web app — reallow
    "verisign.com", "nic.com", "whois.com",
}
EXACT |= EXTRA_INFRA
EXACT.discard("godaddy.com")

REALLOW = {
    "msn.com", "newrelic.com", "sentry.io", "w3.org", "giphy.com", "tenor.com",
    "ubuntu.com", "hotjar.com", "fullstory.com", "amplitude.com", "mixpanel.com",
    "segment.com", "fastly.com", "cloudinary.com", "hcaptcha.com",
}

EXACT -= REALLOW

SUFFIXES = (
    ".cdn.cloudflare.net", ".cloudfront.net", ".amazonaws.com", ".azurefd.net",
    ".azureedge.net", ".windows.net", ".akamaihd.net", ".akamaized.net",
    ".akamai.net", ".edgekey.net", ".edgesuite.net", ".fastly.net",
    ".s3.amazonaws.com", ".googleapis.com", ".googleusercontent.com",
    ".fbcdn.net", ".gvt1.com", ".trafficmanager.net", ".msecnd.net",
    ".cloudflare.com",  # subdomains of cf
)

PREFIX_LABELS = (
    "cdn", "cdn1", "cdn2", "cdn3", "static", "statics", "static1", "img", "imgs",
    "images", "image", "media-cdn", "assets", "asset", "fonts", "font",
    "ns", "ns1", "ns2", "ns3", "ns4", "dns", "mx", "smtp", "pop", "imap",
    "mailgun", "spf", "dkim",
)

ADULT = {
    "pornhub.com", "xvideos.com", "xhamster.com", "xnxx.com", "xhamster.desi",
    "xnxx.tv", "xvideos.es", "pornhub.org", "pornhub.net", "pornhub.co.uk",
    "redtube.com", "youporn.com", "tube8.com", "spankbang.com", "chaturbate.com",
    "onlyfans.com", "fansly.com", "manyvids.com", "stripchat.com", "bongacams.com",
    "livejasmin.com", "cam4.com", "adultfriendfinder.com", "ashleymadison.com",
    "brazzers.com", "bangbros.com", "realitykings.com", "digitalplayground.com",
    "xhamsterpremium.com", "pornhubpremium.com", "iqqtv.net", "91porn.com",
    "missav.com", "javdb.com", "javlibrary.com", "avgle.com", "jable.tv",
    "hanime.tv", "nhentai.net", "rule34.xxx", "gelbooru.com", "e621.net",
    "pornhub.com", "xvideos.com",
    "dmm.co.jp", "dmm.com",  # mixed; often adult shop. skip to be safe? DMM is also legal shop. skip.
    "f95zone.to",
}

# Labels that usually mean "not a product homepage".
JUNK_LABEL_RE = (
    "cdn", "static", "akamai", "edgekey", "cloudfront", "s3-website",
    "tracker", "pixel", "beacon", "adsystem", "adservice", "syndication",
    "telemetry", "metrics-op", "ocsp", "crl",
)


def looks_random(label: str) -> bool:
    import re
    if len(label) >= 14 and any(c.isdigit() for c in label):
        vowels = len([c for c in label if c in "aeiou"])
        if vowels / max(len(label), 1) < 0.18:
            return True
    if re.fullmatch(r"[a-z0-9]{8,}-[a-z0-9]{1,3}", label) and any(c.isdigit() for c in label):
        return True
    return False


def is_excluded(domain: str) -> bool:
    d = domain.lower().strip(".")
    if d in EXACT or d in ADULT or d in SHORTENERS:
        return True
    if any(d.endswith(s) for s in SUFFIXES) or any(d.endswith(s) for s in INFRA_SUFFIXES):
        return True
    label = d.split(".")[0]
    if label in PREFIX_LABELS or looks_random(label) or looks_infra(d):
        return True
    if any(part in d for part in JUNK_LABEL_RE) and d not in REALLOW:
        # don't exclude youtube-nocookie already in EXACT; careful with 'ads' in ads.google? 
        # 'telemetry' in domain.
        if any(tok in d.split(".")[0] or tok in d for tok in (
            "googlesyndication", "googleadservices", "doubleclick", "adsystem",
            "adservice", "cloudfront", "akamaihd", "akamaized", "fbcdn",
        )):
            return True
        if d.split(".")[0] in {"cdn", "static", "statics", "assets", "img", "images"}:
            return True
    if d in ADULT or any(d == a or d.endswith("." + a) for a in ADULT):
        return True
    return False


INFRA_LABELS = {
    "cdn", "cdn1", "cdn2", "cdn3", "scdn", "fcdn", "tcdn", "wcdn", "gcdn", "acdn",
    "gslb", "cdnlb", "vedcdn", "edgecdn", "imagecdn", "staticcdn",
    "dns", "ntp", "ocsp", "crl", "lencr", "akam", "aaplimg", "aliyuncs",
    "tiktokcdn", "tiktokv", "spotifycdn", "alicdn", "licdn", "douyincdn",
    "bytefcdn", "ksyuncdn", "cdngslb", "amazonaws", "s3", "fastly-edge",
    "3gppnetwork", "phncdn", "xhcdn",  # adult CDNs
}

def looks_infra(domain: str) -> bool:
    d = domain.lower().strip(".")
    labels = d.split(".")
    for lab in labels:
        if lab in INFRA_LABELS or lab.endswith("cdn") or "cdn" in lab or lab.endswith("gslb"):
            return True
        # dns-shop.ru is a real retailer; other *dns* labels are infrastructure.
        if lab != "dns-shop" and ("dns" in lab or lab.endswith("dns")):
            return True
        if lab.endswith("img") and lab not in {"imgur"}:
            return True
        if lab.endswith("msedge") or "trafficmanager" in lab or lab.endswith("-sync"):
            return True
        if lab.endswith("net") and lab in {"whatsapp"}:
            return True
    return False


# ---- 0.5.1: hosts with no user-facing page -------------------------------
import re as _re

# Label fragments that mark infrastructure, telemetry, captive-portal checks,
# CDNs and ad tech. Matched against the registrable label(s), not the TLD.
NON_APP_RE = _re.compile(
    r"(^|[.-])(cdn\d*|cdns|static|statics|assets|img\d*|imgs|images\d*|media\d*|edge|edges|origin|"
    r"telemetry|metric|metrics|analytics|stats?|tracking|tracker|trk|pixel|beacon|tag|tags|"
    r"adserver|adserv|adsystem|ads|adtech|adnxs|doubleclick|ocsp|crl|pki|ntp|dns|ns\d*|resolver|"
    r"captive|portal-detection|connecttest|connectivity|ncsi|msftncsi|generate204|"
    r"push|notify|update|updates|upgrade|sync|api|apis|gateway|sdk|sdks|log|logs|logging|"
    r"collect|collector|events?|ingest|rum|monitor|healthcheck|clients?\d*|static-?content|"
    r"waf|lb|loadbalancer|proxy|relay|tunnel|turn|stun|mqtt|cloudfront|akamai|fastly|edgekey|"
    r"azurefd|azureedge|trafficmanager|gtm|gslb|cname|dl|download\d+|mirror\d*)([.-]|$)"
)
# Exact hosts known to be test/reserved/infra only.
NON_APP_EXACT = {"gstatic.cn", "googleapis.cn", 
    "example.com", "example.net", "example.org", "localhost", "invalid", "test.com",
    "firefox-portal-detection.com", "h264.io", "gwfb.net", "tm-azurefd.net", "virginm.net",
    "dotaplabs.net", "app-analytics-services.com", "app-measurement.com", "msftconnecttest.com",
    "sfx.ms", "nflxso.net", "nflxvideo.net", "nflximg.net", "nflxext.com", "tiktok-row.net",
    "awswaf.com", "amazon.dev", "aliyuncsslbintl.com", "tbcache.com", "ttvnw.net", "xcal.tv",
    "wsdvs.com", "supertms.com", "quickconnect.to", "shifen.com", "azurewebsites.net",
}


def non_app_host(host: str) -> bool:
    """True for hosts that are plumbing (CDN, telemetry, captive-portal checks...)."""
    h = host.lower().removeprefix("www.")
    if h in NON_APP_EXACT:
        return True
    labels = h.split(".")
    core = ".".join(labels[:-1]) if len(labels) > 1 else h
    return bool(NON_APP_RE.search(core))


ERROR_TITLES = _re.compile(r"^(|404.*|not found|page not found|error.*|index of /.*|domain .*for sale.*|"
                           r"this domain .*|parked.*|welcome to nginx.*|apache2? .*default page.*|iis windows server|"
                           r"test page.*|it works!?|coming soon|under construction|default web site page)$", _re.I)


def user_facing(probe: dict | None) -> bool:
    """HTTP/HTML check from probe_sites.py: the homepage answers with an HTML document.

    Bot challenges (Cloudflare "Just a moment", 403 with HTML) still count: real
    browsers get the site. Parked/default server pages do not.
    """
    if not probe or not probe.get("html"):
        return False
    title = (probe.get("title") or "").strip()
    if title and ERROR_TITLES.match(title) and (probe.get("status") or 200) >= 400:
        return False
    if _re.match(r"^(domain .*for sale|this domain (is|may be) for sale|parked|welcome to nginx|apache2? .*default page|it works!?)", title, _re.I):
        return False
    return True


# 0.5.2: infrastructure / ad-tech / API hosts with no page a person would open, found while naming the top 5,000.
NON_APP_EXACT |= set("""
ezviz7.com hicloudcam.com workers.dev pages.dev vkuserphoto.ru dotomi.com elasticbeanstalk.com xboxlive.com 3lift.com
aboutads.info translate.goog sentinelone.net adjust.com appspot.com ngenix.net unrulymedia.com imgsmail.ru fwmrm.net
cootlogix.com amemv.com bidmachine.io juicyscore.com liftoff.io firebaseio.com yastatic.net ioam.de enable-javascript.com
avito.st sitescout.com azurecontainerapps.io connatix.com redd.it redditstatic.com redditmedia.com m.me privacymanager.io sparteo.com
iponweb.net tribalfusion.com eskimi.com 1drv.com ogury.io mgid.com zenlogic.net adsmoloco.com adobelogin.com yximgs.com
otm-r.com optimove.net in.net snssdk.com verify.hn dropboxapi.com mediago.io emarsys.net cookieyes.com ksapisrv.com
adition.com blismedia.com eyeota.net ntppool.org cloudflarestatus.com stspg-customer.com snowflakecomputing.com simperium.com
betweendigital.com skimresources.com parastorage.com bounceexchange.com hybrid.ai insightexpressai.com consentmanager.net
senderscore.com entrust.net clinch.co atl-paas.net brandmetrics.com quicksetcloud.com appboy.com hpdaas.com amazonsilk.com
quago.io emxdgt.com cloudlinks.cn youradchoices.com counterpane.com bluecava.com smartclip.net pixad.com.tr exponea.com
adikteev.com ampproject.net atomex.net wurflcloud.com sleepycat.com dmac-solutions.net d-net.pro changeip.com myworkday.com
pythonhosted.org dler.org lenovomm.com sliide.cloud zaloapp.com attn.tv kwai.net amagi.tv scw.cloud one.one webrootcloudav.com
nvms9000.su hikvision-cctv.su loxonecloud.com your-storageshare.de your-storagebox.de splunkcloud.com forticloud.com
cloudappsecurity.com siteground.biz namefind.com buydomains.com abovedomains.com brandbucket.com expireddomains.com sedo.com
attacheatableoverlabor.com samsungapps.com samsungmobile.com shopeemobile.com hihonorcloud.com miwifi.com lgthinq.com
page.link blacktoon421.com blacktoon425.com userapi.com registrar-servers.com heytapmobi.com rayjump.com inkuai.com azure.net tizen.org cymru.com iana.org pcre.org xmlsoft.org hardened-php.net ijg.org pdflib.com sf.net
""".split())
