import { useEffect, useState } from "react";
import { iconSource } from "../lib/brands.ts";
import { cacheFavicon } from "../lib/icon-cache.ts";
import { packIcon } from "../lib/icon-pack.ts";

export function ServiceIcon({
  slug,
  catalogId,
  letter,
  host,
}: {
  slug: string;
  catalogId?: string;
  letter: string;
  host?: string;
}) {
  const bundled = iconSource(slug, catalogId);
  const [src, setSrc] = useState<string | undefined>(bundled);
  const [tone, setTone] = useState<string | undefined>(undefined);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    setSrc(bundled);
    setTone(undefined);
    setFailed(false);
    let gone = false;
    const apply = (url: string | null) => {
      if (!gone && url) setSrc(url);
    };
    const id = catalogId || slug;
    if (id) {
      // The pack also carries the contrast tone for bundled logos.
      void packIcon(id).then((icon) => {
        if (gone) return;
        if (icon?.tone) setTone(icon.tone);
        if (bundled) return;
        if (icon) apply(icon.src);
        else if (host) void cacheFavicon(host).then(apply);
      });
    } else if (host && !bundled) {
      void cacheFavicon(host).then(apply);
    }
    return () => {
      gone = true;
    };
  }, [bundled, host, slug, catalogId]);
  if (!src || failed) return <span className="letter">{letter.slice(0, 1).toUpperCase()}</span>;
  return (
    <img
      className={tone ? `brand-icon tone-${tone}` : "brand-icon"}
      data-tone={tone}
      src={src}
      alt=""
      draggable={false}
      onError={() => setFailed(true)}
    />
  );
}
