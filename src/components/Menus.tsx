import { useEffect, useState } from "react";
import { useT } from "../lib/i18n.ts";
import { useStore, swapTarget } from "../state.tsx";

const EMOJIS = ["🏠", "💼", "❤️", "⭐", "🛒", "📦", "💬", "🌙", "📌", "☕", "✨", "🔔"];

export function TileMenu() {
  const store = useStore();
  const { t } = useT();
  const snap = store.snap;
  const menu = store.menu;
  const tile = snap && menu ? snap.tiles.find((item) => item.id === menu.tileId) : undefined;
  const [name, setName] = useState(tile?.name ?? "");
  const [url, setUrl] = useState(tile?.url ?? "");
  const [emoji, setEmoji] = useState(tile?.emoji ?? "");
  const [confirm, setConfirm] = useState(false);
  useEffect(() => {
    setName(tile?.name ?? "");
    setUrl(tile?.url ?? "");
    setEmoji(tile?.emoji ?? "");
    setConfirm(false);
  }, [tile?.id, tile?.name, tile?.url, tile?.emoji]);
  if (!snap || !menu || !tile) return null;
  const left = Math.min(menu.x, window.innerWidth - 280);
  const top = Math.max(8, Math.min(menu.y, window.innerHeight - 220));
  return (
    <div className="scrim clear" onMouseDown={store.closeMenu}>
      <form
        className="menu"
        style={{ left, top, maxHeight: Math.max(220, window.innerHeight - top - 28) }}
        onMouseDown={(event) => event.stopPropagation()}
        onSubmit={(event) => {
          event.preventDefault();
          void store.patchTile(tile.id, { name, url, emoji });
          store.closeMenu();
        }}
      >
        <label>
          {t("name")}
          <input value={name} onChange={(event) => setName(event.target.value)} />
        </label>
        <div className="emoji-row">
          {EMOJIS.map((item) => (
            <button key={item} type="button" className={emoji === item ? "on" : ""} onClick={() => setEmoji(item)}>
              {item}
            </button>
          ))}
          <input value={emoji} onChange={(event) => setEmoji(event.target.value)} aria-label={t("emoji")} maxLength={8} />
        </div>
        <button type="button" onClick={() => void store.patchTile(tile.id, { muted: !tile.muted })}>
          {tile.muted ? t("unmute") : t("mute")}
        </button>
        <button type="button" onClick={() => void store.patchTile(tile.id, { keepAwake: !tile.keepAwake })}>
          {tile.keepAwake ? t("allowSleep") : t("keepAwake")}
        </button>
        <button type="button" onClick={() => void store.patchTile(tile.id, { quiet: !tile.quiet })}>
          {tile.quiet ? t("ignoreQuiet") : t("includeQuiet")}
        </button>
        <div className="zoom-row">
          <button type="button" onClick={() => void store.patchTile(tile.id, { zoom: tile.zoom - 0.1 })}>
            −
          </button>
          <span>{Math.round(tile.zoom * 100)}%</span>
          <button type="button" onClick={() => void store.patchTile(tile.id, { zoom: tile.zoom + 0.1 })}>
            +
          </button>
          <button type="button" onClick={() => void store.patchTile(tile.id, { zoom: 1 })}>
            {t("reset")}
          </button>
        </div>
        <button
          type="button"
          data-action={tile.popped ? "dock" : "popout"}
          onClick={() => void (tile.popped ? store.dock(tile.id) : store.popOut(tile.id))}
        >
          {tile.popped ? t("dockBack") : t("popOut")}
        </button>
        <button
          type="button"
          data-action="publish"
          onClick={() => {
            void store.publishApp(tile);
            store.closeMenu();
          }}
        >
          {t("publishApp")}
        </button>
        <button type="button" data-action="network" onClick={() => store.openNetwork(tile.id)}>
          {t("networkMenu")}
          {tile.proxy && tile.proxy.mode !== "system" ? ` · ${t(`proxyMode.${tile.proxy.mode}`)}` : ""}
        </button>
        <button type="button" onClick={() => void store.reloadTile(tile.id)}>
          {t("reload")}
        </button>
        <button type="button" onClick={() => void store.restartTile(tile.id)}>
          {t("fresh")}
        </button>
        <button type="button" onClick={() => void store.patchTile(tile.id, { sleeping: !tile.sleeping })}>
          {tile.sleeping ? t("wake") : t("sleepNow")}
        </button>
        <button
          type="button"
          onClick={() => {
            void store.openExternal(tile.url);
            store.closeMenu();
          }}
        >
          {t("openBrowserMenu")}
        </button>
        <p className="muted tiny">
          {tile.memoryMb != null ? t("memoryAbout", { mb: tile.memoryMb }) : t("memoryUnknown")}
        </p>
        <label>
          {t("address")}
          <input value={url} onChange={(event) => setUrl(event.target.value)} />
        </label>
        <div className="row">
          <button type="submit" className="primary">
            {t("save")}
          </button>
          <button
            type="button"
            className="danger"
            onClick={() => {
              if (!confirm) {
                setConfirm(true);
                return;
              }
              void store.removeTile(tile.id);
            }}
          >
            {confirm ? t("confirmRemove") : t("remove")}
          </button>
        </div>
      </form>
    </div>
  );
}

export function SwapDialog() {
  const store = useStore();
  const { t } = useT();
  const snap = store.snap;
  if (!snap || !store.swapId) return null;
  const incoming = snap.tiles.find((tile) => tile.id === store.swapId);
  if (!incoming) return null;
  const enabled = snap.tiles.filter((tile) => tile.enabled);
  const suggested = swapTarget(snap, incoming.id);
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog narrow" role="dialog" aria-labelledby="swap-title" onMouseDown={(event) => event.stopPropagation()}>
        <h2 id="swap-title">{t("swapTitle")}</h2>
        <p>{t("swapBody", { name: incoming.name })}</p>
        <div className="stack">
          {enabled.map((tile) => (
            <button key={tile.id} type="button" className="ghost wide" onClick={() => void store.confirmSwap(tile.id)}>
              {t("swapFor", { incoming: incoming.name, current: tile.name })}
              {suggested?.id === tile.id ? ` · ${t("lru")}` : ""}
            </button>
          ))}
          <button type="button" className="primary" onClick={() => store.openSettings("plan")}>
            {t("seePro")}
          </button>
          <button type="button" className="texty" onClick={store.closeOverlay}>
            {t("leaveOff")}
          </button>
        </div>
      </section>
    </div>
  );
}
