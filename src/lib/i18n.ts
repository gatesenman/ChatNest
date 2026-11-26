import { useEffect, useState } from "react";

export type Lang = "en" | "zh-CN";

const KEY = "chatnest.lang";

function detect(): Lang {
  try {
    const saved = localStorage.getItem(KEY);
    if (saved === "en" || saved === "zh-CN") return saved;
  } catch {
    /* private mode */
  }
  const lang = (navigator.language || "en").toLowerCase();
  return lang.startsWith("zh") ? "zh-CN" : "en";
}

let current: Lang = detect();
if (typeof document !== "undefined") document.documentElement.lang = current;

const STR: Record<string, Record<Lang, string>> = {
  paused: { en: "Paused", "zh-CN": "已暂停" },
  quietChip: { en: "Quiet hours", "zh-CN": "安静时段" },
  minimize: { en: "Minimize", "zh-CN": "最小化" },
  maximize: { en: "Maximize", "zh-CN": "最大化" },
  close: { en: "Close", "zh-CN": "关闭" },
  cycleTheme: { en: "{label}. {feel}. Click to switch theme.", "zh-CN": "{label}。{feel}。点击切换主题。" },
  addApp: { en: "Add an app", "zh-CN": "添加应用" },
  pauseAll: { en: "Pause everything", "zh-CN": "全部暂停" },
  resumeAll: { en: "Resume notifications", "zh-CN": "恢复通知" },
  settings: { en: "Settings", "zh-CN": "设置" },
  emptyTitle: { en: "All your chats, one window", "zh-CN": "所有聊天，一个窗口" },
  emptyBody: {
    en: "Pick from 190+ popular apps or add any website. Each app is its own login, stored only on this computer.",
    "zh-CN": "从 190 多个常用应用里挑，或添加任意网站。每个应用独立登录，只保存在这台电脑上。",
  },
  offTitle: { en: "{name} is turned off", "zh-CN": "{name} 已关闭" },
  offBody: {
    en: "Basic keeps two apps running. Swap this one in, or unlock Pro for every tile.",
    "zh-CN": "基础版同时只运行两个应用。换上这个，或解锁专业版以打开全部应用。",
  },
  swapIn: { en: "Swap into Basic", "zh-CN": "换进基础版" },
  yourPlan: { en: "Your plan", "zh-CN": "你的方案" },
  asleepTitle: { en: "{name} is asleep", "zh-CN": "{name} 在休眠" },
  asleepBody: {
    en: "It has been quiet, so {brand} unloaded it to save memory. The login stays in this tile’s private session.",
    "zh-CN": "它已经安静了一会儿，{brand} 把它卸掉以节省内存。登录仍留在这个应用自己的会话里。",
  },
  wake: { en: "Wake", "zh-CN": "唤醒" },
  loadTitle: { en: "{name} did not load", "zh-CN": "{name} 没有打开" },
  loadBody: {
    en: "The system webview reported {code}. ChatNest does not change the proxy, user agent, or TLS. Try again, or open it in your browser.",
    "zh-CN": "系统网页组件报告 {code}。ChatNest 没有改代理、用户代理或 TLS。可以重试，或用浏览器打开。",
  },
  loadBlocked: {
    en: "{name} will not sign in inside this window. Open it in your browser, or try again.",
    "zh-CN": "{name} 拒绝在这个窗口里登录。请用浏览器打开，或再试一次。",
  },
  tryAgain: { en: "Try again", "zh-CN": "重试" },
  openBrowser: { en: "Open in browser", "zh-CN": "在浏览器中打开" },
  previewBody: {
    en: "This browser view is the shell. The desktop app loads this address in its own system webview, with cookies that are not shared with any other tile.",
    "zh-CN": "这是外壳。桌面版会用系统网页组件单独打开这个地址，Cookie 不会和其他应用共用。",
  },
  sample: { en: "Sample tile for the layout. Remove it whenever you like.", "zh-CN": "这是布局用的示例应用，可以随时移除。" },
  opening: { en: "Opening {name}…", "zh-CN": "正在打开 {name}…" },
  boot: { en: "Opening ChatNest…", "zh-CN": "正在打开 ChatNest…" },
  retry: { en: "Retry", "zh-CN": "重试" },
  catalogLead: { en: "Sorted by global traffic (Tranco). The same app can be added twice, and you can also add any website.", "zh-CN": "按全球访问量（Tranco）排序。同一个应用可以加两次，也可以自己添加任意网站。" },
  search: { en: "Search chats, mail, AI…", "zh-CN": "搜索聊天、邮件、AI…" },
  searchLabel: { en: "Search apps", "zh-CN": "搜索应用" },
  noMatch: { en: "No apps match that search.", "zh-CN": "没有匹配的应用。" },
  addedCount: { en: "{count} added", "zh-CN": "已添加 {count}" },
  name: { en: "Name", "zh-CN": "名称" },
  address: { en: "Address", "zh-CN": "地址" },
  customColor: { en: "Custom colour", "zh-CN": "自定义颜色" },
  back: { en: "Back", "zh-CN": "返回" },
  addWebsite: { en: "Add website", "zh-CN": "添加网站" },
  networkMenu: { en: "Network & proxy…", "zh-CN": "网络与代理…" },
  networkTitle: { en: "Network for {name}", "zh-CN": "{name} 的网络" },
  networkLead: { en: "Give this app its own proxy or static IP. Other apps are not affected.", "zh-CN": "给这个应用单独设置代理或静态 IP，不影响其他应用。" },
  "proxyMode.system": { en: "Use system proxy", "zh-CN": "跟随系统代理" },
  "proxyMode.direct": { en: "Direct (no proxy)", "zh-CN": "直连（不走代理）" },
  "proxyMode.http": { en: "HTTP proxy", "zh-CN": "HTTP 代理" },
  "proxyMode.https": { en: "HTTPS proxy", "zh-CN": "HTTPS 代理" },
  "proxyMode.socks5": { en: "SOCKS5 proxy", "zh-CN": "SOCKS5 代理" },
  "proxyModeHint.system": { en: "Same as Windows settings (for example Clash).", "zh-CN": "和 Windows 设置一致（例如 Clash）。" },
  "proxyModeHint.direct": { en: "Ignore any system proxy for this app.", "zh-CN": "这个应用不走任何系统代理。" },
  "proxyModeHint.http": { en: "Plain HTTP proxy, optional login.", "zh-CN": "普通 HTTP 代理，可带账号密码。" },
  "proxyModeHint.https": { en: "HTTP proxy reached over TLS.", "zh-CN": "通过 TLS 连接的 HTTP 代理。" },
  "proxyModeHint.socks5": { en: "SOCKS5, optional username and password.", "zh-CN": "SOCKS5，可带用户名和密码。" },
  proxyHost: { en: "Host or IP", "zh-CN": "主机或 IP" },
  proxyPort: { en: "Port", "zh-CN": "端口" },
  proxyUser: { en: "Username", "zh-CN": "用户名" },
  proxyPass: { en: "Password", "zh-CN": "密码" },
  optional: { en: "Optional", "zh-CN": "可选" },
  proxyPassStored: { en: "Saved (leave empty to keep)", "zh-CN": "已保存（留空则不变）" },
  proxyClearPass: { en: "Remove the saved password", "zh-CN": "删除已保存的密码" },
  proxyNeedHost: { en: "Enter the proxy host or IP address.", "zh-CN": "请填写代理主机或 IP。" },
  proxyNeedPort: { en: "Enter a port between 1 and 65535.", "zh-CN": "请填写 1–65535 之间的端口。" },
  proxyTest: { en: "Test connection", "zh-CN": "测试连接" },
  proxyTesting: { en: "Testing…", "zh-CN": "正在测试…" },
  proxySave: { en: "Save and reload app", "zh-CN": "保存并重新加载" },
  proxySaving: { en: "Saving…", "zh-CN": "正在保存…" },
  proxySaved: { en: "Network saved. The app reloaded with the new route.", "zh-CN": "网络设置已保存，应用已按新线路重新加载。" },
  proxyExit: { en: "Works. Exit IP {ip}{country} · {ms} ms", "zh-CN": "连接成功。出口 IP：{ip}{country} · {ms} 毫秒" },
  proxyFailed: { en: "Couldn't connect: {error}", "zh-CN": "连接失败：{error}" },
  networkNote: { en: "Saving reloads this app. Logins stay. Passwords are kept in Windows Credential Manager, not in ChatNest's files.", "zh-CN": "保存后这个应用会重新加载，登录状态不受影响。密码保存在 Windows 凭据管理器里，不写入 ChatNest 的文件。" },
  "group.all": { en: "All", "zh-CN": "全部" },
  "group.messages": { en: "Chat", "zh-CN": "聊天" },
  "group.mail": { en: "Mail", "zh-CN": "邮件" },
  "group.work": { en: "Work", "zh-CN": "办公协作" },
  "group.ai": { en: "AI", "zh-CN": "AI" },
  "group.social": { en: "Social", "zh-CN": "社交" },
  "group.selling": { en: "Commerce & support", "zh-CN": "电商与客服" },
  "group.video": { en: "Video", "zh-CN": "视频与直播" },
  "group.music": { en: "Music", "zh-CN": "音乐" },
  "group.news": { en: "News", "zh-CN": "新闻阅读" },
  "group.cloud": { en: "Cloud", "zh-CN": "云存储" },
  "group.dev": { en: "Developer", "zh-CN": "开发者" },
  "group.design": { en: "Design", "zh-CN": "设计" },
  "group.finance": { en: "Finance", "zh-CN": "财务支付" },
  "group.education": { en: "Education", "zh-CN": "教育" },
  "group.travel": { en: "Travel", "zh-CN": "旅行出行" },
  "group.game": { en: "Games", "zh-CN": "游戏" },
  "group.life": { en: "Lifestyle", "zh-CN": "生活服务" },
  "group.search": { en: "Search", "zh-CN": "搜索" },
  "group.tools": { en: "Tools", "zh-CN": "软件工具" },
  "group.other": { en: "Other", "zh-CN": "其他" },
  catalogCount: { en: "{n} apps", "zh-CN": "{n} 款应用" },
  popOut: { en: "Open in its own window", "zh-CN": "弹出为独立窗口" },
  dockBack: { en: "Return to main window", "zh-CN": "回到主窗口" },
  poppedHint: { en: "Open in its own window", "zh-CN": "已在独立窗口中" },

  mute: { en: "Mute", "zh-CN": "静音" },
  unmute: { en: "Unmute", "zh-CN": "取消静音" },
  allowSleep: { en: "Allow sleep", "zh-CN": "允许休眠" },
  keepAwake: { en: "Keep awake", "zh-CN": "保持唤醒" },
  ignoreQuiet: { en: "Ignore quiet hours", "zh-CN": "不受安静时段影响" },
  includeQuiet: { en: "Include in quiet hours", "zh-CN": "加入安静时段" },
  reset: { en: "Reset", "zh-CN": "重置" },
  reload: { en: "Reload page", "zh-CN": "重新加载" },
  fresh: { en: "Fresh start", "zh-CN": "重新开始" },
  sleepNow: { en: "Sleep now", "zh-CN": "立即休眠" },
  openBrowserMenu: { en: "Open in your browser", "zh-CN": "在浏览器中打开" },
  memoryAbout: { en: "About {mb} MB", "zh-CN": "大约 {mb} MB" },
  memoryUnknown: { en: "Memory is counted per session when the system reports it.", "zh-CN": "系统能统计到时，按会话计算内存。" },
  save: { en: "Save", "zh-CN": "保存" },
  remove: { en: "Remove", "zh-CN": "移除" },
  confirmRemove: { en: "Confirm remove", "zh-CN": "确认移除" },
  emoji: { en: "Emoji tag", "zh-CN": "表情标签" },
  swapTitle: { en: "Basic keeps two apps", "zh-CN": "基础版只保留两个应用" },
  swapBody: {
    en: "{name} is on the sidebar, but only two tiles can run. Turn one off to use it, or unlock Pro.",
    "zh-CN": "{name} 已在侧栏，但只能同时运行两个。关掉一个来使用它，或解锁专业版。",
  },
  swapFor: { en: "Use {incoming} instead of {current}", "zh-CN": "用 {incoming} 替换 {current}" },
  lru: { en: "least recently used", "zh-CN": "最久未用" },
  seePro: { en: "See Pro", "zh-CN": "查看专业版" },
  leaveOff: { en: "Leave it turned off", "zh-CN": "保持关闭" },
  tabGeneral: { en: "General", "zh-CN": "通用" },
  tabNotifications: { en: "Notifications", "zh-CN": "通知" },
  tabAppearance: { en: "Appearance", "zh-CN": "外观" },
  tabPlan: { en: "Your plan", "zh-CN": "你的方案" },
  tabAbout: { en: "About", "zh-CN": "关于" },
  general: { en: "General", "zh-CN": "通用" },
  launch: { en: "Launch when the computer starts", "zh-CN": "开机时启动" },
  tray: { en: "Keep running in the tray when the window closes", "zh-CN": "关闭窗口后留在托盘" },
  sleepMinutes: { en: "Unload an app after this many minutes away (0 keeps them awake)", "zh-CN": "离开这么多分钟后卸载应用（0 表示一直保持）" },
  memoryLimit: { en: "Restart a background app that passes this many megabytes", "zh-CN": "后台应用超过这么多 MB 就重启" },
  sleepExplain: {
    en: "Every open tile stays loaded so badges can move, until it falls asleep. Keep-awake tiles never sleep. A background tile past the memory line is closed and opened again; its login stays in its private folder.",
    "zh-CN": "打开的应用会一直留着，角标才能更新，直到它休眠。设为保持唤醒的不会休眠。后台应用超过内存线会被关掉再打开，登录仍在它自己的文件夹里。",
  },
  shortcuts: { en: "Shortcuts", "zh-CN": "快捷键" },
  key19: { en: "Ctrl+1 through Ctrl+9 switch tiles", "zh-CN": "Ctrl+1 到 Ctrl+9 切换应用" },
  keyZoom: { en: "Ctrl+plus and Ctrl+minus zoom the active app", "zh-CN": "Ctrl+加号和 Ctrl+减号缩放当前应用" },
  keyZero: { en: "Ctrl+0 resets zoom", "zh-CN": "Ctrl+0 恢复缩放" },
  keyComma: { en: "Ctrl+comma opens settings", "zh-CN": "Ctrl+逗号打开设置" },
  keyDrag: { en: "Drag a tile to reorder it. Right-click for mute, emoji, and sleep.", "zh-CN": "拖动应用可排序。右键可静音、加表情、休眠。" },
  notifLead: { en: "Counts keep updating while notifications are quiet. Popups and the chime do not.", "zh-CN": "安静时数字仍会更新，弹窗和提示音不会。" },
  resumeEverything: { en: "Resume everything", "zh-CN": "全部恢复" },
  pauseEverything: { en: "Pause everything", "zh-CN": "全部暂停" },
  pauseHour: { en: "Pause for one hour", "zh-CN": "暂停一小时" },
  fitWidth: { en: "Fit wide pages to the window (zoom out a little instead of a sideways scrollbar)", "zh-CN": "页面自动适应窗口宽度（略微缩小，避免横向滚动条）" },
  chime: { en: "Play a short chime", "zh-CN": "播放短提示音" },

  inboxTitle: { en: "Message center", "zh-CN": "消息中心" },
  inboxLead: { en: "{n} unread across your apps.", "zh-CN": "各应用共有 {n} 条未读。" },
  inboxEmpty: { en: "No messages yet. Notifications from every app will land here.", "zh-CN": "还没有消息。各应用的通知都会汇总到这里。" },
  markAllRead: { en: "Mark all read", "zh-CN": "全部已读" },
  clearInbox: { en: "Clear", "zh-CN": "清空" },
  aiDigest: { en: "AI digest", "zh-CN": "智能摘要" },
  retryDirect: { en: "Retry without proxy", "zh-CN": "用直连重试" },
  assistant: { en: "Page assistant", "zh-CN": "页面助手" },
  assistantLead: { en: "Working on {name}. Summarize, translate, or draft a reply.", "zh-CN": "当前应用：{name}。可以总结页面、翻译或起草回复。" },
  assistantSetup: { en: "Turn on AI in Settings and add an API key to generate text. The buttons stay available so you can set this up when you want.", "zh-CN": "在设置中打开 AI 并填写密钥后才能生成文字。功能入口已就绪，可随时配置。" },
  assistantPlaceholder: { en: "The result will appear here. You can copy it or insert it into the page.", "zh-CN": "结果会显示在这里，可以复制或插入到当前页面。" },
  assistantNoTile: { en: "Open an app first.", "zh-CN": "请先打开一个应用。" },
  summarizePage: { en: "Summarize", "zh-CN": "总结此页" },
  translatePage: { en: "Translate", "zh-CN": "翻译" },
  draftReply: { en: "Draft a reply", "zh-CN": "拟一份回复" },
  copy: { en: "Copy", "zh-CN": "复制" },
  copied: { en: "Copied.", "zh-CN": "已复制。" },
  insertPage: { en: "Insert into page", "zh-CN": "插入页面" },
  inserted: { en: "Inserted, or copied if the page has no text field.", "zh-CN": "已插入；如果页面没有输入框则已复制。" },
  tabAi: { en: "AI", "zh-CN": "AI" },
  aiLead: { en: "Optional. Works with any OpenAI-compatible API (OpenAI, DeepSeek, a local Ollama server, and others). Left off until you add a key.", "zh-CN": "可选。兼容 OpenAI 接口（OpenAI、DeepSeek、本地 Ollama 等）。默认关闭，填入密钥后才启用。" },
  aiEnabled: { en: "Enable the AI assistant", "zh-CN": "启用 AI 助手" },
  aiBaseUrl: { en: "API base URL", "zh-CN": "接口地址" },
  aiModel: { en: "Model", "zh-CN": "模型" },
  aiKey: { en: "API key", "zh-CN": "API 密钥" },
  aiKeySet: { en: "A key is already saved. Type a new one to replace it.", "zh-CN": "已保存过密钥。输入新密钥即可替换。" },
  aiKeyPlaceholder: { en: "Will be stored in Windows Credential Manager", "zh-CN": "将保存在 Windows 凭据管理器中" },
  aiPrivacy: { en: "The key is never written to state.json or the log. ChatNest only sends page text or notification text when you click a button.", "zh-CN": "密钥不会写入配置文件或日志。只有你点了按钮，才会把页面文字或通知发给接口。" },
  quietHours: { en: "Quiet hours", "zh-CN": "安静时段" },
  useQuiet: { en: "Use quiet hours", "zh-CN": "启用安静时段" },
  from: { en: "From", "zh-CN": "从" },
  until: { en: "Until", "zh-CN": "到" },
  weekends: { en: "Also stay quiet all weekend", "zh-CN": "周末全天安静" },
  quietApps: { en: "Apps that go quiet", "zh-CN": "进入安静的应用" },
  addFirst: { en: "Add an app first.", "zh-CN": "请先添加一个应用。" },
  sidebarColor: { en: "Sidebar colour", "zh-CN": "侧栏颜色" },
  themeLead: { en: "Click the logo in the sidebar to cycle these. The websites themselves keep their own look.", "zh-CN": "点击侧栏标志可轮换这些主题。网站本身的外观不变。" },
  language: { en: "Language", "zh-CN": "语言" },
  languageLead: { en: "Follows this computer unless you pick one.", "zh-CN": "默认跟随这台电脑，也可以在这里改。" },
  planPro: { en: "Pro is on for this computer.", "zh-CN": "这台电脑已解锁专业版。" },
  planTrial: { en: "Trial · {days} left. No account, no card.", "zh-CN": "试用 · 还剩 {days}。不用账号，也不用银行卡。" },
  planBasic: { en: "Basic · 2 apps, Classic theme.", "zh-CN": "基础版 · 2 个应用，经典主题。" },
  basic: { en: "Basic", "zh-CN": "基础版" },
  free: { en: "Free", "zh-CN": "免费" },
  pro: { en: "Pro", "zh-CN": "专业版" },
  offline: { en: "Offline unlock", "zh-CN": "离线解锁" },
  b1: { en: "2 apps of your choice", "zh-CN": "任选 2 个应用" },
  b2: { en: "Notifications and unread counts", "zh-CN": "通知和未读数" },
  b3: { en: "Mute, pause, and quiet hours", "zh-CN": "静音、暂停和安静时段" },
  b4: { en: "Smart sleep", "zh-CN": "智能休眠" },
  b5: { en: "Classic theme", "zh-CN": "经典主题" },
  p1: { en: "Unlimited apps and accounts", "zh-CN": "不限应用和账号" },
  p2: { en: "All 6 colour themes", "zh-CN": "全部 6 种颜色主题" },
  p3: { en: "Everything in Basic", "zh-CN": "包含基础版的全部功能" },
  licenseNote: {
    en: "Licensing here is a local stub. A key that starts with {prefix} unlocks Pro on this computer only. There is no payment and nothing leaves the machine.",
    "zh-CN": "这里的许可是本地占位。以 {prefix} 开头的密钥只在这台电脑上解锁专业版。没有付款，也不会把任何东西发出去。",
  },
  removeLicense: { en: "Remove from this computer", "zh-CN": "从这台电脑移除" },
  licenseKey: { en: "License key", "zh-CN": "许可密钥" },
  activate: { en: "Activate", "zh-CN": "激活" },
  previewBasic: { en: "Preview Basic limits", "zh-CN": "预览基础版限制" },
  restoreTrial: { en: "Restore the 30-day trial", "zh-CN": "恢复 30 天试用" },
  aboutVersion: { en: "Version {version}. No account. Tiles, settings, and each site’s cookies live in this computer’s app data.", "zh-CN": "版本 {version}。没有账号。应用、设置和每个网站的 Cookie都在这台电脑的应用数据里。" },
  aboutIcons: {
    en: "Built with Tauri 2 so Windows uses the system WebView2 and Mac uses WebKit. Each app tile uses that service’s own icon, saved in the app. A website you add keeps a copy of its favicon, or a letter if the site has none. {brand} is not affiliated with those services.",
    "zh-CN": "用 Tauri 2 构建，Windows 使用系统 WebView2，Mac 使用 WebKit。每个应用用的是该服务自己的图标，并随应用保存。你添加的网站会留下一份它的站点图标，没有的话就用字母。{brand} 与这些服务没有隶属关系。",
  },
  aboutDrop: { en: "Drag photos and files straight into a chat. The site receives the drop; {brand} does not upload it.", "zh-CN": "把照片和文件直接拖进聊天。网站收到文件，{brand} 不会上传它。" },
  added: { en: "Added {name}. Sign in on its own page — the login stays on this computer.", "zh-CN": "已添加 {name}。在它自己的页面登录，登录信息只留在这台电脑上。" },
  proTheme: { en: "That colour theme is part of Pro. Classic stays free.", "zh-CN": "这个颜色主题属于专业版。经典主题仍然免费。" },
  proRemoved: { en: "Pro was removed from this computer.", "zh-CN": "已从这台电脑移除专业版。" },
  day: { en: "1 day", "zh-CN": "1 天" },
  days: { en: "{n} days", "zh-CN": "{n} 天" },
  "theme.classic": { en: "Classic", "zh-CN": "经典" },
  "theme.ocean": { en: "Ocean", "zh-CN": "海洋" },
  "theme.forest": { en: "Forest", "zh-CN": "森林" },
  "theme.lavender": { en: "Lavender", "zh-CN": "薰衣草" },
  "theme.sakura": { en: "Sakura", "zh-CN": "樱花" },
  "theme.paper": { en: "Paper", "zh-CN": "纸本" },
  "feel.classic": { en: "Dark & orange", "zh-CN": "深色与橙色" },
  "feel.ocean": { en: "Calm blue", "zh-CN": "沉静的蓝" },
  "feel.forest": { en: "Soft green", "zh-CN": "柔和的绿" },
  "feel.lavender": { en: "Gentle purple", "zh-CN": "淡雅的紫" },
  "feel.sakura": { en: "Light pink", "zh-CN": "浅粉" },
  "feel.paper": { en: "Light", "zh-CN": "浅色" },
};

export function translate(lang: Lang, key: string, vars?: Record<string, string | number>): string {
  const row = STR[key];
  let text = row ? row[lang] : key;
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      text = text.replaceAll(`{${name}}`, String(value));
    }
  }
  return text;
}

export function setLang(lang: Lang) {
  current = lang;
  try {
    localStorage.setItem(KEY, lang);
  } catch {
    /* ignore */
  }
  if (typeof document !== "undefined") document.documentElement.lang = lang;
  window.dispatchEvent(new Event("chatnest-lang"));
}

export function useT() {
  const [lang, setLangState] = useState<Lang>(current);
  useEffect(() => {
    const onChange = () => setLangState(current);
    window.addEventListener("chatnest-lang", onChange);
    return () => window.removeEventListener("chatnest-lang", onChange);
  }, []);
  const t = (key: string, vars?: Record<string, string | number>) => translate(lang, key, vars);
  return { lang, t, setLang };
}
