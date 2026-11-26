import { useMemo, useState } from "react";
import { CATALOG, GROUPS, type CatalogGroup } from "../lib/catalog.ts";
import { cx } from "../lib/cx.ts";
import { needsRing } from "../lib/logic.ts";
import { useStore } from "../state.tsx";
import { iconSource } from "../lib/brands.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";

const SWATCHES = ["#25D366", "#4cc2ff", "#f0a73a", "#e5484d", "#5b5fc7", "#111111", "#5fd39a", "#e5588c"];

export function Catalog() {
  const store = useStore();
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
    if (!needle) return true;
    return `${entry.name} ${entry.keywords} ${entry.group}`.toLowerCase().includes(needle);
  });
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog catalog" role="dialog" aria-labelledby="catalog-title" onMouseDown={(event) => event.stopPropagation()}>
        <header>
          <div>
            <h2 id="catalog-title">Add an app</h2>
            <p>The same app can be added twice. Each tile gets a separate login.</p>
          </div>
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label="Close">
            ×
          </button>
        </header>
        <div className="filters">
          <input
            autoFocus
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Search chats, mail, AI…"
            aria-label="Search apps"
          />
          <div className="chips">
            {GROUPS.map((item) => (
              <button key={item.id} type="button" className={cx(group === item.id && "on")} onClick={() => setGroup(item.id)}>
                {item.label}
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
              Name
              <input value={name} onChange={(event) => setName(event.target.value)} placeholder="Client portal" />
            </label>
            <label>
              Address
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
              <input type="color" value={color} aria-label="Custom colour" onChange={(event) => setColor(event.target.value)} />
            </div>
            <div className="row">
              <button type="button" className="ghost" onClick={() => setCustom(false)}>
                Back
              </button>
              <button type="submit" className="primary">
                Add website
              </button>
            </div>
          </form>
        ) : (
          <div className="grid">
            {items.length === 0 ? <p className="empty">No apps match that search.</p> : null}
            {items.map((entry) => {
              const count = counts.get(entry.id) ?? 0;
              return (
                <button
                  key={entry.id}
                  type="button"
                  className="card"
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
                    {entry.custom ? <span className="letter">+</span> : <ServiceIcon slug={entry.icon} catalogId={entry.id} letter={entry.name} />}
                  </span>
                  <span className="card-name">{entry.name}</span>
                  {entry.hint ? <span className="hint">{entry.hint}</span> : <span className="hint">{entry.group}</span>}
                  {count > 0 ? <span className="count">{count} added</span> : null}
                </button>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
