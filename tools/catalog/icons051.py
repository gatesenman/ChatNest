"""0.5.1 icon resolution: one real icon per catalog row, plus a contrast tone.

Order per row:
  0. Hand-curated overlay (/opt/chatnest/icon-pack2/manual/<id>.webp)
  1. Official bundled PNG (src/assets/brands/<id>.png)
  2. Simple Icons SVG for curated rows (matched by id/icon), drawn in the brand colour
  3. Site icon by host (cached per host under /opt/chatnest/icon-pack2/hosts):
     cached favicon bytes -> <link rel=icon/apple-touch-icon> from the homepage
     probe -> gstatic faviconV2 (host, www.host) -> icon.horse (real only) ->
     DuckDuckGo -> Yandex -> /apple-touch-icon.png, /favicon.ico ->
     Wikidata logo (P154/P8972/P2910 via the official-website search) ->
     og:image (centre crop)
  4. Simple Icons matched by the host label, in brand colour (last resort)

Tone: decoded 32px RGBA, visible pixels (alpha > 40). "dark" = mean luma < 0.24
with < 10% bright pixels (vanishes on dark cards); "light" = mean luma > 0.82,
< 10% dark pixels and a transparent background (vanishes on light cards).
"""
from __future__ import annotations

import hashlib
import io
import json
import re
import subprocess
import threading
from pathlib import Path
from urllib.parse import quote

import requests
import urllib3
from PIL import Image

urllib3.disable_warnings()

ROOT = Path(__file__).resolve().parents[2]
BUNDLED = ROOT / "src/assets/brands"
SIMPLE = ROOT / "node_modules/simple-icons"
OLD_CACHE = Path("/opt/chatnest/icon-cache")
HOSTS = Path("/opt/chatnest/icon-pack2/hosts")
NEG = Path("/opt/chatnest/icon-pack2/neg")
MANUAL = Path("/opt/chatnest/icon-pack2/manual")
SIZE = 32
QUALITY = 72
UA = ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
      "(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
GSTATIC_DEFAULT = "59bfe9bc385ad69f50793ce4a53397316d7a875a7148a63c16df9b674c6cda64"
HOSTS.mkdir(parents=True, exist_ok=True)
NEG.mkdir(parents=True, exist_ok=True)
_local = threading.local()


def session() -> requests.Session:
    s = getattr(_local, "s", None)
    if s is None:
        s = requests.Session()
        s.headers.update({"User-Agent": UA, "Accept": "image/avif,image/webp,image/*,*/*;q=0.8"})
        _local.s = s
    return s


def get(url: str, timeout: float = 6) -> tuple[bytes | None, dict]:
    try:
        extra = {"User-Agent": "ChatNestCatalog/0.5.1 (icon build)"} if "wikipedia.org" in url or "wikimedia.org" in url else None
        r = session().get(url, headers=extra, timeout=(4, timeout), verify=False, allow_redirects=True, stream=True)
        if r.status_code >= 400:
            r.close()
            return None, {}
        raw = b""
        for chunk in r.iter_content(65536):
            raw += chunk
            if len(raw) > 1_500_000:
                break
        r.close()
        return raw, {k.lower(): v for k, v in r.headers.items()}
    except Exception:
        return None, {}


# ---------- image handling ----------

def _svg_png(svg: bytes, fill: str | None = None) -> bytes | None:
    if fill:
        svg = re.sub(rb"<svg\b", b'<svg fill="#' + fill.encode() + b'"', svg, count=1)
    try:
        return subprocess.check_output(["rsvg-convert", "-w", "96", "-h", "96"], input=svg,
                                       stderr=subprocess.DEVNULL, timeout=10)
    except Exception:
        return None


