import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { capFamilies, familyKey, orderForAll } from "../src/lib/catalog-order.ts";

const data = JSON.parse(readFileSync(new URL("../src/lib/catalog-data.json", import.meta.url), "utf8")) as {
  services: Array<{ id: string; url: string; iconHost?: string; rank?: number; nameZh?: string }>;
};

test("family key groups brand sub-products", () => {
  assert.equal(familyKey({ id: "a", url: "https://docs.google.com/" }), "google.com");
  assert.equal(familyKey({ id: "b", url: "https://x", iconHost: "mail.qq.com" }), "qq.com");
  assert.equal(familyKey({ id: "c", url: "https://www.bbc.co.uk/" }), "bbc.co.uk");
});

test("Chinese first screen interleaves China and global apps", () => {
  const ordered = orderForAll(data.services, "zh-CN");
  const first = ordered.slice(0, 12).map((s) => s.id);
  for (const id of ["wechat", "taobao", "douyin", "alipay", "whatsapp", "gmail"]) assert.ok(first.includes(id), `${id} not on first screen: ${first}`);
  const head = ordered.slice(0, 60);
  const google = head.filter((s) => familyKey(s) === "google.com").length;
  assert.ok(google <= 3, `google family on first screens: ${google}`);
  assert.equal(new Set(ordered.map((s) => s.id)).size, data.services.length);
});

test("family cap keeps every entry", () => {
  const list = Array.from({ length: 10 }, (_, i) => ({ id: `g${i}`, url: `https://p${i}.google.com/` }));
  const out = capFamilies(list, 2, 5);
  assert.equal(out.length, 10);
  assert.deepEqual(out.slice(0, 2).map((s) => s.id), ["g0", "g1"]);
});

test("Chinese first screen keeps 抖音 and not TikTok; English keeps TikTok and not 抖音", () => {
  const zh = orderForAll(data.services, "zh-CN").slice(0, 14).map((s) => s.id);
  const en = orderForAll(data.services, "en").slice(0, 14).map((s) => s.id);
  assert.ok(zh.includes("douyin"), String(zh));
  assert.ok(!zh.includes("tiktok"), String(zh));
  assert.ok(en.includes("tiktok"), String(en));
  assert.ok(!en.includes("douyin"), String(en));
});
