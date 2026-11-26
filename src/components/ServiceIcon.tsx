import { iconSource } from "../lib/brands.ts";

export function ServiceIcon({ slug, catalogId, letter }: { slug: string; catalogId?: string; letter: string }) {
  const src = iconSource(slug, catalogId);
  if (!src) return <span className="letter">{letter.slice(0, 1).toUpperCase()}</span>;
  return <img className="brand-icon" src={src} alt="" draggable={false} />;
}
