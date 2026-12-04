import assert from "node:assert/strict";
import test from "node:test";
import { clampZoom } from "../src/lib/logic.ts";

test("clampZoom falls back when the value is NaN", () => {
  assert.equal(clampZoom(Number.NaN), 1);
});
