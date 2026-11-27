#!/usr/bin/env node
/** Decompress src-tauri/resources/icons.pack.gz when the raw pack is missing (CI / fresh clone). */
import { createReadStream, createWriteStream, existsSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const pack = join(root, "src-tauri/resources/icons.pack");
const gz = join(root, "src-tauri/resources/icons.pack.gz");

if (existsSync(pack) && statSync(pack).size > 1_000_000) {
  process.exit(0);
}
if (!existsSync(gz)) {
  console.error("Missing src-tauri/resources/icons.pack.gz — the icon pack is required to build a release.");
  process.exit(1);
}
await pipeline(createReadStream(gz), createGunzip(), createWriteStream(pack));
console.log(`wrote ${pack} (${statSync(pack).size} bytes)`);
