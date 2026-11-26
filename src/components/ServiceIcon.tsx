import { useEffect, useState } from "react";
import { iconSource } from "../lib/brands.ts";
import { cacheFavicon } from "../lib/icon-cache.ts";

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
    if (bundled || !host) return;
    let gone = false;
    cacheFavicon(host).then((url) => {
      if (!gone && url) setSrc(url);
    });
    return () => {
      gone = true;
    };
  }, [bundled, host]);
  if (!src || failed) return <span className="letter">{letter.slice(0, 1).toUpperCase()}</span>;
  return <img className="brand-icon" src={src} alt="" draggable={false} onError={() => setFailed(true)} />;
}
