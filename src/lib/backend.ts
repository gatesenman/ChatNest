import { BRAND } from "./brand.ts";
import {
  activateLicense,
  addTile,
  deactivateLicense,
  endTrial,
  focusTile,
  normalize,
  removeTile,
  restoreTrial,
  sampleModel,
  setPause,
  setTheme,
  swapSlots,
  toSnapshot,
  updateTile,
} from "./reduce.ts";
import type { AddTileInput, AddTileResult, Model, ProxyInput, ProxyTest, Settings, Snapshot, TilePatch } from "./types.ts";
import { reorderByIds } from "./logic.ts";

export type Backend = {
  getState(): Promise<Snapshot>;
  syncTiles(): Promise<Snapshot>;
  addTile(input: AddTileInput): Promise<AddTileResult>;
  removeTile(id: string): Promise<Snapshot>;
  reorderTiles(ids: string[]): Promise<Snapshot>;
  focusTile(id: string): Promise<Snapshot>;
  updateTile(id: string, patch: TilePatch): Promise<Snapshot>;
  swapSlots(enableId: string, disableId: string): Promise<Snapshot>;
  setTheme(theme: string): Promise<Snapshot>;
  updateSettings(settings: Settings): Promise<Snapshot>;
  setPause(mode: "toggle" | "hour" | "off"): Promise<Snapshot>;
  activateLicense(key: string): Promise<Snapshot>;
  deactivateLicense(): Promise<Snapshot>;
  endTrial(): Promise<Snapshot>;
  restoreTrial(): Promise<Snapshot>;
  setOverlay(open: boolean): Promise<void>;
  reloadTile(id: string): Promise<void>;
  restartTile(id: string): Promise<Snapshot>;
  openExternal(url: string): Promise<void>;
  cacheSiteIcon(url: string): Promise<string | null>;
  setTileProxy(id: string, proxy: ProxyInput): Promise<Snapshot>;
  setLanguage(lang: string): Promise<void>;
  popOutTile(id: string): Promise<Snapshot>;
  setToastIcon(id: string, png: string): Promise<void>;
  retryTile(id: string, mode?: string | null): Promise<Snapshot>;
  inboxMark(id: string | null, read: boolean): Promise<Snapshot>;
  inboxClear(): Promise<Snapshot>;
  inboxOpen(id: string): Promise<Snapshot>;
  publishApp(spec: { catalogId: string; name: string; url: string; color: string; icon: string }, png?: string | null): Promise<{ ok: boolean; folder: string; shortcut: string; launcher: string; error?: string | null }>;
  startOAuth(platform: string, clientId?: string | null, clientSecret?: string | null): Promise<import("./types.ts").OAuthStart>;
  refreshAccount(id: string): Promise<Snapshot>;
  revokeAccount(id: string): Promise<Snapshot>;
  signOutAccount(id: string): Promise<Snapshot>;
  removeAccount(id: string): Promise<Snapshot>;
  setOAuthClient(platform: string, clientId: string, clientSecret?: string | null): Promise<void>;
  setAssistant(open: boolean): Promise<Snapshot>;
  setAiKey(key: string): Promise<Snapshot>;
  assistantRun(task: string, tileId?: string | null, context?: string | null): Promise<string>;
  pageText(id: string): Promise<string>;
  pageInsert(id: string, text: string): Promise<void>;
  dockTile(id: string): Promise<Snapshot>;
  testProxy(id: string | null, proxy: ProxyInput): Promise<ProxyTest>;
  on(event: string, callback: (payload: unknown) => void): Promise<() => void>;
};

