import { ICON_PATHS } from "../lib/icon-paths.ts";

export function ServiceIcon({ slug, letter }: { slug: string; letter: string }) {
  const path = ICON_PATHS[slug];
  if (!path) return <span className="letter">{letter.slice(0, 1).toUpperCase()}</span>;
  return (
    <svg className="glyph" viewBox="0 0 24 24" aria-hidden="true">
      <path fill="#fff" d={path} />
    </svg>
  );
}
