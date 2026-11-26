#!/usr/bin/env python3
"""Local pages ChatNest can load without signing into a real service."""

from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parent
PORT = 47331


PAGE = """<!doctype html>
<html>
<head>
<meta charset="utf-8">
<title>{title}</title>
<style>
  html, body {{ margin: 0; height: 100%; font: 18px/1.4 "Segoe UI", sans-serif; background: {bg}; color: #1b1916; }}
  main {{ padding: 28px 32px; max-width: 640px; }}
  h1 {{ margin: 0 0 8px; font-size: 28px; }}
  button, input {{ font: inherit; padding: 8px 12px; border-radius: 10px; border: 1px solid #cfc8bc; background: white; }}
  button {{ cursor: pointer; background: #1b1916; color: white; border: 0; }}
  .drop {{ margin-top: 16px; border: 2px dashed #8a857c; border-radius: 16px; padding: 28px; text-align: center; }}
  .drop.over {{ background: #fff4d6; }}
  #badge {{ display: inline-grid; place-items: center; min-width: 28px; height: 28px; border-radius: 14px; background: #e5484d; color: white; font-size: 14px; }}
</style>
</head>
<body>
<main>
  <h1>{heading}</h1>
  <p id="status">{status}</p>
  <p><span id="badge" aria-label="{count} unread">{count}</span></p>
  <p>
    <button id="bump" type="button">Add an unread</button>
    <button id="ping" type="button">Send a notification</button>
    <button id="worker" type="button">Ask the service worker</button>
  </p>
  <div id="drop" class="drop">Drop a file here</div>
</main>
<script>
const who = {who!r};
const key = who + "=1";
if (!document.cookie.split("; ").includes(key)) {{
  document.cookie = key + "; path=/; max-age=86400";
}}
const cookies = document.cookie || "(none)";
const leaked = ["home=1", "work=1", "gpt=1"].filter((item) => item !== key && cookies.includes(item));
document.getElementById("status").textContent = "cookies: " + cookies + (leaked.length ? " LEAK " + leaked.join(",") : " isolated");
let count = {count};
function paint() {{
  document.title = "(" + count + ") " + who;
  const badge = document.getElementById("badge");
  badge.textContent = String(count);
  badge.setAttribute("aria-label", count + " unread");
}}
paint();
document.getElementById("bump").onclick = () => {{ count += 1; paint(); }};
document.getElementById("ping").onclick = () => {{
  new Notification(who + " says hi", {{ body: "From the page Notification constructor" }});
}};
document.getElementById("worker").onclick = async () => {{
  const reg = await navigator.serviceWorker.register("/sw.js");
  const ready = await navigator.serviceWorker.ready;
  ready.active.postMessage({{ title: who + " worker", body: "Service worker notification" }});
  document.getElementById("status").textContent += " worker posted";
}};
const drop = document.getElementById("drop");
drop.ondragover = (event) => {{ event.preventDefault(); drop.classList.add("over"); }};
drop.ondragleave = () => drop.classList.remove("over");
drop.ondrop = (event) => {{
  event.preventDefault();
  drop.classList.remove("over");
  const names = [...event.dataTransfer.files].map((file) => file.name + " (" + file.size + " bytes)");
  drop.textContent = names.length ? names.join(", ") : "Drop received with no file";
}};
if (location.search.includes("autofire=1")) {{
  setTimeout(() => new Notification(who + " arrived", {{ body: "Automatic notification" }}), 400);
}}
</script>
</body>
</html>
"""


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        return

    def do_GET(self):
        path = urlparse(self.path).path
        if path == "/sw.js":
            body = ROOT.joinpath("sw.js").read_bytes()
            self.send_response(200)
            self.send_header("Content-Type", "text/javascript")
            self.send_header("Service-Worker-Allowed", "/")
            self.end_headers()
            self.wfile.write(body)
            return
        rooms = {
            "/home": ("home", "#e7f6ee", 2),
            "/work": ("work", "#e7eef8", 0),
            "/gpt": ("gpt", "#f3e9ff", 1),
            "/drop": ("drop", "#fff7ea", 0),
        }
        if path in rooms:
            who, bg, count = rooms[path]
            html = PAGE.format(
                title=f"({count}) {who}",
                heading=who,
                status="loading cookies…",
                bg=bg,
                who=who,
                count=count,
            ).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.end_headers()
            self.wfile.write(html)
            return
        self.send_response(404)
        self.end_headers()


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
