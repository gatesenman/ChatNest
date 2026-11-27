"""Display names and short descriptors for catalog rows (0.5.2).

Order per row (curated rows keep their hand-written names):
  1. overrides052.OVERRIDES[host]            ns="o"
  2. Wikidata label of the item whose official website (P856) is the host   ns="w"
     - acronym hosts (nih.gov, cdc.gov, miit.gov.cn) keep the acronym in caps when the label's initials contain it
  3. cleaned homepage <title> / og:site_name  ns="t"
  4. Simple Icons brand title matching the domain stem   ns="s"
  5. domain stem (short stems upper-cased)     ns="f"  (fallback; counted in the report)
Subtitles: short Wikidata description (en <= 42 chars, zh <= 16 chars) else the UI shows the localized group label.
"""
from __future__ import annotations

import re

from opencc import OpenCC

from classify2 import CHALLENGE

T2S = OpenCC("t2s")
SLD = {"co", "com", "net", "org", "gov", "ac", "edu", "ne", "or", "go", "gob", "gouv", "gv", "info", "biz", "nic", "mil", "in"}
CJK = re.compile(r"[\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af]")
HAN = re.compile(r"[\u3400-\u9fff]")
STOP = {"of", "the", "and", "for", "de", "du", "des", "la", "le", "of", "&", "a", "an", "in", "on", "at", "für", "und", "y", "e", "del"}
GENERIC = re.compile(r"^(home|home ?page|welcome( to)?|official (web)?site|website|index|main page|start( page)?|portal|accueil|startseite|"
                     r"inicio|página inicial|главная( страница)?|トップ(ページ)?|ホーム|首页|主页|官网|官方网站|网站首页|登录|login|log ?in|"
                     r"sign ?in|sign ?up|untitled|default|new tab|loading\.*|redirecting\.*|online|blog|news|shop|store|search)$", re.I)
SEP = re.compile(r"\(|（|(?<=[\u3400-\u9fff])-|-(?=[\u3400-\u9fff])|\s+[|\-–—·•:：»›~/]\s+|\s*[|｜–—•·»›_]\s*|\s+-|-\s+|：|【|】|〖|〗|「|」|\s\(|\)|（|）")
SUFFIX = re.compile(r"\s*(官方网站|官方网|官网|官方|网站首页|首页|official (web)?site|official|online|homepage|home page|website)\s*$", re.I)
BADNAME = re.compile(r"just a moment|attention required|access denied|forbidden|not found|error|captcha|cloudflare|"
                     r"client challenge|verif|security check|redirect|please wait|请稍候|loading|maintenance|index of|it works|default page|"
                     r"domain (is )?for sale|parked|coming soon|under construction|welcome to nginx|iis windows|unavailable|not available|"
                     r"suspended|expired|blocked|human verification|checking your browser|ddos|人机校验|访问验证|antibot|年龄确认|"
                     r"アクセス制限|access restricted|restriction page|登录页面|最新地址|최신 접속|보안 시스템|百度一下|"
                     r"invalid dynamic link|^login\b|login$|安全验证|验证码|正在跳转|下载$", re.I)
CORP = re.compile(r",?\s+(Inc\.?|Incorporated|Corporation|Corp\.?|Group|Ltd\.?|LLC|L\.L\.C\.|AG|GmbH|S\.A\.|plc|PLC|Limited|"
                  r"Holdings|Co\.,? Ltd\.?|Joint Stock Company|SE|N\.V\.|B\.V\.)$")
INVISIBLE = re.compile(r"[\u200b-\u200f\u2060\ufeff]")


def tidy_name(name: str) -> str:
    name = INVISIBLE.sub("", name or "").strip()
    name = re.sub(r"^www\.", "", name)
    if name.startswith("The ") and CORP.search(name):
        name = name[4:]
    stripped = CORP.sub("", name).strip(" ,")
    return stripped if len(stripped) >= 2 else name


_SI: dict[str, str] | None = None
_SI_HOST: dict[str, str] = {}


