import { useEffect, useState } from "react";
import { BRAND } from "../lib/brand.ts";
import { cx } from "../lib/cx.ts";
import { THEMES } from "../lib/themes.ts";
import { useStore, type SettingsTab } from "../state.tsx";
import type { Settings } from "../lib/types.ts";

const TABS: { id: SettingsTab; label: string }[] = [
  { id: "general", label: "General" },
  { id: "notifications", label: "Notifications" },
  { id: "appearance", label: "Appearance" },
  { id: "plan", label: "Your plan" },
  { id: "about", label: "About" },
];

export function SettingsDialog() {
  const store = useStore();
  const snap = store.snap;
  const [draft, setDraft] = useState<Settings | null>(snap?.settings ?? null);
  const [key, setKey] = useState("");
  useEffect(() => {
    if (snap) setDraft(snap.settings);
  }, [snap]);
  if (!snap || !draft || store.overlay !== "settings") return null;
  const daysLeft = Math.max(0, Math.ceil((snap.trialEndsAt - Date.now()) / 86_400_000));
  return (
    <div className="scrim" onMouseDown={store.closeOverlay}>
      <section className="dialog settings" role="dialog" aria-labelledby="settings-title" onMouseDown={(event) => event.stopPropagation()}>
        <aside>
          <h2 id="settings-title">Settings</h2>
          {TABS.map((tab) => (
            <button key={tab.id} type="button" className={cx(store.settingsTab === tab.id && "on")} onClick={() => store.openSettings(tab.id)}>
              {tab.label}
            </button>
          ))}
        </aside>
        <div className="settings-body">
          <button type="button" className="icon-x" onClick={store.closeOverlay} aria-label="Close">
            ×
          </button>
          {store.settingsTab === "general" ? (
            <>
              <h3>General</h3>
              <Toggle
                label="Launch when the computer starts"
                checked={draft.launchAtStartup}
                onChange={(value) => setDraft({ ...draft, launchAtStartup: value })}
              />
              <Toggle
                label="Keep running in the tray when the window closes"
                checked={draft.closeToTray}
                onChange={(value) => setDraft({ ...draft, closeToTray: value })}
              />
              <label className="field">
                Unload an app after this many minutes away (0 keeps them awake)
                <input
                  type="number"
                  min={0}
                  max={1440}
                  value={draft.sleepMinutes}
                  onChange={(event) => setDraft({ ...draft, sleepMinutes: Number(event.target.value) })}
                />
              </label>
              <label className="field">
                Restart a background app that passes this many megabytes
                <input
                  type="number"
                  min={256}
                  max={8192}
                  value={draft.memoryLimitMb}
                  onChange={(event) => setDraft({ ...draft, memoryLimitMb: Number(event.target.value) })}
                />
              </label>
              <p className="muted">
                Apps marked “keep awake” stay loaded so their badges can move. Everyone else falls asleep. A background tile past the
                memory line is closed and opened again; its login stays in its private folder.
              </p>
              <h3>Shortcuts</h3>
              <ul className="keys">
                <li>Ctrl+1 through Ctrl+9 switch tiles</li>
                <li>Ctrl+plus and Ctrl+minus zoom the active app</li>
                <li>Ctrl+0 resets zoom</li>
                <li>Ctrl+comma opens settings</li>
                <li>Drag a tile to reorder it. Right-click for mute, emoji, and sleep.</li>
              </ul>
              <button type="button" className="primary" onClick={() => void store.saveSettings(draft)}>
                Save
              </button>
            </>
          ) : null}
          {store.settingsTab === "notifications" ? (
            <>
              <h3>Notifications</h3>
              <p>Counts keep updating while notifications are quiet. Popups and the chime do not.</p>
              <div className="row">
                <button type="button" className="primary" onClick={() => void store.pause("toggle")}>
                  {store.paused ? "Resume everything" : "Pause everything"}
                </button>
                <button type="button" className="ghost" onClick={() => void store.pause("hour")}>
                  Pause for one hour
                </button>
              </div>
              <Toggle label="Play a short chime" checked={draft.notifySound} onChange={(value) => setDraft({ ...draft, notifySound: value })} />
              <h3>Quiet hours</h3>
              <Toggle label="Use quiet hours" checked={draft.quietEnabled} onChange={(value) => setDraft({ ...draft, quietEnabled: value })} />
              <div className="row">
                <label className="field">
                  From
                  <input type="time" value={draft.quietStart} onChange={(event) => setDraft({ ...draft, quietStart: event.target.value })} />
                </label>
                <label className="field">
                  Until
                  <input type="time" value={draft.quietEnd} onChange={(event) => setDraft({ ...draft, quietEnd: event.target.value })} />
                </label>
              </div>
              <Toggle
                label="Also stay quiet all weekend"
                checked={draft.quietWeekends}
                onChange={(value) => setDraft({ ...draft, quietWeekends: value })}
              />
              <h3>Apps that go quiet</h3>
              <ul className="checks">
                {snap.tiles.length === 0 ? <li className="muted">Add an app first.</li> : null}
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
                Save
              </button>
            </>
          ) : null}
          {store.settingsTab === "appearance" ? (
            <>
              <h3>Sidebar colour</h3>
              <p>Click the logo in the sidebar to cycle these. The websites themselves keep their own look.</p>
              <div className="theme-grid">
                {THEMES.map((theme) => {
                  const locked = snap.plan === "basic" && theme.id !== "classic";
                  return (
                    <button
                      key={theme.id}
                      type="button"
                      className={cx("theme-card", snap.theme === theme.id && "on")}
                      onClick={() => void store.chooseTheme(theme.id)}
                    >
                      <span className="theme-preview" style={{ background: theme.vars["--sb"], color: theme.vars["--sb-accent"] }}>
                        <i style={{ background: theme.swatch }} />
                        <i style={{ background: theme.vars["--sb-plate"] }} />
                        <i style={{ background: theme.vars["--sb-plate"] }} />
                      </span>
                      <strong>{theme.label}</strong>
                      <span>{theme.feel}</span>
                      {locked ? <em>Pro</em> : null}
                    </button>
                  );
                })}
              </div>
            </>
          ) : null}
          {store.settingsTab === "plan" ? (
            <>
              <h3>Your plan</h3>
              <p className="plan-now">
                {snap.plan === "pro" ? "Pro is on for this computer." : null}
                {snap.plan === "trial" ? `Trial · ${daysLeft} day${daysLeft === 1 ? "" : "s"} left. No account, no card.` : null}
                {snap.plan === "basic" ? "Basic · 2 apps, Classic theme." : null}
              </p>
              <div className="plans">
                <article>
                  <h4>Basic</h4>
                  <p>Free</p>
                  <ul>
                    <li>2 apps of your choice</li>
                    <li>Notifications and unread counts</li>
                    <li>Mute, pause, and quiet hours</li>
                    <li>Smart sleep</li>
                    <li>Classic theme</li>
                  </ul>
                </article>
                <article className="pro">
                  <h4>Pro</h4>
                  <p>Offline unlock</p>
                  <ul>
                    <li>Unlimited apps and accounts</li>
                    <li>All 6 colour themes</li>
                    <li>Everything in Basic</li>
                  </ul>
                </article>
              </div>
              <p className="note">
                Licensing here is a local stub. A key that starts with {BRAND.licensePrefix} unlocks Pro on this computer only. There is no
                payment and nothing leaves the machine.
              </p>
              {snap.license.pro ? (
                <button type="button" className="ghost" onClick={() => void store.deactivate()}>
                  Remove from this computer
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
                    aria-label="License key"
                    spellCheck={false}
                  />
                  <button type="submit" className="primary">
                    Activate
                  </button>
                </form>
              )}
              <div className="row subtle-row">
                {snap.plan !== "basic" ? (
                  <button type="button" className="texty" onClick={() => void store.endTrial()}>
                    Preview Basic limits
                  </button>
                ) : (
                  <button type="button" className="texty" onClick={() => void store.restoreTrial()}>
                    Restore the 30-day trial
                  </button>
                )}
              </div>
            </>
          ) : null}
          {store.settingsTab === "about" ? (
            <>
              <h3>{BRAND.name}</h3>
              <p>{BRAND.description}</p>
              <p>Version {BRAND.version}. No account. Tiles, settings, and each site’s cookies live in this computer’s app data.</p>
              <p>
                Built with Tauri 2 so Windows uses the system WebView2 and Mac uses WebKit. Each app tile uses that service’s own icon,
                saved in the app. A website you add keeps a copy of its favicon, or a letter if the site has none. {BRAND.name} is not
                affiliated with those services.
              </p>
              <p className="muted">Drag photos and files straight into a chat. The site receives the drop; {BRAND.name} does not upload it.</p>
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
