import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { matches } from "../src/lib/catalog-text.ts";

type Entry = { id: string; name: string; nameZh?: string; keywords: string; group: string; url: string };


const data = JSON.parse(readFileSync(new URL("../src/lib/catalog-data.json", import.meta.url), "utf8")) as {
  services: Entry[];
};

function find(id: string): Entry {
  const entry = data.services.find((item) => item.id === id);
  assert.ok(entry, id);
  return entry;
}

test("pinyin and aliases find common China apps", () => {
  const wechat = find("wechat");
  for (const q of ["微信", "weixin", "wei xin", "wx", "WeChat"]) {
    assert.ok(matches(wechat, q), q);
  }
  const taobao = find("taobao");
  for (const q of ["淘宝", "taobao", "tao bao"]) {
    assert.ok(matches(taobao, q), q);
  }
});
