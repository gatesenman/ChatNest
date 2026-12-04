import type { License, PlanId, Settings, Tile } from "./types.ts";
import { BASIC_LIMIT, THEME_IDS, TRIAL_DAYS } from "./types.ts";

const DAY_MS = 24 * 60 * 60 * 1000;

export function parseHhmm(value: string): number | null {
  const match = /^(\d{1,2}):(\d{2})$/.exec(value.trim());
  if (!match) return null;
  const hours = Number(match[1]);
  const minutes = Number(match[2]);
  if (hours > 23 || minutes > 59) return null;
  return hours * 60 + minutes;
}

export function inQuietRange(now: number, start: number, end: number): boolean {
  if (start === end) return true;
  if (start < end) return now >= start && now < end;
  return now >= start || now < end;
}

export function parseUnreadTitle(title: string): number | null {
  const trimmed = title.trim();
  if (!trimmed || trimmed.startsWith("\u2060")) return null;
  const paren = /\((\d{1,4})\)/.exec(trimmed) ?? /（(\d{1,4})）/.exec(trimmed) ?? /\[(\d{1,4})\]/.exec(trimmed);
  if (paren) return clampCount(Number(paren[1]));
  const lower = trimmed.toLowerCase();
  const at = lower.indexOf("unread");
  if (at >= 0) {
    const before = trimmed.slice(Math.max(0, at - 8), at);
    const after = trimmed.slice(at + "unread".length, at + "unread".length + 12);
    const found = trailingNumber(before) ?? leadingNumber(after);
    if (found != null) return found;
  }
  const tiao = trimmed.indexOf("条未读");
  if (tiao >= 0) {
    const found = trailingNumber(trimmed.slice(0, tiao));
    if (found != null) return found;
  }
  return null;
}

function clampCount(value: number): number | null {
  if (!Number.isFinite(value) || value < 0 || value > 9999) return null;
  return Math.floor(value);
}

function trailingNumber(value: string): number | null {
  const match = /(\d{1,4})\D*$/.exec(value);
  return match ? clampCount(Number(match[1])) : null;
}

function leadingNumber(value: string): number | null {
  const match = /^\D*(\d{1,4})/.exec(value);
  return match ? clampCount(Number(match[1])) : null;
}

export function effectivePlan(license: License, trialStartedAt: number, now: number): PlanId {
  if (license.pro) return "pro";
  if (now < trialStartedAt + TRIAL_DAYS * DAY_MS) return "trial";
  return "basic";
}

export function trialEndsAt(trialStartedAt: number): number {
  return trialStartedAt + TRIAL_DAYS * DAY_MS;
}

export function themeAllowed(plan: PlanId, theme: string): boolean {
  if (!THEME_IDS.includes(theme as (typeof THEME_IDS)[number])) return false;
  if (plan === "basic") return theme === "classic";
  return true;
}

export function nextTheme(current: string, plan: PlanId): string | null {
  const allowed = THEME_IDS.filter((id) => themeAllowed(plan, id));
  if (allowed.length <= 1) return null;
  const index = allowed.indexOf(current as (typeof THEME_IDS)[number]);
  return allowed[(index + 1) % allowed.length];
}

export function isPaused(settings: Settings, now: number): boolean {
  if (settings.pauseIndefinite) return true;
  if (settings.pauseUntil != null && now < settings.pauseUntil) return true;
  return false;
}

export function quietScheduleActive(settings: Settings, now: Date): boolean {
  if (!settings.quietEnabled) return false;
  const day = now.getDay();
  if (settings.quietWeekends && (day === 0 || day === 6)) return true;
  const start = parseHhmm(settings.quietStart);
  const end = parseHhmm(settings.quietEnd);
  if (start == null || end == null) return false;
  return inQuietRange(now.getHours() * 60 + now.getMinutes(), start, end);
}

export function notificationsBlocked(settings: Settings, tile: Pick<Tile, "muted" | "quiet">, now: Date): boolean {
  if (tile.muted) return true;
  if (isPaused(settings, now.getTime())) return true;
  if (tile.quiet && quietScheduleActive(settings, now)) return true;
  return false;
}

export function displayUnread(tile: Pick<Tile, "titleUnread" | "domUnread" | "domUnreadAt" | "notifyUnread">, now: number): number {
  const dom = Math.max(now - tile.domUnreadAt < 20_000 ? tile.domUnread : 0, tile.notifyUnread ?? 0);
  return Math.max(tile.titleUnread, dom);
}

export function aggregateUnread(tiles: Pick<Tile, "unread" | "enabled">[]): number {
  return tiles.filter((tile) => tile.enabled).reduce((sum, tile) => sum + tile.unread, 0);
}

export function formatBadge(count: number): string {
  if (count > 99) return "99+";
  return String(count);
}

export function reorderByIds<T extends { id: string }>(items: T[], ids: string[]): T[] {
  const map = new Map(items.map((item) => [item.id, item]));
  const next: T[] = [];
  for (const id of ids) {
    const item = map.get(id);
    if (!item) continue;
    next.push(item);
    map.delete(id);
  }
  for (const item of items) {
    if (map.has(item.id)) next.push(item);
  }
  return next;
}

export function nextCopyName(base: string, existing: string[]): string {
  if (!existing.includes(base)) return base;
  let n = 2;
  while (existing.includes(`${base} ${n}`)) n += 1;
  return `${base} ${n}`;
}

export function normalizeUrl(input: string): string | null {
  const trimmed = input.trim();
  if (!trimmed) return null;
  const withScheme = /^[a-z][a-z0-9+.-]*:/i.test(trimmed) ? trimmed : `https://${trimmed}`;
  try {
    const url = new URL(withScheme);
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    return url.toString();
  } catch {
    return null;
  }
}

export function isProKey(key: string, prefix: string): boolean {
  const normalized = key.trim().toUpperCase();
  const expected = prefix.trim().toUpperCase();
  return normalized === expected || normalized.startsWith(`${expected}-`);
}

export function clampZoom(value: number): number {
  if (!Number.isFinite(value)) return 1;
  const stepped = Math.round(value * 10) / 10;
  return Math.min(2.5, Math.max(0.5, stepped));
}

export function enabledCount(tiles: Pick<Tile, "enabled">[]): number {
  return tiles.filter((tile) => tile.enabled).length;
}

export function canEnableAnother(plan: PlanId, tiles: Pick<Tile, "enabled">[]): boolean {
  if (plan !== "basic") return true;
  return enabledCount(tiles) < BASIC_LIMIT;
}

export function leastRecentlyUsedEnabled(tiles: Tile[], exceptId?: string): Tile | null {
  const candidates = tiles.filter((tile) => tile.enabled && tile.id !== exceptId);
  candidates.sort((a, b) => a.lastUsed - b.lastUsed);
  return candidates[0] ?? null;
}

export function needsRing(hex: string): boolean {
  const raw = hex.replace("#", "");
  if (!/^[0-9a-fA-F]{6}$/.test(raw)) return false;
  const value = Number.parseInt(raw, 16);
  const r = (value >> 16) & 255;
  const g = (value >> 8) & 255;
  const b = value & 255;
  return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255 < 0.2;
}
