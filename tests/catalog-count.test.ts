import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

test("catalog covers at least 20,000 sites after junk removal", () => {
  const data = JSON.parse(readFileSync(new URL("../src/lib/catalog-data.json", import.meta.url), "utf8")) as {
    meta: { count: number; source?: string; listId?: string; chinaSource?: string };
    services: Array<{ id: string; url: string; nameZh?: string }>;
  };
  assert.ok(data.meta.count >= 20000, `count ${data.meta.count}`);
  assert.equal(data.services.length, data.meta.count);
  assert.match(String(data.meta.source), /Tranco/);
  assert.match(String(data.meta.chinaSource), /NetAPI/);
  const hay = data.services.map((s) => `${s.id} ${s.url} ${s.nameZh ?? ""}`).join("\n");
  for (const needle of ["wx.qq.com", "alipay.com", "taobao.com", "pinduoduo.com", "douyin.com", "weibo.com", "bilibili.com", "www.163.com", "huawei.com", "mi.com", "10086.cn", "www.gov.cn"]) {
    assert.ok(hay.includes(needle), `missing ${needle}`);
  }
});

test("categories stay useful: Other is under a quarter, no same-brand duplicates", () => {
  const data = JSON.parse(readFileSync(new URL("../src/lib/catalog-data.json", import.meta.url), "utf8")) as {
    services: Array<{ id: string; name: string; url: string; group: string }>;
  };
  const other = data.services.filter((s) => s.group === "other").length;
  assert.ok(other / data.services.length < 0.25, `other ${other}/${data.services.length}`);
  assert.ok(!data.services.some((s) => s.id === "dingtalk-2"), "dingtalk duplicate");
  const urls = new Set<string>();
  for (const s of data.services) {
    const key = s.url.replace(/\/+$/, "").toLowerCase();
    assert.ok(!urls.has(key), `duplicate url ${key}`);
    urls.add(key);
  }
});
