import { useEffect, useMemo, useRef, useState } from "react";
import { CATALOG_META, GROUPS, displayHint, displayName, loadCatalog, matches, type CatalogEntry, type CatalogGroup } from "../lib/catalog.ts";
import { cx } from "../lib/cx.ts";
import { needsRing } from "../lib/logic.ts";
import { useStore } from "../state.tsx";
import { iconSource } from "../lib/brands.ts";
import { useT } from "../lib/i18n.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";
import { Icon, X } from "./Icon.tsx";
import { CATALOG_CARD_HEIGHT, catalogColumns } from "../lib/catalog-layout.ts";
import { capFamilies, orderForAll } from "../lib/catalog-order.ts";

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
  const [list, setList] = useState<CatalogEntry[] | null>(null);
  const [total, setTotal] = useState(CATALOG_META.count);
  useEffect(() => {
    let gone = false;
    void loadCatalog().then((data) => {
      if (gone) return;
      setList(data.list);
      setTotal(data.count);
    });
    return () => {
      gone = true;
    };
  }, []);
  const counts = useMemo(() => {
    const map = new Map<string, number>();
    snap?.tiles.forEach((tile) => map.set(tile.catalogId, (map.get(tile.catalogId) ?? 0) + 1));
    return map;
  }, [snap]);
  const groupCounts = useMemo(() => {
    const map = new Map<string, number>();
    if (!list) return map;
    for (const entry of list) {
      if (entry.custom) continue;
      map.set(entry.group, (map.get(entry.group) ?? 0) + 1);
    }
    map.set("all", list.filter((entry) => !entry.custom).length);
    return map;
  }, [list]);
  if (!snap || store.overlay !== "catalog") return null;
  if (!list) {
    return (
      <div className="scrim" onMouseDown={store.closeOverlay}>
        <section className="dialog catalog" role="dialog" aria-labelledby="catalog-title" onMouseDown={(event) => event.stopPropagation()}>
          <header>
            <div>
              <h2 id="catalog-title">{t("addApp")}</h2>
              <p>{t("catalogLoading")}</p>
            </div>
            <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label={t("close")}>
              <Icon icon={X} size={18} />
            </button>
          </header>
        </section>
      </div>
    );
  }
  const needle = query.trim().toLowerCase();
  const filtered = list.filter((entry) => {
    if (group !== "all" && entry.group !== group && !entry.custom) return false;
    return matches(entry, needle);
  });
  // Search keeps pure rank order; browsing leads with popular apps and caps brand families.
  const items = needle ? filtered : group === "all" ? orderForAll(filtered, lang) : capFamilies(filtered, 3, 60);
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog catalog" role="dialog" aria-labelledby="catalog-title" onMouseDown={(event) => event.stopPropagation()}>
        <header>
          <div>
            <h2 id="catalog-title">{t("addApp")}</h2>
            <p>
              {t("catalogLead")}{" "}
              <span className="muted">{t("catalogCount", { n: total || CATALOG_META.count || items.length })}</span>
            </p>
          </div>
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label={t("close")}>
            <Icon icon={X} size={18} />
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
              <button key={item.id} type="button" data-group={item.id} className={cx(group === item.id && "on")} onClick={() => setGroup(item.id)}>
                {t(`group.${item.id}`)}
                {groupCounts.get(item.id) ? <span className="chip-n">{groupCounts.get(item.id)}</span> : null}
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
          <VirtualGrid items={items} counts={counts} lang={lang} t={t} onCustom={() => setCustom(true)} onAdd={(id) => void store.addFromCatalog(id)} />
        )}
      </section>
    </div>
  );
}

function VirtualGrid({
  items,
  counts,
  lang,
  t,
  onCustom,
  onAdd,
}: {
  items: CatalogEntry[];
  counts: Map<string, number>;
  lang: string;
  t: (key: string, vars?: Record<string, string | number>) => string;
  onCustom: () => void;
  onAdd: (id: string) => void;
}) {
  const scroller = useRef<HTMLDivElement>(null);
  const [scroll, setScroll] = useState(0);
  const [width, setWidth] = useState(720);
  const [height, setHeight] = useState(480);
  useEffect(() => {
    const el = scroller.current;
    if (!el) return;
    const measure = () => {
      const cs = getComputedStyle(el);
      const pad = (parseFloat(cs.paddingLeft) || 0) + (parseFloat(cs.paddingRight) || 0);
      setWidth(Math.max(0, el.clientWidth - pad));
      setHeight(el.clientHeight);
    };
    measure();
    const obs = new ResizeObserver(measure);
    obs.observe(el);
    return () => obs.disconnect();
  }, []);
  const columns = catalogColumns(width);
  const rows = Math.ceil(items.length / columns);
  const startRow = Math.max(0, Math.floor(scroll / CATALOG_CARD_HEIGHT) - 2);
  const visibleRows = Math.ceil(height / CATALOG_CARD_HEIGHT) + 4;
  const endRow = Math.min(rows, startRow + visibleRows);
  const sliceStart = startRow * columns;
  const sliceEnd = Math.min(items.length, endRow * columns);
  return (
    <div
      className="grid virt"
      ref={scroller}
      data-catalog-count={items.length}
      data-catalog-cols={columns}
      onScroll={(event) => setScroll(event.currentTarget.scrollTop)}
    >
      {items.length === 0 ? <p className="empty">{t("noMatch")}</p> : null}
      <div className="virt-space" style={{ height: rows * CATALOG_CARD_HEIGHT }}>
        <div className="virt-window" style={{ top: startRow * CATALOG_CARD_HEIGHT, gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}>
          {items.slice(sliceStart, sliceEnd).map((entry) => {
            const count = counts.get(entry.id) ?? 0;
            const hasIcon = !!iconSource(entry.icon, entry.id);
            return (
              <button
                key={entry.id}
                type="button"
                className="card"
                data-catalog-id={entry.id}
                title={entry.url}
                onClick={() => (entry.custom ? onCustom() : onAdd(entry.id))}
              >
                <span className={cx("mark", hasIcon && "has-icon", !hasIcon && needsRing(entry.color) && "ring")} style={hasIcon ? undefined : { background: entry.color }}>
                  {entry.custom ? <span className="letter">+</span> : <ServiceIcon slug={entry.icon} catalogId={entry.id} letter={displayName(entry, lang)} host={entry.iconHost} />}
                </span>
                <span className="card-name">{displayName(entry, lang)}</span>
                {displayHint(entry, lang) ? (
                  <span className="hint">{displayHint(entry, lang)}</span>
                ) : (
                  <span className="hint">{lang === "zh-CN" && entry.nameZh && entry.nameZh !== entry.name ? entry.name : t(`group.${entry.group}`)}</span>
                )}
                {count > 0 ? <span className="count">{t("addedCount", { count })}</span> : null}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}
