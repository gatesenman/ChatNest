#!/usr/bin/env python3
"""Second pass: use probe titles + host maps to shrink 'other', drop more junk."""
from __future__ import annotations
import json, re, sys
from collections import Counter
from pathlib import Path
from urllib.parse import urlparse
from classify import GROUPS, classify, domain_of

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "src/lib/catalog-data.json"
PROBE = Path("/opt/chatnest/tmp/probe/probe.jsonl")

JUNK_HOSTS = {
    "example.com", "example.org", "example.net",
    "app-measurement.com", "crashlytics.com", "awswaf.com",
    "tm-azurefd.net", "azurewebsites.net", "azurefd.net",
    "firefox-portal-detection.net", "firefox-portal-detection.com",
    "hcaptcha.com", "recaptcha.net",
    "centinel-analytica.com", "ipify.org",
    "macromedia.com", "publicnode.com",
    "wsdvs.com", "xcal.tv", "xcal.com", "mtgglobals.com", "dotaplabs.com",
    "virginm.net", "reg.com",  # too generic / empty
}

# host -> group when still in other
HOST_GROUP = {
    "t-online.de": "news",
    "android.com": "tools",
    "archive.org": "education",
    "meraki.com": "dev",
    "ubuntu.com": "dev",
    "pages.dev": "dev", "pages.cloudflare.com": "dev",
    "creativecommons.org": "education",
    "telekom.de": "life", "telekom.com": "life",
    "flickr.com": "social",
    "godaddy.com": "tools", "namecheap.com": "tools", "hichina.com": "tools",
    "kaspersky.com": "tools",
    "unity.com": "game", "unity3d.com": "game",
    "roku.com": "video",
    "vk.ru": "social", "vk.com": "social",
    "amplitude.com": "dev",
    "sciencedirect.com": "education",
    "researchgate.net": "education",
    "forbes.com": "news",
    "w3.org": "dev",
    "doi.org": "education",
    "comcast.com": "life", "xfinity.com": "life",
    "mts.ru": "life",
    "nic.ru": "tools", "nic.com": "tools",
}

TITLE_RULES = [
    ("messages", r"\b(messenger|messaging|chat app|instant message|web chat)\b|即时通信|聊天"),
    ("mail", r"\b(e-?mail|webmail|mailbox|inbox)\b|邮箱|邮件"),
    ("news", r"\b(news|newspaper|headlines|journalism|magazine|breaking)\b|新闻|资讯|时报"),
    ("video", r"\b(streaming tv|watch movies|watch videos|video streaming|live tv|smart tvs)\b|视频|影视|直播"),
    ("music", r"\b(music streaming|listen to music|podcasts)\b|音乐|播客"),
    ("game", r"\b(play games|video games|game store|gaming platform)\b|游戏"),
    ("finance", r"\b(online bank|banking|payments? platform|stock trading|crypto exchange)\b|银行|支付|证券"),
    ("selling", r"\b(online store|marketplace|shop now|ecommerce|e-commerce|add to cart)\b|商城|购物|电商"),
    ("social", r"\b(social network|social media|community platform)\b|社交|社区"),
    ("education", r"\b(university|research|scientific|library of|academic|courses? online)\b|大学|学术|图书馆"),
    ("travel", r"\b(book a (hotel|flight)|airline|car rental|ride.?hail)\b|机票|酒店|出行"),
    ("cloud", r"\b(object storage|cloud storage|file hosting)\b|网盘|云存储"),
    ("dev", r"\b(open source|developer platform|cloud-managed|documentation for developers|api platform|devops)\b|开源|开发者"),
    ("design", r"\b(graphic design|design tool|prototyping)\b|设计工具"),
    ("ai", r"\b(ai (assistant|chat|model|platform)|generative ai|llm)\b|人工智能"),
    ("tools", r"\b(domain registrar|domain names|cyber ?security|antivirus|password manager|vpn service)\b|域名注册|杀毒|安全软件"),
    ("life", r"\b(internet service|broadband|mobile carrier|telecom)\b|电信|宽带|运营商"),
]


def host_of(url: str) -> str:
    try:
        h = (urlparse(url).hostname or "").lower()
    except Exception:
        h = ""
    return h[4:] if h.startswith("www.") else h


def load_probe():
    out = {}
    if not PROBE.exists():
        return out
    for line in PROBE.open():
        line = line.strip()
        if not line:
            continue
        try:
            o = json.loads(line)
        except Exception:
            continue
        d = (o.get("d") or o.get("host") or "").lower()
        d = d[4:] if d.startswith("www.") else d
        out[d] = o
    return out


def from_title(title: str, desc: str) -> str | None:
    blob = f"{title} {desc}"
    for group, pat in TITLE_RULES:
        if re.search(pat, blob, re.I):
            return group
    return None


def main() -> int:
    data = json.loads(OUT.read_text())
    probe = load_probe()
    before = len(data["services"])
    other_before = sum(1 for s in data["services"] if s["group"] == "other")
    kept, removed, moved = [], [], Counter()
    for s in data["services"]:
        h = host_of(s.get("url") or "")
        if h in JUNK_HOSTS:
            removed.append((s.get("id"), s.get("url")))
            continue
        if s.get("group") == "other":
            if h in HOST_GROUP:
                s["group"] = HOST_GROUP[h]
                moved[s["group"]] += 1
            else:
                pr = probe.get(h) or probe.get("www." + h) or {}
                g = from_title(pr.get("title") or "", pr.get("desc") or "")
                if g:
                    s["group"] = g
                    moved[g] += 1
        kept.append(s)
    if len(kept) < 2000:
        print("ERROR too few", len(kept), file=sys.stderr)
        return 1
    by = Counter(s["group"] for s in kept)
    data["services"] = kept
    data["meta"]["count"] = len(kept)
    data["meta"]["groups"] = {g: by.get(g, 0) for g in GROUPS}
    OUT.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    print(f"kept {len(kept)} (was {before}); removed {len(removed)}; other {other_before} -> {by.get('other',0)}")
    print("moved into:", dict(moved))
    print("removed:", removed)
    print("groups:")
    for g in GROUPS:
        print(f"  {g}: {by.get(g, 0)}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