def simple_icons_title(host: str) -> str | None:
    """Brand spelling from Simple Icons (title whose key equals the domain stem, or whose source URL is this site)."""
    global _SI
    if _SI is None:
        import json
        from urllib.parse import urlparse
        _SI = {}
        try:
            data = json.load(open("/workspace/chatnest/src/node_modules/simple-icons/data/simple-icons.json"))
            icons = data if isinstance(data, list) else data.get("icons", [])
        except Exception:  # noqa: BLE001
            icons = []
        for icon in icons:
            t = icon.get("title", "")
            if t:
                _SI.setdefault(key(t), t)
                src = (urlparse(icon.get("source", "")).hostname or "").removeprefix("www.")
                if src and src.count(".") == 1:
                    _SI_HOST.setdefault(src, t)
    h = host.lower().removeprefix("www.")
    st = key(stem_of(h))
    if st in _SI and len(st) >= 3:
        return _SI[st]
    return None


def stem_of(host: str) -> str:
    parts = host.lower().removeprefix("www.").split(".")[:-1]
    while len(parts) > 1 and parts[-1] in SLD:
        parts.pop()
    return parts[-1] if parts else host


def key(s: str) -> str:
    return re.sub(r"[\W_]", "", s.lower())


KNOWN_ACR = {"finra", "icrc", "npci", "nlm", "wto", "imf", "oecd", "ietf", "usps", "fema"}
_HEADS = ("my", "get", "the", "try", "use", "our", "ask", "all", "best", "top", "pro", "new")
_TAILS = tuple(sorted((
    "platform", "updates", "playground", "online", "shop", "store", "news", "mail", "bank", "group",
    "soft", "books", "book", "games", "game", "live", "part", "tips", "plays", "scribe", "vendor",
    "central", "market", "world", "today", "daily", "media", "photo", "video", "radio", "travel",
    "hotel", "health", "finance", "capital", "global", "digital", "solutions", "systems", "network",
    "portal", "cloud", "data", "tech", "labs", "studio", "design", "mobile", "express", "direct",
    "plus", "hub", "zone", "box", "pay", "cash", "card", "point", "line", "link", "site", "page",
    "blog", "wiki", "forum", "chat", "apps", "app", "info", "city", "land", "house", "works",
    "watch", "share", "base", "time", "space", "press", "post", "cast", "flow", "center", "centre",
    "service", "services",
), key=len, reverse=True))


def split_compound(st: str) -> list[str]:
    """Split myherbalife / chocolateplatform into readable words when the join is obvious."""
    s = (st or "").lower()
    if not s:
        return []
    if "-" in s or "_" in s:
        return [p for p in re.split(r"[-_]", s) if p]
    for h in _HEADS:
        if s.startswith(h) and len(s) - len(h) >= 3:
            return [h] + split_compound(s[len(h):])
    for t in _TAILS:
        if s.endswith(t) and len(s) - len(t) >= 3:
            return split_compound(s[:-len(t)]) + [t]
    return [s]


def fallback_name(host: str) -> str:
    st = stem_of(host)
    if st.lower() in KNOWN_ACR:
        return st.upper()
    if st.lower() in {"word", "blog", "shop", "news", "mail", "game", "play", "live", "home", "city", "bank", "page", "book", "film", "food", "star", "tips"}:
        return st[:1].upper() + st[1:]
    if st.isalpha() and len(st) <= 4 and not re.search(r"[aeiouy]{2}", st):
        return st.upper()
    parts = split_compound(st)
    return " ".join(p[:1].upper() + p[1:] for p in parts) if parts else host


def is_fallback_like(name: str, host: str) -> bool:
    """True when a name is just the capitalised domain stem (what the 0.5.1 catalog showed for 'Nih', 'Gob')."""
    return name == fallback_name(host) or name == stem_of(host).capitalize()


def initials(label: str) -> str:
    words = [w for w in re.split(r"[\s\-]+", re.sub(r"[^\w\s\-]", " ", label)) if w and w.lower() not in STOP]
    return "".join(w[0] for w in words).lower()


