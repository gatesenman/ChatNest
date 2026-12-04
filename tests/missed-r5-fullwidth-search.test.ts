import assert from "node:assert/strict";
import test from "node:test";
import { matches } from "../src/lib/catalog-text.ts";

const entry = {
  name: "WeChat",
  nameZh: "微信",
  keywords: "wechat",
  group: "chat",
  url: "https://web.wechat.com",
};

test("catalog search matches fullwidth Latin letters", () => {
  assert.equal(matches(entry, "ＷｅＣｈａｔ"), true);
});
