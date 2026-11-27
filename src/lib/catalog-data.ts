// Generated catalog is fetched as a URL so the 20k JSON is not inlined into the shell bundle.
import type { CatalogEntry } from "./catalog.ts";
import catalogUrl from "./catalog-data.json?url";

export const CATALOG_DATA_URL = catalogUrl;

export type CatalogFile = {
  meta: {
    count: number;
    groups?: Record<string, number>;
    source?: string;
    listId?: string;
    permalink?: string;
    createdOn?: string;
    window?: string;
    chinaSource?: string;
    generatedOn?: string;
    [key: string]: unknown;
  };
  services: (Omit<CatalogEntry, "custom"> & { rank: number; iconHost?: string })[];
  skipped: { name: string; reason: string }[];
};

export const CATALOG_META: CatalogFile["meta"] = { count: 0 };
export let SERVICES: CatalogFile["services"] = [];
export let SKIPPED: CatalogFile["skipped"] = [];

let pending: Promise<CatalogFile> | null = null;

export function loadCatalogData(): Promise<CatalogFile> {
  if (CATALOG_META.count > 0 && SERVICES.length > 0) {
    return Promise.resolve({ meta: CATALOG_META, services: SERVICES, skipped: SKIPPED });
  }
  if (!pending) {
    pending = fetch(catalogUrl)
      .then((response) => {
        if (!response.ok) throw new Error(`catalog ${response.status}`);
        return response.json() as Promise<CatalogFile>;
      })
      .then((data) => {
        Object.assign(CATALOG_META, data.meta);
        SERVICES = data.services.map((entry) => ({
          ...entry,
          keepAwake: entry.keepAwake ?? false,
          quiet: entry.quiet ?? false,
        }));
        SKIPPED = data.skipped ?? [];
        return { ...data, services: SERVICES };
      });
  }
  return pending;
}
