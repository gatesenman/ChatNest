"""Second-chance Wikidata identity: P856 values that carry a path or a language subdomain
(https://unesco.org/en, https://www.mercedes-benz.com/en/). Batched SPARQL VALUES, no full scans.
Writes into /opt/chatnest/probe/wd-search.json with via="path" (verified: the official website is this host)."""
from __future__ import annotations

import json
import os
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

import wikidata_names as WN
import wikidata_search as WS

TAILS = ["", "/", "/en", "/en/", "/index.html", "/home", "/en-us", "/en-us/", "/us/", "/global/", "/int/", "/cn/", "/zh/",
         "/en/home", "/en_us/", "/zh-cn/", "/en/index.html", "/portal/", "/web/"]
PREFIX = ["", "www.", "en.", "global.", "about."]


def fetch(hosts: list[str]) -> dict:
    cache = WS.load()
    todo = [h.removeprefix("www.") for h in hosts if not cache.get(h.removeprefix("www."))]
    chunks = [todo[i:i + 12] for i in range(0, len(todo), 12)]
    lock = threading.Lock()
    done = 0

    def work(chunk):
        nonlocal done
        vals = " ".join(f"<{s}{p}{h}{t}>" for h in chunk for s in ("http://", "https://") for p in PREFIX for t in TAILS)
        import requests
        rows = None
        for _ in range(3):
            try:
                r = requests.post("https://query.wikidata.org/sparql", data={"query": WN.QUERY % vals}, headers=WN.HEADERS, timeout=120)
                rows = r.json()["results"]["bindings"]
                break
            except Exception as exc:  # noqa: BLE001
                print("batch failed", type(exc).__name__, file=sys.stderr, flush=True)
        if rows is None:
            return
        best: dict[str, dict] = {}
        for row in rows:
            site = row["site"]["value"].lower()
            host = site.split("://", 1)[1].split("/", 1)[0]
            for p in PREFIX:
                if p and host.startswith(p):
                    host = host[len(p):]
            if host not in chunk:
                continue
            sl = int(row["sl"]["value"])
            if host in best and best[host]["sl"] >= sl:
                continue
            g = lambda k: row.get(k, {}).get("value", "")  # noqa: E731
            best[host] = {"q": g("item").rsplit("/", 1)[-1], "sl": sl, "en": g("en"), "zh": g("zhcn") or g("zhhans") or g("zh"),
                          "za": [a for a in g("zas").split("\u001f") if a][:12], "de": g("de"), "dz": g("dz"), "via": "path"}
        with lock:
            cache.update(best)
            done += 1
            if done % 20 == 0 or done == len(chunks):
                print(f"wd-paths {done}/{len(chunks)}", flush=True)
                json.dump(cache, open(WS.CACHE + ".tmp", "w"), ensure_ascii=False)
                os.replace(WS.CACHE + ".tmp", WS.CACHE)

    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(work, chunks))
    json.dump(cache, open(WS.CACHE + ".tmp", "w"), ensure_ascii=False)
    os.replace(WS.CACHE + ".tmp", WS.CACHE)
    return cache


if __name__ == "__main__":
    hs = [l.split()[0] for f in sys.argv[1:] for l in open(f) if l.strip()]
    c = fetch(hs)
    print("hosts", len(hs), "found", sum(1 for h in hs if c.get(h.removeprefix("www."))))
