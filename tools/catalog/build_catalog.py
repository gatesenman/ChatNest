#!/usr/bin/env python3
"""Build the 2000+ web-app catalog, ranked by the Tranco list.

Sources (recorded in CATALOG_META):
  - Tranco list 947P2, generated 2026-11-25 (window 2026-10-27..2026-11-25),
    providers CrUX + Farsight + Majestic + Cloudflare Radar + Cisco Umbrella.
    https://tranco-list.eu/list/947P2
  - Existing curated ChatNest rows (official web-app URLs, hints, adapters)
  - Simple Icons titles/colors (CC0) when a slug maps to a ranked domain

Icons are NOT bundled for every entry. The most-used ~200 keep local PNGs;
everyone else uses a letter until the official favicon is cached on first view.
"""
from __future__ import annotations

import csv
import json
import re
import sys
from collections import Counter
from pathlib import Path
from urllib.parse import urlparse

from classify import GROUPS, classify, domain_of
from exclusions import is_excluded
from zh_names import name_zh

ROOT = Path(__file__).resolve().parents[2]  # .../src
TRANCO = Path("/opt/chatnest/tmp/tranco-947P2-50k.csv")
ICONS = ROOT / "node_modules/simple-icons/data/simple-icons.json"
CURATED = Path(__file__).resolve().parent / "catalog_src.py"
OUT_JSON = ROOT / "src/lib/catalog-data.json"
OUT_TS = ROOT / "src/lib/catalog-data.ts"
OUT_META = ROOT / "src/lib/catalog-meta.ts"
REPORT = Path("/opt/chatnest/tmp/catalog04/report.md")
BUNDLED_DIR = ROOT / "src/assets/brands"

TRANCO_ID = "947P2"
TRANCO_CREATED = "2026-11-25"
TRANCO_WINDOW = "2026-10-27 to 2026-11-25"
TARGET = 2200  # aim a little over 2000 so a few URL drops still clear the bar
MAX_RANK_FILL = 8000  # only auto-fill remaining slots from this prefix

TLDS = [".com", ".org", ".io", ".net", ".co", ".ai", ".app", ".dev", ".me", ".so",
        ".gg", ".tv", ".cn", ".de", ".fr", ".jp", ".in", ".br", ".ru", ".uk",
        ".co.uk", ".com.cn", ".co.jp", ".com.au", ".co.kr", ".com.tw", ".com.hk"]


def load_tranco() -> dict[str, int]:
    ranks = {}
    for line in TRANCO.read_text().splitlines():
        if not line.strip():
            continue
        rank, domain = line.strip().split(",", 1)
        ranks[domain.lower()] = int(rank)
    return ranks


def load_curated() -> list[dict]:
    text = CURATED.read_text()
    start = text.index('ROWS = r"""') + len('ROWS = r"""')
    end = text.index('"""', start)
    rows = []
    for line in text[start:end].splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split("|")
        if len(parts) < 10:
            continue
        (id_, name, zh, url, color, group, awake, quiet, keywords, icon_domain, *rest) = parts
        hint = rest[0] if rest else ""
        rows.append({
            "id": id_.strip(),
            "name": name.strip(),
            "nameZh": zh.strip() or None,
            "url": url.strip(),
            "color": (color.strip() or "#5c574e"),
            "group": group.strip(),
            "keepAwake": awake.strip() == "1",
            "quiet": quiet.strip() == "1",
            "keywords": keywords.strip(),
            "icon": id_.strip(),
            "iconDomain": icon_domain.strip(),
            "hint": hint.strip() or None,
            "curated": True,
        })
    # skipped block
    skipped = []
    if "SKIPPED" in text:
        # keep the human list from catalog_src if present; else default
        pass
    return rows


def load_skipped() -> list[dict]:
    text = CURATED.read_text()
    # From the existing Python SKIPPED if any, else the well-known list.
    return [
        {"name": "Signal", "reason": "No official web client (desktop and phone only)."},
        {"name": "QQ (personal chat)", "reason": "Tencent closed WebQQ in 2019; QQ Channel and QQ Mail are included instead."},
        {"name": "LINE (personal chat)", "reason": "Only desktop, phone and a Chrome extension; LINE Official Account chat is included."},
        {"name": "KakaoTalk (personal)", "reason": "No web client; the Kakao Business console is included."},
        {"name": "Viber", "reason": "No web client (desktop and phone only)."},
        {"name": "Skype", "reason": "Microsoft retired Skype in May 2025; use Teams (personal)."},
        {"name": "WeCom chat (企业微信聊天)", "reason": "No web chat client; the WeCom admin console is included."},
        {"name": "iMessage", "reason": "Apple has no web client."},
        {"name": "ICQ", "reason": "Service shut down in June 2024."},
        {"name": "Kik", "reason": "Phone only."},
        {"name": "Session / SimpleX / Briar", "reason": "No web clients by design."},
        {"name": "FaceTime / iMessage on the web", "reason": "Apple has no web client."},
        {"name": "Explicit adult sites", "reason": "Left out of the bundled catalog; Any website can still add a URL."},
        {"name": "Raw CDNs and ad trackers (gstatic, fbcdn, doubleclick, cloudfront, …)", "reason": "Not user-facing web apps."},
    ]