def to_rgba(raw: bytes) -> Image.Image | None:
    if not raw or len(raw) < 40:
        return None
    if hashlib.sha256(raw).hexdigest() == GSTATIC_DEFAULT:
        return None
    head = raw.lstrip()[:200].lower()
    if head.startswith(b"<svg") or (head.startswith(b"<?xml") and b"<svg" in raw[:2000].lower()):
        raw = _svg_png(raw) or b""
        if not raw:
            return None
    elif head.startswith((b"<!doctype", b"<html", b"{", b"<")):
        return None
    try:
        im = Image.open(io.BytesIO(raw))
        if getattr(im, "n_frames", 1) > 1 and im.format == "ICO":
            pass
        if im.format == "ICO":
            # pick the largest frame
            sizes = sorted(im.info.get("sizes", []) or [im.size], key=lambda s: s[0] * s[1])
            if sizes:
                im.size = sizes[-1]  # type: ignore[misc]
        im.load()
        if im.width < 8 or im.height < 8:
            return None
        return im.convert("RGBA")
    except Exception:
        return None


def square(im: Image.Image, crop: bool = False, emblem: bool = False) -> Image.Image:
    if emblem:
        box = im.getbbox()
        if box:
            im = im.crop(box)
        if im.width > im.height * 1.8:
            # Wide wordmark: keep the leading emblem square.
            im = im.crop((0, 0, im.height, im.height))
    if crop and abs(im.width - im.height) > 2:
        side = min(im.width, im.height)
        left = (im.width - side) // 2
        top = (im.height - side) // 2
        im = im.crop((left, top, left + side, top + side))
    im = im.copy()
    im.thumbnail((SIZE, SIZE), Image.Resampling.LANCZOS)
    canvas = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    canvas.paste(im, ((SIZE - im.width) // 2, (SIZE - im.height) // 2), im)
    return canvas


def luma(p) -> float:
    return (0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]) / 255


def stats(im: Image.Image) -> dict:
    px = list(im.getdata())
    vis = [p for p in px if p[3] > 40]
    if not vis:
        return {"coverage": 0.0}
    ls = [luma(p) for p in vis]
    mean = sum(ls) / len(ls)
    var = sum((x - mean) ** 2 for x in ls) / len(ls)
    cols = {(p[0] // 24, p[1] // 24, p[2] // 24) for p in vis}
    return {
        "coverage": len(vis) / len(px),
        "mean": mean,
        "std": var ** 0.5,
        "bright": sum(1 for x in ls if x > 0.55) / len(ls),
        "dark": sum(1 for x in ls if x < 0.25) / len(ls),
        "colors": len(cols),
    }


def usable(im: Image.Image) -> bool:
    s = stats(im)
    if s["coverage"] < 0.04:
        return False
    # A flat single-colour square carries no mark.
    if s["coverage"] > 0.95 and s["std"] < 0.012 and s["colors"] <= 2:
        return False
    return True


def tone_of(im: Image.Image) -> str | None:
    s = stats(im)
    if s["coverage"] == 0:
        return None
    if s["mean"] < 0.24 and s["bright"] < 0.10:
        return "dark"
    if s["mean"] > 0.82 and s["dark"] < 0.10 and s["coverage"] < 0.80:
        return "light"
    return None


def encode(im: Image.Image) -> bytes:
    buf = io.BytesIO()
    im.save(buf, "WEBP", quality=QUALITY, method=6)
    return buf.getvalue()


def from_raw(raw: bytes | None, crop: bool = False, emblem: bool = False) -> Image.Image | None:
    if not raw:
        return None
    im = to_rgba(raw)
    if im is None:
        return None
    sq = square(im, crop=crop, emblem=emblem)
    return sq if usable(sq) else None


# ---------- simple icons ----------

_si: dict | None = None


def simple_index() -> dict[str, dict]:
    global _si
    if _si is None:
        data = json.loads((SIMPLE / "data/simple-icons.json").read_text())
        data = data if isinstance(data, list) else data.get("icons", [])
        _si = {}
        for ic in data:
            slug = ic.get("slug") or re.sub(r"[^a-z0-9]", "", ic["title"].lower())
            _si[slug] = ic
    return _si


def simple_icon(slug: str) -> Image.Image | None:
    slug = (slug or "").lower()
    info = simple_index().get(slug)
    path = SIMPLE / "icons" / f"{slug}.svg"
    if not info or not path.exists():
        return None
    png = _svg_png(path.read_bytes(), info.get("hex") or "000000")
    return from_raw(png) if png else None


# ---------- host chain ----------

WIKI: dict[str, list[str]] = {}
WIKI_HEADERS = {"User-Agent": "ChatNestCatalog/0.5.1 (icon build; contact: box)", "Accept": "application/sparql-results+json"}
_LOGO_SKIP = re.compile(r"(commons-logo|wikidata|wiktionary|wikiquote|wikinews|wikisource|wikibooks|wikimedia|ooui|oojs|symbol|flag of|edit-ltr|question_book|ambox|padlock)", re.I)


def wikidata_prefetch(hosts: list[str]) -> None:
    """Fill WIKI[host] with candidate logo file URLs from Wikidata/Wikipedia (batched)."""
    hosts = [h.removeprefix("www.") for h in hosts if h]
    for i in range(0, len(hosts), 40):
        chunk = hosts[i:i + 40]
        vals = []
        for h in chunk:
            for scheme in ("http://", "https://"):
                for w in ("", "www."):
                    for tail in ("", "/"):
                        vals.append(f"<{scheme}{w}{h}{tail}>")
        q = ("SELECT ?site ?logo ?icon ?small ?en ?zh WHERE { VALUES ?site { " + " ".join(vals) + " } "
             "?item wdt:P856 ?site . OPTIONAL { ?item wdt:P154 ?logo } OPTIONAL { ?item wdt:P2910 ?icon } "
             "OPTIONAL { ?item wdt:P8972 ?small } "
             "OPTIONAL { ?en schema:about ?item ; schema:isPartOf <https://en.wikipedia.org/> } "
             "OPTIONAL { ?zh schema:about ?item ; schema:isPartOf <https://zh.wikipedia.org/> } }")
        try:
            r = requests.post("https://query.wikidata.org/sparql", data={"query": q}, headers=WIKI_HEADERS, timeout=90)
            rows = r.json()["results"]["bindings"]
        except Exception as exc:  # noqa: BLE001
            print("wikidata batch failed", type(exc).__name__)
            continue
        for row in rows:
            site = row["site"]["value"].lower()
            host = re.sub(r"^https?://(www\.)?", "", site).rstrip("/")
            urls = WIKI.setdefault(host, [])
            for key in ("small", "icon", "logo"):
                if key in row:
                    name = row[key]["value"].rsplit("/", 1)[-1]
                    urls.append("https://commons.wikimedia.org/wiki/Special:FilePath/" + name + "?width=128")
            for key, wiki in (("en", "en"), ("zh", "zh")):
                if key in row:
                    title = row[key]["value"].rsplit("/wiki/", 1)[-1]
                    try:
                        api = requests.get(f"https://{wiki}.wikipedia.org/w/api.php", params={
                            "action": "query", "prop": "images", "titles": requests.utils.unquote(title),
                            "imlimit": 50, "format": "json", "redirects": 1}, headers=WIKI_HEADERS, timeout=15).json()
                        for page in api.get("query", {}).get("pages", {}).values():
                            for img in page.get("images", []):
                                name = img["title"].split(":", 1)[-1]
                                if ("logo" in name.lower() or "标志" in name or "標誌" in name) and not _LOGO_SKIP.search(name):
                                    urls.append(f"https://{wiki}.wikipedia.org/wiki/Special:FilePath/" + quote(name.replace(" ", "_")) + "?width=128")
                    except Exception:
                        pass


def _wikidata_logo(host: str) -> bytes | None:
    for url in WIKI.get(host.removeprefix("www."), [])[:4]:
        raw, _ = get(url, 12)
        if raw:
            return raw
    return None


def host_chain(host: str, probe: dict | None) -> tuple[Image.Image | None, str]:
    h = host.removeprefix("www.")
    variants = [h, "www." + h]
    old = OLD_CACHE / f"{h}.bin"
    if old.exists():
        im = from_raw(old.read_bytes())
        if im:
            return im, "cache"
    links = list((probe or {}).get("icons") or [])

    def rank(link: dict) -> int:
        rel = link.get("rel", "")
        m = re.findall(r"(\d+)x\d+", link.get("sizes", ""))
        size = max(map(int, m)) if m else (180 if "apple" in rel else 32)
        if link["href"].lower().endswith(".svg") or "mask-icon" in rel:
            size = 120 if "mask" not in rel else 1
        return -min(size, 256)

    for link in sorted(links, key=rank)[:4]:
        if link["href"].startswith("data:"):
            continue
        raw, _ = get(link["href"])
        im = from_raw(raw)
        if im:
            return im, "html-link"
    for v in variants:
        raw, _ = get(f"https://t1.gstatic.com/faviconV2?client=SOCIAL&type=FAVICON&fallback_opts=TYPE,SIZE,URL&url=http://{v}&size=64", 5)
        im = from_raw(raw)
        if im:
            return im, "gstatic"
    raw, headers = get(f"https://icon.horse/icon/{h}", 7)
    if raw and headers.get("x-icon-fallback", "").lower() != "true":
        im = from_raw(raw)
        if im:
            return im, "icon.horse"
    for url in (f"https://icons.duckduckgo.com/ip3/{h}.ico", f"https://favicon.yandex.net/favicon/{h}?size=32&stub=0"):
        raw, _ = get(url, 5)
        im = from_raw(raw)
        if im:
            return im, "ddg-yandex"
    for v in variants:
        for path in ("/apple-touch-icon.png", "/favicon.ico", "/favicon.png", "/favicon.svg"):
            raw, _ = get(f"https://{v}{path}", 5)
            im = from_raw(raw)
            if im:
                return im, "origin"
    raw = _wikidata_logo(h)
    im = from_raw(raw, emblem=True) if raw else None
    if im:
        return im, "wikidata"
    og = (probe or {}).get("og")
    if og:
        raw, _ = get(og, 8)
        im = from_raw(raw, crop=True)
        if im:
            return im, "og-image"
    return None, ""


def resolve_host(host: str, probe: dict | None) -> tuple[bytes | None, str]:
    """Cached per host. Returns (webp, source)."""
    h = host.removeprefix("www.")
    hit = HOSTS / f"{h}.webp"
    meta = HOSTS / f"{h}.src"
    if hit.exists():
        return hit.read_bytes(), meta.read_text() if meta.exists() else "cache2"
    neg = NEG / h
    if neg.exists():
        return None, ""
    im, src = host_chain(h, probe)
    if im is None:
        neg.write_text("1")
        return None, ""
    blob = encode(im)
    hit.write_bytes(blob)
    meta.write_text(src)
    return blob, src


def resolve_entry(entry: dict, probe: dict | None) -> tuple[bytes | None, str]:
    eid = entry["id"]
    icon = entry.get("icon") or eid
    # 0.6.1: hand-curated marks win over bundled and fetched favicons.
    for stem in dict.fromkeys([eid, icon]):
        webp = MANUAL / f"{stem}.webp"
        if webp.exists():
            im = from_raw(webp.read_bytes())
            if im:
                return encode(im), "manual"
    for stem in dict.fromkeys([icon, eid]):
        png = BUNDLED / f"{stem}.png"
        if png.exists():
            im = from_raw(png.read_bytes())
            if im:
                return encode(im), "bundled"
    if entry.get("curated"):
        for stem in dict.fromkeys([icon, eid]):
            im = simple_icon(stem)
            if im:
                return encode(im), "simple"
    host = (entry.get("iconHost") or "").removeprefix("www.")
    if host:
        blob, src = resolve_host(host, probe)
        if blob:
            return blob, src
        label = host.split(".")[0]
        im = simple_icon(label)
        if im:
            return encode(im), "simple-label"
    return None, ""


def tone_of_blob(blob: bytes) -> str | None:
    try:
        return tone_of(Image.open(io.BytesIO(blob)).convert("RGBA"))
    except Exception:
        return None
