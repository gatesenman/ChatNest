// Probe homepages: node probe.mjs candidates.txt out.jsonl [concurrency]
// Records final URL/host, status, <title>, meta description/og:site_name, lang, content-type.
import { readFileSync, appendFileSync, existsSync } from "node:fs";
const [inFile, outFile, conc = "80"] = process.argv.slice(2);
const done = new Set();
if (existsSync(outFile)) for (const line of readFileSync(outFile, "utf8").split("\n")) { try { done.add(JSON.parse(line).d); } catch {} }
const todo = readFileSync(inFile, "utf8").split("\n").map((s) => s.trim()).filter((d) => d && !done.has(d));
const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36 Edg/141.0.0.0";
const pick = (re, s) => { const m = re.exec(s); return m ? m[1].replace(/\s+/g, " ").trim().slice(0, 200) : ""; };
const decode = (s) => s.replace(/&amp;/g, "&").replace(/&#39;|&apos;/g, "'").replace(/&quot;/g, '"').replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(+n)).replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)));
async function probe(d) {
  const started = Date.now();
  for (const url of [`https://${d}/`, `https://www.${d}/`]) {
    try {
      const res = await fetch(url, { redirect: "follow", signal: AbortSignal.timeout(9000), headers: { "user-agent": UA, "accept-language": "en-US,en;q=0.9,zh-CN;q=0.8", accept: "text/html,*/*" } });
      const ct = res.headers.get("content-type") || "";
      let html = "";
      if (/html|xml|text/i.test(ct) || !ct) { const buf = await res.arrayBuffer(); html = new TextDecoder("utf-8").decode(buf.slice(0, 300000)); }
      const title = decode(pick(/<title[^>]*>([\s\S]*?)<\/title>/i, html));
      const desc = decode(pick(/<meta[^>]+name=["']description["'][^>]+content=["']([^"']*)/i, html) || pick(/<meta[^>]+content=["']([^"']*)["'][^>]+name=["']description["']/i, html) || pick(/<meta[^>]+property=["']og:description["'][^>]+content=["']([^"']*)/i, html));
      const site = decode(pick(/<meta[^>]+property=["']og:site_name["'][^>]+content=["']([^"']*)/i, html));
      const lang = pick(/<html[^>]+lang=["']?([a-zA-Z-]+)/i, html);
      return { d, ok: true, status: res.status, url: res.url, host: new URL(res.url).hostname, ct: ct.slice(0, 40), title, desc, site, lang, bytes: html.length, ms: Date.now() - started };
    } catch (e) { if (url.includes("www.")) return { d, ok: false, err: String(e.cause?.code || e.name || e).slice(0, 60), ms: Date.now() - started }; }
  }
}
let i = 0, n = 0;
async function worker() { while (i < todo.length) { const d = todo[i++]; const r = await probe(d); appendFileSync(outFile, JSON.stringify(r) + "\n"); if (++n % 500 === 0) console.log(new Date().toISOString(), n, "/", todo.length); } }
await Promise.all(Array.from({ length: +conc }, worker));
console.log("done", n);