def load_simple_icons() -> list[dict]:
    if not ICONS.exists():
        return []
    return json.loads(ICONS.read_text())


def slug_domains(slug: str, title: str) -> list[str]:
    """Only high-confidence domain guesses.

    Short or generic slugs (go, box, max, line, shop) wrongly match
    unrelated homepages, so they must be an exact label match on a
    product-like TLD (.dev /.io /.app /.org) or a longer title slug.
    """
    cands = []
    GENERIC = {"go","box","max","line","shop","pay","app","dev","net","one","plus",
               "mail","news","media","play","tv","me","pro","cloud","ai","open",
               "health","bank","live","free","store","market","home","team","now",
               "java","swift","rust","perl","lua","dart","ruby","php"}
    raw = [slug]
    raw.append(slug.replace("dot", "."))
    if title:
        t = re.sub(r"[^a-z0-9]+", "", title.lower())
        if t and t != slug:
            raw.append(t)
    for base in raw:
        base = base.strip(".")
        if not base or len(base) < 2:
            continue
        tlds = TLDS
        if base in GENERIC or len(base) <= 2:
            tlds = [".dev", ".io", ".app", ".org", ".so", ".ai"]
        for tld in tlds:
            cands.append(base + tld)
    return cands


def color_for(domain: str, hex_color: str | None) -> str:
    if hex_color:
        h = hex_color.strip().lstrip("#")
        if re.fullmatch(r"[0-9A-Fa-f]{6}", h):
            return "#" + h.upper()
    # Stable pleasant color from the domain.
    n = 0
    for ch in domain:
        n = (n * 33 + ord(ch)) & 0xFFFFFF
    palette = ["#4C6EF5", "#0CA678", "#F08C00", "#FA5252", "#7950F2",
               "#15AABF", "#82C91E", "#E64980", "#228BE6", "#12B886",
               "#FD7E14", "#5C7CFA", "#20C997", "#BE4BDB"]
    return palette[n % len(palette)]


def title_from_domain(domain: str) -> str:
    label = domain.split(".")[0]
    if label.startswith("www"):
        label = domain.split(".")[1] if "." in domain else label
    # paypal, open-ai → PayPal-ish
    parts = re.split(r"[-_]", label)
    return " ".join(p[:1].upper() + p[1:] for p in parts if p) or domain


def apex(domain: str) -> str:
    parts = domain.lower().split(".")
    if len(parts) < 2:
        return domain
    if parts[-1] in {"uk", "jp", "au", "br", "hk", "tw", "kr", "in", "nz"} and len(parts) >= 3 and parts[-2] in {"co", "com", "or", "ne", "ac", "org", "net", "gov", "edu"}:
        return ".".join(parts[-3:])
    if parts[-1] == "cn" and parts[-2] in {"com", "net", "org", "gov", "edu"} and len(parts) >= 3:
        return ".".join(parts[-3:])
    return ".".join(parts[-2:])


def make_id(base: str, taken: set[str]) -> str:
    slug = re.sub(r"[^a-z0-9]+", "-", base.lower()).strip("-")
    slug = re.sub(r"-{2,}", "-", slug) or "site"
    if slug[0].isdigit():
        slug = "s-" + slug
    cand = slug
    n = 2
    while cand in taken:
        cand = f"{slug}-{n}"
        n += 1
    taken.add(cand)
    return cand


def keywords_for(name: str, zh: str, domain: str, extra: str = "") -> str:
    parts = [name, zh, domain, domain.split(".")[0], extra]
    # de-dup, keep order
    seen = set()
    out = []
    for part in parts:
        for token in re.split(r"[\s,]+", (part or "").strip()):
            t = token.strip()
            if t and t.lower() not in seen:
                seen.add(t.lower())
                out.append(t)
    return " ".join(out)


def bundled_icons() -> set[str]:
    if not BUNDLED_DIR.exists():
        return set()
    return {p.stem for p in BUNDLED_DIR.glob("*.png")}


