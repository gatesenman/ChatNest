"""Second-chance Wikidata identity for hosts the P856 exact match missed (P856 often carries a path or another host).

For each host: wbsearchentities on the domain stem, then accept a candidate only if one of its official websites
(P856) has the same registrable domain as the host. Cache: /opt/chatnest/probe/wd-search.json (same shape as wd-names.json).
"""
from __future__ import annotations

import json
import os
import re
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import urlparse

import requests

sys.path.insert(0, os.path.dirname(__file__))
import build_catalog as bc  # noqa: E402
from names052 import stem_of  # noqa: E402

CACHE = "/opt/chatnest/probe/wd-search.json"
API = "https://www.wikidata.org/w/api.php"
HEADERS = {"User-Agent": "ChatNestCatalog/0.5.2 (catalog naming)"}
lock = threading.Lock()
S = requests.Session()
S.headers.update(HEADERS)


def load() -> dict:
    try:
        return json.load(open(CACHE))
    except Exception:  # noqa: BLE001
        return {}


def _label(ent: dict, *langs: str) -> str:
    for l in langs:
        v = ent.get("labels", {}).get(l, {}).get("value")
        if v:
            return v
    return ""


def _desc(ent: dict, *langs: str) -> str:
    for l in langs:
        v = ent.get("descriptions", {}).get(l, {}).get("value")
        if v:
            return v
    return ""


def _get(params: dict, timeout: int = 30) -> dict | None:
    import time
    for attempt in range(4):
        try:
            r = S.get(API, params=params, timeout=timeout)
            if r.status_code == 429 or r.status_code >= 500:
                time.sleep(3 * (attempt + 1))
                continue
            return r.json()
        except Exception:  # noqa: BLE001
            time.sleep(2 * (attempt + 1))
    return None


def lookup(host: str) -> dict | None:
    h = host.removeprefix("www.")
    apex = bc.apex(h)
    st = stem_of(h)
    terms = list(dict.fromkeys([st.replace("-", " "), st, apex]))
    ids: list[str] = []
    for term in terms:
        r = _get({"action": "wbsearchentities", "search": term, "language": "en", "limit": 7, "format": "json"})
        if r is None:
            return None
        ids += [x["id"] for x in r.get("search", []) if x["id"] not in ids]
        if len(ids) >= 10:
            break
    if not ids:
        return {}
    got = _get({"action": "wbgetentities", "ids": "|".join(ids[:50]), "props": "claims|labels|descriptions|aliases|sitelinks",
                "languages": "en|zh|zh-hans|zh-cn", "format": "json"})
    if got is None:
        return None
    ents = got.get("entities", {})
    best = None
    for qid, ent in ents.items():
        sites = []
        for c in ent.get("claims", {}).get("P856", []):
            v = c.get("mainsnak", {}).get("datavalue", {}).get("value")
            if isinstance(v, str):
                sites.append((urlparse(v).hostname or "").removeprefix("www."))
        if not any(s and (s == h or bc.apex(s) == apex) for s in sites):
            continue
        sl = len(ent.get("sitelinks", {}))
        if best and best["sl"] >= sl:
            continue
        aliases = [a["value"] for l in ("zh", "zh-hans", "zh-cn") for a in ent.get("aliases", {}).get(l, [])]
        best = {"q": qid, "sl": sl, "en": _label(ent, "en"), "zh": _label(ent, "zh-cn", "zh-hans", "zh"), "za": aliases[:12],
                "de": _desc(ent, "en"), "dz": _desc(ent, "zh", "zh-hans", "zh-cn"), "via": "search"}
    return best or {}


def fetch(hosts: list[str], threads: int = 2) -> dict:
    cache = load()
    todo = list(dict.fromkeys(h.removeprefix("www.") for h in hosts if h.removeprefix("www.") not in cache))
    done = 0

    def work(h):
        nonlocal done
        res = lookup(h)
        with lock:
            if res is not None:
                cache[h] = res
            done += 1
            if done % 50 == 0:
                print(f"wd-search {done}/{len(todo)}", flush=True)
                json.dump(cache, open(CACHE + ".tmp", "w"), ensure_ascii=False)
                os.replace(CACHE + ".tmp", CACHE)

    with ThreadPoolExecutor(max_workers=threads) as pool:
        list(pool.map(work, todo))
    json.dump(cache, open(CACHE + ".tmp", "w"), ensure_ascii=False)
    os.replace(CACHE + ".tmp", CACHE)
    return cache


if __name__ == "__main__":
    hs = [l.split()[0] for f in sys.argv[1:] for l in open(f) if l.strip()]
    c = fetch(hs)
    print("hosts", len(hs), "found", sum(1 for h in hs if c.get(h.removeprefix("www."))))
