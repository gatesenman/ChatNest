export type PlanId = "trial" | "basic" | "pro";

export type Tile = {
  id: string;
  token?: string;
  catalogId: string;
  name: string;
  url: string;
  color: string;
  icon: string;
  emoji: string | null;
  muted: boolean;
  quiet: boolean;
  keepAwake: boolean;
  zoom: number;
  unread: number;
  titleUnread: number;
  domUnread: number;
  domUnreadAt: number;
  lastUsed: number;
  sleeping: boolean;
  enabled: boolean;
  lastRestartAt: number;
  memoryMb: number | null;
  lastError: string | null;
  sample?: boolean;
};

export type Settings = {
  launchAtStartup: boolean;
  closeToTray: boolean;
  sleepMinutes: number;
  memoryLimitMb: number;
  pauseUntil: number | null;
  pauseIndefinite: boolean;
  quietEnabled: boolean;
  quietStart: string;
  quietEnd: string;
  quietWeekends: boolean;
  notifySound: boolean;
};

export type License = {
  pro: boolean;
  key: string | null;
};

export type Model = {
  tiles: Tile[];
  activeId: string | null;
  theme: string;
  settings: Settings;
  license: License;
  trialStartedAt: number;
};

export type Snapshot = Model & {
  plan: PlanId;
  trialEndsAt: number;
  quietNow: boolean;
  paused: boolean;
  brandName: string;
  version: string;
  desktop: boolean;
  shot: string | null;
  basicLimit: number;
  autostartError: string | null;
};

export type TilePatch = {
  name?: string;
  url?: string;
  emoji?: string | null;
  muted?: boolean;
  quiet?: boolean;
  keepAwake?: boolean;
  enabled?: boolean;
  zoom?: number;
  sleeping?: boolean;
};

export type AddTileInput = {
  catalogId: string;
  name: string;
  url: string;
  color: string;
  icon: string;
  keepAwake: boolean;
  quiet: boolean;
  emoji?: string | null;
};

export type AddTileResult = {
  snapshot: Snapshot;
  limited: boolean;
  tileId: string;
};

export const BASIC_LIMIT = 2;
export const TRIAL_DAYS = 30;
export const THEME_IDS = ["classic", "ocean", "forest", "lavender", "sakura", "paper"] as const;
export type ThemeId = (typeof THEME_IDS)[number];
