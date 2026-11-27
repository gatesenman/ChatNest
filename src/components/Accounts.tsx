import { useMemo, useState } from "react";
import { useStore } from "../state.tsx";
import { useT } from "../lib/i18n.ts";
import { ServiceIcon } from "./ServiceIcon.tsx";
import { Icon, ChevronLeft, KeyRound, LogOut, Plus, Shield, Trash2, X } from "./Icon.tsx";
import { findCatalog } from "../lib/catalog.ts";
import { cx } from "../lib/cx.ts";
import type { AuthAccount, ProtocolNote } from "../lib/types.ts";

const FILTERS = ["all", "cookie", "oauth2_pkce", "oidc", "saml-site"] as const;

function protocolOf(account: AuthAccount): string {
  return account.protocol || "cookie";
}

function matches(account: AuthAccount, filter: string): boolean {
  if (filter === "all") return true;
  const proto = protocolOf(account);
  if (filter === "oauth2_pkce") return proto === "oauth2_pkce" || proto === "oidc";
  return proto === filter;
}

export function Accounts() {
  const store = useStore();
  const { t, lang } = useT();
  const snap = store.snap;
  const accounts = snap?.accounts ?? [];
  const notes = snap?.protocolNotes ?? [];
  const tiles = snap?.tiles ?? [];
  const [filter, setFilter] = useState<string>("all");
  const [selected, setSelected] = useState<string | null>(accounts[0]?.id ?? null);
  const [provider, setProvider] = useState("google");
  const [clientId, setClientId] = useState("");
  const [busy, setBusy] = useState("");
  const [notice, setNotice] = useState("");
  const [level, setLevel] = useState<1 | 2 | 3>(accounts.length ? 2 : 1);

  const rows = useMemo(() => accounts.filter((account) => matches(account, filter)), [accounts, filter]);
  const current = rows.find((account) => account.id === selected) ?? rows[0] ?? null;
  const providers = [
    { id: "google", label: "Google" },
    { id: "microsoft", label: "Microsoft" },
    { id: "github", label: "GitHub" },
    { id: "slack", label: "Slack" },
  ];

  const startOAuth = async () => {
    setBusy("oauth");
    setNotice("");
    try {
      const started = await store.startOAuth(provider, clientId.trim() || null);
      setNotice(t("accountsOauthOpened"));
      if (started.authorizeUrl) await store.openExternal(started.authorizeUrl);
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy("");
    }
  };

  const onSignOut = async (account: AuthAccount) => {
    setBusy("out");
    try {
      await store.signOutAccount(account.id);
    } finally {
      setBusy("");
    }
  };

  const onRevoke = async (account: AuthAccount) => {
    setBusy("revoke");
    try {
      await store.revokeAccount(account.id);
    } finally {
      setBusy("");
    }
  };

  const onRemove = async (account: AuthAccount) => {
    setBusy("remove");
    try {
      await store.removeAccount(account.id);
      setSelected(null);
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy("");
    }
  };

  const onAddAnother = async (account: AuthAccount) => {
    const entry = findCatalog(account.catalogId);
    if (!entry) {
      setNotice(t("accountsAddAnotherMissing"));
      return;
    }
    setBusy("add");
    try {
      await store.addFromCatalog(entry.id);
    } finally {
      setBusy("");
    }
  };

  const onOpen = (account: AuthAccount) => {
    if (account.tileId) void store.focusTile(account.tileId);
    store.closeOverlay();
  };

  return (
    <section className="accounts-page messages-page" data-accounts="1" data-accounts-empty={accounts.length === 0 ? "1" : "0"}>
      <header className="messages-head">
        <div>
          <h1 id="accounts-title">{t("accountsTitle")}</h1>
          <p className="muted">{t("accountsLead")}</p>
          <div className="protocol-legend" data-protocol-legend="1">
            {notes.map((note) => {
              const zh = lang.startsWith("zh");
              return (
                <span key={note.id} className="protocol-legend-item" data-protocol={note.id} data-available={note.available ? "true" : "false"}>
                  <strong>{zh ? note.titleZh : note.titleEn}</strong>
                  <span className={cx("protocol-flag", note.available && "on")}>{note.available ? (zh ? "已接入" : "Hooked") : zh ? "未作为本程序协议接入" : "Not a ChatNest protocol"}</span>
                </span>
              );
            })}
          </div>
        </div>
        <div className="row-actions">
          <button type="button" className="ghost" data-accounts-close="1" onClick={store.closeOverlay} aria-label={t("close")}>
            <Icon icon={X} />
          </button>
        </div>
      </header>
      <div className="messages-cols" data-level={level}>
        <nav className="messages-col" data-col="1" aria-label={t("accountsColProtocol")}>
          <h2>{t("accountsColProtocol")}</h2>
          {FILTERS.map((id) => (
            <button
              key={id}
              type="button"
              className={cx("messages-row", filter === id && "on")}
              data-account-filter={id}
              onClick={() => {
                setFilter(id);
                setLevel(2);
              }}
            >
              <span className="who">{t(`accountsFilter.${id}`)}</span>
              <span className="chip-n">{id === "all" ? accounts.length : accounts.filter((account) => matches(account, id)).length}</span>
            </button>
          ))}
        </nav>
        <nav className="messages-col" data-col="2" aria-label={t("accountsColAccount")}>
          <button type="button" className="messages-back" onClick={() => setLevel(1)}>
            <Icon icon={ChevronLeft} size={16} /> {t("accountsColProtocol")}
          </button>
          <h2>{t("accountsColAccount")}</h2>
          {rows.length === 0 ? <p className="empty" data-accounts-empty-list="1">{t("accountsEmpty")}</p> : null}
          {rows.map((account) => (
            <button
              key={account.id}
              type="button"
              className={cx("messages-row account", current?.id === account.id && "on")}
              data-account-id={account.id}
              data-account-protocol={protocolOf(account)}
              data-account-status={account.status}
              onClick={() => {
                setSelected(account.id);
                setLevel(3);
              }}
            >
              <span className="mark">
                {account.avatar ? <img src={account.avatar} alt="" /> : <ServiceIcon slug={account.catalogId || account.platform} catalogId={account.catalogId} letter={account.name || account.platform} host="" />}
              </span>
              <span className="who">{account.email || account.name || account.platform}</span>
            </button>
          ))}
        </nav>
        <div className="messages-col accounts-detail" data-col="3">
          <button type="button" className="messages-back" onClick={() => setLevel(2)}>
            <Icon icon={ChevronLeft} size={16} /> {t("accountsColAccount")}
          </button>
          <h2>{t("accountsColDetail")}</h2>
          {current ? (
            <div className="account-card" data-account-detail={current.id}>
              <p className="account-name">{current.name || current.email || current.platform}</p>
              {current.email ? <p className="muted">{current.email}</p> : null}
              <p className="muted" data-account-protocol-label={protocolOf(current)}>
                {t("accountsPlatform")}: {current.platform} · {t(`accountsProtocol.${protocolOf(current)}`)} · {t(`accountsStatus.${current.status}`)}
                {current.hasToken ? ` · ${t("accountsHasToken")}` : ""}
              </p>
              <div className="row-actions">
                {current.tileId && tiles.some((tile) => tile.id === current.tileId) ? (
                  <button type="button" className="ghost" onClick={() => onOpen(current)}>{t("accountsOpen")}</button>
                ) : null}
                {current.catalogId ? (
                  <button type="button" className="ghost" data-account-add-another="1" onClick={() => void onAddAnother(current)}>
                    <Icon icon={Plus} size={16} /> {t("accountsAddAnother")}
                  </button>
                ) : null}
                <button type="button" className="ghost" data-account-sign-out="1" disabled={busy !== ""} onClick={() => void onSignOut(current)}>
                  <Icon icon={LogOut} size={16} /> {t("accountsSignOut")}
                </button>
                {current.hasToken ? (
                  <button type="button" className="ghost" data-account-revoke="1" disabled={busy !== ""} onClick={() => void onRevoke(current)}>
                    <Icon icon={KeyRound} size={16} /> {t("accountsRevoke")}
                  </button>
                ) : null}
                {!current.id.startsWith("tile-") ? (
                  <button type="button" className="ghost" data-account-remove="1" disabled={busy !== ""} onClick={() => void onRemove(current)}>
                    <Icon icon={Trash2} size={16} /> {t("accountsRemove")}
                  </button>
                ) : null}
              </div>
            </div>
          ) : (
            <p className="empty">{t("accountsPick")}</p>
          )}
          <div className="account-oauth" data-account-oauth="1">
            <h3>
              <Icon icon={KeyRound} size={16} /> {t("accountsOauthTitle")}
            </h3>
            <p className="muted">{t("accountsOauthLead")}</p>
            <label>
              {t("accountsOauthProvider")}
              <select value={provider} onChange={(event) => setProvider(event.target.value)} data-oauth-provider="1">
                {providers.map((item) => (
                  <option key={item.id} value={item.id}>{item.label}</option>
                ))}
              </select>
            </label>
            <label>
              {t("accountsOauthClient")}
              <input value={clientId} onChange={(event) => setClientId(event.target.value)} data-oauth-client="1" autoComplete="off" />
            </label>
            <button type="button" className="primary" data-oauth-start="1" disabled={busy !== ""} onClick={() => void startOAuth()}>
              {t("accountsOauthStart")}
            </button>
            {notice ? <p className="muted" data-oauth-notice="1">{notice}</p> : null}
          </div>
          <div className="account-notes" data-protocol-notes="1">
            <h3>
              <Icon icon={Shield} size={16} /> {t("accountsProtocols")}
            </h3>
            {notes.map((note) => (
              <ProtocolBlock key={note.id} note={note} lang={lang} />
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}

function ProtocolBlock({ note, lang }: { note: ProtocolNote; lang: string }) {
  const zh = lang.startsWith("zh");
  return (
    <article className="protocol-note" data-protocol={note.id} data-available={note.available ? "true" : "false"}>
      <p>
        <Icon icon={Shield} size={16} />{" "}
        <strong>{zh ? note.titleZh : note.titleEn}</strong>
        <span className={cx("protocol-flag", note.available && "on")}>{note.available ? (zh ? "已接入" : "Hooked") : zh ? "未作为本程序协议接入" : "Not a ChatNest protocol"}</span>
      </p>
      <p className="muted">{zh ? note.detailZh : note.detailEn}</p>
    </article>
  );
}
