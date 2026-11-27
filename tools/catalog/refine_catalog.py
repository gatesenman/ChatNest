#!/usr/bin/env python3
"""0.5.1 catalog refinement: every row is a real web page with a real icon.

Input : src/lib/catalog-data.json (0.5.0, 20,009 rows), Tranco 947P2, NetAPI
        China, homepage probes (probe_sites.py), UT1 category lists.
Output: src/lib/catalog-data.json, /opt/chatnest/icon-pack/icons.pack,
        /opt/chatnest/icon-pack/{report.json,missing.txt,removed.tsv}

1. Drop rows that are not apps: UT1 adult/malware/ads/redirector lists, adult
   titles, known infra hosts, and hosts whose homepage is not HTML (probe) and
   that are neither curated, top-3000, nor Chinese.
2. Resolve an icon for every remaining row (icons051.py). Rows with no icon
   anywhere are dropped (curated rows are reported instead).
3. Backfill with the next-ranked Tranco/NetAPI sites that pass the same checks
   and do have an icon, until the catalog holds >= 20,000 rows.
4. Remove same-brand duplicates; label regional storefronts by country.
5. Re-classify by host patterns, UT1 categories, and homepage title/description.
"""
from __future__ import annotations

import json
import re
import sys
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

import build_catalog as bc
import build_catalog_20k as b20
import icons051 as I
from classify2 import CHALLENGE, NEW_GROUPS, classify2, classify_fallback, classify_wd, is_adult
from exclusions import NON_APP_EXACT, is_excluded, non_app_host, user_facing
from zh_names import name_zh

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "src/lib/catalog-data.json"
PROBE = Path("/opt/chatnest/probe/probe.jsonl")
CAND = Path("/opt/chatnest/probe/hosts-cand.txt")
CAND2 = Path("/opt/chatnest/probe/hosts-cand2.txt")  # next 5,000 Tranco hosts (ranks ~33k-38k)
UT1 = Path("/opt/chatnest/ut1/blacklists")
OUT = Path("/opt/chatnest/icon-pack")
TARGET = 20000
BUFFER = 30
TODAY = "2026-11-27"

ADULT_OK = {"vice.com", "menshealth.com", "womenshealthmag.com", "bustle.com", "cosmopolitan.com", "healthline.com", "webmd.com", "plannedparenthood.org"}
UT1_BAD = {"adult", "malware", "phishing", "dynamic-dns"}
UT1_GROUP = {"audio-video": "video", "bank": "bank", "bitcoin": "finance", "blog": "news", "celebrity": "news",
             "chat": "messages", "cooking": "life", "dating": "social", "educational_games": "education",
             "filehosting": "cloud", "financial": "finance", "forums": "social", "games": "game",
             "jobsearch": "work", "manga": "video", "mobile-phone": "tech", "press": "news", "radio": "music",
             "shopping": "shopping", "social_networks": "social", "sports": "sports", "translation": "tools",
             "webmail": "mail", "download": "tools", "vpn": "tools", "webhosting": "dev", "ai": "ai",
             "astrology": "life", "associations_religieuses": "life", "hacking": "dev",
             "remote-control": "tools", "sexual_education": "health", "child": "education",
             "gambling": "game", "arjel": "game", "lingerie": "shopping",
             "redirector": "tools", "strong_redirector": "tools", "strict_redirector": "tools", "doh": "tools",
             "residential-proxies": "tools", "shortener": "tools", "publicite": "business", "warez": "tools",
             "cryptojacking": "finance"}
GENERIC_SITE = re.compile(r"^(home|homepage|index|welcome|login|sign in|首页|主页|登录|官网|official site|website|"
                          r"web site|just a moment.*|access denied|403 forbidden|attention required.*)$", re.I)
