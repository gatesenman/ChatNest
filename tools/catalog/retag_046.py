#!/usr/bin/env python3
"""Re-tag and prune the 0.4.x catalog in place (rounds 4–5).

Keeps official URLs, icons and ranks. Removes lookalike / tracker / CDN /
infra leftovers that slipped into the 2500. Reclassifies everything with the
updated classifier so 'other' is no longer the majority.
"""
from __future__ import annotations

import json
import sys
from collections import Counter
from pathlib import Path
from urllib.parse import urlparse

from classify import GROUPS, classify, domain_of
from exclusions import is_excluded

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "src/lib/catalog-data.json"

# Hosts (no www.) that are not a user-facing app tile.
JUNK_HOSTS = {
    "chatgpt.site", "chatgpt-team.site",
    "app-analytics-services.com", "app-analytics-services-att.com",
    "vk-analytics.ru",
    "adtrafficquality.google", "adobedtm.com", "adobedc.net",
    "bdtelemetry.amazon",
    "steamstatic.com", "yastatic.net", "featureassets.org", "nflxso.net",
    "registrar-servers.com", "yandex.net",
    "microsoftpersonalcontent.com", "apple-cloudkit.com",
    "safebrowsing.apple", "apple.co",
    "samsungcloudsolution.com", "samsungcloudsolution.net",
    "samsungosp.com", "samsungacr.com", "samsungqbe.com", "samsungcloud.tv",
    "core.microsoft.com", "usgovcloudapi.net",
    "googlezip.net", "share.google", "withgoogle.com",
    "cloudflarestorage.com", "h264.io",
    "xiaomi.net",  # infra sibling of xiaomi.com
    "gwfb.net", "triplinkintl.com",  # leftover unidentifiable / typo-like
}

# Host prefixes / suffixes that are almost always infra in this list.
JUNK_SUBSTR = (
    "telemetry", "tagmanager", "googletag", "doubleclick",
    "akamaized", "akamaihd", "fbcdn", "yimg.com",
)

# Keep these even if a heuristic would drop them.
KEEP_HOSTS = {
    "akamai.com", "fastly.com", "cloudflare.com", "cloudflare.app",
    "dns-shop.ru", "newrelic.com", "sentry.io",
}


def host_of(url: str) -> str:
    try:
        h = (urlparse(url).hostname or "").lower()
    except Exception:
        h = ""
    if h.startswith("www."):
        h = h[4:]
    return h


def is_junk(url: str, entry_id: str, name: str) -> bool:
    h = host_of(url)
    if h in KEEP_HOSTS:
        return False
    if h in JUNK_HOSTS or host_of("https://" + h) in JUNK_HOSTS:
        return True
    if is_excluded(h):
        return True
    blob = f"{h} {entry_id} {name}".lower()
    if any(s in blob for s in JUNK_SUBSTR):
        return True
    # typo-squat style: well-known brand + odd TLD already listed in JUNK_HOSTS
    return False


def main() -> int:
    data = json.loads(OUT.read_text())
    before = len(data["services"])
    by_group_before = Counter(s["group"] for s in data["services"])
    kept = []
    removed = []
    for s in data["services"]:
        if is_junk(s.get("url") or "", s.get("id") or "", s.get("name") or ""):
            removed.append((s.get("id"), s.get("url"), s.get("group")))
            continue
        # Only retag 'other'. Existing group assignments were curated or already
        # classified; remapping them demotes real Work/Selling apps.
        host = host_of(s.get("url") or "")
        if s.get("group") == "other" or s.get("group") not in GROUPS:
            fresh = classify(host, s.get("name") or "", s.get("keywords") or "", preset=None)
            s["group"] = fresh
        kept.append(s)

    if len(kept) < 2000:
        print(f"ERROR: only {len(kept)} left after pruning (need >= 2000)", file=sys.stderr)
        return 1

    by_group = Counter(s["group"] for s in kept)
    data["services"] = kept
    data["meta"]["count"] = len(kept)
    data["meta"]["groups"] = {g: by_group.get(g, 0) for g in GROUPS}
    data["meta"]["retag"] = "0.4.6: reclassified; removed infra/lookalike/tracker leftovers"
    # skipped already lists adult + CDNs; append a short note as skipped items for removed lookalikes
    extra = [
        {"name": "chatgpt.site / chatgpt-team.site", "reason": "Lookalike domains, not official ChatGPT."},
        {"name": "App analytics / Adobe DTM / CDN hostnames (steamstatic, yastatic, nflxso, …)", "reason": "Tracker or infrastructure, not a user-facing web app."},
    ]
    skipped = list(data.get("skipped") or [])
    have = {s.get("name") for s in skipped}
    for item in extra:
        if item["name"] not in have:
            skipped.append(item)
    data["skipped"] = skipped
    OUT.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")

    print(f"kept {len(kept)} (was {before}); removed {len(removed)}")
    print("removed:")
    for row in removed:
        print(f"  {row}")
    print("groups before:", dict(by_group_before))
    print("groups after:")
    for g in GROUPS:
        print(f"  {g}: {by_group.get(g, 0)}")
    print(f"other share: {by_group.get('other', 0)}/{len(kept)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
