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
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    setSrc(bundled);
    setFailed(false);
    if (bundled) return;
    let gone = false;
    const apply = (url: string | null) => {
      if (!gone && url) setSrc(url);
    };
    const id = catalogId || slug;
    if (id) {
      void packIcon(id).then((url) => {
        if (url) apply(url);
        else if (host) void cacheFavicon(host).then(apply);
      });
    } else if (host) {
      void cacheFavicon(host).then(apply);
    }
    return () => {
      gone = true;
    };
  }, [bundled, host, slug, catalogId]);
  if (!src || failed) return <span className="letter">{letter.slice(0, 1).toUpperCase()}</span>;
  return <img className="brand-icon" src={src} alt="" draggable={false} onError={() => setFailed(true)} />;
}
