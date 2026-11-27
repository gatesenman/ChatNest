import { useEffect, useState } from "react";
import { withWindow } from "../lib/backend.ts";
import { BRAND } from "../lib/brand.ts";
import { cx } from "../lib/cx.ts";
import { aggregateUnread, formatBadge, needsRing } from "../lib/logic.ts";
import { findTheme } from "../lib/themes.ts";
import { useStore } from "../state.tsx";
import type { Tile } from "../lib/types.ts";
import { iconSource } from "../lib/brands.ts";
import { useT } from "../lib/i18n.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";
import { displayName, findCatalog, loadCatalog } from "../lib/catalog.ts";
import { Icon, Bell, Moon, Pause, Play, Plus, RotateCw, Settings, Sparkles, Lock, UserRound } from "./Icon.tsx";
import { Messages } from "./Messages.tsx";
import { Accounts } from "./Accounts.tsx";

export function Logo({ size = 30 }: { size?: number }) {
  return (
    <svg className="logo" width={size} height={size} viewBox="0 0 40 40" aria-hidden="true">
      <rect x="1" y="1" width="38" height="38" rx="11" className="plate" />
      <circle cx="16" cy="23" r="7.2" className="mk" />
      <circle cx="26.2" cy="15.2" r="5.1" className="mk soft" />
      <circle cx="27.4" cy="26.6" r="4.3" className="leaf" />
    </svg>
  );
}

export function TitleBar() {
  const store = useStore();
  const { t } = useT();
  const snap = store.snap;
  if (!snap) return null;
  const count = aggregateUnread(snap.tiles);
  const label = count > 0 ? `${snap.brandName} (${count})` : snap.brandName;
  return (
    <header className="titlebar" onDoubleClick={() => void withWindow((window) => window.toggleMaximize())}>
      <div className="drag" data-tauri-drag-region>
        <Logo size={16} />
        <span data-tauri-drag-region>{label}</span>
        {store.paused ? <em className="chip">{t("paused")}</em> : null}
        {!store.paused && store.quietNow ? <em className="chip quiet">{t("quietChip")}</em> : null}
        {store.notice ? (
          <span className="notice" role="status">
            {store.notice}
          </span>
        ) : null}
      </div>
      <div className="controls">
        <button type="button" aria-label={t("minimize")} onClick={() => void withWindow((window) => window.minimize())}>
          <i />
        </button>
        <button type="button" aria-label={t("maximize")} onClick={() => void withWindow((window) => window.toggleMaximize())}>
          <b />
        </button>
        <button type="button" className="close" aria-label={t("close")} onClick={() => void withWindow((window) => window.close())}>
          <s />
        </button>
      </div>
    </header>
  );
}

export function Sidebar() {
  const store = useStore();
  const { t } = useT();
  const snap = store.snap;
  const [dragId, setDragId] = useState<string | null>(null);
  const [overId, setOverId] = useState<string | null>(null);
  if (!snap) return null;
  const theme = findTheme(snap.theme);
  const move = (from: string, to: string) => {
    if (from === to) return;
    const ids = snap.tiles.map((tile) => tile.id).filter((id) => id !== from);
    const index = ids.indexOf(to);
    ids.splice(index, 0, from);
    void store.reorder(ids);
  };
  return (
    <nav className="sidebar" aria-label={t("apps")}>
      <button
        type="button"
        className="brand"
        aria-label={t("cycleTheme", { label: t(`theme.${theme.id}`), feel: t(`feel.${theme.id}`) })}
        onClick={() => void store.cycleTheme()}
      >
        <Logo />
      </button>
      <div className="tiles">
        {snap.tiles.map((tile, index) => (
          <TileButton
            key={tile.id}
            tile={tile}
            index={index}
            active={snap.activeId === tile.id}
            dragOver={overId === tile.id}
            onFocus={() => void store.focusTile(tile.id)}
            onMenu={(x, y) => store.openMenu(tile.id, x, y)}
            onDragStart={() => setDragId(tile.id)}
            onDragEnd={() => {
              setDragId(null);
              setOverId(null);
            }}
            onDragOver={() => setOverId(tile.id)}
            onDrop={() => {
              if (dragId) move(dragId, tile.id);
              setDragId(null);
              setOverId(null);
            }}
            onReorder={(from, to) => move(from, to)}
          />
        ))}
        <button type="button" className="tile add" aria-label={t("addApp")} onClick={store.openCatalog}>
          <span className="plus"><Icon icon={Plus} /></span>
        </button>
      </div>
      <div className="dock">
        <button type="button" className={cx("dock-btn", store.overlay === "accounts" && "on")} data-dock="accounts" aria-label={t("accountsTitle")} onClick={store.openAccounts}>
          <Icon icon={UserRound} />
        </button>
        <button type="button" className={cx("dock-btn", store.overlay === "messages" && "on")} data-dock="messages" aria-label={t("messagesTitle")} onClick={store.openInbox}>
          <Icon icon={Bell} />
          {(snap.inboxUnread ?? 0) > 0 ? <span className="badge">{snap.inboxUnread}</span> : null}
        </button>
        <button type="button" className={cx("dock-btn", store.assistant && "on")} aria-label={t("assistant")} onClick={() => void store.setAssistant(!store.assistant)}>
          <Icon icon={Sparkles} />
        </button>
        <button
          type="button"
          className={cx("dock-btn", store.paused && "on")}
          aria-pressed={store.paused}
          aria-label={store.paused ? t("resumeAll") : t("pauseAll")}
          onClick={() => void store.pause("toggle")}
        >
          <Icon icon={store.paused ? Play : Pause} />
        </button>
        <button type="button" className={cx("dock-btn", store.overlay === "settings" && "on")} data-dock="settings" aria-label={t("settings")} onClick={() => store.openSettings("general")}>
          <Icon icon={Settings} />
        </button>
      </div>
    </nav>
  );
}

