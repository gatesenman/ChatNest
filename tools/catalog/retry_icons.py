#!/usr/bin/env python3
"""Second pass over catalog hosts still missing from the pack."""
from __future__ import annotations

import json
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from urllib.parse import urlparse

import build_icon_pack as p

CATALOG = p.CATALOG
PACK = p.PACK
MISSING = p.MISSING
REPORT = p.REPORT


def current_ids() -> set[str]:
    # Re-parse existing pack
    data = PACK.read_bytes() if PACK.exists() else b""
    ids = set()
    if data.startswith(b"CNIC1\0") and len(data) >= 10:
        import struct
        off = 6
        count = struct.unpack_from("<I", data, off)[0]
        off += 4
        for _ in range(count):
            (n,) = struct.unpack_from("<H", data, off)
            off += 2
            ids.add(data[off:off + n].decode())
            off += n + 8
    return ids


def extra_fetch(host: str) -> bytes | None:
    host = host.removeprefix("www.")
    urls = [
        f"https://www.google.com/s2/favicons?domain={host}&sz=64",
        f"https://favicon.im/{host}?larger=true",
        f"https://favicon.yandex.net/favicon/{host}?size=32",
        f"https://api.iowen.cc/favicon/{host}.png",
        f"https://icons.duckduckgo.com/ip3/{host}.ico",
        f"https://{host}/apple-touch-icon-precomposed.png",
        f"https://{host}/favicon.png",
        f"https://{host}/favicon.svg",
    ]
    for url in urls:
        raw = p.http_get(url, timeout=8)
        if not raw:
            continue
        blob = p.to_webp(raw)
        if blob:
            try:
                (p.CACHE / f"{host}.bin").write_bytes(raw)
            except Exception:
                pass
            return blob
    return None


def main() -> int:
    catalog = json.loads(CATALOG.read_text())
    have = current_ids()
    need = [s for s in catalog["services"] if s["id"] not in have]
    print(f"have={len(have)} need={len(need)}")
    found = {}
    # reload existing blobs from pack to merge
    # easier: re-run write after fetching missing, but keep existing via cache+reconvert
    # Load all found by re-reading services already in pack: we'll rebuild from cache + bundled later.
    start = time.time()
    got = 0

    def job(entry):
        host = (entry.get("iconHost") or "").removeprefix("www.")
        if not host:
            try:
                host = (urlparse(entry["url"]).hostname or "").removeprefix("www.")
            except Exception:
                host = ""
        if not host:
            return entry["id"], None
        return entry["id"], extra_fetch(host)

    new_blobs: dict[str, bytes] = {}
    with ThreadPoolExecutor(max_workers=40) as pool:
        futs = [pool.submit(job, e) for e in need]
        for fut in as_completed(futs):
            eid, blob = fut.result()
            got += 1
            if blob:
                new_blobs[eid] = blob
                # also store immediately under cache already
            if got % 400 == 0 or got == len(need):
                print(f"retry {got}/{len(need)} ok={len(new_blobs)} elapsed={time.time()-start:.0f}s")

    # Rebuild full pack: existing + new, using build_icon_pack local sources + cache
    # Simplest: write new blobs into cache by host, then rerun main local+cache path only?
    # We already wrote cache files. Merge into pack by parsing old pack blobs.
    import struct
    data = PACK.read_bytes()
    merged: dict[str, bytes] = dict(new_blobs)
    if data.startswith(b"CNIC1\0"):
        off = 6
        count = struct.unpack_from("<I", data, off)[0]
        off += 4
        entries = []
        for _ in range(count):
            (n,) = struct.unpack_from("<H", data, off)
            off += 2
            eid = data[off:off + n].decode()
            off += n
            blob_off, blob_len = struct.unpack_from("<II", data, off)
            off += 8
            entries.append((eid, blob_off, blob_len))
        blob_start = off
        for eid, blob_off, blob_len in entries:
            if eid not in merged:
                merged[eid] = bytes(data[blob_start + blob_off:blob_start + blob_off + blob_len])

    p.write_pack(merged)
    still = [s for s in catalog["services"] if s["id"] not in merged]
    MISSING.write_text("\n".join(f"{s['id']}\t{s.get('iconHost','')}\t{s['url']}" for s in still) + ("\n" if still else ""))
    report = {
        "total": len(catalog["services"]),
        "packed": len(merged),
        "missing": len(still),
        "retryAdded": len(new_blobs),
        "packBytes": PACK.stat().st_size,
    }
    REPORT.write_text(json.dumps(report, indent=2))
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
