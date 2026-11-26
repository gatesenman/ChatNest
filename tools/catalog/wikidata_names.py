"""Wikidata identity per host (official website P856): QID, en/zh labels, short zh aliases, en/zh descriptions.

Cache: /opt/chatnest/probe/wd-names.json  {host: {"q":QID,"sl":sitelinks,"en":..,"zh":..,"za":[aliases],"de":..,"dz":..} | {}}
When several items claim one site, the one with most sitelinks wins (the organisation, not a sub-page item).
"""
from __future__ import annotations

import json
import os
import re
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

import requests

CACHE = "/opt/chatnest/probe/wd-names.json"
HEADERS = {"User-Agent": "ChatNestCatalog/0.5.2 (catalog naming)", "Accept": "application/sparql-results+json"}
lock = threading.Lock()

QUERY = """SELECT ?site ?item ?sl ?en ?zh ?zhhans ?zhcn ?de ?dz (GROUP_CONCAT(DISTINCT ?za; separator='\\u001f') AS ?zas) WHERE {
 VALUES ?site { %s }
 ?item wdt:P856 ?site . ?item wikibase:sitelinks ?sl .
 OPTIONAL { ?item rdfs:label ?en FILTER(lang(?en)='en') }
 OPTIONAL { ?item rdfs:label ?zh FILTER(lang(?zh)='zh') }
 OPTIONAL { ?item rdfs:label ?zhhans FILTER(lang(?zhhans)='zh-hans') }
 OPTIONAL { ?item rdfs:label ?zhcn FILTER(lang(?zhcn)='zh-cn') }
 OPTIONAL { ?item schema:description ?de FILTER(lang(?de)='en') }
 OPTIONAL { ?item schema:description ?dz FILTER(lang(?dz)='zh' || lang(?dz)='zh-hans' || lang(?dz)='zh-cn') }
 OPTIONAL { ?item skos:altLabel ?za FILTER(lang(?za)='zh' || lang(?za)='zh-hans' || lang(?za)='zh-cn') }
} GROUP BY ?site ?item ?sl ?en ?zh ?zhhans ?zhcn ?de ?dz"""


def load() -> dict:
    try:
        return json.load(open(CACHE))
    except Exception:  # noqa: BLE001
        return {}


def _host(site: str) -> str:
    return re.sub(r"^https?://(www\.)?", "", site.lower()).rstrip("/")


def _batch(chunk: list[str]) -> dict | None:
    vals = " ".join(f"<{s}{w}{h}{t}>" for h in chunk for s in ("http://", "https://") for w in ("", "www.") for t in ("", "/"))
    for _ in range(3):
        try:
            r = requests.post("https://query.wikidata.org/sparql", data={"query": QUERY % vals}, headers=HEADERS, timeout=120)
            if r.status_code == 429:
                import time
                time.sleep(10)
                continue
            rows = r.json()["results"]["bindings"]
            break
        except Exception as exc:  # noqa: BLE001
            print("wd batch failed", type(exc).__name__, file=sys.stderr, flush=True)
            rows = None
    if rows is None:
        return None
    out: dict[str, dict] = {h: {} for h in chunk}
    for r in rows:
        h = _host(r["site"]["value"])
        if h not in out:
            continue
        sl = int(r["sl"]["value"])
        if out[h] and out[h]["sl"] >= sl:
            continue
        g = lambda k: r.get(k, {}).get("value", "")  # noqa: E731
        out[h] = {"q": g("item").rsplit("/", 1)[-1], "sl": sl, "en": g("en"), "zh": g("zhcn") or g("zhhans") or g("zh"),
                  "za": [a for a in g("zas").split("\u001f") if a][:12], "de": g("de"), "dz": g("dz")}
    return out


def fetch(hosts: list[str], threads: int = 4) -> dict:
    cache = load()
    todo = list(dict.fromkeys(h.removeprefix("www.") for h in hosts if h and h.removeprefix("www.") not in cache))
    chunks = [todo[i:i + 50] for i in range(0, len(todo), 50)]
    done = 0

    def work(chunk):
        nonlocal done
        res = _batch(chunk)
        with lock:
            if res is not None:
                cache.update(res)
            done += 1
            if done % 20 == 0 or done == len(chunks):
                print(f"wd-names {done}/{len(chunks)} batches", flush=True)
                tmp = CACHE + ".tmp"
                json.dump(cache, open(tmp, "w"), ensure_ascii=False)
                os.replace(tmp, CACHE)

    with ThreadPoolExecutor(max_workers=threads) as pool:
        list(pool.map(work, chunks))
    json.dump(cache, open(CACHE + ".tmp", "w"), ensure_ascii=False)
    os.replace(CACHE + ".tmp", CACHE)
    return cache


if __name__ == "__main__":
    hs = []
    for f in sys.argv[1:]:
        hs += [h.strip() for h in open(f) if h.strip()]
    c = fetch(hs)
    print("hosts", len(hs), "with item", sum(1 for h in hs if c.get(h.removeprefix("www."))))
