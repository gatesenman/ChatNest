import { SERVICES } from "./catalog-data.ts";

export type CatalogGroup = "messages" | "social" | "mail" | "work" | "ai" | "selling" | "other";

export type CatalogEntry = {
  id: string;
  name: string;
  /** Chinese display name, when the service has one. */
  nameZh?: string;
  url: string;
  color: string;
  icon: string;
  group: CatalogGroup;
  keepAwake: boolean;
  quiet: boolean;
  keywords: string;
  hint?: string;
  hintZh?: string;
  custom?: boolean;
};

export const GROUPS: { id: CatalogGroup | "all"; label: string }[] = [
  { id: "all", label: "All" },
  { id: "messages", label: "Chat" },
  { id: "mail", label: "Mail" },
  { id: "work", label: "Work" },
  { id: "social", label: "Social" },
  { id: "ai", label: "AI" },
  { id: "selling", label: "Commerce & support" },
  { id: "other", label: "Other" },
];

export const CATALOG: CatalogEntry[] = [
  ...(SERVICES as CatalogEntry[]),
  {
    id: "custom",
    name: "Any website",
    nameZh: "任意网站",
    url: "https://",
    color: "#5c574e",
    icon: "",
    group: "other",
    keepAwake: false,
    quiet: false,
    keywords: "custom url 自定义 网址",
    custom: true,
  },
];

export function findCatalog(id: string): CatalogEntry | undefined {
  return CATALOG.find((item) => item.id === id);
}

export function displayName(entry: CatalogEntry, lang: string): string {
  return lang === "zh-CN" && entry.nameZh ? entry.nameZh : entry.name;
}

export function displayHint(entry: CatalogEntry, lang: string): string | undefined {
  return lang === "zh-CN" && entry.hintZh ? entry.hintZh : entry.hint;
}

/** Case-insensitive match on both names, keywords, URL host and group. */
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