CC_NAMES = {"br": "BR", "sg": "SG", "my": "MY", "ph": "PH", "vn": "VN", "th": "TH", "id": "ID", "tw": "TW",
            "jp": "JP", "kr": "KR", "de": "DE", "fr": "FR", "uk": "UK", "it": "IT", "es": "ES", "ca": "CA",
            "au": "AU", "in": "IN", "mx": "MX", "nl": "NL", "pl": "PL", "tr": "TR", "ru": "RU", "cn": "CN",
            "hk": "HK", "ae": "AE", "sa": "SA", "ar": "AR", "cl": "CL", "co": "CO", "se": "SE", "be": "BE",
            "ch": "CH", "at": "AT", "pt": "PT", "ie": "IE", "nz": "NZ", "za": "ZA", "eg": "EG", "pk": "PK"}


def host_of(e: dict) -> str:
    return (e.get("iconHost") or b20.host_of(e["url"]) or "").lower().removeprefix("www.")


def load_probe() -> dict[str, dict]:
    out = {}
    for line in PROBE.read_text().splitlines():
        try:
            r = json.loads(line)
        except Exception:
            continue
        out[r["host"]] = r
    return out


def load_ut1(hosts: set[str]) -> dict[str, set[str]]:
    want = set(hosts) | {bc.apex(h) for h in hosts}
    cats: dict[str, set[str]] = {}
    for d in sorted(UT1.iterdir()):
        f = d / "domains"
        if not f.exists():
            continue
        cat = d.name
        if cat not in UT1_BAD and cat not in UT1_GROUP:
            continue
        with f.open(errors="ignore") as fh:
            for line in fh:
                dom = line.strip().lower()
                if dom in want:
                    cats.setdefault(dom, set()).add(cat)
    return cats


def ut1_cats(host: str, cats: dict[str, set[str]]) -> set[str]:
    return cats.get(host, set()) | cats.get(bc.apex(host), set())


def is_cn(host: str) -> bool:
    return host.endswith(".cn") or ".com.cn" in host


def site_name(probe: dict | None) -> str:
    if not probe:
        return ""
    for key in ("site",):
        v = (probe.get(key) or "").strip()
        if 2 <= len(v) <= 24 and not GENERIC_SITE.match(v) and not re.search(r"[|–—<>]", v):
            return v
    return ""


