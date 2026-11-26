import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";

// Rules of Hooks, structurally: a component must not call a hook after an early
// return. 0.4.0 shipped `useMemo` after `return null` in Catalog and the whole shell
// went blank the first time the catalog opened. Fix: move the hook above the return.
test("no hook is called after an early return in a component", () => {
  const dir = new URL("../src/components/", import.meta.url);
  const files = readdirSync(dir).filter((f) => f.endsWith(".tsx"));
  const bad: string[] = [];
  for (const file of files) {
    const src = readFileSync(new URL(file, dir), "utf8");
    const parts = src.split(/\n(?=(?:export )?function [A-Z]\w*\()/);
    for (const part of parts) {
      const name = /function ([A-Z]\w*)\(/.exec(part)?.[1];
      if (!name) continue;
      const early = /\n  (?:if \([^\n]*\) )?return\b[^\n]*;/.exec(part);
      if (!early) continue;
      const hooks = part.slice(early.index + early[0].length).match(/\buse[A-Z]\w*\(/g);
      if (hooks) bad.push(`${file} ${name}: ${hooks.join(", ")} after early return - move them above it`);
    }
  }
  assert.deepEqual(bad, []);
});
