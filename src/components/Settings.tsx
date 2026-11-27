import { useEffect, useState } from "react";
import { BRAND } from "../lib/brand.ts";
import { cx } from "../lib/cx.ts";
import { useT, type Lang } from "../lib/i18n.ts";
import { THEMES } from "../lib/themes.ts";
import { useStore, type SettingsTab } from "../state.tsx";
import type { Settings } from "../lib/types.ts";
import { Icon, X } from "./Icon.tsx";

const TABS: { id: SettingsTab; label: string }[] = [
  { id: "general", label: "tabGeneral" },
  { id: "notifications", label: "tabNotifications" },
  { id: "ai", label: "tabAi" },
  { id: "appearance", label: "tabAppearance" },
  { id: "plan", label: "tabPlan" },
  { id: "about", label: "tabAbout" },
];

export function SettingsDialog() {
  const store = useStore();
  const { t, lang, setLang } = useT();
  const snap = store.snap;
  const [draft, setDraft] = useState<Settings | null>(snap?.settings ?? null);
  const [key, setKey] = useState("");
  const [aiKey, setAiKey] = useState("");
  useEffect(() => {
    if (snap) setDraft(snap.settings);
  }, [snap]);
  if (!snap || !draft || store.overlay !== "settings") return null;
  const daysLeft = Math.max(0, Math.ceil((snap.trialEndsAt - Date.now()) / 86_400_000));
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog settings" role="dialog" aria-labelledby="settings-title" onMouseDown={(event) => event.stopPropagation()}>
        <aside>
          <h2 id="settings-title">{t("settings")}</h2>
          {TABS.map((tab) => (
            <button key={tab.id} type="button" data-settings-tab={tab.id} className={cx(store.settingsTab === tab.id && "on")} onClick={() => store.openSettings(tab.id)}>
              {t(tab.label)}
            </button>
          ))}
        </aside>
        <div className="settings-body">
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label={t("close")}>
            <Icon icon={X} size={18} />
          </button>
          {store.settingsTab === "general" ? (
            <>
              <h3>{t("general")}</h3>
              <Toggle
                label={t("launch")}
                checked={draft.launchAtStartup}
                onChange={(value) => setDraft({ ...draft, launchAtStartup: value })}
              />
              <Toggle
                label={t("tray")}
                checked={draft.closeToTray}
                onChange={(value) => setDraft({ ...draft, closeToTray: value })}
              />
              <Toggle label={t("fitWidth")} checked={draft.fitWidth ?? true} onChange={(value) => setDraft({ ...draft, fitWidth: value })} />
              <label className="field">
                {t("sleepMinutes")}
                <input
                  type="number"
                  min={0}
                  max={1440}
                  value={draft.sleepMinutes}
                  onChange={(event) => setDraft({ ...draft, sleepMinutes: Number(event.target.value) })}
                />
              </label>
              <label className="field">
                {t("memoryLimit")}
                <input
                  type="number"
                  min={256}
                  max={8192}
                  value={draft.memoryLimitMb}
                  onChange={(event) => setDraft({ ...draft, memoryLimitMb: Number(event.target.value) })}
                />
              </label>
              <p className="muted">
                {t("sleepExplain")}
              </p>
              <h3>{t("shortcuts")}</h3>
              <ul className="keys">
                <li>{t("key19")}</li>
                <li>{t("keyZoom")}</li>
                <li>{t("keyZero")}</li>
                <li>{t("keyComma")}</li>
                <li>{t("keyDrag")}</li>
              </ul>
              <button type="button" className="primary" onClick={() => void store.saveSettings(draft)}>
                {t("save")}
              </button>
            </>
          ) : null}
          {store.settingsTab === "notifications" ? (
            <>
              <h3>{t("tabNotifications")}</h3>
              <p>{t("notifLead")}</p>
              <div className="row">
                <button type="button" className="primary" onClick={() => void store.pause("toggle")}>
                  {store.paused ? t("resumeEverything") : t("pauseEverything")}
                </button>
                <button type="button" className="ghost" onClick={() => void store.pause("hour")}>
                  {t("pauseHour")}
                </button>
              </div>
              <Toggle label={t("chime")} checked={draft.notifySound} onChange={(value) => setDraft({ ...draft, notifySound: value })} />
              <h3>{t("quietHours")}</h3>
              <Toggle label={t("useQuiet")} checked={draft.quietEnabled} onChange={(value) => setDraft({ ...draft, quietEnabled: value })} />
              <div className="row">
                <label className="field">
                  {t("from")}
                  <input type="time" value={draft.quietStart} onChange={(event) => setDraft({ ...draft, quietStart: event.target.value })} />
                </label>
                <label className="field">
                  {t("until")}
                  <input type="time" value={draft.quietEnd} onChange={(event) => setDraft({ ...draft, quietEnd: event.target.value })} />
                </label>
              </div>
              <Toggle
                label={t("weekends")}
                checked={draft.quietWeekends}
                onChange={(value) => setDraft({ ...draft, quietWeekends: value })}
              />
              <h3>{t("quietApps")}</h3>
              <ul className="checks">
                {snap.tiles.length === 0 ? <li className="muted">{t("addFirst")}</li> : null}
                {snap.tiles.map((tile) => (
                  <li key={tile.id}>
                    <label>
                      <input
                        type="checkbox"
                        checked={tile.quiet}
                        onChange={(event) => void store.patchTile(tile.id, { quiet: event.target.checked })}
                      />
                      {tile.emoji ? `${tile.emoji} ` : ""}
                      {tile.name}
                    </label>
                  </li>
                ))}
              </ul>
              <button type="button" className="primary" onClick={() => void store.saveSettings(draft)}>
                {t("save")}
              </button>
            </>
          ) : null}
          {store.settingsTab === "ai" ? (
            <>
              <h3>{t("tabAi")}</h3>
              <p className="muted">{t("aiLead")}</p>
              <Toggle
                label={t("aiEnabled")}
                checked={!!draft.aiEnabled}
                onChange={(value) => setDraft({ ...draft, aiEnabled: value })}
              />
              <label className="field">
                {t("aiBaseUrl")}
                <input
                  value={draft.aiBaseUrl ?? ""}
                  placeholder="https://api.deepseek.com/v1"
                  onChange={(event) => setDraft({ ...draft, aiBaseUrl: event.target.value })}
                />
              </label>
              <label className="field">
                {t("aiModel")}
                <input
                  value={draft.aiModel ?? "deepseek-chat"}
                  placeholder="deepseek-chat"
                  onChange={(event) => setDraft({ ...draft, aiModel: event.target.value })}
                />
              </label>
              <label className="field">
                {t("aiKey")}
                <input
                  type="password"
                  value={aiKey}
                  placeholder={snap.aiHasKey ? t("aiKeySet") : t("aiKeyPlaceholder")}
                  onChange={(event) => setAiKey(event.target.value)}
                  autoComplete="off"
                />
              </label>
              <p className="muted">{t("aiPrivacy")}</p>
              <div className="row">
                <button
                  type="button"
                  className="primary"
                  onClick={() => {
                    void store.saveSettings({ ...draft, aiEnabled: draft.aiEnabled, aiBaseUrl: draft.aiBaseUrl, aiModel: draft.aiModel });
                    if (aiKey.trim()) void store.setAiKey(aiKey).then(() => setAiKey(""));
                  }}
                >
                  {t("save")}
                </button>
              </div>
            </>
          ) : null}
          {store.settingsTab === "appearance" ? (
            <>
              <h3>{t("language")}</h3>
              <p>{t("languageLead")}</p>
              <div className="row">
                {(["en", "zh-CN"] as Lang[]).map((item) => (
                  <button key={item} type="button" className={cx("ghost", lang === item && "primary")} onClick={() => setLang(item)}>
                    {item === "en" ? "English" : "简体中文"}
                  </button>
                ))}
              </div>
              <h3>{t("sidebarColor")}</h3>
              <p>{t("themeLead")}</p>
              <div className="theme-grid">
                {THEMES.map((theme) => {
                  const locked = snap.plan === "basic" && theme.id !== "classic";
                  return (
                    <button
                      key={theme.id}
                      type="button"
                      data-theme-id={theme.id}
                      className={cx("theme-card", snap.theme === theme.id && "on")}
                      onClick={() => void store.chooseTheme(theme.id)}
                    >
                      <span className="theme-preview" style={{ background: theme.vars["--sb"], color: theme.vars["--sb-accent"] }}>
                        <i style={{ background: theme.swatch }} />
                        <i style={{ background: theme.vars["--sb-plate"] }} />
                        <i style={{ background: theme.vars["--sb-plate"] }} />
                      </span>
                      <strong>{t(`theme.${theme.id}`)}</strong>
                      <span>{t(`feel.${theme.id}`)}</span>
                      {locked ? <em>{t("pro")}</em> : null}
                    </button>
                  );
                })}
              </div>
            </>
          ) : null}
          {store.settingsTab === "plan" ? (
            <>
              <h3>{t("yourPlan")}</h3>
              <p className="plan-now">
                {snap.plan === "pro" ? t("planPro") : null}
                {snap.plan === "trial" ? t("planTrial", { days: daysLeft === 1 ? t("day") : t("days", { n: daysLeft }) }) : null}
                {snap.plan === "basic" ? t("planBasic") : null}
              </p>
              <div className="plans">
                <article>
                  <h4>{t("basic")}</h4>
                  <p>{t("free")}</p>
                  <ul>
                    <li>{t("b1")}</li>
                    <li>{t("b2")}</li>
                    <li>{t("b3")}</li>
                    <li>{t("b4")}</li>
                    <li>{t("b5")}</li>
                  </ul>
                </article>
                <article className="pro">
                  <h4>{t("pro")}</h4>
                  <p>{t("offline")}</p>
                  <ul>
                    <li>{t("p1")}</li>
                    <li>{t("p2")}</li>
                    <li>{t("p3")}</li>
                  </ul>
                </article>
              </div>
              <p className="note">
                {t("licenseNote", { prefix: BRAND.licensePrefix })}
              </p>
              {snap.license.pro ? (
                <button type="button" className="ghost" onClick={() => void store.deactivate()}>
                  {t("removeLicense")}
                </button>
              ) : (
                <form
                  className="license"
                  onSubmit={(event) => {
                    event.preventDefault();
                    void store.activate(key);
                  }}
                >
                  <input
                    value={key}
                    onChange={(event) => setKey(event.target.value)}
                    placeholder={`${BRAND.licensePrefix}-LOCAL`}
                    aria-label={t("licenseKey")}
                    spellCheck={false}
                  />
                  <button type="submit" className="primary">
                    {t("activate")}
                  </button>
                </form>
              )}
              <div className="row subtle-row">
                {snap.plan !== "basic" ? (
                  <button type="button" className="texty" onClick={() => void store.endTrial()}>
                    {t("previewBasic")}
                  </button>
                ) : (
                  <button type="button" className="texty" onClick={() => void store.restoreTrial()}>
                    {t("restoreTrial")}
                  </button>
                )}
              </div>
            </>
          ) : null}
          {store.settingsTab === "about" ? (
            <>
              <h3>{BRAND.name}</h3>
              <p>{t("aboutTagline")}</p>
              <p>{t("aboutVersion", { version: BRAND.version })}</p>
              <p>{t("aboutIcons", { brand: BRAND.name })}</p>
              <p className="muted">{t("aboutDrop", { brand: BRAND.name })}</p>
            </>
          ) : null}
        </div>
      </section>
    </div>
  );
}

function Toggle({ label, checked, onChange }: { label: string; checked: boolean; onChange: (value: boolean) => void }) {
  return (
    <label className="toggle">
      <input type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
      <span>{label}</span>
    </label>
  );
}
