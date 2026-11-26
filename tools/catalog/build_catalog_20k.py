#!/usr/bin/env python3
"""Build a 20,000+ web-app catalog from Tranco + a China traffic ranking.

Sources recorded in CATALOG_META:
  - Tranco list 947P2, generated 2026-11-25 (window 2026-10-27..2026-11-25),
    providers CrUX + Farsight + Majestic + Cloudflare Radar + Cisco Umbrella.
    https://tranco-list.eu/list/947P2
  - NetAPI China Top 1,000 (2026-11-26), CrUX country ranking blended with
    authority signals, CC BY 4.0. https://netapi.com/zh-Hans/top-websites/cn/
  - Existing curated ChatNest rows (official web-app URLs)
  - Official Chinese web URLs in china_must.py
  - Simple Icons titles/colors (CC0) when a slug maps to a ranked domain

Rank for sorting is min(Tranco rank, China rank) when both exist, so domestic
apps are not under-ranked relative to the global list.
"""
from __future__ import annotations

import csv
import json
import re
import sys
from collections import Counter
from datetime import date
from pathlib import Path
from urllib.parse import urlparse

from china_must import CHINA_MUST
from classify import GROUPS, classify, domain_of
from exclusions import is_excluded
from zh_names import name_zh

# Reuse helpers from the existing builder.
import build_catalog as bc

ROOT = Path(__file__).resolve().parents[2]
TRANCO = Path("/opt/chatnest/tmp/catalog05/top-1m.csv")
CHINA_CSV = Path("/opt/chatnest/tmp/catalog05/netapi-cn.csv")
OUT_JSON = ROOT / "src/lib/catalog-data.json"
OUT_TS = ROOT / "src/lib/catalog-data.ts"
REPORT = Path("/opt/chatnest/tmp/catalog05/report.md")

TRANCO_ID = "947P2"
TRANCO_CREATED = "2026-11-25"
TRANCO_WINDOW = "2026-10-27 to 2026-11-25"
TARGET = 20000
# Walk far enough past 20k raw ranks to replace excluded CDNs/trackers/adult.
MAX_RANK_FILL = 30000

TODAY = "2026-11-26"


def load_tranco() -> dict[str, int]:
    ranks: dict[str, int] = {}
    for line in TRANCO.read_text().splitlines():
        if not line.strip():
            continue
        rank, domain = line.strip().split(",", 1)
        ranks[domain.lower()] = int(rank)
    return ranks


def load_china() -> dict[str, int]:
    ranks: dict[str, int] = {}
    if not CHINA_CSV.exists():
        print("missing China CSV", CHINA_CSV, file=sys.stderr)
        return ranks
    with CHINA_CSV.open() as fh:
        reader = csv.DictReader(fh)
        for row in reader:
            domain = (row.get("Domain") or row.get("domain") or "").strip().lower()
            raw = row.get("NetAPI_Rank_CN") or row.get("rank") or ""
            if not domain or not raw:
                continue
            ranks[domain] = int(raw)
    return ranks


def blended_rank(domain: str, tranco: dict[str, int], china: dict[str, int]) -> int:
    host = domain.lower().removeprefix("www.")
    t = tranco.get(host, tranco.get(bc.apex(host)))
    c = china.get(host, china.get(bc.apex(host)))
    vals = [v for v in (t, c) if v]
    return min(vals) if vals else 10**7


def parse_must() -> list[dict]:
    rows = []
    for line in CHINA_MUST.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split("|")
        if len(parts) < 7:
            continue
        id_, name, zh, url, group, keywords, icon_host = (p.strip() for p in parts[:7])
        rows.append({
            "id": id_,
            "name": name,
            "nameZh": zh or None,
            "url": url,
            "color": "#5c574e",
            "group": group,
            "keepAwake": group in {"messages", "mail"},
            "quiet": group in {"mail", "work"},
            "keywords": keywords,
            "icon": id_,
            "iconDomain": icon_host,
            "curated": True,
        })
    return rows


def host_of(url: str) -> str:
    try:
        return urlparse(url).hostname or ""
    except Exception:
        return ""


