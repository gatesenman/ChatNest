import assert from "node:assert/strict";
import test from "node:test";
import { parseUnreadTitle } from "../src/lib/logic.ts";

test("parses Chinese 条未读 unread counts", () => {
  assert.equal(parseUnreadTitle("你有 5 条未读消息"), 5);
});