export function isDesktop(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const STORAGE_KEY = "chatnest.model.v1";

class BrowserBackend implements Backend {
  private model: Model;
  private shot: string | null;

  constructor() {
    const params = new URLSearchParams(window.location.search);
    this.shot = params.get("shot");
    const now = Date.now();
    let model: Model;
    if (params.get("fresh") === "1") {
      model = sampleModel(now);
    } else {
      const saved = window.localStorage.getItem(STORAGE_KEY);
      model = saved ? (JSON.parse(saved) as Model) : sampleModel(now);
    }
    if (this.shot === "basic") model = endTrial(model, now);
    const theme = params.get("theme");
    if (theme) {
      try {
        model = setTheme(model, theme, now);
      } catch {
        model = { ...model, theme: "classic" };
      }
    }
    this.model = normalize(model, now);
    this.persist();
  }

  private persist() {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(this.model));
  }

  private snap(): Snapshot {
    return toSnapshot(normalize(this.model, Date.now()), Date.now(), {
      shot: this.shot,
      desktop: false,
      brandName: BRAND.name,
      version: BRAND.version,
    });
  }

  private commit(model: Model): Snapshot {
    this.model = normalize(model, Date.now());
    this.persist();
    return this.snap();
  }

  async getState() {
    return this.snap();
  }
  async syncTiles() {
    return this.snap();
  }
  async addTile(input: AddTileInput) {
    const result = addTile(this.model, input, Date.now());
    this.model = result.snapshot;
    this.persist();
    return { ...result, snapshot: this.snap() };
  }
  async removeTile(id: string) {
    return this.commit(removeTile(this.model, id, Date.now()));
  }
  async reorderTiles(ids: string[]) {
    return this.commit({ ...this.model, tiles: reorderByIds(this.model.tiles, ids) });
  }
  async focusTile(id: string) {
    const tile = this.model.tiles.find((item) => item.id === id);
    if (tile && !tile.enabled) throw new Error("limit");
    return this.commit(focusTile(this.model, id, Date.now()));
  }
  async updateTile(id: string, patch: TilePatch) {
    return this.commit(updateTile(this.model, id, patch, Date.now()));
  }
  async swapSlots(enableId: string, disableId: string) {
    return this.commit(swapSlots(this.model, enableId, disableId, Date.now()));
  }
  async setTheme(theme: string) {
    return this.commit(setTheme(this.model, theme, Date.now()));
  }
  async updateSettings(settings: Settings) {
    return this.commit({ ...this.model, settings });
  }
  async setPause(mode: "toggle" | "hour" | "off") {
    return this.commit(setPause(this.model, mode, Date.now()));
  }
  async activateLicense(key: string) {
    return this.commit(activateLicense(this.model, key, Date.now()));
  }
  async deactivateLicense() {
    return this.commit(deactivateLicense(this.model, Date.now()));
  }
  async endTrial() {
    return this.commit(endTrial(this.model, Date.now()));
  }
  async restoreTrial() {
    return this.commit(restoreTrial(this.model, Date.now()));
  }
  async setOverlay() {}
  async cacheSiteIcon() {
    return null;
  }
  async setTileProxy(id: string, proxy: ProxyInput) {
    const tile = this.model.tiles.find((item) => item.id === id);
    if (tile) {
      tile.proxy = {
        mode: proxy.mode,
        host: proxy.host,
        port: proxy.port,
        username: proxy.username,
        hasPassword: proxy.password ? true : proxy.password === "" ? false : Boolean(tile.proxy?.hasPassword),
      };
    }
    return this.getState();
  }
  async setLanguage() {}
  async popOutTile(_id: string) { return this.getState(); }
  async setToastIcon() {}
  async retryTile() { return this.getState(); }
  async inboxMark() { return this.getState(); }
  async inboxClear() { return this.getState(); }
  async inboxOpen() { return this.getState(); }
  async publishApp() { return { ok: false, folder: "", shortcut: "", launcher: "", error: "Not available in the preview." }; }
  async startOAuth(_platform: string, _clientId?: string | null, _clientSecret?: string | null): Promise<import("./types.ts").OAuthStart> {
    throw new Error("OAuth is only available in the desktop app.");
  }
  async refreshAccount() { return this.getState(); }
  async revokeAccount() { return this.getState(); }
  async signOutAccount() { return this.getState(); }
  async removeAccount() { return this.getState(); }
  async setOAuthClient() { return; }
  async setAssistant() { return this.getState(); }
  async setAiKey() { return this.getState(); }
  async assistantRun() { return "在浏览器预览里没有 AI 接口。"; }
  async pageText() { return document.body?.innerText?.slice(0, 12000) ?? ""; }
  async pageInsert() {}
  async dockTile(_id: string) { return this.getState(); }
  async testProxy(): Promise<ProxyTest> {
    return { ok: false, ip: null, country: null, ms: 0, error: "Only the desktop app can test a proxy." };
  }
  async reloadTile() {}
  async restartTile(id: string) {
    return this.updateTile(id, { sleeping: false });
  }
  async openExternal(url: string) {
    window.open(url, "_blank", "noopener");
  }
  async on() {
    return () => {};
  }
}

