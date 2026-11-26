"""Wikidata English description + instance-of labels per host (P856 match), cached in /opt/chatnest/probe/wd-desc.json.

Used only as a last-resort category hint for catalog rows whose homepage said nothing (bot challenge, empty title).
"""
from __future__ import annotations

import json
import os
import re
import sys

import requests

CACHE = "/opt/chatnest/probe/wd-desc.json"
HEADERS = {"User-Agent": "ChatNestCatalog/0.5.1 (catalog categorisation; contact via app repo)", "Accept": "application/sparql-results+json"}


def load() -> dict[str, str]:
    try:
        return json.load(open(CACHE))
    except Exception:  # noqa: BLE001
        return {}


def fetch(hosts: list[str]) -> dict[str, str]:
    cache = load()
    todo = [h.removeprefix("www.") for h in hosts if h and h.removeprefix("www.") not in cache]
    for i in range(0, len(todo), 60):
        chunk = todo[i:i + 60]
        vals = [f"<{s}{w}{h}{t}>" for h in chunk for s in ("http://", "https://") for w in ("", "www.") for t in ("", "/")]
        q = ("SELECT ?site ?d (GROUP_CONCAT(DISTINCT ?cl; separator=' | ') AS ?cls) WHERE { VALUES ?site { " + " ".join(vals) + " } "
             "?item wdt:P856 ?site . OPTIONAL { ?item schema:description ?d FILTER(lang(?d)='en') } "
             "OPTIONAL { ?item wdt:P31|wdt:P452 ?c . ?c rdfs:label ?cl FILTER(lang(?cl)='en') } } GROUP BY ?site ?d")
        try:
            rows = requests.post("https://query.wikidata.org/sparql", data={"query": q}, headers=HEADERS, timeout=90).json()["results"]["bindings"]
        except Exception as exc:  # noqa: BLE001
            print("wd batch failed", type(exc).__name__, file=sys.stderr)
            continue
        for h in chunk:
            cache.setdefault(h, "")
        for r in rows:
            host = re.sub(r"^https?://(www\.)?", "", r["site"]["value"].lower()).rstrip("/")
            text = " ".join(x for x in (r.get("d", {}).get("value", ""), r.get("cls", {}).get("value", "")) if x)
            if host in cache:
                cache[host] = (cache[host] + " " + text).strip()
        print(f"wd-desc {min(i + 60, len(todo))}/{len(todo)}", flush=True)
        tmp = CACHE + ".tmp"
        json.dump(cache, open(tmp, "w"), ensure_ascii=False)
        os.replace(tmp, CACHE)
    return cache
