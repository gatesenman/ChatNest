#!/usr/bin/env python3
"""Launch ChatNest under Xvfb, poke it, and save a screenshot."""

import json
import os
import signal
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "src-tauri" / "target" / "debug" / "chatnest"
OUT = Path("/tmp/cn-shots")
DISPLAY = os.environ.get("CHATNEST_DISPLAY", ":95")


def seed(path: Path, tiles: list, **extra) -> None:
    now = int(time.time() * 1000)
    base = {
        "id": "t",
        "token": "shot",
        "catalogId": "custom",
        "name": "Tile",
        "url": "https://example.com/",
        "color": "#4cc2ff",
        "icon": "",
        "emoji": None,
        "muted": False,
        "quiet": False,
        "keepAwake": True,
        "zoom": 1,
        "unread": 0,
        "titleUnread": 0,
        "domUnread": 0,
        "domUnreadAt": 0,
        "lastUsed": now,
        "sleeping": False,
        "enabled": True,
        "lastRestartAt": 0,
        "memoryMb": None,
        "lastError": None,
        "sample": False,
    }
    built = []
    for index, tile in enumerate(tiles):
        item = dict(base)
        item.update(tile)
        item["id"] = tile.get("id", f"t{index}")
        built.append(item)
    state = {
        "trialStartedAt": extra.get("trialStartedAt", now),
        "theme": extra.get("theme", "classic"),
        "activeId": extra.get("activeId", built[0]["id"] if built else None),
        "license": extra.get("license", {"pro": False, "key": None}),
        "settings": {
            "launchAtStartup": False,
            "closeToTray": True,
            "sleepMinutes": extra.get("sleepMinutes", 20),
            "memoryLimitMb": extra.get("memoryLimitMb", 1024),
            "pauseUntil": None,
            "pauseIndefinite": extra.get("pauseIndefinite", False),
            "quietEnabled": extra.get("quietEnabled", False),
            "quietStart": extra.get("quietStart", "19:00"),
            "quietEnd": extra.get("quietEnd", "08:00"),
            "quietWeekends": extra.get("quietWeekends", True),
            "notifySound": False,
        },
        "tiles": built,
    }
    path.write_text(json.dumps(state))


def start_display() -> subprocess.Popen:
    proc = subprocess.Popen(
        ["Xvfb", DISPLAY, "-screen", "0", "1280x800x24"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    time.sleep(0.4)
    return proc


def launch(state: Path, theme: str = "classic", shot: str = "sidebar") -> subprocess.Popen:
    env = os.environ.copy()
    env.update(
        {
            "DISPLAY": DISPLAY,
            "WEBKIT_DISABLE_COMPOSITING_MODE": "1",
            "WEBKIT_DISABLE_DMABUF_RENDERER": "1",
            "GDK_BACKEND": "x11",
            "LIBGL_ALWAYS_SOFTWARE": "1",
            "CHATNEST_STATE": str(state),
            "CHATNEST_THEME": theme,
            "CHATNEST_SHOT": shot,
            "CHATNEST_TICK_SECS": os.environ.get("CHATNEST_TICK_SECS", "20"),
        }
    )
    return subprocess.Popen(
        [str(BINARY)],
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def shot(name: str) -> Path:
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / name
    subprocess.check_call(["import", "-window", "root", str(path)], env={**os.environ, "DISPLAY": DISPLAY})
    return path


def key(combo: str) -> None:
    subprocess.check_call(["xdotool", "key", "--delay", "40", combo], env={**os.environ, "DISPLAY": DISPLAY})


def click(x: int, y: int) -> None:
    subprocess.check_call(["xdotool", "mousemove", str(x), str(y), "click", "1"], env={**os.environ, "DISPLAY": DISPLAY})


def type_text(text: str) -> None:
    subprocess.check_call(["xdotool", "type", "--delay", "20", text], env={**os.environ, "DISPLAY": DISPLAY})


def stop(*procs: subprocess.Popen) -> None:
    for proc in procs:
        if proc and proc.poll() is None:
            proc.send_signal(signal.SIGTERM)
    time.sleep(0.3)
    for proc in procs:
        if proc and proc.poll() is None:
            proc.kill()
