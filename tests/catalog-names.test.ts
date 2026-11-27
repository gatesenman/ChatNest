import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { cardSubtitle } from "../src/lib/catalog-text.ts";
import type { CatalogEntry } from "../src/lib/catalog.ts";

const data = JSON.parse(readFileSync(new URL("../src/lib/catalog-data.json", import.meta.url), "utf8")) as {
  services: CatalogEntry[];
};
const SLD = new Set(["co", "com", "net", "org", "gov", "ac", "edu", "ne", "or", "go", "gob", "gouv", "gv", "info", "biz", "nic", "mil", "in"]);

function stemOf(url: string): string {
  const parts = new URL(url).hostname.replace(/^www\./, "").split(".").slice(0, -1);
  while (parts.length > 1 && SLD.has(parts[parts.length - 1])) parts.pop();
  return parts[parts.length - 1] ?? "";
}

const top = [...data.services].sort((a, b) => (a.rank ?? 1e9) - (b.rank ?? 1e9)).slice(0, 5000);

test("top 5,000 names are real names, not a capitalised domain stem fallback", () => {
  const bad = top.filter((entry) => {
    const stem = stemOf(entry.url);
    const capitalised = stem.charAt(0).toUpperCase() + stem.slice(1);
    return entry.ns === "f" || (entry.name === capitalised && !entry.ns);
  });
  assert.deepEqual(bad.slice(0, 20).map((entry) => `${entry.id}=${entry.name}`), []);
});

test("government cards read as institutions (NIH, CDC, UN, 工信部)", () => {
  const byHost = new Map(data.services.map((entry) => [new URL(entry.url).hostname.replace(/^www\./, ""), entry]));
  for (const [host, bad] of [["nih.gov", "Nih"], ["cdc.gov", "Cdc"], ["nist.gov", "Nist"], ["un.org", "Un"], ["miit.gov.cn", "Miit"], ["state.gov", "State"]]) {
    const entry = byHost.get(host);
    if (!entry) continue;
    assert.notEqual(entry.name, bad, host);
    assert.notEqual(entry.nameZh, bad, host);
  }
});

test("Chinese UI subtitles are localized: never ASCII-only, never a caveat sentence", () => {
  const label = () => "分类";
  const ascii = data.services.filter((entry) => /^[\x00-\x7f]*$/.test(cardSubtitle(entry, "zh-CN", label, "添加任意网址")));
  assert.deepEqual(ascii.slice(0, 10).map((entry) => entry.id), []);
  const wechat = data.services.find((entry) => entry.id === "wechat");
  assert.ok(wechat && !cardSubtitle(wechat, "zh-CN", label, "").includes("Web WeChat"));
  assert.equal(cardSubtitle({ ...wechat!, custom: true }, "zh-CN", label, "添加任意网址"), "添加任意网址");
});

test("distinct organisations sharing a name are not merged (nature.com vs nature.org)", () => {
  const hosts = new Set(data.services.map((entry) => new URL(entry.url).hostname.replace(/^www\./, "")));
  for (const host of ["nature.com", "nature.org"]) assert.ok(hosts.has(host), host);
});

test("hotmail is merged into Outlook; youtube is Video; consumer stores are Shopping", () => {
  const hosts = new Map(data.services.map((entry) => [new URL(entry.url).hostname.replace(/^www\./, ""), entry]));
  assert.equal(hosts.get("hotmail.com"), undefined);
  assert.ok(hosts.get("outlook.live.com"));
  assert.equal(hosts.get("youtube.com")?.group, "video");
  for (const host of ["taobao.com", "jd.com", "pinduoduo.com", "tmall.com"]) {
    assert.equal(hosts.get(host)?.group, "shopping", host);
  }
});

test("card subtitles do not repeat the title", () => {
  const label = (group: string) => group;
  const repeats = data.services.filter((entry) => {
    const sub = cardSubtitle(entry, "zh-CN", () => "分类", "添加任意网址");
    const title = entry.nameZh || entry.name;
    return !!sub && (sub === title || sub === entry.name);
  });
  assert.deepEqual(repeats.slice(0, 8).map((entry) => `${entry.id}:${entry.nameZh}`), []);
});
