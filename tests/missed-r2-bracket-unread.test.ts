import assert from "node:assert/strict";
import test from "node:test";
import { parseUnreadTitle } from "../src/lib/logic.ts";

test("parses unread counts in square brackets", () => {
  assert.equal(parseUnreadTitle("钉钉 [12]"), 12);
});
