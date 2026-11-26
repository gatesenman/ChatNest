export type CatalogGroup = "messages" | "social" | "mail" | "work" | "ai" | "selling" | "other";

export type CatalogEntry = {
  id: string;
  name: string;
  url: string;
  color: string;
  icon: string;
  group: CatalogGroup;
  keepAwake: boolean;
  quiet: boolean;
  keywords: string;
  hint?: string;
  custom?: boolean;
};

export const GROUPS: { id: CatalogGroup | "all"; label: string }[] = [
  { id: "all", label: "All" },
  { id: "messages", label: "Messages" },
  { id: "mail", label: "Mail" },
  { id: "work", label: "Work" },
  { id: "ai", label: "AI" },
  { id: "social", label: "Social" },
  { id: "selling", label: "Selling" },
  { id: "other", label: "Other" },
];

export const CATALOG: CatalogEntry[] = [
  entry("whatsapp", "WhatsApp", "https://web.whatsapp.com/", "#25D366", "whatsapp", "messages", true, false, "wa chat"),
  entry("telegram", "Telegram", "https://web.telegram.org/a/", "#26A5E4", "telegram", "messages", true, false, "tg"),
  entry("messenger", "Messenger", "https://www.messenger.com/", "#0866FF", "messenger", "messages", true, false, "facebook fb"),
  entry("wechat", "WeChat", "https://web.wechat.com/", "#07C160", "wechat", "messages", true, false, "weixin"),
  entry("discord", "Discord", "https://discord.com/app", "#5865F2", "discord", "messages", true, false, "gaming"),
  entry("google-messages", "Google Messages", "https://messages.google.com/web/conversations", "#1A73E8", "google-messages", "messages", true, false, "sms android"),
  entry("whatsapp-business", "WhatsApp Business", "https://web.whatsapp.com/", "#128C7E", "whatsapp-business", "messages", true, false, "wab business shop"),
  entry("instagram", "Instagram", "https://www.instagram.com/direct/inbox/", "#FF0069", "instagram", "social", true, false, "ig dm"),
  entry("tiktok", "TikTok", "https://www.tiktok.com/messages", "#111111", "tiktok", "social", false, false, "douyin"),
  entry("x", "X", "https://x.com/messages", "#111111", "x", "social", false, false, "twitter"),
  entry("gmail", "Gmail", "https://mail.google.com/", "#EA4335", "gmail", "mail", true, true, "google mail inbox"),
  entry("outlook", "Outlook", "https://outlook.live.com/mail/", "#0F6CBD", "", "mail", true, true, "hotmail microsoft office"),
  entry("proton-mail", "Proton Mail", "https://mail.proton.me/", "#6D4AFF", "proton-mail", "mail", true, true, "protonmail"),
  entry("icloud-mail", "iCloud Mail", "https://www.icloud.com/mail", "#3693F3", "icloud-mail", "mail", false, true, "apple"),
  entry("teams", "Microsoft Teams", "https://teams.microsoft.com/v2/", "#5B5FC7", "", "work", true, true, "ms teams"),
  entry("slack", "Slack", "https://app.slack.com/client", "#4A154B", "slack", "work", true, true, "workspace"),
  entry("google-chat", "Google Chat", "https://mail.google.com/chat/", "#34A853", "google-chat", "work", true, true, "gchat hangouts"),
  entry("linkedin", "LinkedIn", "https://www.linkedin.com/messaging/", "#0A66C2", "", "work", false, true, "in jobs"),
  entry("meta-business", "Meta Business Suite", "https://business.facebook.com/latest/inbox", "#0467DF", "meta-business", "work", true, true, "facebook inbox pages"),
  entry("chatgpt", "ChatGPT", "https://chatgpt.com/", "#412991", "chatgpt", "ai", false, true, "openai gpt"),
  entry("claude", "Claude", "https://claude.ai/", "#D97757", "claude", "ai", false, true, "anthropic"),
  entry("gemini", "Gemini", "https://gemini.google.com/", "#8E75B2", "gemini", "ai", false, true, "google bard"),
  entry("perplexity", "Perplexity", "https://www.perplexity.ai/", "#1FB8CD", "perplexity", "ai", false, true, "search"),
  entry("copilot", "Microsoft Copilot", "https://copilot.microsoft.com/", "#4F6BED", "", "ai", false, true, "bing"),
  entry("deepseek", "DeepSeek", "https://chat.deepseek.com/", "#4D6BFE", "", "ai", false, true, "deep seek"),
  entry("grok", "Grok", "https://grok.com/", "#1A1A1A", "", "ai", false, true, "xai"),
  entry("shopee", "Shopee Seller", "https://seller.shopee.sg/", "#EE4D2D", "shopee", "selling", true, false, "shop", "Seller Centre URLs differ by country. Edit the URL if this is not your region."),
  entry("lazada", "Lazada Seller", "https://sellercenter.lazada.sg/", "#0F136D", "", "selling", true, false, "shop", "Seller Centre URLs differ by country. Edit the URL if this is not your region."),
  entry("tiktok-shop", "TikTok Shop", "https://seller.tiktok.com/", "#111111", "tiktok-shop", "selling", true, false, "seller", "Shop URLs differ by country. Edit the URL if this is not your region."),
  entry("temu", "Temu Seller", "https://seller.temu.com/", "#FB7701", "", "selling", true, false, "shop"),
  entry("carousell", "Carousell", "https://www.carousell.sg/", "#E23D3D", "", "selling", true, false, "marketplace", "The site is regional. Edit the URL if you sell somewhere else."),
  entry("custom", "Any website", "https://", "#5c574e", "", "other", false, false, "custom url", undefined, true),
];

function entry(
  id: string,
  name: string,
  url: string,
  color: string,
  _icon: string,
  group: CatalogGroup,
  keepAwake: boolean,
  quiet: boolean,
  keywords: string,
  hint?: string,
  custom?: boolean,
): CatalogEntry {
  return { id, name, url, color, icon: custom ? "" : id, group, keepAwake, quiet, keywords, hint, custom };
}

export function findCatalog(id: string): CatalogEntry | undefined {
  return CATALOG.find((item) => item.id === id);
}
