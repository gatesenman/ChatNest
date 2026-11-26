import { CATALOG_META, SKIPPED, loadCatalogData } from "./catalog-data.ts";

export type CatalogGroup =
  | "messages"
  | "mail"
  | "work"
  | "social"
  | "ai"
  | "selling"
  | "video"
  | "music"
  | "news"
  | "cloud"
  | "dev"
  | "design"
  | "finance"
  | "education"
  | "travel"
  | "game"
  | "life"
  | "search"
  | "tools"
  | "gov"
  | "bank"
  | "shopping"
  | "auto"
  | "realestate"
  | "health"
  | "sports"
  | "tech"
  | "business"
  | "other";

export type CatalogEntry = {
  id: string;
  name: string;
  nameZh?: string;
  url: string;
  color: string;
  icon: string;
  iconHost?: string;
  group: CatalogGroup;
  keepAwake: boolean;
  quiet: boolean;
  keywords: string;
  /** Caveat (regional URL, partial web client). Shown as tooltip and in the "added" notice, never as the card subtitle. */
  hint?: string;
  hintZh?: string;
  /** Short descriptor under the card name (e.g. "US space agency" / "美国航天机构"). Falls back to the group label. */
  sub?: string;
  subZh?: string;
  /** Name source: c curated, o override, w Wikidata, t page title, s Simple Icons brand title, b brand family (regional sibling), f domain-stem fallback. */
  ns?: "c" | "o" | "w" | "t" | "s" | "b" | "f";
  custom?: boolean;
  /** Tranco rank of the registrable domain (1 = most visited). Missing or large = unranked. */
  rank?: number;
};

export const GROUPS: { id: CatalogGroup | "all"; label: string }[] = [
  { id: "all", label: "All" },
  { id: "messages", label: "Chat" },
  { id: "mail", label: "Mail" },
  { id: "work", label: "Work" },
  { id: "social", label: "Social" },
  { id: "ai", label: "AI" },
  { id: "selling", label: "Commerce & support" },
  { id: "shopping", label: "Shopping" },
  { id: "video", label: "Video" },
  { id: "music", label: "Music" },
  { id: "news", label: "News" },
  { id: "sports", label: "Sports" },
  { id: "cloud", label: "Cloud" },
  { id: "dev", label: "Developer" },
  { id: "design", label: "Design" },
  { id: "finance", label: "Finance" },
  { id: "bank", label: "Banking & insurance" },
  { id: "education", label: "Education" },
  { id: "travel", label: "Travel" },
  { id: "game", label: "Games" },
  { id: "life", label: "Lifestyle" },
  { id: "health", label: "Health" },
  { id: "auto", label: "Automotive" },
  { id: "realestate", label: "Real estate & home" },
  { id: "gov", label: "Government & public services" },
  { id: "tech", label: "Technology" },
  { id: "business", label: "Company sites" },
  { id: "search", label: "Search" },
  { id: "tools", label: "Tools" },
  { id: "other", label: "Other" },
];

export { CATALOG_META, SKIPPED };

const CUSTOM: CatalogEntry = {
  id: "custom",
  name: "Any website",
  nameZh: "任意网站",
  url: "https://",
  color: "#5c574e",
  icon: "",
  group: "other",
  keepAwake: false,
  quiet: false,
  keywords: "custom url 自定义 网址 添加",
  custom: true,
  rank: 0,
};

/** Ranked services plus the "Any website" action (always first). Filled after loadCatalog(). */
export const CATALOG: CatalogEntry[] = [CUSTOM];

const byId = new Map<string, CatalogEntry>([[CUSTOM.id, CUSTOM]]);

export async function loadCatalog(): Promise<{ list: CatalogEntry[]; count: number }> {
  const data = await loadCatalogData();
  if (CATALOG.length === 1) {
    CATALOG.push(...(data.services as CatalogEntry[]));
    for (const entry of data.services) byId.set(entry.id, entry as CatalogEntry);
    // Read by the Windows selftest to prove every row has a packed icon.
    (globalThis as { __chatnestCatalogIds?: string[] }).__chatnestCatalogIds = data.services.map((entry) => entry.id);
  }
  return { list: CATALOG, count: data.meta.count ?? CATALOG.length - 1 };
}

export function findCatalog(id: string): CatalogEntry | undefined {
  return byId.get(id) ?? CATALOG.find((item) => item.id === id);
}

export function displayName(entry: CatalogEntry, lang: string): string {
  return lang === "zh-CN" && entry.nameZh ? entry.nameZh : entry.name;
}

export function displayHint(entry: CatalogEntry, lang: string): string | undefined {
  if (lang === "zh-CN") return entry.hintZh ?? (entry.hint && /[\u3400-\u9fff]/.test(entry.hint) ? entry.hint : undefined);
  return entry.hint;
}

/** Card subtitle: a short localized descriptor, never a caveat or an English sentence in the Chinese UI. */
export function cardSubtitle(entry: CatalogEntry, lang: string, groupLabel: (group: CatalogGroup) => string, customLabel: string): string {
  if (entry.custom) return customLabel;
  if (lang === "zh-CN") return entry.subZh ?? groupLabel(entry.group);
  return entry.sub ?? groupLabel(entry.group);
}

export function matches(entry: CatalogEntry, needle: string): boolean {
  if (!needle) return true;
  let host = "";
  try {
    host = new URL(entry.url).hostname;
  } catch {
    host = "";
  }
  const hay = `${entry.name} ${entry.nameZh ?? ""} ${entry.keywords} ${entry.group} ${host}`.toLowerCase();
  return needle
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => hay.includes(word));
}
