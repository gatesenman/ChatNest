/**
 * First-screen ordering for the Add App catalog.
 *
 * The catalog itself stays sorted by blended rank (Tranco + NetAPI China, see
 * catalog-data.json meta). For the default "All" view we lead with a short
 * hand-picked list of popular apps (interleaving global and China apps when the
 * UI is Chinese), then continue by rank while capping how many products of one
 * brand family (e.g. *.google.com) can appear near the top.
 */
type Orderable = { id: string; url: string; iconHost?: string; rank?: number; custom?: boolean };

/** Popular global apps, in display order. */
export const FEATURED_GLOBAL = [
  "whatsapp", "gmail", "chatgpt", "telegram", "youtube", "instagram", "tiktok", "facebook",
  "x", "outlook", "linkedin", "discord", "amazon", "netflix", "teams", "zoom", "gemini",
  "claude", "slack", "github", "spotify", "notion", "messenger", "deepseek",
];

/** Popular China apps, in display order. */
export const FEATURED_CHINA = [
  "wechat", "taobao", "douyin", "alipay", "jd", "pinduoduo", "weibo", "bilibili", "feishu",
  "dingtalk", "xiaohongshu", "qq-mail", "baidu", "zhihu", "meituan", "kuaishou",
  "tencent-meeting", "doubao", "kimi", "iqiyi", "youku",
];

const SECOND_LEVEL = new Set(["com", "net", "org", "gov", "edu", "ac", "co", "or", "ne", "go"]);

/** Registrable-domain-ish key so products of one brand (docs.google.com, mail.google.com) group together. */
export function familyKey(entry: Orderable): string {
  let host = entry.iconHost ?? "";
  if (!host) {
    try {
      host = new URL(entry.url).hostname;
    } catch {
      host = "";
    }
  }
  const parts = host.toLowerCase().replace(/^www\./, "").split(".").filter(Boolean);
  if (parts.length <= 2) return parts.join(".");
  const sld = parts[parts.length - 2];
  const take = SECOND_LEVEL.has(sld) && parts[parts.length - 1].length === 2 ? 3 : 2;
  return parts.slice(-take).join(".");
}

function interleave(a: string[], b: string[]): string[] {
  const out: string[] = [];
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if (i < a.length) out.push(a[i]);
    if (i < b.length) out.push(b[i]);
  }
  return out;
}

/** Cap brand families within the first `head` rows; the overflow keeps rank order after it. */
export function capFamilies<T extends Orderable>(list: T[], perFamily = 2, head = 120, already: Orderable[] = []): T[] {
  const out: T[] = [];
  const deferred: T[] = [];
  const seen = new Map<string, number>();
  for (const entry of already) {
    const key = familyKey(entry);
    seen.set(key, (seen.get(key) ?? 0) + 1);
  }
  let i = 0;
  for (; i < list.length && out.length < head; i++) {
    const entry = list[i];
    const key = entry.custom ? `custom:${entry.id}` : familyKey(entry);
    const n = seen.get(key) ?? 0;
    if (n >= perFamily) {
      deferred.push(entry);
      continue;
    }
    seen.set(key, n + 1);
    out.push(entry);
  }
  return out.concat(deferred, list.slice(i));
}

/** Order for the default "All" view: custom action, featured apps, then rank with family caps. */
export function orderForAll<T extends Orderable>(list: T[], lang: string): T[] {
  const byId = new Map(list.map((entry) => [entry.id, entry]));
  // Douyin and TikTok are the same product family; Chinese leads with 抖音, English with TikTok.
  const china = lang === "zh-CN" ? FEATURED_CHINA : FEATURED_CHINA.filter((id) => id !== "douyin").slice(0, 8);
  const global = lang === "zh-CN" ? FEATURED_GLOBAL.filter((id) => id !== "tiktok") : FEATURED_GLOBAL;
  const picks = lang === "zh-CN" ? interleave(china, global) : interleave(global, china);
  const lead: T[] = list.filter((entry) => entry.custom);
  const used = new Set(lead.map((entry) => entry.id));
  for (const id of picks) {
    const entry = byId.get(id);
    if (entry && !used.has(id)) {
      lead.push(entry);
      used.add(id);
    }
  }
  const rest = list.filter((entry) => !used.has(entry.id));
  return lead.concat(capFamilies(rest, 2, 120, lead.filter((entry) => !entry.custom)));
}
