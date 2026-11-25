import { readFileSync, writeFileSync } from "node:fs";

const brand = JSON.parse(readFileSync(new URL("../brand.json", import.meta.url), "utf8"));
const root = new URL("../", import.meta.url);

function edit(relative, change) {
  const url = new URL(relative, root);
  const next = change(readFileSync(url, "utf8"));
  writeFileSync(url, next);
}

edit("src-tauri/tauri.conf.json", (text) => {
  const json = JSON.parse(text);
  json.productName = brand.name;
  json.version = brand.version;
  json.identifier = brand.identifier;
  if (json.app?.windows?.[0]) json.app.windows[0].title = brand.name;
  return JSON.stringify(json, null, 2) + "\n";
});

edit("src-tauri/Cargo.toml", (text) =>
  text
    .replace(/^version = ".*"$/m, `version = "${brand.version}"`)
    .replace(/^description = ".*"$/m, `description = "${brand.description}"`),
);

edit("package.json", (text) => {
  const json = JSON.parse(text);
  json.version = brand.version;
  json.description = brand.description;
  return JSON.stringify(json, null, 2) + "\n";
});

edit("index.html", (text) => text.replace(/<title>.*<\/title>/, `<title>${brand.name}</title>`));

console.log(`Applied ${brand.name} (${brand.identifier})`);