class DesktopBackend implements Backend {
  async getState() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("get_state");
  }
  async syncTiles() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("sync_tiles");
  }
  async addTile(input: AddTileInput) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<AddTileResult>("add_tile", { input });
  }
  async removeTile(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("remove_tile", { id });
  }
  async reorderTiles(ids: string[]) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("reorder_tiles", { ids });
  }
  async focusTile(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("focus_tile", { id });
  }
  async updateTile(id: string, patch: TilePatch) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("update_tile", { id, patch });
  }
  async swapSlots(enableId: string, disableId: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("swap_slots", { enableId, disableId });
  }
  async setTheme(theme: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("set_theme", { theme });
  }
  async updateSettings(settings: Settings) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("update_settings", { settings });
  }
  async setPause(mode: "toggle" | "hour" | "off") {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("set_pause", { mode });
  }
  async activateLicense(key: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("activate_license", { key });
  }
  async deactivateLicense() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("deactivate_license");
  }
  async endTrial() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("end_trial");
  }
  async restoreTrial() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("restore_trial");
  }
  async setOverlay(open: boolean) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("set_overlay", { open });
  }
  async reloadTile(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("reload_tile", { id });
  }
  async restartTile(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("restart_tile", { id });
  }
  async openExternal(url: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("open_external", { url });
  }
  async cacheSiteIcon(url: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<string | null>("cache_site_icon", { url });
  }
  async setTileProxy(id: string, proxy: ProxyInput) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("set_tile_proxy", { id, proxy });
  }
  async setLanguage(lang: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("set_language", { lang });
  }
  async popOutTile(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("pop_out_tile", { id });
  }
  async setToastIcon(id: string, png: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("set_toast_icon", { id, png });
  }
  async retryTile(id: string, mode?: string | null) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("retry_tile", { id, mode: mode ?? null });
  }
  async inboxMark(id: string | null, read: boolean) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("inbox_mark", { id, read });
  }
  async inboxClear() {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("inbox_clear");
  }
  async inboxOpen(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("inbox_open", { id });
  }
  async publishApp(spec: { catalogId: string; name: string; url: string; color: string; icon: string }, png?: string | null) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<{ ok: boolean; folder: string; shortcut: string; launcher: string; error?: string | null }>("publish_app", { spec, png: png ?? null });
  }
  async startOAuth(platform: string, clientId?: string | null, clientSecret?: string | null) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<import("./types.ts").OAuthStart>("oauth_start", { platform, clientId: clientId ?? null, clientSecret: clientSecret ?? null });
  }
  async refreshAccount(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("oauth_refresh", { id });
  }
  async revokeAccount(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("oauth_revoke", { id });
  }
  async signOutAccount(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("account_sign_out", { id });
  }
  async removeAccount(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("account_remove", { id });
  }
  async setOAuthClient(platform: string, clientId: string, clientSecret?: string | null) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("oauth_set_client", { platform, clientId, clientSecret: clientSecret ?? null });
  }
  async setAssistant(open: boolean) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("set_assistant", { open });
  }
  async setAiKey(key: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("set_ai_key", { key });
  }
  async assistantRun(task: string, tileId?: string | null, context?: string | null) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<string>("assistant_run", { task, tileId: tileId ?? null, context: context ?? null });
  }
  async pageText(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<string>("page_text", { id });
  }
  async pageInsert(id: string, text: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("page_insert", { id, text });
  }
  async dockTile(id: string) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<Snapshot>("dock_tile", { id });
  }
  async testProxy(id: string | null, proxy: ProxyInput) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<ProxyTest>("test_proxy", { id, proxy });
  }
  async on(event: string, callback: (payload: unknown) => void) {
    const { listen } = await import("@tauri-apps/api/event");
    const unlisten = await listen(event, (message) => callback(message.payload));
    return unlisten;
  }
}

export const backend: Backend = isDesktop() ? new DesktopBackend() : new BrowserBackend();

export async function withWindow(run: (current: {
  minimize: () => Promise<void>;
  toggleMaximize: () => Promise<void>;
  close: () => Promise<void>;
  startDragging: () => Promise<void>;
}) => Promise<void>): Promise<void> {
  if (!isDesktop()) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await run(getCurrentWindow());
}
