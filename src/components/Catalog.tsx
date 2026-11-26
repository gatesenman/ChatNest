import { useMemo, useState } from "react";
import { CATALOG, GROUPS, displayHint, displayName, matches, type CatalogGroup } from "../lib/catalog.ts";
import { cx } from "../lib/cx.ts";
import { needsRing } from "../lib/logic.ts";
import { useStore } from "../state.tsx";
import { iconSource } from "../lib/brands.ts";
import { useT } from "../lib/i18n.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";

const SWATCHES = ["#25D366", "#4cc2ff", "#f0a73a", "#e5484d", "#5b5fc7", "#111111", "#5fd39a", "#e5588c"];

export function Catalog() {
  const store = useStore();
  const { t, lang } = useT();
  const snap = store.snap;
  const [query, setQuery] = useState("");
  const [group, setGroup] = useState<CatalogGroup | "all">("all");
  const [custom, setCustom] = useState(false);
  const [name, setName] = useState("");
  const [url, setUrl] = useState("https://");
  const [color, setColor] = useState("#5c574e");
  const counts = useMemo(() => {
    const map = new Map<string, number>();
    snap?.tiles.forEach((tile) => map.set(tile.catalogId, (map.get(tile.catalogId) ?? 0) + 1));
    return map;
  }, [snap]);
  if (!snap || store.overlay !== "catalog") return null;
  const needle = query.trim().toLowerCase();
  const items = CATALOG.filter((entry) => {
    if (group !== "all" && entry.group !== group) return false;
    return matches(entry, needle);
  });
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog catalog" role="dialog" aria-labelledby="catalog-title" onMouseDown={(event) => event.stopPropagation()}>
        <header>
          <div>
            <h2 id="catalog-title">{t("addApp")}</h2>
            <p>{t("catalogLead")}</p>
          </div>
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label={t("close")}>
            ×
          </button>
        </header>
        <div className="filters">
          <input
            autoFocus
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("search")}
            aria-label={t("searchLabel")}
          />
          <div className="chips">
            {GROUPS.map((item) => (
              <button key={item.id} type="button" className={cx(group === item.id && "on")} onClick={() => setGroup(item.id)}>
                {t(`group.${item.id}`)}
              </button>
            ))}
          </div>
        </div>
        {custom ? (
          <form
            className="custom"
            onSubmit={(event) => {
              event.preventDefault();
              void store.addCustom({
                catalogId: "custom",
                name: name || "Website",
                url,
                color,
                icon: "",
                keepAwake: false,
                quiet: false,
              });
            }}
          >
            <label>
              {t("name")}
              <input value={name} onChange={(event) => setName(event.target.value)} placeholder={t("name")} />
            </label>
            <label>
              {t("address")}
              <input value={url} onChange={(event) => setUrl(event.target.value)} placeholder="https://" />
            </label>
            <div className="swatches">
              {SWATCHES.map((swatch) => (
                <button
                  key={swatch}
                  type="button"
                  className={cx("dot", color === swatch && "on")}
                  style={{ background: swatch }}
                  aria-label={swatch}
                  onClick={() => setColor(swatch)}
                />
              ))}
              <input type="color" value={color} aria-label={t("customColor")} onChange={(event) => setColor(event.target.value)} />
            </div>
            <div className="row">
              <button type="button" className="ghost" onClick={() => setCustom(false)}>
                {t("back")}
              </button>
              <button type="submit" className="primary">
                {t("addWebsite")}
              </button>
            </div>
          </form>
        ) : (
          <div className="grid">
            {items.length === 0 ? <p className="empty">{t("noMatch")}</p> : null}
            {items.map((entry) => {
              const count = counts.get(entry.id) ?? 0;
              return (
                <button
                  key={entry.id}
                  type="button"
                  className="card"
                  data-catalog-id={entry.id}
                  title={entry.url}
                  onClick={() => {
                    if (entry.custom) {
                      setCustom(true);
                      return;
                    }
                    void store.addFromCatalog(entry.id);
                  }}
                >
                  <span
                    className={cx("mark", iconSource(entry.icon, entry.id) && "has-icon", !iconSource(entry.icon, entry.id) && needsRing(entry.color) && "ring")}
                    style={iconSource(entry.icon, entry.id) ? undefined : { background: entry.color }}
                  >
                    {entry.custom ? <span className="letter">+</span> : <ServiceIcon slug={entry.icon} catalogId={entry.id} letter={displayName(entry, lang)} />}
                  </span>
                  <span className="card-name">{displayName(entry, lang)}</span>
                  {displayHint(entry, lang) ? (
                    <span className="hint">{displayHint(entry, lang)}</span>
                  ) : (
                    <span className="hint">{lang === "zh-CN" && entry.nameZh ? entry.name : t(`group.${entry.group}`)}</span>
                  )}
                  {count > 0 ? <span className="count">{t("addedCount", { count })}</span> : null}
                </button>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
