import { writeFileSync } from "node:fs";

const now = Date.now();
const tile = (partial) => ({
  token: "shot",
  emoji: null,
  muted: false,
  quiet: false,
  keepAwake: false,
  zoom: 1,
  unread: 0,
  titleUnread: 0,
  domUnread: 0,
  domUnreadAt: 0,
  lastUsed: now,
  sleeping: true,
  enabled: true,
  lastRestartAt: 0,
  memoryMb: null,
  lastError: null,
  sample: false,
  ...partial,
});

const basic = process.argv.includes("--basic");
const model = {
  trialStartedAt: basic ? now - 40 * 24 * 60 * 60 * 1000 : now,
  theme: "classic",
  activeId: "shotwa",
  license: { pro: false, key: null },
  settings: {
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
  },
  tiles: [
    tile({
      id: "shotwa",
      catalogId: "whatsapp",
      name: "WhatsApp",
      url: "https://web.whatsapp.com/",
      color: "#25D366",
      icon: "whatsapp",
      emoji: "🏠",
      unread: 2,
      titleUnread: 2,
      keepAwake: true,
      quiet: false,
    }),
    tile({
      id: "shotbiz",
      catalogId: "whatsapp",
      name: "WhatsApp 2",
      url: "https://web.whatsapp.com/",
      color: "#128C7E",
      icon: "whatsapp-business",
      emoji: "💼",
      unread: 5,
      titleUnread: 5,
      quiet: false,
    }),
    tile({
      id: "shottg",
      catalogId: "telegram",
      name: "Telegram",
      url: "https://web.telegram.org/a/",
      color: "#26A5E4",
      icon: "telegram",
      unread: 1,
      titleUnread: 1,
    }),
    tile({
      id: "shotgm",
      catalogId: "gmail",
      name: "Gmail",
      url: "https://mail.google.com/",
      color: "#EA4335",
      icon: "gmail",
      quiet: true,
      unread: 4,
      titleUnread: 4,
    }),
    tile({
      id: "shotdc",
      catalogId: "discord",
      name: "Discord",
      url: "https://discord.com/app",
      color: "#5865F2",
      icon: "discord",
      unread: 1,
      titleUnread: 1,
    }),
    tile({
      id: "shotai",
      catalogId: "chatgpt",
      name: "ChatGPT",
      url: "https://chatgpt.com/",
      color: "#412991",
      icon: "chatgpt",
      quiet: true,
      enabled: !basic,
      sleeping: true,
    }),
  ],
};

if (basic) {
  model.tiles = model.tiles.map((item, index) =>
    index < 2 ? item : { ...item, enabled: false, sleeping: true, unread: item.unread },
  );
  model.activeId = "shotwa";
}

writeFileSync(process.argv[2] || "/tmp/chatnest-shot.json", JSON.stringify(model, null, 2));