def acronym_case(host: str, label: str) -> str | None:
    st = stem_of(host)
    if not (st.isalpha() and 2 <= len(st) <= 6):
        return None
    if label.replace(".", "").lower() == st:
        return label if label.isupper() else None
    ini = initials(label)
    if len(ini) >= len(st) and st in ini:
        return st.upper()
    return None


def simp(s: str) -> str:
    return T2S.convert(s or "").strip()


def zh_short(label: str, aliases: list[str]) -> str:
    """Simplified Chinese name: the label, or the shortest common alias when the label is a long legal name."""
    label = simp(label)
    cands = [simp(a) for a in aliases if HAN.search(a or "") and not re.search(r"[A-Za-z]", a or "")]
    if label and len(label) <= 12:
        return label
    # Only abbreviations of the label itself (工信部 from 中华人民共和国工业和信息化部), never unrelated aliases.
    short = sorted({a for a in cands if 3 <= len(a) < len(label or "x" * 99) and label and set(a) <= set(label)}, key=len)
    return short[0] if short else label


def clean_title(title: str, site: str, host: str) -> str | None:
    st = key(stem_of(host))
    cands = []
    for raw in ([site] if site else []) + [title or ""]:
        raw = re.sub(r"\s+", " ", INVISIBLE.sub("", raw or "")).strip()
        if not raw or CHALLENGE.search(raw) or BADNAME.search(raw):
            continue
        parts = [s for s in SEP.split(raw) if s and s.strip()]
        for seg in ([raw] if len(parts) <= 1 else []) + parts:
            seg = SUFFIX.sub("", seg.strip(" -|·:,.")).strip()
            seg = re.sub(r"^(welcome to( the)?|bienvenue sur|willkommen bei|欢迎(来到|访问))\s*", "", seg, flags=re.I).strip()
            seg = re.sub(r"[®™©]", "", seg).strip()
            bare = re.sub(r"\.(com|net|org|ru|io|cn|de|jp|co|uk|fr|br|in|it|es|pl|me|tv|ai|app)$", "", seg, flags=re.I)
            if len(bare) >= 4:
                seg = bare
            if not seg or GENERIC.match(seg) or len(seg) > 40 or BADNAME.search(seg):
                continue
            cands.append(seg)
    if not cands:
        return None
    match = [c for c in cands if key(c) and (key(c) == st or (key(c).startswith(st) and len(key(c)) <= len(st) + 10)
                                              or (st.startswith(key(c)) and len(key(c)) >= 3)
                                              or (key(c).endswith(st) and len(st) >= 4))]
    if match:
        exact = [c for c in match if key(c) == st]
        return min(exact or match, key=len)
    cjk = [c for c in cands if CJK.search(c) and len(c) <= 12 and not re.search(r"[。！？，、；]", c)]
    if cjk:
        return cjk[0] if not site else min(cjk, key=len)
    if site and len(site) <= 30 and not GENERIC.match(site):
        return SUFFIX.sub("", site).strip() or None
    first = cands[0] if cands[0] != (title or "").strip() or len(cands) == 1 else cands[1] if len(cands) > 1 else cands[0]
    if len(first.split()) <= 4 and len(first) <= 28:
        return first
    return None


def short_en_desc(d: str) -> str | None:
    d = (d or "").strip()
    if not d or len(d) > 42 or re.search(r"\b(wikimedia|disambiguation|category)\b", d, re.I):
        return None
    return d[0].upper() + d[1:]


def short_zh_desc(d: str) -> str | None:
    d = simp(d)
    if not d or not HAN.search(d) or len(d) > 16 or re.search(r"[。；]|维基", d):
        return None
    return d


CN_HOST = re.compile(r"\.(cn|hk|tw|mo)$|\.com\.(cn|hk|tw)$")


def resembles(label: str, host: str, title_name: str | None) -> bool:
    """Is this Wikidata item about the site (not a random item that lists the URL)?"""
    st = key(stem_of(host))
    k = key(label)
    if not k:
        return False
    if st in k or (k in st and len(k) >= 3) or acronym_case(host, label):
        return True
    if title_name and (key(title_name) in k or k in key(title_name)) and min(len(k), len(key(title_name))) >= 3:
        return True
    # shared 4-gram
    return any(st[i:i + 4] in k for i in range(max(0, len(st) - 3))) if len(st) >= 4 else False