def main() -> int:
    t0 = time.time()
    data = json.loads(CATALOG.read_text())
    meta = data["meta"]
    current = data["services"]
    curated_urls = {r["url"].rstrip("/").lower() for r in bc.load_curated()} | {r["url"].rstrip("/").lower() for r in b20.parse_must()}
    for e in current:
        if e["url"].rstrip("/").lower() in curated_urls:
            e["curated"] = True
    probe = load_probe()
    tranco = b20.load_tranco()
    china = b20.load_china()
    cand_hosts = [h for f in (CAND, CAND2) if f.exists() for h in f.read_text().splitlines() if h.strip()]
    all_hosts = {host_of(e) for e in current} | set(cand_hosts)
    cats = load_ut1(all_hosts)
    print(f"current={len(current)} candidates={len(cand_hosts)} probes={len(probe)} ut1-hits={len(cats)}", flush=True)

    removed: list[tuple[str, str, str]] = []

    def verdict(host: str, curated: bool, rank: int, title_text: str) -> str | None:
        """Reason to drop, or None to keep (pending an icon)."""
        p = probe.get(host)
        c = ut1_cats(host, cats)
        if curated:
            return None
        if c & UT1_BAD:
            return "ut1:" + ",".join(sorted(c & UT1_BAD))
        if is_adult(host, title_text) and host not in ADULT_OK:
            return "adult"
        if host in NON_APP_EXACT:
            return "infra"
        uf = user_facing(p)
        if not uf and non_app_host(host):
            return "infra-no-page"
        if not uf and not (is_cn(host) or rank <= 3000):
            return "no-page"
        return None

    keep: list[dict] = []
    for e in current:
        h = host_of(e)
        p = probe.get(h) or {}
        text = " ".join([p.get("title", ""), p.get("desc", ""), p.get("kw", "")])
        why = verdict(h, bool(e.get("curated")), e.get("rank") or 10**7, text)
        if why:
            removed.append((e["id"], h, why))
        else:
            keep.append(e)
    print(f"kept {len(keep)} removed {len(removed)} {Counter(r[2].split(':')[0] for r in removed)}", flush=True)

    # Candidate backfill rows (rank order), same checks plus a real homepage.
    used = {host_of(e) for e in keep} | {bc.apex(host_of(e)) for e in keep}
    taken = {e["id"] for e in current}
    cands: list[dict] = []
    for h in cand_hosts:
        if h in used or bc.apex(h) in used or is_excluded(h):
            continue
        p = probe.get(h)
        if not user_facing(p):
            continue
        text = " ".join([p.get("title", ""), p.get("desc", ""), p.get("kw", "")])
        rank = b20.blended_rank(h, tranco, china)
        if verdict(h, False, rank, text):
            continue
        title = site_name(p) or bc.title_from_domain(h)
        eid = bc.make_id(h.split(".")[0] if h.split(".")[0] not in taken else h, taken)
        zh = name_zh(h, title)
        cands.append({
            "id": eid, "name": title, "nameZh": zh, "url": f"https://{h}/", "color": bc.color_for(h, None),
            "group": "other", "keepAwake": False, "quiet": False,
            "keywords": bc.keywords_for(title, zh, h, ""), "icon": eid, "iconHost": h, "rank": rank,
        })
        used.add(h)
        used.add(bc.apex(h))
    need_extra = TARGET + BUFFER - len(keep)
    print(f"backfill candidates {len(cands)}, need about {need_extra}", flush=True)

    # Wikidata logos for hosts the fast chain is likely to miss (no cached icon, no html icon link).
    def fast_known(h: str) -> bool:
        return (I.HOSTS / f"{h}.webp").exists() or (I.OLD_CACHE / f"{h}.bin").exists()
    wd_hosts = [host_of(e) for e in keep if not fast_known(host_of(e))]
    print(f"wikidata prefetch {len(wd_hosts)} hosts", flush=True)
    I.wikidata_prefetch(wd_hosts)
    print(f"wikidata logos for {len(I.WIKI)} hosts ({time.time()-t0:.0f}s)", flush=True)

    blobs: dict[str, bytes] = {}
    sources: Counter = Counter()

    def run(rows: list[dict], label: str) -> None:
        done = 0
        with ThreadPoolExecutor(max_workers=48) as pool:
            futs = {pool.submit(I.resolve_entry, e, probe.get(host_of(e))): e for e in rows}
            for fut in as_completed(futs):
                e = futs[fut]
                try:
                    blob, src = fut.result()
                except Exception:
                    blob, src = None, ""
                if blob:
                    blobs[e["id"]] = blob
                    sources[src] += 1
                done += 1
                if done % 1000 == 0:
                    print(f"{label} {done}/{len(rows)} packed={len(blobs)} {time.time()-t0:.0f}s", flush=True)

    run(keep, "icons-current")
    no_icon = [e for e in keep if e["id"] not in blobs]
    curated_missing = [e for e in no_icon if e.get("curated")]
    for e in no_icon:
        if not e.get("curated"):
            removed.append((e["id"], host_of(e), "no-icon"))
    keep = [e for e in keep if e["id"] in blobs or e.get("curated")]
    print(f"current with icon {sum(1 for e in keep if e['id'] in blobs)}; curated missing {[e['id'] for e in curated_missing]}", flush=True)

    # Backfill in rank order, in slices, until the target holds.
    added = 0
    pos = 0
    while len(keep) < TARGET + BUFFER and pos < len(cands):
        want = TARGET + BUFFER - len(keep)
        batch = cands[pos:pos + int(want * 1.4) + 50]
        pos += len(batch)
        run(batch, "icons-backfill")
        for e in batch:
            if e["id"] in blobs and len(keep) < TARGET + BUFFER:
                keep.append(e)
                added += 1
    print(f"backfilled {added}; total {len(keep)}", flush=True)

    # Display names (0.5.2): override > Wikidata label > cleaned <title> > domain stem. Curated rows keep theirs.
    import names052 as NM
    import overrides052 as OV
    import wikidata_names as WN
    wdn = WN.load()
    import wikidata_search as WS
    wds = WS.load()  # verified by P856 registrable domain, for hosts the exact P856 match missed
    name_src: Counter = Counter()

    def wd_of(h: str) -> dict:
        h = h.removeprefix("www.")
        if wdn.get(h):
            return wdn[h]
        if wds.get(h):
            return wds[h]
        if h.split(".", 1)[0] in ("m", "web", "app", "en", "global") and h != bc.apex(h):
            return wdn.get(bc.apex(h)) or {}
        return {}

    def name_row(e: dict) -> None:
        h = host_of(e).removeprefix("www.")
        if e.get("curated"):
            e["ns"] = "c"
            if e["id"] in OV.HINT_ZH:
                e["hintZh"] = OV.HINT_ZH[e["id"]]
        else:
            got = NM.choose(e, probe.get(h) or probe.get("www." + h), wd_of(h), OV.OVERRIDES.get(h))
            for k in ("sub", "subZh"):
                e.pop(k, None)
            e.update(got)
            extra = " ".join(x for x in (got["name"], got.get("nameZh", "")) if x and x.lower() not in e["keywords"].lower())
            if extra:
                e["keywords"] = (e["keywords"] + " " + extra).strip()
        name_src[e["ns"]] += 1

    for e in keep:
        name_row(e)

    # Brand family: a fallback-named regional/mirror domain takes the brand name of its well-named sibling
    # (amazon.es -> Amazon, later suffixed "ES"; mercadolibre.com.ar -> Mercado Libre).
    def brand_names(rows: list[dict]) -> dict[str, dict]:
        fam: dict[str, dict] = {}
        for e in sorted(rows, key=lambda e: e.get("rank") or 10**7):
            if e.get("ns") in ("c", "o", "w", "s", "t") and NM.key(e["name"]).startswith(NM.key(NM.stem_of(host_of(e)))):
                fam.setdefault(NM.key(NM.stem_of(host_of(e))), e)
        return fam

    GENERIC_FAMILY = {"gov", "gob", "gouv", "govt", "nic", "moe", "mof", "moh", "mfa", "mod", "rt", "edu", "uni", "my", "web", "app", "online"}

    def adopt_family(e: dict, fam: dict[str, dict]) -> None:
        sib = fam.get(NM.key(NM.stem_of(host_of(e))))
        h = host_of(e)
        if NM.stem_of(h) in GENERIC_FAMILY or re.search(r"(^|\.)(gov|gob|gouv|govt|go|gc|mil|edu|ac)\.", h):
            return  # gov.il is not GOV.UK, moe.gov.cn is not MoeVideo, nic.cz is not NIC.DO
        if e.get("ns") == "f" and sib is not None and sib is not e:
            e["name"], e["nameZh"], e["ns"] = sib["name"], sib.get("nameZh") or sib["name"], "b"
            for k in ("sub", "subZh"):
                if sib.get(k):
                    e[k] = sib[k]

    family = brand_names(keep)
    for e in keep:
        adopt_family(e, family)

    # Same-organisation duplicates only. Two rows with one display name merge when they are provably one organisation:
    # same Wikidata item, or the same brand label (google.com / google.co.il, case-battle / casebattle), or a curated row
    # claiming its own name for a site with no Wikidata identity of its own (gmail.com -> Gmail). Different Wikidata
    # items never merge (nature.com vs nature.org). Regional marketplaces stay separate and get a country suffix.
    def norm(name: str) -> str:
        return re.sub(r"[\W_]", "", name.lower())  # keep every script (Cyrillic, Arabic, kana...)
    REGIONAL_OK = {"leroymerlin", "decathlon", "carrefour", "amazon", "ebay", "shopee", "lazada", "mercadolibre", "mercadolivre", "olx", "rakuten", "zalando",
                   "ikea", "walmart", "aliexpress", "temu", "shein", "jumia", "noon", "tokopedia", "flipkart", "vinted",
                   "leboncoin", "allegro", "trendyol", "coupang", "etsy", "booking", "idealista", "craigslist"}

    # hand-checked: same stem, different organisation (Copernicus Publications vs EU Copernicus programme)
    DISTINCT_ORGS = {"copernicus.org", "nature.org", "wb.gov.in", "bt.co", "eu.com", "shkola.in.ua",
                     "topstepx.com", "gitea.dev", "plusgrade.com", "lightning.com", "wb.ru"}

    def label_of(e: dict) -> str:
        return NM.stem_of(host_of(e)).replace("-", "")

    def qid_of(e: dict) -> str:
        return wd_of(host_of(e)).get("q", "")

    from io import BytesIO
    from PIL import Image
    ahash_cache: dict[str, int | None] = {}

    def ahash(eid: str) -> int | None:
        if eid not in ahash_cache:
            blob = blobs.get(eid)
            try:
                im = Image.open(BytesIO(blob)).convert("RGBA").resize((8, 8))
                bg = Image.new("RGBA", im.size, (255, 255, 255, 255))
                px = list(Image.alpha_composite(bg, im).convert("L").getdata())
                avg = sum(px) / len(px)
                ahash_cache[eid] = sum(1 << i for i, v in enumerate(px) if v > avg)
            except Exception:  # noqa: BLE001
                ahash_cache[eid] = None
        return ahash_cache[eid]

    def same_icon(e: dict, k: dict) -> bool:
        a, b = ahash(e["id"]), ahash(k["id"])
        return a is not None and b is not None and bin(a ^ b).count("1") <= 12

    def name_in_host(e: dict, k: dict) -> bool:
        # gmail.com -> Gmail, onedrive.com -> OneDrive, chinamobile.com -> China Mobile (not topstepx.com -> X)
        cur, other = (k, e) if k.get("curated") else (e, k)
        n, lab = norm(cur.get("name", "")), label_of(other)
        return len(n) >= 4 and len(lab) >= 4 and (n == lab or n in lab and len(n) * 2 >= len(lab) or lab in n and len(lab) * 2 >= len(n))

    merge_kind: Counter = Counter()
    merged_log: list = []

    # Hotmail is Outlook. Distinct from nature.com / nature.org (different stems stay unless proven).
    CANON_HOST = {
        "hotmail.com": "outlook.live.com",
        "hotmail.co.uk": "outlook.live.com",
        "hotmail.fr": "outlook.live.com",
        "outlook.com": "outlook.live.com",
    }

    def canon_host(h: str) -> str:
        return CANON_HOST.get(h, h)

    def same_org(e: dict, k: dict) -> bool:
        if canon_host(host_of(e)) == canon_host(host_of(k)) or bc.apex(host_of(e)) == bc.apex(host_of(k)):
            merge_kind["same-domain"] += 1
            return True
        if host_of(e) in DISTINCT_ORGS or host_of(k) in DISTINCT_ORGS:
            return False
        if label_of(e) in REGIONAL_OK and label_of(e) == label_of(k):
            return False  # separate regional stores (Amazon DE, OLX PL) stay, with a country suffix
        qa, qb = qid_of(e), qid_of(k)
        if qa and qb:
            if qa == qb:
                merge_kind["same-wikidata-item"] += 1
            return qa == qb
        if label_of(e) == label_of(k) and same_icon(e, k):
            merge_kind["same-brand-label+icon"] += 1  # google.de / google.com; not copernicus.org / copernicus.eu
            return True
        if ((k.get("curated") and not qa) or (e.get("curated") and not qb)) and (same_icon(e, k) or name_in_host(e, k)):
            merge_kind["curated-name"] += 1  # gmail.com -> Gmail; a same-stem different-logo site (copernicus.org) is another org
            merged_log.append((e["id"], host_of(e), k["id"], host_of(k)))
            return True
        return False

    keep.sort(key=lambda e: (0 if e.get("curated") else 1, e.get("rank") or 10**7))
    by_norm: dict[str, list[dict]] = {}
    deduped = []

    seen_urls: dict[str, dict] = {}

    def admit(e: dict, reason: str) -> bool:
        u = e["url"].lower().rstrip("/").replace("://www.", "://")
        if u in seen_urls:
            removed.append((e["id"], host_of(e), f"{reason}:{seen_urls[u]['id']}"))
            return False
        n = norm(e["name"]) or e["id"]
        hit = next((k for k in by_norm.get(n, []) if same_org(e, k)), None)
        if hit:
            removed.append((e["id"], host_of(e), f"{reason}:{hit['id']}"))
            return False
        by_norm.setdefault(n, []).append(e)
        seen_urls[u] = e
        return True

    for e in keep:
        if admit(e, "duplicate-of"):
            deduped.append(e)
    keep = deduped
    # Regional storefronts of one brand: label by country.
    by_name: dict[str, list[dict]] = {}
    for e in keep:
        by_name.setdefault(norm(e["name"]), []).append(e)
    GENERIC_TLD = {"co", "io", "ai", "me", "tv", "gg", "cc", "ly", "fm", "to", "sh", "ws", "la", "so", "vc", "gl", "im", "ag",
                   "sc", "su", "pw", "nu", "tk", "ml", "ga", "cf", "gq", "app", "dev"}
    CC_ZH = {"DE": "德国", "UK": "英国", "GB": "英国", "JP": "日本", "FR": "法国", "IT": "意大利", "ES": "西班牙", "CA": "加拿大",
             "AU": "澳大利亚", "BR": "巴西", "MX": "墨西哥", "IN": "印度", "SG": "新加坡", "MY": "马来西亚", "PH": "菲律宾",
             "VN": "越南", "TH": "泰国", "ID": "印尼", "TW": "台湾", "HK": "香港", "KR": "韩国", "NL": "荷兰", "PL": "波兰",
             "TR": "土耳其", "SA": "沙特", "AE": "阿联酋", "SE": "瑞典", "BE": "比利时", "AR": "阿根廷", "CL": "智利", "CO": "哥伦比亚",
             "PE": "秘鲁", "RU": "俄罗斯", "UA": "乌克兰", "CZ": "捷克", "PT": "葡萄牙", "CH": "瑞士", "AT": "奥地利", "IE": "爱尔兰",
             "ZA": "南非", "EG": "埃及", "NZ": "新西兰", "CN": "中国", "RO": "罗马尼亚", "HU": "匈牙利", "GR": "希腊", "DK": "丹麦",
             "NO": "挪威", "FI": "芬兰", "LT": "立陶宛", "LU": "卢森堡", "SK": "斯洛伐克"}
    for group in by_name.values():
        if len(group) < 2:
            continue
        group.sort(key=lambda e: e.get("rank") or 10**7)
        for e in group[1:]:  # the best-ranked row keeps the plain brand name
            if e.get("curated"):
                continue
            tld = host_of(e).rsplit(".", 1)[-1]
            if tld in GENERIC_TLD:
                continue
            cc = CC_NAMES.get(tld) or (tld.upper() if len(tld) == 2 else None)
            if cc and not e["name"].endswith(cc):
                e["name"] = f"{e['name']} {cc}"
                zh = CC_ZH.get(cc, cc)
                base = e.get("nameZh") or e["name"]
                if not base.endswith(zh):
                    e["nameZh"] = f"{base}（{zh}）" if zh != cc else f"{base} {cc}"
    # Top up again if dedupe dipped below target.
    while len(keep) < TARGET and pos < len(cands):
        batch = cands[pos:pos + 400]
        pos += len(batch)
        run(batch, "icons-topup")
        for e in batch:
            if e["id"] in blobs and len(keep) < TARGET + 10:
                name_row(e)
                adopt_family(e, family)
                if admit(e, "duplicate-of"):
                    keep.append(e)

    # Classification.
    import wikidata_desc
    wd_text = wikidata_desc.load()  # filled by wikidata_desc.fetch() for rows earlier passes left in Other
    moved = Counter()
    for e in keep:
        h = host_of(e)
        p = probe.get(h) or {}
        old = e.get("group") or "other"
        if e.get("curated") and old != "other":
            continue
        g = classify2(h) if (h.endswith((".gov.cn", ".edu.cn")) or re.search(r"\.(gov|gob|gouv|edu|ac)\.", h + ".") or h.endswith((".gov", ".edu", ".mil"))) else None
        if not g:
            c = ut1_cats(h, cats)
            for cat in sorted(c):
                if cat in UT1_GROUP:
                    g = UT1_GROUP[cat]
                    break
        if not g and old not in ("other", "life", "education", "finance"):
            g = old
        title = p.get("title", "") or ""
        if CHALLENGE.search(title):
            title = ""  # bot-challenge pages say nothing about the site
        if not g:
            g = classify2(h, title, p.get("desc", ""), p.get("kw", ""), p.get("site", ""))
        if not g:
            g = classify_wd(h, wd_text.get(h.removeprefix("www."), ""))
        if not g:
            g = classify_fallback(h, title, p.get("desc", ""))
        if not g:
            g = old
        if g == "finance" and classify2(h, p.get("title", ""), p.get("desc", ""), "", "") == "bank":
            g = "bank"
        if g != old:
            moved[(old, g)] += 1
        e["group"] = g

    keep.sort(key=lambda e: (e.get("rank") or 10**7, e["name"].lower()))
    for e in keep:
        e.pop("curated", None) if False else None

    # Consumer storefronts belong in Shopping; YouTube is Video — even when a curated row said otherwise.
    FORCE_GROUP = {
        "youtube.com": "video",
        "studio.youtube.com": "video",
        "taobao.com": "shopping",
        "jd.com": "shopping",
        "pinduoduo.com": "shopping",
        "tmall.com": "shopping",
    }
    for e in keep:
        h = host_of(e)
        if h in FORCE_GROUP:
            e["group"] = FORCE_GROUP[h]

    GROUP_SUB = {
        "messages": ("Messaging", "即时通讯"),
        "mail": ("Email", "电子邮箱"),
        "work": ("Workplace", "办公协作"),
        "social": ("Social network", "社交网络"),
        "ai": ("AI assistant", "AI 助手"),
        "selling": ("Seller tools", "商家后台"),
        "shopping": ("Online shopping", "网上购物"),
        "video": ("Video", "视频平台"),
        "music": ("Music", "音乐"),
        "news": ("News", "新闻阅读"),
        "cloud": ("Cloud storage", "云存储"),
        "dev": ("Developer tools", "开发者"),
        "design": ("Design", "设计工具"),
        "finance": ("Payments", "财务支付"),
        "education": ("Education", "教育"),
        "travel": ("Travel", "旅行出行"),
        "game": ("Gaming", "游戏"),
        "life": ("Lifestyle", "生活服务"),
        "search": ("Search", "搜索"),
        "tools": ("Tools", "软件工具"),
        "gov": ("Government services", "政务服务"),
        "bank": ("Banking", "银行保险"),
        "auto": ("Automotive", "汽车"),
        "realestate": ("Real estate", "房产家居"),
        "health": ("Health", "医疗健康"),
        "sports": ("Sports", "体育"),
        "tech": ("Technology", "科技数码"),
        "business": ("Company site", "企业官网"),
        "other": ("Website", "网站"),
    }

    def fill_sub(e: dict) -> None:
        en, zh = GROUP_SUB.get(e["group"], ("Website", "网站"))
        name, name_zh = e.get("name") or "", e.get("nameZh") or e.get("name") or ""
        sub, subzh = (e.get("sub") or "").strip(), (e.get("subZh") or "").strip()
        if not sub or sub in {name, name_zh}:
            e["sub"] = en
        if not subzh or subzh in {name, name_zh, sub}:
            e["subZh"] = zh

    try:
        from pypinyin import Style, lazy_pinyin

        def py_kw(text: str) -> str:
            if not NM.HAN.search(text or ""):
                return ""
            full = "".join(lazy_pinyin(text))
            init = "".join(lazy_pinyin(text, style=Style.FIRST_LETTER))
            return " ".join(x for x in (full, init) if x)
    except ImportError:
        def py_kw(text: str) -> str:
            return ""

    for e in keep:
        fill_sub(e)
        extra = py_kw(e.get("nameZh") or "")
        if extra:
            kw = e.get("keywords") or ""
            add = " ".join(p for p in extra.split() if p.lower() not in kw.lower())
            if add:
                e["keywords"] = (kw + " " + add).strip()

    groups = Counter(e["group"] for e in keep)
    order = list(b20.GROUPS[:-1]) + [g for g in NEW_GROUPS if g not in b20.GROUPS] + ["other"]
    meta.update({
        "generatedOn": TODAY,
        "count": len(keep),
        "groups": {g: groups.get(g, 0) for g in order},
        "categorySource": "Host patterns, UT1 blacklists categories (Université Toulouse Capitole, CC BY-SA 4.0), homepage title/description keywords",
        "iconStrategy": "Every row ships a pre-built 32px WebP: official logo, Simple Icons in brand colour, the site's own icon, public favicon services, or the Wikidata/Wikipedia logo. Dark or light monochrome marks carry a tone flag and render on a contrasting chip.",
        "sort": "Blended rank ascending (min of Tranco 947P2 and NetAPI China; 1 = most visited). The default 'All' view leads with a curated popular-apps row (China + global interleaved in Chinese) and caps brand families on the first screens.",
        "removedNonApps": len(removed),
        "nameSource": "ns: c=curated, o=hand-checked override, w=Wikidata label (official website P856), t=cleaned homepage title, f=domain stem fallback",
    })
    shipped = []
    for e in keep:
        item = {k: e[k] for k in ("id", "name", "nameZh", "url", "color", "group", "keepAwake", "quiet", "keywords", "icon", "iconHost", "rank", "hint", "hintZh", "curated", "sub", "subZh", "ns") if k in e and e[k] not in (None, "") and not (k in ("keepAwake", "quiet", "curated") and e[k] is False)}
        if "icon" not in item:
            item["icon"] = e["id"]
        shipped.append(item)
    data["meta"] = meta
    data["services"] = shipped
    CATALOG.write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")))

    # Pack + tones.
    items = {e["id"]: blobs[e["id"]] for e in keep if e["id"] in blobs}
    tones: dict[str, list[str]] = {"dark": [], "light": []}
    for eid, blob in items.items():
        t = I.tone_of_blob(blob)
        if t:
            tones[t].append(eid)
    pack_items = dict(items)
    pack_items["__tones__"] = json.dumps(tones, separators=(",", ":")).encode()
    import build_icon_pack as bip
    bip.write_pack(pack_items)
    missing = [e for e in keep if e["id"] not in items]
    (OUT / "missing.txt").write_text("".join(f"{e['id']}\t{host_of(e)}\t{e['url']}\n" for e in missing))
    (OUT / "removed.tsv").write_text("".join(f"{a}\t{b}\t{c}\n" for a, b, c in removed))
    report = {
        "total": len(keep), "packed": len(items), "missing": len(missing),
        "sources": dict(sources), "tones": {k: len(v) for k, v in tones.items()},
        "removed": dict(Counter(r[2].split(":")[0] for r in removed)), "backfilled": added,
        "mergeKinds": dict(merge_kind),
        "curatedMerges": ["%s(%s)->%s(%s)" % m for m in merged_log],
        "names": dict(Counter(e.get("ns", "?") for e in keep)),
        "namesTop5000Fallback": sum(1 for e in sorted(keep, key=lambda e: e.get("rank") or 10**7)[:5000] if e.get("ns") == "f"),
        "groups": dict(groups.most_common()), "packBytes": bip.PACK.stat().st_size,
        "moved": {f"{a}->{b}": n for (a, b), n in moved.most_common(30)}, "elapsedSec": round(time.time() - t0),
    }
    (OUT / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
