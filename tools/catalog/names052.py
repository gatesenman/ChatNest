"""Display names and short descriptors for catalog rows (0.5.2).

Order per row (curated rows keep their hand-written names):
  1. overrides052.OVERRIDES[host]            ns="o"
  2. Wikidata label of the item whose official website (P856) is the host   ns="w"
     - acronym hosts (nih.gov, cdc.gov, miit.gov.cn) keep the acronym in caps when the label's initials contain it
  3. cleaned homepage <title> / og:site_name  ns="t"
  4. domain stem (short stems upper-cased)     ns="f"  (fallback; counted in the report)
Subtitles: short Wikidata description (en <= 42 chars, zh <= 16 chars) else the UI shows the localized group label.
"""
from __future__ import annotations

import re

from opencc import OpenCC

from classify2 import CHALLENGE

T2S = OpenCC("t2s")
SLD = {"co", "com", "net", "org", "gov", "ac", "edu", "ne", "or", "go", "gob", "gouv", "gv", "info", "biz", "nic", "mil"}
CJK = re.compile(r"[\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af]")
HAN = re.compile(r"[\u3400-\u9fff]")
STOP = {"of", "the", "and", "for", "de", "du", "des", "la", "le", "of", "&", "a", "an", "in", "on", "at", "für", "und", "y", "e", "del"}
GENERIC = re.compile(r"^(home|home ?page|welcome( to)?|official (web)?site|website|index|main page|start( page)?|portal|accueil|startseite|"
                     r"inicio|página inicial|главная( страница)?|トップ(ページ)?|ホーム|首页|主页|官网|官方网站|网站首页|登录|login|log ?in|"
                     r"sign ?in|sign ?up|untitled|default|new tab|loading\.*|redirecting\.*|online|blog|news|shop|store|search)$", re.I)
SEP = re.compile(r"\s+[|\-–—·•:：»›~/]\s+|\s*[|｜–—•·»›_]\s*|\s+-|-\s+|：|【|】|〖|〗|「|」|\s\(|\)|（|）")
SUFFIX = re.compile(r"\s*(官方网站|官方网|官网|官方|网站首页|首页|official (web)?site|official|online|homepage|home page|website)\s*$", re.I)
BADNAME = re.compile(r"just a moment|attention required|access denied|forbidden|not found|error|captcha|cloudflare|"
                     r"client challenge|verif|security check|redirect|please wait|请稍候|loading|maintenance|index of|it works|default page|"
                     r"domain (is )?for sale|parked|coming soon|under construction|welcome to nginx|iis windows", re.I)


def stem_of(host: str) -> str:
    parts = host.lower().removeprefix("www.").split(".")[:-1]
    while len(parts) > 1 and parts[-1] in SLD:
        parts.pop()
    return parts[-1] if parts else host


def key(s: str) -> str:
    return re.sub(r"[\W_]", "", s.lower())


def fallback_name(host: str) -> str:
    st = stem_of(host)
    if st.isalpha() and len(st) <= 4 and not re.search(r"[aeiouy]{2}", st):
        return st.upper()
    return " ".join(p[:1].upper() + p[1:] for p in re.split(r"[-_]", st) if p) or host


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
    if label and len(label) <= 8:
        return label
    short = sorted({a for a in cands if 3 <= len(a) < len(label or "x" * 99)}, key=len)
    return short[0] if short else label


def clean_title(title: str, site: str, host: str) -> str | None:
    st = key(stem_of(host))
    cands = []
    for raw in ([site] if site else []) + [title or ""]:
        raw = re.sub(r"\s+", " ", raw or "").strip()
        if not raw or CHALLENGE.search(raw) or BADNAME.search(raw):
            continue
        for seg in [raw] + [s for s in SEP.split(raw) if s]:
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
    cjk = [c for c in cands if CJK.search(c) and len(c) <= 16]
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


def choose(entry: dict, probe: dict | None, wd: dict | None, override: tuple | None) -> dict:
    """Return {name, nameZh, sub?, subZh?, ns} for one non-curated row."""
    host = (entry.get("iconHost") or re.sub(r"^https?://", "", entry["url"]).split("/")[0]).lower().removeprefix("www.")
    p = probe or {}
    wd = wd or {}
    title_name = clean_title(p.get("title", ""), p.get("site", ""), host)
    out: dict = {}
    if override:
        en, zh = override[0], override[1] if len(override) > 1 and override[1] else override[0]
        out.update(name=en, nameZh=zh, ns="o")
        if len(override) > 2 and override[2]:
            out["sub"] = override[2]
        if len(override) > 3 and override[3]:
            out["subZh"] = override[3]
    elif wd.get("en") or wd.get("zh"):
        label = wd.get("en") or ""
        acr = acronym_case(host, label) if label else None
        if acr:
            en = acr
        elif label and len(label) <= 28:
            en = label
        elif title_name and not CJK.search(title_name):
            en = title_name
        else:
            en = label or title_name or fallback_name(host)
        zh = zh_short(wd.get("zh", ""), wd.get("za", [])) if (wd.get("zh") or wd.get("za")) else ""
        out.update(name=en, nameZh=zh or en, ns="w")
        if acr and label and len(label) <= 42:
            out["sub"] = label
    elif title_name:
        en = title_name
        out.update(name=en, nameZh=en, ns="t")
        if CJK.search(en):
            # Latin name for the English UI when the title is CJK: keep the CJK title (brands read that way) unless the stem matches.
            out["name"] = en
    else:
        out.update(name=fallback_name(host), nameZh=fallback_name(host), ns="f")
    # A zh_names.py mapping (hand-made table) beats a generic choice.
    old_zh = entry.get("nameZh") or ""
    if out["ns"] != "o" and HAN.search(old_zh) and old_zh != entry.get("name"):
        out["nameZh"] = old_zh
    if out["ns"] == "t" and title_name and HAN.search(title_name):
        out["nameZh"] = simp(title_name) if not re.search(r"[\u3040-\u30ff]", title_name) else title_name
    if "sub" not in out:
        s = short_en_desc(wd.get("de", ""))
        if s:
            out["sub"] = s
    if "subZh" not in out:
        s = short_zh_desc(wd.get("dz", ""))
        if s:
            out["subZh"] = s
    if out["name"] == out.get("sub"):
        out.pop("sub")
    return out
