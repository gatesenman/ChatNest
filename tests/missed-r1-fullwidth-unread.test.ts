import assert from "node:assert/strict";
import test from "node:test";
import { parseUnreadTitle } from "../src/lib/logic.ts";

test("parses unread counts in fullwidth parentheses", () => {
  assert.equal(parseUnreadTitle("微信（3）"), 3);
});