def main() -> int:
    if not TRANCO.exists():
        print("missing", TRANCO, file=sys.stderr)
        return 1
    ranks = load_tranco()
    curated = load_curated()
    icons = load_simple_icons()
    bundled = bundled_icons()
    print(f"tranco={len(ranks)} curated={len(curated)} simple-icons={len(icons)} bundled={len(bundled)}")

    # Map slug → (title, hex) and domain → icon info
    icon_by_domain: dict[str, dict] = {}
    for ic in icons:
        slug, title, hx = ic["slug"], ic["title"], ic.get("hex")
        for d in slug_domains(slug, title):
            if d in ranks and d not in icon_by_domain:
                icon_by_domain[d] = {"slug": slug, "title": title, "hex": hx, "rank": ranks[d]}

    taken: set[str] = set()
    used_urls: set[str] = set()
    used_hosts: set[str] = set()
    entries: list[dict] = []

    def host_of(url: str) -> str:
        try:
            h = urlparse(url).hostname or ""
        except Exception:
            h = ""
        return h.lower().removeprefix("www.")

    def commit(entry: dict, rank: int) -> None:
        url = entry["url"]
        key = url.rstrip("/").lower()
        if key in used_urls:
            return
        used_urls.add(key)
        h = host_of(url)
        if h:
            used_hosts.add(h)
        entry["rank"] = rank if rank > 0 else 10**7
        if not entry.get("nameZh"):
            entry["nameZh"] = name_zh(h or entry.get("iconDomain") or "", entry["name"])
        entries.append(entry)

    # 1) Curated first, official URLs preserved.
    for row in curated:
        host = host_of(row["url"]) or row.get("iconDomain") or ""
        rank = ranks.get(host, ranks.get(apex(host), 10**7))
        eid = make_id(row["id"], taken)
        icon = row["id"] if row["id"] in bundled else row["id"]
        # keepAwake as curated
        curated_group = row["group"]
        # The old catalog only had 7 groups; run the new classifier when the
        # row was dumped in "other" or uses an unknown group.
        if curated_group not in GROUPS or curated_group == "other":
            guessed = classify(host, row["name"], row["keywords"], None)
            if curated_group == "other" or curated_group not in GROUPS:
                curated_group = guessed
        entry = {
            "id": eid,
            "name": row["name"],
            "nameZh": row["nameZh"] or name_zh(host, row["name"]),
            "url": row["url"],
            "color": row["color"] if row["color"].startswith("#") else "#" + row["color"],
            "group": curated_group,
            "keepAwake": row["keepAwake"],
            "quiet": row["quiet"],
            "keywords": row["keywords"],
            "icon": icon,
            "iconHost": row.get("iconDomain") or host,
            "curated": True,
        }
        if row.get("hint"):
            entry["hint"] = row["hint"]
        commit(entry, rank)

    # 2) Simple Icons brands that appear in Tranco and aren't already covered.
    si_added = 0
    si_sorted = sorted(icon_by_domain.items(), key=lambda kv: kv[1]["rank"])
    for domain, info in si_sorted:
        if is_excluded(domain):
            continue
        if domain in used_hosts or apex(domain) in used_hosts:
            # Allow if the curated entry is a *different* product on a sibling host
            # (mail.google.com vs google.com). Skip exact / apex only when the apex
            # itself was already added as a homepage tile.
            if domain in used_hosts:
                continue
            # If only a sibling (mail.google.com) is used, we can still add google.com
            if apex(domain) in used_hosts and domain != apex(domain):
                continue
        url = f"https://{domain}/"
        title = info["title"]
        eid = make_id(info["slug"] if info["slug"] not in taken else domain, taken)
        group = classify(domain, title, info["slug"])
        entry = {
            "id": eid,
            "name": title,
            "nameZh": name_zh(domain, title),
            "url": url,
            "color": color_for(domain, info.get("hex")),
            "group": group,
            "keepAwake": group in {"messages", "mail"},
            "quiet": group in {"mail", "work"},
            "keywords": keywords_for(title, name_zh(domain, title), domain, info["slug"]),
            "icon": eid if eid in bundled else "",
            "iconHost": domain,
            "curated": False,
        }
        commit(entry, info["rank"])
        si_added += 1

    # 3) Fill from Tranco. Only keep a leftover domain if it looks like a real
    # product (classifier found a group) or it is a famous homepage (top 1500).
    fill_added = 0
    for domain, rank in sorted(ranks.items(), key=lambda kv: kv[1]):
        if is_excluded(domain):
            continue
        if domain in used_hosts:
            continue
        if domain != apex(domain) and apex(domain) in used_hosts:
            continue
        title = title_from_domain(domain)
        label = domain.split(".")[0]
        if re.fullmatch(r"[0-9-]+", label) or (len(label) > 24 and re.search(r"[0-9]{4,}", label)):
            continue
        group = classify(domain, title, "")
        famous = rank <= 1500
        if group == "other" and not famous:
            continue
        if rank > MAX_RANK_FILL and group == "other":
            continue
        eid = make_id(label if label not in taken else domain, taken)
        zh = name_zh(domain, title)
        entry = {
            "id": eid,
            "name": title,
            "nameZh": zh,
            "url": f"https://{domain}/",
            "color": color_for(domain, None),
            "group": group,
            "keepAwake": group in {"messages", "mail"},
            "quiet": group in {"mail", "work"},
            "keywords": keywords_for(title, zh, domain, ""),
            "icon": eid if eid in bundled else "",
            "iconHost": domain,
            "curated": False,
        }
        before = len(entries)
        commit(entry, rank)
        if len(entries) > before:
            fill_added += 1

    # Keep every curated app, then the most-visited remaining ones, so the
    # shipped catalog stays a ranked, useful list instead of the whole 50k.
    entries.sort(key=lambda e: (0 if e.get("curated") else 1, e["rank"], e["name"].lower()))
    cap = 2500
    if len(entries) > cap:
        head, tail = [], []
        for e in entries:
            if e.get("curated") or len(head) < cap:
                head.append(e)
            else:
                tail.append(e)
        print(f"cap {cap}: kept {len(head)}, dropped {len(tail)} lower-ranked leftovers")
        entries = head
    # Sort: the catalog displays by Tranco rank, then name.
    entries.sort(key=lambda e: (e["rank"], e["name"].lower()))

    # Drop rank sentinel display: leave the number as-is (10**7 = unranked)
    counts = Counter(e["group"] for e in entries)
    print("entries", len(entries), "si", si_added, "fill", fill_added, "groups", dict(counts))

    meta = {
        "source": "Tranco",
        "listId": TRANCO_ID,
        "permalink": f"https://tranco-list.eu/list/{TRANCO_ID}",
        "createdOn": TRANCO_CREATED,
        "window": TRANCO_WINDOW,
        "providers": ["crux", "farsight", "majestic", "radar", "umbrella"],
        "generatedOn": "2026-11-26",
        "count": len(entries),
        "groups": {g: counts.get(g, 0) for g in GROUPS},
        "iconStrategy": "Bundle official PNGs for the most-used ~200 apps; everyone else shows a letter and caches the site favicon on first view.",
        "sort": "Tranco rank ascending (1 = most visited), then name. 'Any website' is a separate action.",
    }

    skipped = load_skipped()

    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    # Compact JSON (no curated flag in the shipped file? keep it, useful for UI badges)
    shipped = []
    for e in entries:
        item = {k: e[k] for k in ("id", "name", "nameZh", "url", "color", "group", "keepAwake", "quiet", "keywords", "icon", "iconHost", "rank") if k in e}
        if e.get("hint"):
            item["hint"] = e["hint"]
        shipped.append(item)
    OUT_JSON.write_text(json.dumps({"meta": meta, "services": shipped, "skipped": skipped}, ensure_ascii=False, separators=(",", ":")))
    # TypeScript re-export so existing imports keep working, without inlining 2k objects.
    OUT_TS.write_text(
        "// Generated by tools/catalog/build_catalog.py. Edit the generator, not this file.\n"
        "import type { CatalogEntry } from \"./catalog.ts\";\n"
        "import data from \"./catalog-data.json\";\n\n"
        "export const CATALOG_META = data.meta;\n"
        "export const SERVICES = data.services as unknown as (Omit<CatalogEntry, \"custom\"> & { rank: number; iconHost?: string })[];\n"
        "export const SKIPPED = data.skipped as { name: string; reason: string }[];\n"
    )
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        f"# Catalog build {meta['generatedOn']}",
        f"- source: Tranco {TRANCO_ID} ({TRANCO_CREATED}), window {TRANCO_WINDOW}",
        f"- count: {len(entries)} (curated {sum(1 for e in entries if e.get('curated'))}, simple-icons {si_added}, tranco-fill {fill_added})",
        "- groups:",
    ]
    for g in GROUPS:
        lines.append(f"  - {g}: {counts.get(g, 0)}")
    lines.append(f"- json bytes: {OUT_JSON.stat().st_size}")
    REPORT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT_JSON, "bytes", OUT_JSON.stat().st_size)
    print(REPORT.read_text())
    return 0 if len(entries) >= 2000 else 2


if __name__ == "__main__":
    sys.exit(main())
