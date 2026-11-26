const files = import.meta.glob("../assets/brands/*.png", {
  eager: true,
  import: "default",
}) as Record<string, string>;

/** Local official icons, keyed by catalog id. */
export const BRAND_ICONS: Record<string, string> = {};
for (const [path, url] of Object.entries(files)) {
  const slug = path.split("/").pop()?.replace(/\.png$/, "");
  if (slug) BRAND_ICONS[slug] = url;
}

export function iconSource(icon: string, catalogId = ""): string | undefined {
  if (icon.startsWith("data:") || icon.startsWith("blob:") || icon.startsWith("http:") || icon.startsWith("https:")) {
    return icon;
  }
  return BRAND_ICONS[icon] || BRAND_ICONS[catalogId];
}
