import { useMemo, useState } from "react";
import { useStore } from "../state.tsx";
import { useT } from "../lib/i18n.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";
import { Icon, Bell, CheckCheck, ChevronLeft, Sparkles, Trash2, X, LoaderCircle } from "./Icon.tsx";
import { findCatalog, GROUPS } from "../lib/catalog.ts";
import { cx } from "../lib/cx.ts";
import type { InboxItem, Tile } from "../lib/types.ts";

function when(at: number, lang: string): string {
  const delta = Date.now() - at;
  if (delta < 60_000) return lang.startsWith("zh") ? "刚刚" : "now";
  if (delta < 3_600_000) return lang.startsWith("zh") ? `${Math.floor(delta / 60_000)} 分钟前` : `${Math.floor(delta / 60_000)}m`;
  if (delta < 86_400_000) return lang.startsWith("zh") ? `${Math.floor(delta / 3_600_000)} 小时前` : `${Math.floor(delta / 3_600_000)}h`;
  return new Date(at).toLocaleString(lang, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}

function groupOf(catalogId: string): string {
  return findCatalog(catalogId)?.group ?? "other";
}

function sourceLabel(source: string, t: (key: string) => string): string {
  if (source === "inpage") return t("messagesSourceInpage");
  if (source === "page" || source === "webview2") return t("messagesSourceNotification");
  if (source === "push" || source === "sw") return t("messagesSourcePush");
  return t("messagesSourceNotification");
}

export function Messages() {
  const store = useStore();
  const { t, lang } = useT();
  const snap = store.snap;
  const [digest, setDigest] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const items = snap?.inbox ?? [];
  const tiles = snap?.tiles ?? [];

  const latest = items.find((item) => !item.read) ?? items[0];
  const [group, setGroup] = useState<string>(() => (latest ? groupOf(latest.catalogId) : "all"));
  const [account, setAccount] = useState<string | null>(() => latest?.tileId ?? null);
  const [level, setLevel] = useState<1 | 2 | 3>(latest ? 3 : 1);

  const tileById = useMemo(() => new Map(tiles.map((tile) => [tile.id, tile])), [tiles]);

  const groups = useMemo(() => {
    const counts = new Map<string, number>();
    for (const item of items) {
      if (item.read) continue;
      const id = groupOf(item.catalogId);
      counts.set(id, (counts.get(id) ?? 0) + 1);
    }
    const present = new Set<string>();
    for (const tile of tiles) present.add(groupOf(tile.catalogId));
    for (const item of items) present.add(groupOf(item.catalogId));
    const rows = GROUPS.filter((entry) => entry.id !== "all" && present.has(entry.id)).map((entry) => ({
      id: entry.id,
      unread: counts.get(entry.id) ?? 0,
    }));
    const allUnread = items.filter((item) => !item.read).length;
    return [{ id: "all" as const, unread: allUnread }, ...rows];
  }, [items, tiles]);

  const accounts = useMemo(() => {
    const ids = new Set<string>();
    for (const tile of tiles) {
      if (group === "all" || groupOf(tile.catalogId) === group) ids.add(tile.id);
    }
    for (const item of items) {
      if (group === "all" || groupOf(item.catalogId) === group) ids.add(item.tileId);
    }
    const rows: { tile: Tile | undefined; id: string; name: string; unread: number; catalogId: string; icon: string; color: string }[] = [];
    for (const id of ids) {
      const tile = tileById.get(id);
      const sample = items.find((item) => item.tileId === id);
      const unread = items.filter((item) => item.tileId === id && !item.read).length;
      rows.push({
        tile,
        id,
        name: tile?.name ?? sample?.tileName ?? id,
        unread,
        catalogId: tile?.catalogId ?? sample?.catalogId ?? "",
        icon: tile?.icon ?? sample?.icon ?? "",
        color: tile?.color ?? sample?.color ?? "#5c574e",
      });
    }
    rows.sort((a, b) => b.unread - a.unread || a.name.localeCompare(b.name, lang));
    return rows;
  }, [group, items, tiles, tileById, lang]);

  const messages = useMemo(() => {
    if (!account) return [];
    return items.filter((item) => item.tileId === account);
  }, [account, items]);

  if (!snap || store.overlay !== "messages") return null;

  const selectGroup = (id: string) => {
    setGroup(id);
    const next = items.find((item) => !item.read && (id === "all" || groupOf(item.catalogId) === id));
    setAccount(next?.tileId ?? accounts.find((row) => id === "all" || groupOf(row.catalogId) === id)?.id ?? null);
    setLevel(2);
  };
  const selectAccount = (id: string) => {
    setAccount(id);
    setLevel(3);
  };
  const openItem = (item: InboxItem) => {
    void store.openInboxItem(item);
  };

  return (
    <section className="pane messages-page" data-messages="1" data-messages-empty={items.length === 0 ? "1" : "0"} data-level={level}>
      <header className="messages-head">
        <div>
          <h1>{t("messagesTitle")}</h1>
          <p className="muted">{t("messagesLead", { n: snap.inboxUnread ?? items.filter((item) => !item.read).length })}</p>
        </div>
        <div className="inbox-toolbar">
          <button type="button" className="ghost" onClick={() => void store.inboxMark(null, true)}>
            <Icon icon={CheckCheck} size={16} /> {t("markAllRead")}
          </button>
          <button type="button" className="ghost" onClick={() => void store.inboxClear()}>
            <Icon icon={Trash2} size={16} /> {t("clearInbox")}
          </button>
          <button
            type="button"
            className="primary"
            disabled={busy}
            onClick={() => {
              setBusy(true);
              void store
                .assistantRun("digest")
                .then(setDigest)
                .catch((error: unknown) => setDigest(String(error)))
                .finally(() => setBusy(false));
            }}
          >
            <Icon icon={busy ? LoaderCircle : Sparkles} size={16} className={busy ? "spin" : undefined} /> {t("aiDigest")}
          </button>
          <button type="button" className="icon-x" data-messages-close="1" onClick={store.closeOverlay} aria-label={t("close")}>
            <Icon icon={X} size={18} />
          </button>
        </div>
      </header>
      {digest ? <div className="inbox-digest">{digest}</div> : null}
      <div className="messages-cols" data-level={level}>
        <nav className="messages-col" data-col="1" aria-label={t("messagesColType")}>
          <h2>{t("messagesColType")}</h2>
          {groups.map((row) => (
            <button
              key={row.id}
              type="button"
              className={cx("messages-row", group === row.id && "on")}
              data-msg-group={row.id}
              onClick={() => selectGroup(row.id)}
            >
              <span>{t(`group.${row.id}`)}</span>
              {row.unread > 0 ? <span className="count">{row.unread}</span> : null}
            </button>
          ))}
        </nav>
        <nav className="messages-col" data-col="2" aria-label={t("messagesColAccount")}>
          <button type="button" className="messages-back" onClick={() => setLevel(1)}>
            <Icon icon={ChevronLeft} size={16} /> {t(`group.${group}`)}
          </button>
          <h2>{t("messagesColAccount")}</h2>
          {accounts.length === 0 ? <p className="empty">{t("messagesNoAccount")}</p> : null}
          {accounts.map((row) => (
            <button
              key={row.id}
              type="button"
              className={cx("messages-row account", account === row.id && "on")}
              data-msg-account={row.id}
              onClick={() => selectAccount(row.id)}
            >
              <span className="mark" style={{ background: row.color }}>
                <ServiceIcon slug={row.icon} catalogId={row.catalogId} letter={row.name} />
              </span>
              <span className="who">{row.name}</span>
              {row.unread > 0 ? <span className="count">{row.unread}</span> : null}
            </button>
          ))}
        </nav>
        <div className="messages-col messages-list" data-col="3" aria-label={t("messagesColBody")}>
          <button type="button" className="messages-back" onClick={() => setLevel(2)}>
            <Icon icon={ChevronLeft} size={16} /> {t("messagesColAccount")}
          </button>
          <h2>{t("messagesColBody")}</h2>
          {items.length === 0 ? (
            <p className="empty" data-messages-blank="1">
              <Icon icon={Bell} size={22} />
              {t("messagesEmpty")}
            </p>
          ) : !account ? (
            <p className="empty">{t("messagesPickAccount")}</p>
          ) : messages.length === 0 ? (
            <p className="empty">{t("messagesEmptyAccount")}</p>
          ) : (
            messages.map((item) => (
              <button
                key={item.id}
                type="button"
                className={cx("inbox-item", !item.read && "unread")}
                data-msg-item={item.id}
                data-msg-title={item.title}
                onClick={() => openItem(item)}
              >
                <span className="mark" style={{ background: item.color, width: 36, height: 36, borderRadius: 10, overflow: "hidden", display: "grid", placeItems: "center" }}>
                  <ServiceIcon slug={item.icon} catalogId={item.catalogId} letter={item.tileName} />
                </span>
                <span>
                  <span className="who">{item.title || item.tileName}</span>
                  {item.body ? <span className="body" style={{ display: "block" }}>{item.body}</span> : null}
                  <span className="body" style={{ display: "block" }}>{sourceLabel(item.source, t)}</span>
                </span>
                <span className="when">{when(item.at, lang)}</span>
              </button>
            ))
          )}
        </div>
      </div>
    </section>
  );
}