def looks_garbage(domain: str) -> bool:
    label = domain.split(".")[0]
    if re.fullmatch(r"[0-9-]+", label):
        return True
    if len(label) > 24 and re.search(r"[0-9]{4,}", label):
        return True
    if domain.startswith("xn--"):
        return True
    if label.endswith("objects") or domain.endswith("objects.com"):
        return True
    return False


def refine_group(domain: str, group: str) -> str:
    d = domain.lower()
    if d == "gov.cn" or d.endswith(".gov.cn") or d.endswith(".gov") or ".gov." in d:
        return "life"
    if d.endswith(".edu") or d.endswith(".edu.cn") or d.endswith(".ac.cn") or ".ac." in d:
        return "education"
    return group


def main() -> int:
    if not TRANCO.exists():
        print("missing", TRANCO, file=sys.stderr)
        return 1
    ranks = load_tranco()
    china = load_china()
    curated = bc.load_curated()
    must = parse_must()
    icons = bc.load_simple_icons()
    bundled = bc.bundled_icons()
    print(f"tranco={len(ranks)} china={len(china)} curated={len(curated)} must={len(must)} simple-icons={len(icons)} bundled={len(bundled)}")

    icon_by_domain: dict[str, dict] = {}
    for ic in icons:
        slug = ic.get("slug") or ""
        title = ic.get("title") or slug
        hex_color = ic.get("hex")
        for domain in bc.slug_domains(slug, title):
            if domain in ranks and domain not in icon_by_domain:
                icon_by_domain[domain] = {
                    "slug": slug,
                    "title": title,
                    "hex": hex_color,
                    "rank": ranks[domain],
                }

    entries: list[dict] = []
    used_urls: set[str] = set()
    used_hosts: set[str] = set()
    taken: set[str] = set()

    def host(url: str) -> str:
        return host_of(url).lower().removeprefix("www.")

    def commit(entry: dict, rank: int) -> bool:
        url = entry["url"]
        key = url.rstrip("/").lower()
        if key in used_urls:
            return False
        used_urls.add(key)
        h = host(url)
        if h:
            used_hosts.add(h)
        if rank <= 0 or rank >= 10**7:
            # Unranked must-includes still belong near other domestic apps.
            rank = 400
        entry["rank"] = rank
        if not entry.get("nameZh"):
            entry["nameZh"] = name_zh(h or entry.get("iconDomain") or "", entry["name"])
        h = host(entry["url"]) or entry.get("iconHost") or ""
        entry["group"] = refine_group(h, entry.get("group") or "other")
        entries.append(entry)
        return True

    def already_covered(domain: str) -> bool:
        d = domain.lower().removeprefix("www.")
        if d in used_hosts:
            return True
        if d != bc.apex(d) and bc.apex(d) in used_hosts:
            return True
        return False

    # 1) Curated official URLs.
    for row in curated:
        h = host(row["url"]) or row.get("iconDomain") or ""
        rank = blended_rank(h, ranks, china)
        eid = bc.make_id(row["id"], taken)
        curated_group = row["group"]
        if curated_group not in GROUPS or curated_group == "other":
            guessed = classify(h, row["name"], row["keywords"], None)
            if curated_group == "other" or curated_group not in GROUPS:
                curated_group = guessed
        entry = {
            "id": eid,
            "name": row["name"],
            "nameZh": row["nameZh"] or name_zh(h, row["name"]),
            "url": row["url"],
            "color": row["color"] if str(row["color"]).startswith("#") else "#" + row["color"],
            "group": curated_group,
            "keepAwake": row["keepAwake"],
            "quiet": row["quiet"],
            "keywords": row["keywords"],
            "icon": row["id"] if row["id"] in bundled else row["id"],
            "iconHost": row.get("iconDomain") or h,
            "curated": True,
        }
        if row.get("hint"):
            entry["hint"] = row["hint"]
        commit(entry, rank)

    # 2) Official Chinese web apps that curated may have missed.
    must_added = 0
    for row in must:
        h = host(row["url"]) or row.get("iconDomain") or ""
        if is_excluded(h) or already_covered(h):
            continue
        rank = blended_rank(h, ranks, china)
        eid = bc.make_id(row["id"], taken)
        entry = {
            "id": eid,
            "name": row["name"],
            "nameZh": row["nameZh"] or name_zh(h, row["name"]),
            "url": row["url"],
            "color": bc.color_for(h, None),
            "group": row["group"] if row["group"] in GROUPS else classify(h, row["name"], row["keywords"]),
            "keepAwake": row["keepAwake"],
            "quiet": row["quiet"],
            "keywords": row["keywords"],
            "icon": eid if eid in bundled else "",
            "iconHost": row.get("iconDomain") or h,
            "curated": True,
        }
        if commit(entry, rank):
            must_added += 1

    # 3) Simple Icons brands on the ranked lists.
    si_added = 0
    for domain, info in sorted(icon_by_domain.items(), key=lambda kv: kv[1]["rank"]):
        if is_excluded(domain) or already_covered(domain) or looks_garbage(domain):
            continue
        title = info["title"]
        eid = bc.make_id(info["slug"] if info["slug"] not in taken else domain, taken)
        group = classify(domain, title, info["slug"])
        entry = {
            "id": eid,
            "name": title,
            "nameZh": name_zh(domain, title),
            "url": f"https://{domain}/",
            "color": bc.color_for(domain, info.get("hex")),
            "group": group,
            "keepAwake": group in {"messages", "mail"},
            "quiet": group in {"mail", "work"},
            "keywords": bc.keywords_for(title, name_zh(domain, title), domain, info["slug"]),
            "icon": eid if eid in bundled else "",
            "iconHost": domain,
            "curated": False,
        }
        if commit(entry, blended_rank(domain, ranks, china)):
            si_added += 1

    # 4) Every non-excluded NetAPI China domain, so domestic apps cannot drop out.
    china_added = 0
    for domain, c_rank in sorted(china.items(), key=lambda kv: kv[1]):
        if is_excluded(domain) or already_covered(domain) or looks_garbage(domain):
            continue
        title = bc.title_from_domain(domain)
        eid = bc.make_id(domain.split(".")[0] if domain.split(".")[0] not in taken else domain, taken)
        group = classify(domain, title, "")
        zh = name_zh(domain, title)
        entry = {
            "id": eid,
            "name": title,
            "nameZh": zh,
            "url": f"https://{domain}/",
            "color": bc.color_for(domain, None),
            "group": group,
            "keepAwake": group in {"messages", "mail"},
            "quiet": group in {"mail", "work"},
            "keywords": bc.keywords_for(title, zh, domain, ""),
            "icon": eid if eid in bundled else "",
            "iconHost": domain,
            "curated": False,
        }
        if commit(entry, blended_rank(domain, ranks, china)):
            china_added += 1

    # 5) Fill from Tranco, including "other" general websites, until TARGET.
    fill_added = 0
    for domain, rank in sorted(ranks.items(), key=lambda kv: kv[1]):
        if rank > MAX_RANK_FILL and len(entries) >= TARGET:
            break
        if is_excluded(domain) or already_covered(domain) or looks_garbage(domain):
            continue
        title = bc.title_from_domain(domain)
        label = domain.split(".")[0]
        eid = bc.make_id(label if label not in taken else domain, taken)
        group = classify(domain, title, "")
        zh = name_zh(domain, title)
        entry = {
            "id": eid,
            "name": title,
            "nameZh": zh,
            "url": f"https://{domain}/",
            "color": bc.color_for(domain, None),
            "group": group,
            "keepAwake": group in {"messages", "mail"},
            "quiet": group in {"mail", "work"},
            "keywords": bc.keywords_for(title, zh, domain, ""),
            "icon": eid if eid in bundled else "",
            "iconHost": domain,
            "curated": False,
        }
        if commit(entry, blended_rank(domain, ranks, china)):
            fill_added += 1
        if len(entries) >= TARGET and rank >= 20000:
            # Keep going slightly if we are still below a small buffer of China-only adds.
            if len(entries) >= TARGET:
                break

    entries.sort(key=lambda e: (e["rank"], e["name"].lower()))
    if len(entries) > TARGET:
        # Keep every curated row, then the best-ranked remainder up to TARGET
        # plus any leftover curated (already included). If we are only slightly
        # over, keep the full list so China must-includes are never trimmed.
        curated_n = sum(1 for e in entries if e.get("curated"))
        if len(entries) > TARGET + 200:
            keep = []
            for e in entries:
                if e.get("curated") or len(keep) < TARGET:
                    keep.append(e)
            print(f"trim {len(entries)} -> {len(keep)}")
            entries = keep
            entries.sort(key=lambda e: (e["rank"], e["name"].lower()))

    counts = Counter(e["group"] for e in entries)
    print("entries", len(entries), "must", must_added, "si", si_added, "china", china_added, "fill", fill_added)
    print("groups", dict(counts))

    skipped = bc.load_skipped()
    # Refresh skip-list wording in business Chinese/English later if needed; keep reasons.

    meta = {
        "source": "Tranco + NetAPI China",
        "listId": TRANCO_ID,
        "permalink": f"https://tranco-list.eu/list/{TRANCO_ID}",
        "createdOn": TRANCO_CREATED,
        "window": TRANCO_WINDOW,
        "providers": ["crux", "farsight", "majestic", "radar", "umbrella"],
        "chinaSource": "NetAPI China Top 1000, 2026-11-26, CC BY 4.0, https://netapi.com/zh-Hans/top-websites/cn/",
        "chinaMethod": "Chrome UX Report country ranking for CN, blended with authority signals. Catalog rank is min(Tranco, China rank) when both exist.",
        "generatedOn": TODAY,
        "count": len(entries),
        "groups": {g: counts.get(g, 0) for g in GROUPS},
        "iconStrategy": "Pre-built compact WebP pack (official logos, Simple Icons, then build-time favicons). Loaded from disk; letters only if a host has no icon.",
        "sort": "Blended rank ascending (1 = most visited), then name. 'Any website' is a separate action.",
    }

    shipped = []
    for e in entries:
        item = {k: e[k] for k in ("id", "name", "nameZh", "url", "color", "group", "keepAwake", "quiet", "keywords", "icon", "iconHost", "rank") if k in e and e[k] not in (None, "")}
        # Keep empty icon as absent; runtime uses iconHost + pack keyed by id.
        if e.get("hint"):
            item["hint"] = e["hint"]
        if "icon" not in item:
            item["icon"] = e.get("id") or ""
        shipped.append(item)

    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    OUT_JSON.write_text(json.dumps({"meta": meta, "services": shipped, "skipped": skipped}, ensure_ascii=False, separators=(",", ":")))
    OUT_TS.write_text(
        "// Generated by tools/catalog/build_catalog_20k.py. Edit the generator, not this file.\n"
        "import type { CatalogEntry } from \"./catalog.ts\";\n"
        "import catalogUrl from \"./catalog-data.json?url\";\n\n"
        "export const CATALOG_DATA_URL = catalogUrl;\n"
        "export const CATALOG_META = { count: 0 } as { count: number; [key: string]: unknown };\n"
        "export const SERVICES: (Omit<CatalogEntry, \"custom\"> & { rank: number; iconHost?: string })[] = [];\n"
        "export const SKIPPED: { name: string; reason: string }[] = [];\n"
    )
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        f"# Catalog build {meta['generatedOn']}",
        f"- Tranco {TRANCO_ID} ({TRANCO_CREATED}), window {TRANCO_WINDOW}",
        f"- China: {meta['chinaSource']}",
        f"- count: {len(entries)} (curated {sum(1 for e in entries if e.get('curated'))}, must {must_added}, simple-icons {si_added}, china-fill {china_added}, tranco-fill {fill_added})",
        "- groups:",
    ]
    for g in GROUPS:
        lines.append(f"  - {g}: {counts.get(g, 0)}")
    lines.append(f"- json bytes: {OUT_JSON.stat().st_size}")
    REPORT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT_JSON, "bytes", OUT_JSON.stat().st_size)
    print(REPORT.read_text())
    return 0 if len(entries) >= TARGET else 2


if __name__ == "__main__":
    sys.exit(main())
