#!/usr/bin/env python3
"""Fetch each catalog/candidate homepage once and record HTML metadata.

Output: /opt/chatnest/probe/probe.jsonl (one JSON object per host, appended,
resumable). Used by refine_catalog.py to drop hosts with no user-facing page,
to find icon links (<link rel=icon>, apple-touch-icon, og:image), and to
classify sites by title/description.
"""
from __future__ import annotations

import html
import json
import re
import ssl
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from urllib.parse import urljoin

import requests
import urllib3

urllib3.disable_warnings()
OUT = Path("/opt/chatnest/probe/probe.jsonl")
UA = ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
      "(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
HEAD_LIMIT = 300_000
lock = threading.Lock()

META_RE = re.compile(r"<meta\s+[^>]*>", re.I)
LINK_RE = re.compile(r"<link\s+[^>]*>", re.I)
ATTR_RE = re.compile(r'([a-zA-Z:_-]+)\s*=\s*("([^"]*)"|\'([^\']*)\'|([^\s>]+))')
TITLE_RE = re.compile(r"<title[^>]*>(.*?)</title>", re.I | re.S)
LANG_RE = re.compile(r"<html[^>]*\blang\s*=\s*[\"']?([a-zA-Z-]+)", re.I)
CHARSET_RE = re.compile(rb"charset\s*=\s*[\"']?([a-zA-Z0-9_-]+)", re.I)


def attrs(tag: str) -> dict[str, str]:
    out = {}
    for m in ATTR_RE.finditer(tag):
        out[m.group(1).lower()] = html.unescape(m.group(3) or m.group(4) or m.group(5) or "")
    return out


def decode(raw: bytes, ctype: str) -> str:
    enc = None
    m = re.search(r"charset=([\w-]+)", ctype or "", re.I)
    if m:
        enc = m.group(1)
    else:
        m2 = CHARSET_RE.search(raw[:4096])
        if m2:
            enc = m2.group(1).decode("ascii", "ignore")
    for e in (enc, "utf-8", "gb18030"):
        if not e:
            continue
        try:
            return raw.decode(e)
        except Exception:
            continue
    return raw.decode("utf-8", "replace")


def clean(s: str, n: int = 300) -> str:
    s = html.unescape(re.sub(r"\s+", " ", s or "")).strip()
    return s[:n]


def probe(host: str) -> dict:
    rec: dict = {"host": host, "t": int(time.time())}
    sess = requests.Session()
    sess.headers.update({"User-Agent": UA, "Accept": "text/html,application/xhtml+xml,*/*;q=0.8",
                         "Accept-Language": "zh-CN,zh;q=0.9,en;q=0.8"})
    tries = [f"https://{host}/"]
    if not host.startswith("www."):
        tries.append(f"https://www.{host}/")
    tries.append(f"http://{host}/")
    for url in tries:
        try:
            r = sess.get(url, timeout=(5, 8), stream=True, verify=False, allow_redirects=True)
            raw = b""
            for chunk in r.iter_content(32768):
                raw += chunk
                if len(raw) >= HEAD_LIMIT:
                    break
            r.close()
        except Exception as exc:  # noqa: BLE001
            rec["err"] = type(exc).__name__
            continue
        ctype = r.headers.get("Content-Type", "")
        rec.update({"status": r.status_code, "final": r.url, "ctype": ctype[:60]})
        rec.pop("err", None)
        is_html = "html" in ctype.lower() or raw.lstrip()[:15].lower().startswith((b"<!doctype", b"<html"))
        rec["html"] = bool(is_html)
        if not is_html:
            if r.status_code < 400:
                break
            continue
        text = decode(raw, ctype)
        m = TITLE_RE.search(text)
        rec["title"] = clean(m.group(1), 200) if m else ""
        m = LANG_RE.search(text)
        rec["lang"] = m.group(1).lower() if m else ""
        icons = []
        for tag in LINK_RE.findall(text):
            a = attrs(tag)
            rel = a.get("rel", "").lower()
            if "icon" in rel and a.get("href"):
                icons.append({"rel": rel, "href": urljoin(r.url, a["href"]), "sizes": a.get("sizes", "")})
        rec["icons"] = icons[:8]
        for tag in META_RE.findall(text):
            a = attrs(tag)
            key = (a.get("name") or a.get("property") or a.get("itemprop") or "").lower()
            val = a.get("content", "")
            if not val:
                continue
            if key in ("description", "og:description") and "desc" not in rec:
                rec["desc"] = clean(val)
            elif key == "keywords" and "kw" not in rec:
                rec["kw"] = clean(val, 200)
            elif key in ("og:image", "twitter:image") and "og" not in rec:
                rec["og"] = urljoin(r.url, val)
            elif key == "og:site_name" and "site" not in rec:
                rec["site"] = clean(val, 80)
            elif key == "rating" and "adult" in val.lower():
                rec["adult"] = True
        if r.status_code < 400 or rec.get("title"):
            break
    return rec


def done_hosts() -> set[str]:
    if not OUT.exists():
        return set()
    out = set()
    for line in OUT.read_text().splitlines():
        try:
            out.add(json.loads(line)["host"])
        except Exception:
            pass
    return out


def main(hosts_file: str) -> int:
    hosts = [h.strip() for h in Path(hosts_file).read_text().splitlines() if h.strip()]
    seen = done_hosts()
    todo = [h for h in dict.fromkeys(hosts) if h not in seen]
    print(f"hosts={len(hosts)} done={len(seen)} todo={len(todo)}", flush=True)
    start = time.time()
    n = 0
    with ThreadPoolExecutor(max_workers=96) as pool, OUT.open("a") as fh:
        futs = {pool.submit(probe, h): h for h in todo}
        for fut in as_completed(futs):
            try:
                rec = fut.result()
            except Exception as exc:  # noqa: BLE001
                rec = {"host": futs[fut], "err": type(exc).__name__}
            with lock:
                fh.write(json.dumps(rec, ensure_ascii=False) + "\n")
                fh.flush()
            n += 1
            if n % 1000 == 0:
                print(f"{n}/{len(todo)} {time.time()-start:.0f}s", flush=True)
    print(f"done {n} in {time.time()-start:.0f}s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
