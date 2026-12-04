import type { CatalogEntry, CatalogGroup } from "./catalog.ts";

/** Card subtitle: a short localized descriptor, never a caveat, never the same text as the title. */
export function cardSubtitle(
  entry: Pick<CatalogEntry, "custom" | "name" | "nameZh" | "sub" | "subZh" | "group">,
  lang: string,
  groupLabel: (group: CatalogGroup) => string,
  customLabel: string,
): string {
  if (entry.custom) return customLabel;
  const title = lang === "zh-CN" ? (entry.nameZh || entry.name) : entry.name;
  const raw = lang === "zh-CN" ? (entry.subZh ?? entry.sub) : (entry.sub ?? entry.subZh);
  const group = groupLabel(entry.group);
  if (raw && raw !== title && raw !== entry.name && raw !== entry.nameZh) return raw;
  return group === title ? "" : group;
}

export function matches(entry: { name: string; nameZh?: string; keywords: string; group: string; url: string }, needle: string): boolean {
  if (!needle) return true;
  let host = "";
  try {
    host = new URL(entry.url).hostname;
  } catch {
    host = "";
  }
  const hay = `${entry.name} ${entry.nameZh ?? ""} ${entry.keywords} ${entry.group} ${host}`.normalize("NFKC").toLowerCase();
  const words = needle
    .normalize("NFKC")
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean);
  if (words.every((word) => hay.includes(word))) return true;
  const compact = needle.normalize("NFKC").toLowerCase().replace(/\s+/g, "");
  return compact.length >= 2 && hay.includes(compact);
}
