import { BRAND } from "./brand.ts";
import {
  aggregateUnread,
  canEnableAnother,
  clampZoom,
  displayUnread,
  effectivePlan,
  isPaused,
  isProKey,
  leastRecentlyUsedEnabled,
  nextCopyName,
  normalizeUrl,
  quietScheduleActive,
  themeAllowed,
  trialEndsAt,
} from "./logic.ts";
import type { AddTileInput, AddTileResult, Model, Settings, Snapshot, Tile, TilePatch } from "./types.ts";
import { BASIC_LIMIT, TRIAL_DAYS } from "./types.ts";

export function defaultSettings(): Settings {
  return {
    launchAtStartup: false,
    closeToTray: true,
    sleepMinutes: 20,
    memoryLimitMb: 1024,
    pauseUntil: null,
    pauseIndefinite: false,
    quietEnabled: false,
    quietStart: "19:00",
    quietEnd: "08:00",
    quietWeekends: true,
    notifySound: true,
    fitWidth: true,
    aiEnabled: false,
    aiBaseUrl: "",
    aiModel: "deepseek-chat",
  };
}

export function emptyModel(now: number): Model {
  return {
    tiles: [],
    activeId: null,
    theme: "classic",
    settings: defaultSettings(),
    license: { pro: false, key: null },
    trialStartedAt: now,
  };
}

export function sampleModel(now: number): Model {
  const tiles: Tile[] = [
    makeTile(now, {
      id: "samplewa",
      catalogId: "whatsapp",
      name: "WhatsApp",
      url: "https://web.whatsapp.com/",
      color: "#25D366",
      icon: "whatsapp",
      emoji: "🏠",
      keepAwake: true,
      quiet: false,
      unread: 2,
      sample: true,
    }),
    makeTile(now, {
      id: "sampletg",
      catalogId: "telegram",
      name: "Telegram",
      url: "https://web.telegram.org/a/",
      color: "#26A5E4",
      icon: "telegram",
      emoji: "💼",
      keepAwake: true,
      quiet: false,
      sample: true,
    }),
    makeTile(now, {
      id: "samplegm",
      catalogId: "gmail",
      name: "Gmail",
      url: "https://mail.google.com/",
      color: "#EA4335",
      icon: "gmail",
      keepAwake: true,
      quiet: true,
      unread: 4,
      sample: true,
    }),
    makeTile(now, {
      id: "sampledc",
      catalogId: "discord",
      name: "Discord",
      url: "https://discord.com/app",
      color: "#5865F2",
      icon: "discord",
      keepAwake: true,
      quiet: false,
      unread: 1,
      sleeping: true,
      sample: true,
    }),
  ];
  return { ...emptyModel(now), tiles, activeId: "samplewa" };
}

function makeTile(now: number, partial: Partial<Tile> & Pick<Tile, "id" | "catalogId" | "name" | "url" | "color" | "icon">): Tile {
  const titleUnread = partial.unread ?? 0;
  return {
    token: "local",
    emoji: null,
    muted: false,
    quiet: false,
    keepAwake: false,
    zoom: 1,
    unread: titleUnread,
    titleUnread,
    domUnread: 0,
    domUnreadAt: 0,
    lastUsed: now,
    sleeping: false,
    enabled: true,
    lastRestartAt: 0,
    memoryMb: null,
    lastError: null,
    sample: false,
    ...partial,
  };
}

export function toSnapshot(model: Model, now: number, extra?: Partial<Snapshot>): Snapshot {
  const plan = effectivePlan(model.license, model.trialStartedAt, now);
  const tiles = model.tiles.map((tile) => ({ ...tile, unread: displayUnread(tile, now) }));
  return {
    ...model,
    tiles,
    plan,
    trialEndsAt: trialEndsAt(model.trialStartedAt),
    quietNow: quietScheduleActive(model.settings, new Date(now)),
    paused: isPaused(model.settings, now),
    brandName: BRAND.name,
    version: BRAND.version,
    desktop: false,
    shot: null,
    basicLimit: BASIC_LIMIT,
    autostartError: null,
    ...extra,
  };
}

export function normalize(model: Model, now: number): Model {
  const plan = effectivePlan(model.license, model.trialStartedAt, now);
  let tiles = model.tiles.map((tile) => ({ ...tile }));
  let theme = model.theme;
  if (plan !== "basic") {
    tiles = tiles.map((tile) => (tile.enabled ? tile : { ...tile, enabled: true }));
  } else {
    if (!themeAllowed(plan, theme)) theme = "classic";
    const enabled = tiles.filter((tile) => tile.enabled);
    if (enabled.length > BASIC_LIMIT) {
      const keep = new Set(
        [...enabled].sort((a, b) => b.lastUsed - a.lastUsed).slice(0, BASIC_LIMIT).map((tile) => tile.id),
      );
      tiles = tiles.map((tile) =>
        tile.enabled && !keep.has(tile.id) ? { ...tile, enabled: false, sleeping: true } : tile,
      );
    }
  }
  let activeId = model.activeId;
  if (activeId && !tiles.some((tile) => tile.id === activeId && tile.enabled)) {
    activeId = tiles.find((tile) => tile.enabled)?.id ?? null;
  }
  return { ...model, tiles, theme, activeId };
}

function freshId(): string {
  return `t${Date.now().toString(16)}${Math.floor(Math.random() * 1e6).toString(16)}`;
}

