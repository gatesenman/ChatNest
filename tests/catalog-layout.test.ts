import assert from "node:assert/strict";
import test from "node:test";
import { CATALOG_CARD_GAP, CATALOG_CARD_MIN, catalogColumns } from "../src/lib/catalog-layout.ts";

test("catalogColumns fills the content width with even tracks", () => {
  const min = CATALOG_CARD_MIN;
  const gap = CATALOG_CARD_GAP;
  assert.equal(catalogColumns(0), 1);
  assert.equal(catalogColumns(-20), 1);
  assert.equal(catalogColumns(min), 1);
  assert.equal(catalogColumns(min * 2 + gap), 2);
  assert.equal(catalogColumns(min * 3 + gap * 2), 3);
  assert.equal(catalogColumns(min * 5 + gap * 4), 5);
  assert.equal(catalogColumns(min * 6 + gap * 5), 6);
  // A wide dialog (~1100px) minus padding should fit at least five columns.
  assert.ok(catalogColumns(1064) >= 5);
  // A narrow dialog should drop columns rather than leave a gutter.
  assert.ok(catalogColumns(1064) > catalogColumns(520));
  assert.equal(catalogColumns(520), Math.max(1, Math.floor((520 + gap) / (min + gap))));
});
