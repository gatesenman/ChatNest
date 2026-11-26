import { useEffect, useState } from "react";
import { useStore, swapTarget } from "../state.tsx";

const EMOJIS = ["🏠", "💼", "❤️", "⭐", "🛒", "📦", "💬", "🌙", "📌", "☕", "✨", "🔔"];

export function TileMenu() {
  const store = useStore();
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
          Name
          <input value={name} onChange={(event) => setName(event.target.value)} />
        </label>
        <div className="emoji-row">
          {EMOJIS.map((item) => (
            <button key={item} type="button" className={emoji === item ? "on" : ""} onClick={() => setEmoji(item)}>
              {item}
            </button>
          ))}
          <input value={emoji} onChange={(event) => setEmoji(event.target.value)} aria-label="Emoji tag" maxLength={8} />
        </div>
        <button type="button" onClick={() => void store.patchTile(tile.id, { muted: !tile.muted })}>
          {tile.muted ? "Unmute" : "Mute"}
        </button>
        <button type="button" onClick={() => void store.patchTile(tile.id, { keepAwake: !tile.keepAwake })}>
          {tile.keepAwake ? "Allow sleep" : "Keep awake"}
        </button>
        <button type="button" onClick={() => void store.patchTile(tile.id, { quiet: !tile.quiet })}>
          {tile.quiet ? "Ignore quiet hours" : "Include in quiet hours"}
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
            Reset
          </button>
        </div>
        <button type="button" onClick={() => void store.reloadTile(tile.id)}>
          Reload page
        </button>
        <button type="button" onClick={() => void store.restartTile(tile.id)}>
          Fresh start
        </button>
        <button type="button" onClick={() => void store.patchTile(tile.id, { sleeping: !tile.sleeping })}>
          {tile.sleeping ? "Wake" : "Sleep now"}
        </button>
        <button
          type="button"
          onClick={() => {
            void store.openExternal(tile.url);
            store.closeMenu();
          }}
        >
          Open in your browser
        </button>
        <p className="muted tiny">
          {tile.memoryMb != null ? `About ${tile.memoryMb} MB` : "Memory is counted per session when the system reports it."}
        </p>
        <label>
          Address
          <input value={url} onChange={(event) => setUrl(event.target.value)} />
        </label>
        <div className="row">
          <button type="submit" className="primary">
            Save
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
            {confirm ? "Confirm remove" : "Remove"}
          </button>
        </div>
      </form>
    </div>
  );
}

export function SwapDialog() {
  const store = useStore();
  const snap = store.snap;
  if (!snap || !store.swapId) return null;
  const incoming = snap.tiles.find((tile) => tile.id === store.swapId);
  if (!incoming) return null;
  const enabled = snap.tiles.filter((tile) => tile.enabled);
  const suggested = swapTarget(snap, incoming.id);
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog narrow" role="dialog" aria-labelledby="swap-title" onMouseDown={(event) => event.stopPropagation()}>
        <h2 id="swap-title">Basic keeps two apps</h2>
        <p>
          {incoming.name} is on the sidebar, but only two tiles can run. Turn one off to use it, or unlock Pro.
        </p>
        <div className="stack">
          {enabled.map((tile) => (
            <button key={tile.id} type="button" className="ghost wide" onClick={() => void store.confirmSwap(tile.id)}>
              Use {incoming.name} instead of {tile.name}
              {suggested?.id === tile.id ? " · least recently used" : ""}
            </button>
          ))}
          <button type="button" className="primary" onClick={() => store.openSettings("plan")}>
            See Pro
          </button>
          <button type="button" className="texty" onClick={store.closeOverlay}>
            Leave it turned off
          </button>
        </div>
      </section>
    </div>
  );
}
