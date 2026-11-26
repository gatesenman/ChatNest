import { useState } from "react";
import { useStore } from "../state.tsx";
import { useT } from "../lib/i18n.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";
import { Icon, Bell, CheckCheck, Sparkles, Trash2, X, LoaderCircle } from "./Icon.tsx";

function when(at: number, lang: string): string {
  const delta = Date.now() - at;
  if (delta < 60_000) return lang.startsWith("zh") ? "刚刚" : "now";
  if (delta < 3_600_000) return lang.startsWith("zh") ? `${Math.floor(delta / 60_000)} 分钟前` : `${Math.floor(delta / 60_000)}m`;
  if (delta < 86_400_000) return lang.startsWith("zh") ? `${Math.floor(delta / 3_600_000)} 小时前` : `${Math.floor(delta / 3_600_000)}h`;
  return new Date(at).toLocaleString(lang, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}

export function Inbox() {
  const store = useStore();
  const { t, lang } = useT();
  const snap = store.snap;
  const [digest, setDigest] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const items = snap?.inbox ?? [];
  if (!snap || store.overlay !== "inbox") return null;
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog inbox" role="dialog" aria-labelledby="inbox-title" onMouseDown={(event) => event.stopPropagation()}>
        <header>
          <div>
            <h2 id="inbox-title">{t("inboxTitle")}</h2>
            <p className="muted">{t("inboxLead", { n: snap.inboxUnread ?? items.filter((item) => !item.read).length })}</p>
          </div>
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label={t("close")}>
            <Icon icon={X} size={18} />
          </button>
        </header>
        <div className="inbox-toolbar" style={{ padding: "0 18px 10px" }}>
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
        </div>
        {digest ? <div className="inbox-digest">{digest}</div> : null}
        <div className="inbox-list">
          {items.length === 0 ? <p className="empty">{t("inboxEmpty")}</p> : null}
          {items.map((item) => (
            <button
              key={item.id}
              type="button"
              className={item.read ? "inbox-item" : "inbox-item unread"}
              onClick={() => void store.openInboxItem(item)}
            >
              <span className="mark" style={{ background: item.color, width: 36, height: 36, borderRadius: 10, overflow: "hidden", display: "grid", placeItems: "center" }}>
                <ServiceIcon slug={item.icon} catalogId={item.catalogId} letter={item.tileName} />
              </span>
              <span>
                <span className="who">{item.tileName}</span>
                {item.title ? <span className="body" style={{ display: "block" }}>{item.title}</span> : null}
                {item.body ? <span className="body" style={{ display: "block" }}>{item.body}</span> : null}
              </span>
              <span className="when">{when(item.at, lang)}</span>
            </button>
          ))}
        </div>
      </section>
    </div>
  );
}

export { Bell };