export function addTile(model: Model, input: AddTileInput, now: number): AddTileResult {
  const normalized = normalize(model, now);
  const url = normalizeUrl(input.url);
  if (!url) throw new Error("Enter a full http or https address.");
  const plan = effectivePlan(normalized.license, normalized.trialStartedAt, now);
  const limited = !canEnableAnother(plan, normalized.tiles);
  const name = nextCopyName(
    input.name.trim().slice(0, 60) || "Website",
    normalized.tiles.map((tile) => tile.name),
  );
  const tile = makeTile(now, {
    id: freshId(),
    catalogId: input.catalogId,
    name,
    url,
    color: input.color,
    icon: input.icon,
    emoji: input.emoji?.trim() ? input.emoji.trim().slice(0, 8) : null,
    keepAwake: input.keepAwake,
    quiet: input.quiet,
    enabled: !limited,
    sleeping: limited,
  });
  const tiles = [...normalized.tiles, tile];
  const next = normalize(
    {
      ...normalized,
      tiles,
      activeId: tile.enabled ? tile.id : normalized.activeId,
    },
    now,
  );
  return { snapshot: toSnapshot(next, now), limited, tileId: tile.id };
}

export function removeTile(model: Model, id: string, now: number): Model {
  const tiles = model.tiles.filter((tile) => tile.id !== id);
  let activeId = model.activeId;
  if (activeId === id) activeId = tiles.find((tile) => tile.enabled)?.id ?? null;
  return normalize({ ...model, tiles, activeId }, now);
}

export function focusTile(model: Model, id: string, now: number): Model {
  const tiles = model.tiles.map((tile) =>
    tile.id === id ? { ...tile, sleeping: false, lastUsed: now, lastError: null } : tile,
  );
  return normalize({ ...model, tiles, activeId: id }, now);
}

export function updateTile(model: Model, id: string, patch: TilePatch, now: number): Model {
  const tiles = model.tiles.map((tile) => {
    if (tile.id !== id) return tile;
    const next = { ...tile };
    if (patch.name != null) next.name = patch.name.trim().slice(0, 60) || tile.name;
    if (patch.url != null) {
      const url = normalizeUrl(patch.url);
      if (!url) throw new Error("Enter a full http or https address.");
      next.url = url;
    }
    if (patch.emoji !== undefined) next.emoji = patch.emoji && patch.emoji.trim() ? patch.emoji.trim().slice(0, 8) : null;
    if (patch.muted != null) next.muted = patch.muted;
    if (patch.quiet != null) next.quiet = patch.quiet;
    if (patch.keepAwake != null) next.keepAwake = patch.keepAwake;
    if (patch.zoom != null) next.zoom = clampZoom(patch.zoom);
    if (patch.sleeping != null) next.sleeping = patch.sleeping;
    if (patch.enabled != null) next.enabled = patch.enabled;
    return next;
  });
  return normalize({ ...model, tiles }, now);
}

export function swapSlots(model: Model, enableId: string, disableId: string, now: number): Model {
  const tiles = model.tiles.map((tile) => {
    if (tile.id === disableId) return { ...tile, enabled: false, sleeping: true };
    if (tile.id === enableId) return { ...tile, enabled: true, sleeping: false, lastUsed: now };
    return tile;
  });
  return normalize({ ...model, tiles, activeId: enableId }, now);
}

export function setTheme(model: Model, theme: string, now: number): Model {
  const plan = effectivePlan(model.license, model.trialStartedAt, now);
  if (!themeAllowed(plan, theme)) throw new Error("theme");
  return { ...model, theme };
}

export function setPause(model: Model, mode: "toggle" | "hour" | "off", now: number): Model {
  const settings = { ...model.settings };
  if (mode === "off") {
    settings.pauseIndefinite = false;
    settings.pauseUntil = null;
  } else if (mode === "hour") {
    settings.pauseIndefinite = false;
    settings.pauseUntil = now + 60 * 60 * 1000;
  } else if (settings.pauseIndefinite || (settings.pauseUntil != null && settings.pauseUntil > now)) {
    settings.pauseIndefinite = false;
    settings.pauseUntil = null;
  } else {
    settings.pauseIndefinite = true;
    settings.pauseUntil = null;
  }
  return { ...model, settings };
}

export function activateLicense(model: Model, key: string, now: number): Model {
  if (!isProKey(key, BRAND.licensePrefix)) {
    throw new Error(`That key is not recognized. Offline keys start with ${BRAND.licensePrefix}.`);
  }
  return normalize({ ...model, license: { pro: true, key: key.trim() } }, now);
}

export function deactivateLicense(model: Model, now: number): Model {
  return normalize({ ...model, license: { pro: false, key: null } }, now);
}

export function endTrial(model: Model, now: number): Model {
  return normalize({ ...model, trialStartedAt: now - (TRIAL_DAYS + 1) * 24 * 60 * 60 * 1000 }, now);
}

export function restoreTrial(model: Model, now: number): Model {
  return normalize({ ...model, trialStartedAt: now }, now);
}

export function totalUnread(model: Model, now: number): number {
  return aggregateUnread(toSnapshot(model, now).tiles);
}

export function swapCandidate(model: Model, enableId: string): Tile | null {
  return leastRecentlyUsedEnabled(model.tiles, enableId);
}