function TileButton({
  tile,
  index,
  active,
  dragOver,
  onFocus,
  onMenu,
  onDragStart,
  onDragEnd,
  onDragOver,
  onDrop,
  onReorder,
}: {
  tile: Tile;
  index: number;
  active: boolean;
  dragOver: boolean;
  onFocus: () => void;
  onMenu: (x: number, y: number) => void;
  onDragStart: () => void;
  onDragEnd: () => void;
  onDragOver: () => void;
  onDrop: () => void;
  onReorder: (fromId: string, toId: string) => void;
}) {
  const shortcut = index < 9 ? `Ctrl+${index + 1}. ` : "";
  const unread = tile.enabled && tile.unread > 0 ? `${tile.unread} unread. ` : "";
  const label = `${shortcut}${tile.emoji ? `${tile.emoji} ` : ""}${tile.name}. ${unread}${tile.sleeping ? "Asleep." : ""}`;
  return (
    <div
      className={cx(
        "tile",
        iconSource(tile.icon, tile.catalogId) && "has-icon",
        active && "active",
        tile.sleeping && tile.enabled && "sleep",
        tile.popped && "popped",
        !tile.enabled && "locked",
        !iconSource(tile.icon, tile.catalogId) && needsRing(tile.color) && "ring",
        dragOver && "drop",
      )}
      data-tile-id={tile.id}
      style={{ ["--c" as string]: tile.color }}
      role="button"
      tabIndex={0}
      draggable
      aria-pressed={active}
      aria-label={label}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        const origin = event.clientY;
        const from = tile.id;
        let target = from;
        const movePointer = (ev: PointerEvent) => {
          if (Math.abs(ev.clientY - origin) < 8) return;
          const hit = document.elementFromPoint(ev.clientX, ev.clientY)?.closest("[data-tile-id]");
          const id = hit?.getAttribute("data-tile-id");
          if (id) target = id;
        };
        const up = (ev: PointerEvent) => {
          window.removeEventListener("pointermove", movePointer);
          window.removeEventListener("pointerup", up);
          if (Math.abs(ev.clientY - origin) >= 8 && target !== from) onReorder(from, target);
        };
        window.addEventListener("pointermove", movePointer);
        window.addEventListener("pointerup", up);
      }}
      onClick={onFocus}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onFocus();
        }
      }}
      onContextMenu={(event) => {
        event.preventDefault();
        onMenu(event.clientX, event.clientY);
      }}
      onDragStart={(event) => {
        event.dataTransfer.setData("text/plain", tile.id);
        event.dataTransfer.effectAllowed = "move";
        onDragStart();
      }}
      onDragEnd={onDragEnd}
      onDragOver={(event) => {
        event.preventDefault();
        onDragOver();
      }}
      onDrop={(event) => {
        event.preventDefault();
        onDrop();
      }}
    >
      <ServiceIcon slug={tile.icon} catalogId={tile.catalogId} letter={tile.name} />
      {tile.enabled && tile.unread > 0 ? <span className="badge">{formatBadge(tile.unread)}</span> : null}
      {tile.emoji ? <span className="tag">{tile.emoji}</span> : null}
      {tile.enabled && tile.sleeping ? (
        <span className="moon" aria-hidden="true">
          <Icon icon={Moon} size={11} />
        </span>
      ) : null}
      {!tile.enabled ? (
        <span className="lock" aria-hidden="true">
          <Icon icon={Lock} size={11} />
        </span>
      ) : null}
    </div>
  );
}

