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
  notifyUnread?: number;
  lastUsed: number;
  sleeping: boolean;
  enabled: boolean;
  lastRestartAt: number;
  memoryMb: number | null;
  lastError: string | null;
  sample?: boolean;
  proxy?: TileProxy;
  popped?: boolean;
};

export type ProxyMode = "system" | "direct" | "http" | "https" | "socks5";

export type TileProxy = {
  mode: ProxyMode;
  host: string;
  port: number;
  username: string;
  hasPassword: boolean;
};

/** `password: null` keeps the stored one; "" clears it. */
export type ProxyInput = {
  mode: ProxyMode;
  host: string;
  port: number;
  username: string;
  password: string | null;
};

export type ProxyTest = {
  ok: boolean;
  ip: string | null;
  country: string | null;
  ms: number;
  error: string | null;
};

export type InboxItem = {
  id: string;
  tileId: string;
  tileName: string;
  color: string;
  icon: string;
  catalogId: string;
  title: string;
  body: string;
  at: number;
  read: boolean;
  source: string;
  /** Deep link or same-origin path, when the adapter or notification provided one. */
  link?: string;
  /** Thread or conversation id for in-page click-through. */
  thread?: string;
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
  fitWidth: boolean;
  aiEnabled?: boolean;
  aiBaseUrl?: string;
  aiModel?: string;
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

export type AuthAccount = {
  id: string;
  tileId?: string | null;
  catalogId: string;
  platform: string;
  protocol: string;
  name: string;
  email: string;
  avatar: string;
  status: string;
  hasToken: boolean;
  createdAt: number;
  updatedAt: number;
};

export type ProtocolNote = {
  id: string;
  available: boolean;
  titleEn: string;
  titleZh: string;
  detailEn: string;
  detailZh: string;
};

export type OAuthStart = {
  authorizeUrl: string;
  redirectUri: string;
  pendingId: string;
  protocol: string;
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
  inbox?: InboxItem[];
  inboxUnread?: number;
  aiHasKey?: boolean;
  assistantOpen?: boolean;
  routeNote?: string | null;
  standalone?: boolean;
  accounts?: AuthAccount[];
  protocolNotes?: ProtocolNote[];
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
