#!/usr/bin/env python3
"""Second pass over catalog hosts still missing from the pack."""
from __future__ import annotations

import json
import struct
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from urllib.parse import urlparse

import build_icon_pack as p

CATALOG = p.CATALOG
PACK = p.PACK
MISSING = p.MISSING
REPORT = p.REPORT

GSTATIC_DEFAULT_SHA = "59bfe9bc385ad69f50793ce4a53397316d7a875a7148a63c16df9b674c6cda64"

# Map a host (or any subdomain of it) to a packed brand host.
KNOWN_ALIAS = {
    "microsoftonline.com": "microsoft.com",
    "microsoftonline.cn": "microsoft.com",
    "office.net": "office.com",
    "office365.com": "office.com",
    "outlook.com": "office.com",
    "outlook.cn": "office.com",
    "sharepoint.com": "microsoft.com",
    "visualstudio.com": "microsoft.com",
    "vsassets.io": "microsoft.com",
    "azurewebsites.net": "azure.com",
    "azurefd.net": "azure.com",
    "azureedge.net": "azure.com",
    "windows.net": "microsoft.com",
    "windows.com": "microsoft.com",
    "sfx.ms": "microsoft.com",
    "msftconnecttest.com": "microsoft.com",
    "msecnd.net": "microsoft.com",
    "trafficmanager.net": "azure.com",
    "cloudapp.net": "azure.com",
    "forms.gle": "google.com",
    "goo.gl": "google.com",
    "googleusercontent.com": "google.com",
    "gstatic.com": "google.com",
    "googleapis.com": "google.com",
    "googleadservices.com": "google.com",
    "googlesyndication.com": "google.com",
    "googletagmanager.com": "google.com",
    "google-analytics.com": "google.com",
    "app-measurement.com": "google.com",
    "youtu.be": "youtube.com",
    "ytimg.com": "youtube.com",
    "nflxso.net": "netflix.com",
    "nflxvideo.net": "netflix.com",
    "nflximg.net": "netflix.com",
    "netflix.net": "netflix.com",
    "tiktok-row.net": "tiktok.com",
    "tiktokv.com": "tiktok.com",
    "tiktokcdn.com": "tiktok.com",
    "musical.ly": "tiktok.com",
    "netease.com": "163.com",
    "sankuai.com": "meituan.com",
    "amazon.dev": "amazon.com",
    "amazonaws.com": "amazon.com",
    "awswaf.com": "amazon.com",
    "cloudfront.net": "amazon.com",
    "woa.com": "qq.com",
    "gtimg.com": "qq.com",
    "qpic.cn": "qq.com",
    "tencent-cloud.com": "tencent.com",
    "alibaba-inc.com": "alibaba.com",
    "alibabausercontent.com": "alibaba.com",
    "alicdn.com": "alibaba.com",
    "aliyuncs.com": "aliyun.com",
    "icloud.com": "apple.com",
    "mzstatic.com": "apple.com",
    "cdn-apple.com": "apple.com",
    "fbcdn.net": "facebook.com",
    "facebook.net": "facebook.com",
    "whatsapp.net": "whatsapp.com",
    "twitter.com": "x.com",
    "twimg.com": "x.com",
    "t.co": "x.com",
}


def parse_pack(data: bytes) -> dict[str, bytes]:
    out: dict[str, bytes] = {}
    if not data.startswith(b"CNIC1\0") or len(data) < 10:
        return out
    off = 6
    count = struct.unpack_from("<I", data, off)[0]
    off += 4
    entries = []
    for _ in range(count):
        (n,) = struct.unpack_from("<H", data, off)
        off += 2
        eid = data[off : off + n].decode()
        off += n
        blob_off, blob_len = struct.unpack_from("<II", data, off)
        off += 8
        entries.append((eid, blob_off, blob_len))
    blob_start = off
    for eid, blob_off, blob_len in entries:
        out[eid] = bytes(data[blob_start + blob_off : blob_start + blob_off + blob_len])
    return out


def current_ids() -> set[str]:
    data = PACK.read_bytes() if PACK.exists() else b""
    return set(parse_pack(data))


def host_variants(host: str) -> list[str]:
    host = host.removeprefix("www.")
    return [host, f"www.{host}"] if host else []