export function Pane() {
  const store = useStore();
  const { t, lang } = useT();
  const snap = store.snap;
  const [catalogReady, setCatalogReady] = useState(false);
  useEffect(() => {
    void loadCatalog().then(() => setCatalogReady(true));
  }, []);
  if (!snap) return null;
  if (store.overlay === "messages") return <Messages />;
  if (store.overlay === "accounts") return <Accounts />;
  const tile = snap.tiles.find((item) => item.id === snap.activeId) ?? null;
  if (!tile) {
    const starters = (lang === "zh-CN"
      ? ["wechat", "whatsapp", "taobao", "gmail", "chatgpt", "alipay"]
      : ["whatsapp", "gmail", "youtube", "chatgpt", "outlook", "notion"]
    ).map((id) => findCatalog(id)).filter((entry): entry is NonNullable<typeof entry> => !!entry);
    return (
      <section className="pane">
        <div className="hero" data-empty="1">
          <Logo size={64} />
          <h1>{t("emptyTitle")}</h1>
          <p>{t("emptyBody")}</p>
          <button type="button" className="primary" onClick={store.openCatalog}>
            {t("addApp")}
          </button>
          {catalogReady && starters.length > 0 ? (
            <div className="starter">
              <p className="starter-lead">{t("starterLead")}</p>
              <div className="starter-row">
                {starters.map((entry) => (
                  <button key={entry.id} type="button" className="starter-card" data-starter={entry.id} onClick={() => void store.addFromCatalog(entry.id)}>
                    <ServiceIcon slug={entry.icon} catalogId={entry.id} letter={displayName(entry, lang)} host={entry.iconHost} />
                    <span>{displayName(entry, lang)}</span>
                  </button>
                ))}
              </div>
            </div>
          ) : null}
        </div>
      </section>
    );
  }
  if (!tile.enabled) {
    return (
      <section className="pane">
        <div className="hero">
          <h1>{t("offTitle", { name: tile.name })}</h1>
          <p>{t("offBody")}</p>
          <button type="button" className="primary" onClick={() => void store.focusTile(tile.id)}>
            {t("swapIn")}
          </button>
          <button type="button" className="ghost" onClick={() => store.openSettings("plan")}>
            {t("yourPlan")}
          </button>
        </div>
      </section>
    );
  }
  if (tile.sleeping) {
    return (
      <section className="pane">
        <div className="hero">
          <h1>{t("asleepTitle", { name: tile.name })}</h1>
          <p>{t("asleepBody", { brand: BRAND.name })}</p>
          <button type="button" className="primary" onClick={() => void store.focusTile(tile.id)}>
            {t("wake")}
          </button>
        </div>
      </section>
    );
  }
  if (tile.lastError) {
    return (
      <section className="pane">
        <div className="hero">
          <h1>{t("loadTitle", { name: tile.name })}</h1>
          <p>
            {tile.lastError === "ERR_BLOCKED"
              ? t("loadBlocked", { name: tile.name })
              : tile.lastError?.startsWith("ERR_")
                ? t("loadBody", { code: tile.lastError })
                : tile.lastError}
          </p>
          {snap.routeNote ? <p className="muted">{snap.routeNote}</p> : null}
          <div className="row">
            <button type="button" className="primary" onClick={() => void store.reloadTile(tile.id)}>
              <Icon icon={RotateCw} size={16} /> {t("tryAgain")}
            </button>
            <button type="button" className="ghost" onClick={() => void store.retryTile(tile.id, "direct")}>
              {t("retryDirect")}
            </button>
            <button type="button" className="ghost" onClick={() => void store.openExternal(tile.url)}>
              {t("openBrowser")}
            </button>
          </div>
        </div>
      </section>
    );
  }
  if (!snap.desktop) {
    return (
      <section className="pane">
        <div className="hero preview">
          <div className="swatch" style={{ background: tile.color }} />
          <h1>{tile.name}</h1>
          <p>
            {t("previewBody", { url: "" })} <span className="url">{tile.url}</span>
          </p>
          {tile.sample ? <p className="muted">{t("sample")}</p> : null}
          <button type="button" className="ghost" onClick={() => void store.openExternal(tile.url)}>
            {t("openBrowserMenu")}
          </button>
        </div>
      </section>
    );
  }
  return (
    <section className="pane">
      <div className="hero subtle loading">
        <ServiceIcon slug={tile.icon} catalogId={tile.catalogId} letter={tile.name} />
        <p>{t("opening", { name: tile.name })}</p>
        <span className="spin" aria-hidden="true" />
      </div>
    </section>
  );
}

