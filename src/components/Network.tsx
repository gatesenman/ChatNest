import { useEffect, useState } from "react";
import { useT } from "../lib/i18n.ts";
import type { ProxyInput, ProxyMode, ProxyTest } from "../lib/types.ts";
import { useStore } from "../state.tsx";
import { Icon, X } from "./Icon.tsx";

const MODES: ProxyMode[] = ["system", "direct", "http", "https", "socks5"];

/** Per-tile route: system proxy, direct, or its own HTTP/HTTPS/SOCKS5 proxy (a "static IP"). */
export function NetworkDialog() {
  const store = useStore();
  const { t } = useT();
  const tile = store.snap && store.networkId ? store.snap.tiles.find((item) => item.id === store.networkId) : undefined;
  const [mode, setMode] = useState<ProxyMode>("system");
  const [host, setHost] = useState("");
  const [port, setPort] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [clearPassword, setClearPassword] = useState(false);
  const [testing, setTesting] = useState(false);
  const [saving, setSaving] = useState(false);
  const [result, setResult] = useState<ProxyTest | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    const proxy = tile?.proxy;
    setMode(proxy?.mode ?? "system");
    setHost(proxy?.host ?? "");
    setPort(proxy?.port ? String(proxy.port) : "");
    setUsername(proxy?.username ?? "");
    setPassword("");
    setClearPassword(false);
    setResult(null);
    setProblem(null);
  }, [tile?.id]);

  if (!store.snap || store.overlay !== "network" || !tile) return null;
  const custom = mode === "http" || mode === "https" || mode === "socks5";
  const stored = Boolean(tile.proxy?.hasPassword);

  const input = (): ProxyInput | null => {
    let cleanHost = host.trim();
    let cleanPort = Number(port.trim());
    // Accept "host:port" pasted into the host box.
    const pasted = cleanHost.replace(/^[a-z0-9]+:\/\//i, "").match(/^([^:/\s]+):(\d{1,5})\/?$/);
    if (pasted) {
      cleanHost = pasted[1];
      if (!port.trim()) cleanPort = Number(pasted[2]);
    }
    if (custom) {
      if (!cleanHost) {
        setProblem(t("proxyNeedHost"));
        return null;
      }
      if (!Number.isInteger(cleanPort) || cleanPort < 1 || cleanPort > 65535) {
        setProblem(t("proxyNeedPort"));
        return null;
      }
    }
    setProblem(null);
    return {
      mode,
      host: custom ? cleanHost : "",
      port: custom ? cleanPort : 0,
      username: custom ? username.trim() : "",
      password: !custom || clearPassword ? "" : password ? password : null,
    };
  };

  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog narrow network" role="dialog" aria-labelledby="network-title" onMouseDown={(event) => event.stopPropagation()}>
        <header>
          <div>
            <h2 id="network-title">{t("networkTitle", { name: tile.name })}</h2>
            <p>{t("networkLead")}</p>
          </div>
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label={t("close")}>
            <Icon icon={X} size={18} />
          </button>
        </header>
        <div className="mode-list" role="radiogroup" aria-label={t("networkTitle", { name: tile.name })}>
          {MODES.map((item) => (
            <label key={item} className={mode === item ? "mode on" : "mode"}>
              <input type="radio" name="proxy-mode" value={item} checked={mode === item} onChange={() => { setMode(item); setResult(null); }} />
              <span>
                <strong>{t(`proxyMode.${item}`)}</strong>
                <small>{t(`proxyModeHint.${item}`)}</small>
              </span>
            </label>
          ))}
        </div>
        {custom ? (
          <div className="proxy-fields">
            <label className="grow">
              {t("proxyHost")}
              <input value={host} onChange={(event) => setHost(event.target.value)} placeholder="203.0.113.10" spellCheck={false} autoComplete="off" />
            </label>
            <label className="port">
              {t("proxyPort")}
              <input value={port} onChange={(event) => setPort(event.target.value.replace(/[^0-9]/g, ""))} placeholder={mode === "socks5" ? "1080" : "8080"} inputMode="numeric" />
            </label>
            <label className="grow">
              {t("proxyUser")}
              <input value={username} onChange={(event) => setUsername(event.target.value)} placeholder={t("optional")} autoComplete="off" spellCheck={false} />
            </label>
            <label className="grow">
              {t("proxyPass")}
              <input
                type="password"
                value={password}
                onChange={(event) => { setPassword(event.target.value); setClearPassword(false); }}
                placeholder={stored ? t("proxyPassStored") : t("optional")}
                autoComplete="new-password"
                disabled={clearPassword}
              />
            </label>
            {stored ? (
              <label className="check">
                <input type="checkbox" checked={clearPassword} onChange={(event) => setClearPassword(event.target.checked)} />
                {t("proxyClearPass")}
              </label>
            ) : null}
          </div>
        ) : null}
        {problem ? <p className="proxy-result bad">{problem}</p> : null}
        {result ? (
          <p className={result.ok ? "proxy-result ok" : "proxy-result bad"} data-proxy-result={result.ok ? "ok" : "fail"}>
            {result.ok
              ? t("proxyExit", { ip: result.ip ?? "?", country: result.country ? ` · ${result.country}` : "", ms: result.ms })
              : t("proxyFailed", { error: result.error ?? "" })}
          </p>
        ) : null}
        <p className="muted tiny">{t("networkNote")}</p>
        <div className="row">
          <button
            type="button"
            className="ghost"
            disabled={testing}
            onClick={async () => {
              const proxy = input();
              if (!proxy) return;
              setTesting(true);
              setResult(null);
              try {
                setResult(await store.testProxy(tile.id, proxy));
              } catch (caught) {
                setResult({ ok: false, ip: null, country: null, ms: 0, error: String(caught) });
              } finally {
                setTesting(false);
              }
            }}
          >
            {testing ? t("proxyTesting") : t("proxyTest")}
          </button>
          <button
            type="button"
            className="primary"
            disabled={saving}
            onClick={async () => {
              const proxy = input();
              if (!proxy) return;
              setSaving(true);
              await store.saveProxy(tile.id, proxy);
              setSaving(false);
            }}
          >
            {saving ? t("proxySaving") : t("proxySave")}
          </button>
        </div>
      </section>
    </div>
  );
}
