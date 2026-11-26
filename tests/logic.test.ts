import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import {
  aggregateUnread,
  effectivePlan,
  inQuietRange,
  isPaused,
  isProKey,
  nextCopyName,
  nextTheme,
  normalizeUrl,
  notificationsBlocked,
  parseHhmm,
  parseUnreadTitle,
  quietScheduleActive,
  reorderByIds,
  themeAllowed,
} from "../src/lib/logic.ts";
import type { Settings, Tile } from "../src/lib/types.ts";

const settings: Settings = {
  launchAtStartup: false,
  closeToTray: true,
  sleepMinutes: 20,
  memoryLimitMb: 1024,
  pauseUntil: null,
  pauseIndefinite: false,
  quietEnabled: true,
  quietStart: "19:00",
  quietEnd: "08:00",
  quietWeekends: true,
  notifySound: true,
  fitWidth: true,
  aiEnabled: false,
  aiBaseUrl: "",
  aiModel: "deepseek-chat",
};

function tile(partial: Partial<Tile>): Tile {
  return {
    id: "t1",
    catalogId: "whatsapp",
    name: "WhatsApp",
    url: "https://web.whatsapp.com/",
    color: "#25D366",
    icon: "whatsapp",
    emoji: null,
    muted: false,
    quiet: true,
    keepAwake: true,
    zoom: 1,
    unread: 0,
    titleUnread: 0,
    domUnread: 0,
    domUnreadAt: 0,
    lastUsed: 0,
    sleeping: false,
    enabled: true,
    lastRestartAt: 0,
    memoryMb: null,
    lastError: null,
    ...partial,
  };
}

test("title unread patterns", () => {
  assert.equal(parseUnreadTitle("(3) WhatsApp"), 3);
  assert.equal(parseUnreadTitle("Inbox (12) - Gmail"), 12);
  assert.equal(parseUnreadTitle("Discord | 4 unread"), 4);
  assert.equal(parseUnreadTitle("5 unread messages"), 5);
  assert.equal(parseUnreadTitle("WhatsApp"), null);
  assert.equal(parseUnreadTitle("\u2060CN|abcd"), null);
});

test("quiet hours wrap past midnight and cover weekends", () => {
  assert.equal(parseHhmm("19:00"), 19 * 60);
  assert.equal(inQuietRange(19 * 60, 19 * 60, 8 * 60), true);
  assert.equal(inQuietRange(7 * 60, 19 * 60, 8 * 60), true);
  assert.equal(inQuietRange(12 * 60, 19 * 60, 8 * 60), false);
  const saturdayNoon = new Date("2026-06-06T12:00:00");
  const wednesdayNoon = new Date("2026-06-03T12:00:00");
  assert.equal(quietScheduleActive(settings, saturdayNoon), true);
  assert.equal(quietScheduleActive(settings, wednesdayNoon), false);
  assert.equal(quietScheduleActive({ ...settings, quietWeekends: false }, saturdayNoon), false);
});

test("mute, pause, and quiet hours block popups but plan rules stay separate", () => {
  const when = new Date("2026-06-03T20:00:00");
  assert.equal(notificationsBlocked(settings, tile({ quiet: true }), when), true);
  assert.equal(notificationsBlocked(settings, tile({ quiet: false }), when), false);
  assert.equal(notificationsBlocked(settings, tile({ quiet: false, muted: true }), when), true);
  assert.equal(isPaused({ ...settings, pauseIndefinite: true }, when.getTime()), true);
  const hour = { ...settings, pauseUntil: when.getTime() + 1000 };
  assert.equal(notificationsBlocked(hour, tile({ quiet: false }), when), true);
});

test("trial, basic, and pro", () => {
  const start = 1_000_000;
  const license = { pro: false, key: null };
  assert.equal(effectivePlan(license, start, start + 1000), "trial");
  assert.equal(effectivePlan(license, start, start + 31 * 24 * 60 * 60 * 1000), "basic");
  assert.equal(effectivePlan({ pro: true, key: "x" }, start, start + 31 * 24 * 60 * 60 * 1000), "pro");
  assert.equal(themeAllowed("basic", "classic"), true);
  assert.equal(themeAllowed("basic", "sakura"), false);
  assert.equal(themeAllowed("trial", "ocean"), true);
  assert.equal(nextTheme("classic", "basic"), null);
  assert.equal(nextTheme("paper", "pro"), "classic");
  assert.equal(isProKey("chatnest-pro-local", "CHATNEST-PRO"), true);
  assert.equal(isProKey("nope", "CHATNEST-PRO"), false);
});

test("names, urls, reorder, and the total badge", () => {
  assert.equal(nextCopyName("WhatsApp", ["Telegram"]), "WhatsApp");
  assert.equal(nextCopyName("WhatsApp", ["WhatsApp"]), "WhatsApp 2");
  assert.equal(normalizeUrl("example.com/inbox"), "https://example.com/inbox");
  assert.equal(normalizeUrl("javascript:alert(1)"), null);
  const ordered = reorderByIds([{ id: "a" }, { id: "b" }, { id: "c" }], ["c", "a"]);
  assert.deepEqual(ordered.map((item) => item.id), ["c", "a", "b"]);
  assert.equal(aggregateUnread([tile({ unread: 2 }), tile({ unread: 4, enabled: false }), tile({ unread: 1 })]), 3);
});

test("brand.json is the name used by the desktop bundle", () => {
  const brand = JSON.parse(readFileSync(new URL("../brand.json", import.meta.url), "utf8"));
  const tauri = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
  assert.equal(tauri.productName, brand.name);
  assert.equal(tauri.identifier, brand.identifier);
  assert.equal(tauri.version, brand.version);
  assert.equal(brand.licensePrefix, "CHATNEST-PRO");
});
