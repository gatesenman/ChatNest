import { createContext, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { backend } from "./lib/backend.ts";
import { syncToastIcons } from "./lib/toast-icon.ts";
import { useT } from "./lib/i18n.ts";
import { displayHint, findCatalog } from "./lib/catalog.ts";
import { isPaused, leastRecentlyUsedEnabled, nextTheme, quietScheduleActive } from "./lib/logic.ts";
import type { AddTileInput, ProxyInput, ProxyTest, Settings, Snapshot, Tile, TilePatch } from "./lib/types.ts";

export type SettingsTab = "general" | "notifications" | "appearance" | "ai" | "plan" | "about";
export type OverlayName = "catalog" | "settings" | "swap" | "network" | "inbox" | "messages" | "accounts";

type MenuState = { tileId: string; x: number; y: number };

type Store = {
  ready: boolean;
  error: string | null;
  snap: Snapshot | null;
  notice: string | null;
  overlay: OverlayName | null;
  settingsTab: SettingsTab;
  menu: MenuState | null;
  swapId: string | null;
  networkId: string | null;
  openNetwork: (tileId: string) => void;
  saveProxy: (tileId: string, proxy: ProxyInput) => Promise<boolean>;
  testProxy: (tileId: string, proxy: ProxyInput) => Promise<ProxyTest>;
  paused: boolean;
  quietNow: boolean;
  openCatalog: () => void;
  openSettings: (tab?: SettingsTab) => void;
  openInbox: () => void;
  openAccounts: () => void;
  openInboxItem: (item: import("./lib/types.ts").InboxItem) => void;
  inboxMark: (id: string | null, read: boolean) => Promise<void>;
  inboxClear: () => Promise<void>;
  publishApp: (entry: { id?: string; catalogId?: string; name: string; url: string; color: string; icon: string }) => Promise<void>;
  assistant: boolean;
  setAssistant: (open: boolean) => Promise<void>;
  retryTile: (id: string, mode?: string) => Promise<void>;
  assistantRun: (task: string, tileId?: string | null, context?: string | null) => Promise<string>;
  pageText: (id: string) => Promise<string>;
  pageInsert: (id: string, text: string) => Promise<void>;
  setAiKey: (key: string) => Promise<void>;
  flash: (message: string) => void;
  closeOverlay: () => void;
  startOAuth: (platform: string, clientId?: string | null) => Promise<import("./lib/types.ts").OAuthStart>;
  refreshAccount: (id: string) => Promise<void>;
  revokeAccount: (id: string) => Promise<void>;
  signOutAccount: (id: string) => Promise<void>;
  removeAccount: (id: string) => Promise<void>;
  openExternal: (url: string) => Promise<void>;
  openMenu: (tileId: string, x: number, y: number) => void;
  closeMenu: () => void;
  focusTile: (id: string) => Promise<void>;
  addFromCatalog: (id: string) => Promise<void>;
  addCustom: (input: AddTileInput) => Promise<void>;
  removeTile: (id: string) => Promise<void>;
  reorder: (ids: string[]) => Promise<void>;
  patchTile: (id: string, patch: TilePatch) => Promise<void>;
  confirmSwap: (disableId: string) => Promise<void>;
  cycleTheme: () => Promise<void>;
  chooseTheme: (theme: string) => Promise<void>;
  saveSettings: (settings: Settings) => Promise<void>;
  pause: (mode: "toggle" | "hour" | "off") => Promise<void>;
  activate: (key: string) => Promise<void>;
  deactivate: () => Promise<void>;
  endTrial: () => Promise<void>;
  restoreTrial: () => Promise<void>;
  reloadTile: (id: string) => Promise<void>;
  restartTile: (id: string) => Promise<void>;
  popOut: (id: string) => Promise<void>;
  dock: (id: string) => Promise<void>;
  tileById: (id: string) => Tile | undefined;
};

const StoreContext = createContext<Store | null>(null);

function chime() {
  const audio = new AudioContext();
  const oscillator = audio.createOscillator();
  const gain = audio.createGain();
  oscillator.type = "sine";
  oscillator.frequency.value = 880;
  gain.gain.setValueAtTime(0.0001, audio.currentTime);
  gain.gain.exponentialRampToValueAtTime(0.05, audio.currentTime + 0.02);
  gain.gain.exponentialRampToValueAtTime(0.0001, audio.currentTime + 0.18);
  oscillator.connect(gain);
  gain.connect(audio.destination);
  oscillator.start();
  oscillator.stop(audio.currentTime + 0.2);
  oscillator.onended = () => void audio.close();
}

export function StoreProvider({ children }: { children: ReactNode }) {
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [overlay, setOverlay] = useState<OverlayName | null>(null);
  const [assistant, setAssistantOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>("general");
  const [menu, setMenu] = useState<MenuState | null>(null);
  const [swapId, setSwapId] = useState<string | null>(null);
  const [networkId, setNetworkId] = useState<string | null>(null);
  const [clock, setClock] = useState(() => Date.now());
  const { lang, t } = useT();
  const shotApplied = useRef(false);
  const snapRef = useRef<Snapshot | null>(null);
  snapRef.current = snap;

  useEffect(() => {
    if (snap?.desktop) syncToastIcons(snap.tiles);
  }, [snap]);

  useEffect(() => {
    const timer = window.setInterval(() => setClock(Date.now()), 30_000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    let unlisten: Array<() => void> = [];
    let cancelled = false;
    (async () => {
      try {
        const initial = await backend.getState();
        if (cancelled) return;
        setSnap(initial);
        if (initial.desktop) {
          const fresh = await backend.syncTiles();
          if (!cancelled) setSnap(fresh);
          const pairs: Array<[string, (payload: unknown) => void]> = [
            ["state", (payload) => setSnap(payload as Snapshot)],
            ["notice", (payload) => setNotice(String(payload))],
            ["open-settings", () => setOverlay("settings")],
            [
              "chime",
              () => {
                if (snapRef.current?.settings.notifySound) chime();
              },
            ],
          ];
          unlisten = await Promise.all(pairs.map(async ([event, callback]) => backend.on(event, callback)));
        }
      } catch (caught) {
        if (!cancelled) setError(caught instanceof Error ? caught.message : String(caught));
      } finally {
        if (!cancelled) setReady(true);
      }
    })();
    return () => {
      cancelled = true;
      unlisten.forEach((stop) => stop());
    };
  }, []);

  useEffect(() => {
    if (!snap || shotApplied.current) return;
    shotApplied.current = true;
    const params = new URLSearchParams(window.location.search);
    const shot = snap.shot || params.get("shot");
    if (shot === "catalog") setOverlay("catalog");
    if (shot === "settings") setOverlay("settings");
    if (shot === "plan" || shot === "basic") {
      setSettingsTab("plan");
      setOverlay("settings");
    }
  }, [snap]);

  useEffect(() => {
    if (!snap?.desktop) return;
    void backend.setOverlay(overlay !== null || menu !== null || swapId !== null);
  }, [overlay, menu, swapId, snap?.desktop]);

  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(() => setNotice(null), 4200);
    return () => window.clearTimeout(timer);
  }, [notice]);

  const store = useMemo<Store | null>(() => {
    if (!snap) return null;
    const paused = isPaused(snap.settings, clock);
    const quietNow = quietScheduleActive(snap.settings, new Date(clock));
    const fail = (caught: unknown) => {
      const message = caught instanceof Error ? caught.message : String(caught);
      if (message.toLowerCase().includes("limit")) return;
      if (message.toLowerCase().includes("theme")) {
        setNotice(t("proTheme"));
        setSettingsTab("plan");
        setOverlay("settings");
        return;
      }
      setNotice(message);
    };
    const apply = (next: Snapshot) => setSnap(next);
    return {
      ready,
      error,
      snap,
      notice,
      overlay,
      settingsTab,
      menu,
      swapId,
      networkId,
      openNetwork: (tileId) => {
        setMenu(null);
        setNetworkId(tileId);
        setOverlay("network");
      },
      saveProxy: async (tileId, proxy) => {
        try {
          apply(await backend.setTileProxy(tileId, proxy));
          setOverlay(null);
          setNetworkId(null);
          setNotice(t("proxySaved"));
          return true;
        } catch (caught) {
          fail(caught);
          return false;
        }
      },
      testProxy: (tileId, proxy) => backend.testProxy(tileId, proxy),
      paused,
      quietNow,
      tileById: (id) => snap.tiles.find((tile) => tile.id === id),
      openCatalog: () => {
        setMenu(null);
        setOverlay("catalog");
      },
      assistant,
      flash: (message: string) => setNotice(message),
      openAccounts: () => {
        setMenu(null);
        setOverlay("accounts");
      },
      openInbox: () => {
        setMenu(null);
        setOverlay("messages");
      },
      openInboxItem: (item) => {
        void (async () => {
          try {
            apply(await backend.inboxOpen(item.id));
          } catch {
            apply(await backend.inboxMark(item.id, true));
            apply(await backend.focusTile(item.tileId));
          }
        })();
        setOverlay(null);
      },
      inboxMark: async (id, read) => {
        apply(await backend.inboxMark(id, read));
      },
      inboxClear: async () => {
        apply(await backend.inboxClear());
      },
      publishApp: async (entry) => {
        const catalogId = entry.catalogId || entry.id || "";
        let png: string | null = null;
        try {
          const img = document.querySelector(`[data-catalog-id="${catalogId}"] img.brand-icon, [data-tile-id] img`) as HTMLImageElement | null;
          if (img && img.naturalWidth > 0) {
            const canvas = document.createElement("canvas");
            canvas.width = 256;
            canvas.height = 256;
            const ctx = canvas.getContext("2d");
            if (ctx) {
              ctx.drawImage(img, 0, 0, 256, 256);
              png = canvas.toDataURL("image/png");
            }
          }
        } catch {
          png = null;
        }
        try {
          const result = await backend.publishApp(
            { catalogId, name: entry.name, url: entry.url, color: entry.color, icon: entry.icon },
            png,
          );
          if (result.ok) setNotice(t("publishedTo", { path: result.shortcut || result.folder }));
          else setNotice(t("publishFailed", { error: result.error || "" }));
        } catch (caught) {
          fail(caught);
        }
      },
      setAssistant: async (open) => {
        setAssistantOpen(open);
        apply(await backend.setAssistant(open));
      },
      retryTile: async (id, mode) => {
        apply(await backend.retryTile(id, mode));
      },
      assistantRun: (task, tileId, context) => backend.assistantRun(task, tileId, context),
      pageText: (id) => backend.pageText(id),
      pageInsert: async (id, text) => {
        await backend.pageInsert(id, text);
        setNotice(t("inserted"));
      },
      setAiKey: async (key) => {
        apply(await backend.setAiKey(key));
      },
      openSettings: (tab = "general") => {
        setMenu(null);
        setSettingsTab(tab);
        setOverlay("settings");
      },
      startOAuth: async (platform, clientId) => {
        const started = await backend.startOAuth(platform, clientId);
        apply(await backend.getState());
        return started;
      },
      refreshAccount: async (id) => { apply(await backend.refreshAccount(id)); },
      revokeAccount: async (id) => { apply(await backend.revokeAccount(id)); },
      signOutAccount: async (id) => { apply(await backend.signOutAccount(id)); },
      removeAccount: async (id) => { apply(await backend.removeAccount(id)); },
      openExternal: async (url) => { await backend.openExternal(url); },
      closeOverlay: () => {
        setOverlay(null);
        setSwapId(null);
        setMenu(null);
      },
      openMenu: (tileId, x, y) => {
        setOverlay(null);
        setMenu({ tileId, x, y });
      },
      closeMenu: () => setMenu(null),
      focusTile: async (id) => {
        const tile = snap.tiles.find((item) => item.id === id);
        if (tile && !tile.enabled && snap.plan === "basic") {
          setSwapId(id);
          setMenu(null);
          return;
        }
        try {
          apply(await backend.focusTile(id));
          setMenu(null);
          setOverlay(null);
        } catch (caught) {
          fail(caught);
        }
      },
      addFromCatalog: async (id) => {
        const entry = findCatalog(id);
        if (!entry || entry.custom) return;
        try {
          const result = await backend.addTile({
            catalogId: entry.id,
            name: lang === "zh-CN" && entry.nameZh ? entry.nameZh : entry.name,
            url: entry.url,
            color: entry.color,
            icon: entry.icon,
            keepAwake: entry.keepAwake,
            quiet: entry.quiet,
          });
          apply(result.snapshot);
          setOverlay(null);
          if (result.limited) setSwapId(result.tileId);
          else {
            const caveat = displayHint(entry, lang);
            setNotice(t("added", { name: lang === "zh-CN" && entry.nameZh ? entry.nameZh : entry.name }) + (caveat ? ` ${caveat}` : ""));
          }
        } catch (caught) {
          fail(caught);
        }
      },
      addCustom: async (input) => {
        try {
          let icon = input.icon;
          if (!icon && snap.desktop) {
            icon = (await backend.cacheSiteIcon(input.url)) ?? "";
          }
          const result = await backend.addTile({ ...input, icon });
          apply(result.snapshot);
          setOverlay(null);
          if (result.limited) setSwapId(result.tileId);
        } catch (caught) {
          fail(caught);
        }
      },
      removeTile: async (id) => {
        apply(await backend.removeTile(id));
        setMenu(null);
      },
      reorder: async (ids) => apply(await backend.reorderTiles(ids)),
      patchTile: async (id, patch) => {
        try {
          apply(await backend.updateTile(id, patch));
        } catch (caught) {
          const message = caught instanceof Error ? caught.message : String(caught);
          if (message.toLowerCase().includes("limit")) setSwapId(id);
          else fail(caught);
        }
      },
      confirmSwap: async (disableId) => {
        if (!swapId) return;
        const enabled = snap.tiles.find((tile) => tile.id === disableId);
        apply(await backend.swapSlots(swapId, disableId));
        setSwapId(null);
        setNotice(enabled ? `${enabled.name} is turned off so this one can run.` : "Switched apps.");
      },
      cycleTheme: async () => {
        const next = nextTheme(snap.theme, snap.plan);
        if (!next) {
          setSettingsTab("plan");
          setOverlay("settings");
          setNotice("The other colour themes are part of Pro. Classic stays free.");
          return;
        }
        try {
          apply(await backend.setTheme(next));
        } catch (caught) {
          fail(caught);
        }
      },
      chooseTheme: async (theme) => {
        try {
          apply(await backend.setTheme(theme));
        } catch (caught) {
          fail(caught);
        }
      },
      saveSettings: async (settings) => {
        try {
          const next = await backend.updateSettings(settings);
          apply(next);
          if (next.autostartError) setNotice(next.autostartError);
        } catch (caught) {
          fail(caught);
        }
      },
      pause: async (mode) => apply(await backend.setPause(mode)),
      activate: async (key) => {
        try {
          apply(await backend.activateLicense(key));
          setNotice("Pro is unlocked on this computer. Nothing was sent to a server.");
        } catch (caught) {
          fail(caught);
        }
      },
      deactivate: async () => {
        apply(await backend.deactivateLicense());
        setNotice(t("proRemoved"));
      },
      endTrial: async () => apply(await backend.endTrial()),
      restoreTrial: async () => apply(await backend.restoreTrial()),
      reloadTile: async (id) => backend.reloadTile(id),
      popOut: async (id) => {
        apply(await backend.popOutTile(id));
        setMenu(null);
      },
      dock: async (id) => {
        apply(await backend.dockTile(id));
        setMenu(null);
      },
      restartTile: async (id) => apply(await backend.restartTile(id)),
    };
  }, [assistant, clock, error, lang, menu, networkId, notice, overlay, ready, settingsTab, snap, swapId, t]);

  useEffect(() => {
    void backend.setLanguage(lang).catch(() => {});
  }, [lang]);

  useEffect(() => {
    if (!overlay && !menu && !swapId) return;
    const timer = window.setTimeout(() => {
      const node = document.querySelector<HTMLElement>(".dialog input, .dialog button, .menu button, .menu input");
      node?.focus();
    }, 40);
    return () => window.clearTimeout(timer);
  }, [overlay, menu, swapId]);

  useEffect(() => {
    if (!store || !snap) return;
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const typing = target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA");
      if (event.key === "Escape") {
        store.closeOverlay();
        return;
      }
      const mod = event.ctrlKey || event.metaKey;
      if (!mod || typing) return;
      if (event.key === ",") {
        event.preventDefault();
        store.openSettings("general");
      } else if (/^[1-9]$/.test(event.key)) {
        event.preventDefault();
        const tile = snap.tiles[Number(event.key) - 1];
        if (tile) void store.focusTile(tile.id);
      } else if (event.key === "+" || event.key === "=") {
        const id = snap.activeId;
        const tile = snap.tiles.find((item) => item.id === id);
        if (tile) void store.patchTile(tile.id, { zoom: Math.min(2.5, Math.round((tile.zoom + 0.1) * 10) / 10) });
      } else if (event.key === "-" || event.key === "_") {
        const tile = snap.tiles.find((item) => item.id === snap.activeId);
        if (tile) void store.patchTile(tile.id, { zoom: Math.max(0.5, Math.round((tile.zoom - 0.1) * 10) / 10) });
      } else if (event.key === "0") {
        const tile = snap.tiles.find((item) => item.id === snap.activeId);
        if (tile) void store.patchTile(tile.id, { zoom: 1 });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [snap, store]);

  if (!ready || !store || !snap) {
    return (
      <div className="boot">
        <p>{error ? error : t("boot")}</p>
        {error ? (
          <button type="button" onClick={() => window.location.reload()}>
            {t("retry")}
          </button>
        ) : null}
      </div>
    );
  }

  return <StoreContext.Provider value={store}>{children}</StoreContext.Provider>;
}

export function useStore(): Store {
  const store = useContext(StoreContext);
  if (!store) throw new Error("Store missing");
  return store;
}

export function swapTarget(snap: Snapshot, enableId: string): Tile | null {
  return leastRecentlyUsedEnabled(snap.tiles, enableId);
}
