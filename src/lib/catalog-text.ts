import type { CatalogEntry, CatalogGroup } from "./catalog.ts";

/** Card subtitle: a short localized descriptor, never a caveat or an English sentence in the Chinese UI. */
export function cardSubtitle(entry: Pick<CatalogEntry, "custom" | "sub" | "subZh" | "group">, lang: string, groupLabel: (group: CatalogGroup) => string, customLabel: string): string {
  if (entry.custom) return customLabel;
  if (lang === "zh-CN") return entry.subZh ?? groupLabel(entry.group);
  return entry.sub ?? groupLabel(entry.group);
}
