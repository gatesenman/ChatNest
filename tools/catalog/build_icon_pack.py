#!/usr/bin/env python3
"""Build a compact WebP icon pack for every catalog entry.

Sources, in order:
  1. Official bundled PNGs in src/assets/brands
  2. Simple Icons SVGs (CC0)
  3. Previously cached favicon bytes
  4. Build-time fetch: site apple-touch/favicon, DuckDuckGo, Yandex,
     iowen (Chinese hosts), then Google s2 only for non-CN leftovers.

Output: /opt/chatnest/icon-pack/icons.pack  (CNIC1 format)
        /opt/chatnest/icon-pack/missing.txt
        /opt/chatnest/icon-pack/report.json
"""
from __future__ import annotations

import io
import json
import os
import re
import struct
import subprocess
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "src/lib/catalog-data.json"
BUNDLED = ROOT / "src/assets/brands"
SIMPLE_ICONS = ROOT / "node_modules/simple-icons"
CACHE = Path("/opt/chatnest/icon-cache")
OUT_DIR = Path("/opt/chatnest/icon-pack")
PACK = OUT_DIR / "icons.pack"
MISSING = OUT_DIR / "missing.txt"
REPORT = OUT_DIR / "report.json"
UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
SIZE = 32
QUALITY = 70
WORKERS = 36
TIMEOUT = 8

CN_SUFFIXES = (".cn", ".com.cn", ".net.cn", ".org.cn", ".gov.cn", ".edu.cn")


def is_cn_host(host: str, name_zh: str = "") -> bool:
    h = host.lower()
    if h.endswith(CN_SUFFIXES) or h.endswith(".cn"):
        return True
    if re.search(r"[\u4e00-\u9fff]", name_zh or ""):
        return True
    return False