def http_get_ex(url: str, timeout: int = 4) -> tuple[bytes | None, dict[str, str]]:
    import urllib.request

    req = urllib.request.Request(
        url,
        headers={"User-Agent": p.UA, "Accept": "image/*,*/*;q=0.8"},
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as res:
            headers = {k.lower(): v for k, v in res.headers.items()}
            data = res.read(512_000)
            return data, headers
    except Exception:
        return None, {}


def to_webp_any(raw: bytes) -> bytes | None:
    if not raw or len(raw) < 40:
        return None
    import hashlib

    if hashlib.sha256(raw).hexdigest() == GSTATIC_DEFAULT_SHA or (
        len(raw) == 726 and raw[:8] == b"\x89PNG\r\n\x1a\n"
    ):
        return None
    head = raw.lstrip()[:24]
    if head.startswith(b"<svg") or head.startswith(b"<?xml"):
        import subprocess

        try:
            png = subprocess.check_output(
                ["rsvg-convert", "-w", str(p.SIZE), "-h", str(p.SIZE)],
                input=raw,
                stderr=subprocess.DEVNULL,
                timeout=8,
            )
            return p.to_webp(png)
        except Exception:
            return None
    return p.to_webp(raw)


def extra_fetch(host: str) -> bytes | None:
    """CDN-only retry: gstatic (with www) then icon.horse (reject generated fallbacks)."""
    variants = host_variants(host)
    if not variants:
        return None
    urls: list[tuple[str, bool, int]] = []
    for h in variants:
        urls.append(
            (
                "https://t1.gstatic.com/faviconV2?client=SOCIAL&type=FAVICON"
                f"&fallback_opts=TYPE,SIZE,URL&url=http://{h}&size=64",
                False,
                4,
            )
        )
    for h in variants:
        urls.append((f"https://icon.horse/icon/{h}", True, 6))
    for url, require_real, timeout in urls:
        raw, headers = http_get_ex(url, timeout=timeout)
        if not raw:
            continue
        if require_real and (headers.get("x-icon-fallback") or "").lower() == "true":
            continue
        blob = to_webp_any(raw)
        if blob:
            try:
                (p.CACHE / f"{variants[0]}.bin").write_bytes(raw)
            except Exception:
                pass
            return blob
    return None


def entry_host(entry: dict) -> str:
    host = (entry.get("iconHost") or "").removeprefix("www.")
    if host:
        return host
    try:
        return (urlparse(entry["url"]).hostname or "").removeprefix("www.")
    except Exception:
        return ""


def alias_blob(host: str, host_blobs: dict[str, bytes]) -> bytes | None:
    host = host.removeprefix("www.")
    if not host:
        return None
    if host in host_blobs:
        return host_blobs[host]
    for key, target in KNOWN_ALIAS.items():
        if host == key or host.endswith("." + key):
            blob = host_blobs.get(target.removeprefix("www."))
            if blob:
                return blob
    parts = host.split(".")
    for i in range(1, max(len(parts) - 1, 1)):
        parent = ".".join(parts[i:])
        if parent in host_blobs:
            return host_blobs[parent]
    return None


def main() -> int:
    catalog = json.loads(CATALOG.read_text())
    services = catalog["services"]
    merged = parse_pack(PACK.read_bytes() if PACK.exists() else b"")
    need = [s for s in services if s["id"] not in merged]
    print(f"have={len(merged)} need={len(need)}")
    start = time.time()
    got = 0
    fetched: dict[str, bytes] = {}

    def job(entry):
        host = entry_host(entry)
        if not host:
            return entry["id"], None
        return entry["id"], extra_fetch(host)

    with ThreadPoolExecutor(max_workers=24) as pool:
        futs = [pool.submit(job, e) for e in need]
        for fut in as_completed(futs):
            eid, blob = fut.result()
            got += 1
            if blob:
                fetched[eid] = blob
                merged[eid] = blob
            if got % 400 == 0 or got == len(need):
                print(
                    f"retry {got}/{len(need)} ok={len(fetched)} "
                    f"elapsed={time.time() - start:.0f}s",
                    flush=True,
                )

    # Host-family alias from already packed (and newly fetched) brand icons.
    host_blobs: dict[str, bytes] = {}
    id_to_service = {s["id"]: s for s in services}
    for eid, blob in merged.items():
        h = entry_host(id_to_service[eid]) if eid in id_to_service else ""
        if h and h not in host_blobs:
            host_blobs[h] = blob

    aliased = 0
    for entry in services:
        if entry["id"] in merged:
            continue
        blob = alias_blob(entry_host(entry), host_blobs)
        if blob:
            merged[entry["id"]] = blob
            aliased += 1
    print(f"aliased={aliased}", flush=True)

    p.write_pack(merged)
    still = [s for s in services if s["id"] not in merged]
    MISSING.write_text(
        "\n".join(f"{s['id']}\t{s.get('iconHost', '')}\t{s['url']}" for s in still)
        + ("\n" if still else "")
    )
    report = {
        "total": len(services),
        "packed": len(merged),
        "missing": len(still),
        "retryAdded": len(fetched),
        "aliased": aliased,
        "packBytes": PACK.stat().st_size,
        "elapsedSec": round(time.time() - start, 1),
    }
    REPORT.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