def tidy_label(label: str) -> str:
    if "." in label and label[:1].islower():
        return label[:1].upper() + label[1:]  # alibaba.com -> Alibaba.com
    return label


def choose(entry: dict, probe: dict | None, wd: dict | None, override: tuple | None) -> dict:
    """Return {name, nameZh, sub?, subZh?, ns} for one non-curated row."""
    host = (entry.get("iconHost") or re.sub(r"^https?://", "", entry["url"]).split("/")[0]).lower().removeprefix("www.")
    p = probe or {}
    wd = wd or {}
    title_name = clean_title(p.get("title", ""), p.get("site", ""), host)
    out: dict = {}
    wd_ok = False
    if override:
        en, zh = override[0], override[1] if len(override) > 1 and override[1] else override[0]
        out.update(name=en, nameZh=zh, ns="o")
        if len(override) > 2 and override[2]:
            out["sub"] = override[2]
        if len(override) > 3 and override[3]:
            out["subZh"] = override[3]
    elif (wd.get("en") or wd.get("zh")) and (wd.get("via") in ("search", "path") or resembles(wd.get("en") or "", host, title_name)) \
            and not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)+", wd.get("en") or ""):
        label = tidy_label(wd.get("en") or "")
        wd_ok = True
        acr = acronym_case(host, label) if label else None
        if acr:
            en = acr
        elif label and len(label) <= 28:
            en = label
        elif label and stem_of(host).isalpha() and len(stem_of(host)) <= 4:
            en = stem_of(host).upper()  # nrk.no -> NRK (label: Norwegian Broadcasting Corporation)
        elif title_name and not CJK.search(title_name):
            en = title_name
        else:
            en = label or title_name or fallback_name(host)
        zh = zh_short(wd.get("zh", ""), wd.get("za", [])) if (wd.get("zh") or wd.get("za")) else ""
        # Chinese labels of global Latin brands are often machine coinages (OpenAI -> 开放人工智能); use them for
        # Chinese sites, institutions and media, keep the brand spelling otherwise.
        zh_ok = bool(CN_HOST.search(host) or acr or (title_name and HAN.search(title_name))
                     or entry.get("group") in ("gov", "education", "news", "health", "bank")
                     or (entry.get("rank") or 10**7) <= 1000 and entry.get("china"))
        if not zh_ok:
            zh = ""
        out.update(name=en, nameZh=zh or en, ns="w")
        if en != label and label and len(label) <= 42 and en.isupper():
            out["sub"] = label
    elif title_name:
        en = title_name
        out.update(name=en, nameZh=en, ns="t")
        if CJK.search(en):
            # Latin name for the English UI when the title is CJK: keep the CJK title (brands read that way) unless the stem matches.
            out["name"] = en
    elif simple_icons_title(host):
        si = simple_icons_title(host)
        out.update(name=si, nameZh=si, ns="s")
    else:
        out.update(name=fallback_name(host), nameZh=fallback_name(host), ns="f")
    # A zh_names.py mapping (hand-made table) beats a generic choice.
    old_zh = entry.get("nameZh") or ""
    if out["ns"] != "o" and HAN.search(old_zh) and old_zh != entry.get("name"):
        out["nameZh"] = old_zh
    if out["ns"] == "t" and title_name and HAN.search(title_name):
        out["nameZh"] = simp(title_name) if not re.search(r"[\u3040-\u30ff]", title_name) else title_name
    if "sub" not in out and wd_ok:
        s = short_en_desc(wd.get("de", ""))
        if s:
            out["sub"] = s
    if "subZh" not in out and wd_ok:
        s = short_zh_desc(wd.get("dz", ""))
        if s:
            out["subZh"] = s
    out["name"] = tidy_name(out["name"]) or out["name"]
    out["nameZh"] = tidy_name(out.get("nameZh") or out["name"]) or out["name"]
    if out["name"] == out.get("sub"):
        out.pop("sub")
    return out