def to_webp(data: bytes, size: int = SIZE) -> bytes | None:
    try:
        im = Image.open(io.BytesIO(data))
        if im.width < 8 or im.height < 8:
            return None
        im = im.convert("RGBA")
        im.thumbnail((size, size), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        canvas.paste(im, ((size - im.width) // 2, (size - im.height) // 2), im)
        # reject nearly empty
        extrema = canvas.getextrema()
        if extrema and extrema[-1][1] == 0:
            return None
        buf = io.BytesIO()
        canvas.save(buf, "WEBP", quality=QUALITY, method=6)
        blob = buf.getvalue()
        if len(blob) < 40:
            return None
        return blob
    except Exception:
        return None


def svg_to_webp(svg_path: Path) -> bytes | None:
    try:
        png = subprocess.check_output(
            ["rsvg-convert", "-w", str(SIZE), "-h", str(SIZE), str(svg_path)],
            stderr=subprocess.DEVNULL,
        )
        return to_webp(png)
    except Exception:
        return None


def http_get(url: str, timeout: int = TIMEOUT) -> bytes | None:
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "image/*,*/*;q=0.8"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as res:
            ctype = (res.headers.get("Content-Type") or "").lower()
            if "text/html" in ctype or "application/json" in ctype or "text/plain" in ctype:
                # still try if small image/x-icon served as octet
                data = res.read(512_000)
                if data[:20].lstrip().startswith((b"<", b"{", b"<!")):
                    return None
                return data
            return res.read(512_000)
    except Exception:
        return None


def fetch_icon(host: str, chinese: bool) -> bytes | None:
    host = host.removeprefix("www.")
    cached = CACHE / f"{host}.bin"
    if cached.exists() and cached.stat().st_size > 40:
        blob = to_webp(cached.read_bytes())
        if blob:
            return blob
    urls = [
        f"https://{host}/apple-touch-icon.png",
        f"https://{host}/favicon.ico",
        f"https://icons.duckduckgo.com/ip3/{host}.ico",
        f"https://favicon.yandex.net/favicon/{host}?size=32",
    ]
    if chinese:
        urls.insert(2, f"https://api.iowen.cc/favicon/{host}.png")
    else:
        urls.append(f"https://www.google.com/s2/favicons?domain={host}&sz=64")
    for url in urls:
        raw = http_get(url)
        if not raw:
            continue
        blob = to_webp(raw)
        if blob:
            try:
                cached.write_bytes(raw)
            except Exception:
                pass
            return blob
    return None


def load_simple_slugs() -> dict[str, Path]:
    slugs = {}
    icons_dir = SIMPLE_ICONS / "icons"
    if not icons_dir.exists():
        return slugs
    for p in icons_dir.glob("*.svg"):
        slugs[p.stem.lower()] = p
    return slugs


def write_pack(items: dict[str, bytes]) -> None:
    # CNIC1: magic, u32 count, then (u16 id_len, id, u32 off, u32 len)*count, then blobs
    ids = sorted(items)
    index = []
    blobs = bytearray()
    for i in ids:
        blob = items[i]
        index.append((i, len(blobs), len(blob)))
        blobs.extend(blob)
    buf = bytearray(b"CNIC1\0")
    buf.extend(struct.pack("<I", len(index)))
    for i, off, ln in index:
        raw = i.encode("utf-8")
        buf.extend(struct.pack("<H", len(raw)))
        buf.extend(raw)
        buf.extend(struct.pack("<II", off, ln))
    buf.extend(blobs)
    PACK.write_bytes(buf)


def main() -> int:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    CACHE.mkdir(parents=True, exist_ok=True)
    data = json.loads(CATALOG.read_text())
    services = data["services"]
    slugs = load_simple_slugs()
    print(f"services={len(services)} simple-icons={len(slugs)} bundled={len(list(BUNDLED.glob('*.png')))}")

    found: dict[str, bytes] = {}
    sources = {"bundled": 0, "simple": 0, "fetch": 0, "cache": 0}
    need_fetch: list[dict] = []

    for entry in services:
        eid = entry["id"]
        icon = entry.get("icon") or eid
        host = (entry.get("iconHost") or "").removeprefix("www.")
        # official PNG
        for stem in {icon, eid}:
            png = BUNDLED / f"{stem}.png"
            if png.exists():
                blob = to_webp(png.read_bytes())
                if blob:
                    found[eid] = blob
                    sources["bundled"] += 1
                    break
        if eid in found:
            continue
        # simple-icons
        for stem in {icon, eid, host.split(".")[0] if host else ""}:
            path = slugs.get(stem.lower()) if stem else None
            if path:
                blob = svg_to_webp(path)
                if blob:
                    found[eid] = blob
                    sources["simple"] += 1
                    break
        if eid in found:
            continue
        # cache
        if host:
            cached = CACHE / f"{host}.bin"
            if cached.exists():
                blob = to_webp(cached.read_bytes())
                if blob:
                    found[eid] = blob
                    sources["cache"] += 1
                    continue
        need_fetch.append(entry)

    print(f"local {len(found)} bundled={sources['bundled']} simple={sources['simple']} cache={sources['cache']} fetch={len(need_fetch)}")

    # Resume support: existing pack not required; we refetch missing only.
    start = time.time()
    done = 0

    def job(entry: dict) -> tuple[str, bytes | None]:
        host = (entry.get("iconHost") or "").removeprefix("www.")
        if not host:
            try:
                from urllib.parse import urlparse
                host = (urlparse(entry["url"]).hostname or "").removeprefix("www.")
            except Exception:
                host = ""
        if not host:
            return entry["id"], None
        blob = fetch_icon(host, is_cn_host(host, entry.get("nameZh") or ""))
        return entry["id"], blob

    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        futs = [pool.submit(job, e) for e in need_fetch]
        for fut in as_completed(futs):
            eid, blob = fut.result()
            done += 1
            if blob:
                found[eid] = blob
                sources["fetch"] += 1
            if done % 500 == 0 or done == len(need_fetch):
                print(f"fetch {done}/{len(need_fetch)} ok={sources['fetch']} elapsed={time.time()-start:.0f}s")

    missing = [s["id"] + "\t" + (s.get("iconHost") or "") + "\t" + s["url"] for s in services if s["id"] not in found]
    MISSING.write_text("\n".join(missing) + ("\n" if missing else ""))
    write_pack(found)
    report = {
        "total": len(services),
        "packed": len(found),
        "missing": len(missing),
        "sources": sources,
        "packBytes": PACK.stat().st_size,
        "sizePx": SIZE,
        "quality": QUALITY,
        "elapsedSec": round(time.time() - start, 1),
    }
    REPORT.write_text(json.dumps(report, indent=2))
    print(json.dumps(report, indent=2))
    print("wrote", PACK, "missing", len(missing))
    return 0 if len(found) / max(1, len(services)) >= 0.9 else 2


if __name__ == "__main__":
    sys.exit(main())
