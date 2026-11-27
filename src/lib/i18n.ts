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
  quietChip: { en: "Quiet hours", "zh-CN": "免打扰时段" },
  minimize: { en: "Minimize", "zh-CN": "最小化" },
  maximize: { en: "Maximize", "zh-CN": "最大化" },
  close: { en: "Close", "zh-CN": "关闭" },
  cycleTheme: { en: "{label}. {feel}. Click to switch theme.", "zh-CN": "当前主题：{label}（{feel}）。点击可切换。" },
  addApp: { en: "Add an app", "zh-CN": "添加应用" },
  pauseAll: { en: "Pause all notifications", "zh-CN": "暂停全部通知" },
  resumeAll: { en: "Resume notifications", "zh-CN": "恢复通知" },
  settings: { en: "Settings", "zh-CN": "设置" },
  emptyTitle: { en: "Your apps, together in one window", "zh-CN": "常用应用，集中在一个窗口" },
  emptyBody: {
    en: "Pick from the catalog, or add any website. Each app signs in on its own, and everything stays on this computer.",
    "zh-CN": "从目录中选择应用，或自行添加网站。各应用单独登录，数据只保存在这台电脑上。",
  },
  starterLead: { en: "Or start with these", "zh-CN": "也可以先添加这些常用应用" },
  offTitle: { en: "{name} is turned off", "zh-CN": "{name} 已停用" },
  offBody: {
    en: "Basic keeps two apps running. Switch this one in, or unlock Pro to run every tile.",
    "zh-CN": "基础版同时可运行两个应用。请替换其中一个，或升级专业版以运行全部应用。",
  },
  swapIn: { en: "Switch to this app", "zh-CN": "切换到此应用" },
  yourPlan: { en: "Your plan", "zh-CN": "当前方案" },
  asleepTitle: { en: "{name} is asleep", "zh-CN": "{name} 已休眠" },
  asleepBody: {
    en: "This app has been idle, so {brand} unloaded it to save memory. The login remains in this tile’s private session.",
    "zh-CN": "该应用较长时间无活动，{brand} 已将其卸载以节省内存。登录状态仍保留在本应用的独立会话中。",
  },
  wake: { en: "Wake", "zh-CN": "唤醒" },
  loadTitle: { en: "{name} did not load", "zh-CN": "{name} 未能打开" },
  loadBody: {
    en: "The system webview reported {code}. You can try again, or open it in your browser.",
    "zh-CN": "系统网页组件返回 {code}。请重试，或在浏览器中打开。",
  },
  loadBlocked: {
    en: "{name} will not sign in inside this window. Open it in your browser, or try again.",
    "zh-CN": "{name} 无法在此窗口中登录。请在浏览器中打开，或稍后重试。",
  },
  tryAgain: { en: "Try again", "zh-CN": "重试" },
  openBrowser: { en: "Open in browser", "zh-CN": "在浏览器中打开" },
  previewBody: {
    en: "This is the shell preview. The desktop app opens this address in its own system webview, with cookies that are not shared with other tiles.",
    "zh-CN": "当前为界面预览。桌面端将使用系统网页组件单独打开此地址，Cookie 不与其他应用共享。",
  },
  sample: { en: "Sample tile for layout. You can remove it at any time.", "zh-CN": "此为布局示例应用，可随时移除。" },
  opening: { en: "Opening {name}…", "zh-CN": "正在打开 {name}…" },
  boot: { en: "Opening ChatNest…", "zh-CN": "正在启动 ChatNest…" },
  retry: { en: "Retry", "zh-CN": "重试" },
  catalogLead: { en: "Popular apps first, then ranked by traffic (Tranco and NetAPI China), covering widely used sites in China and worldwide. You can add the same app more than once, or any website of your own.", "zh-CN": "首屏为国内外热门应用，其余按综合访问量（Tranco 与 NetAPI 中国榜单）排序。同一应用可重复添加，亦可自行添加网站。" },
  search: { en: "Search by name, pinyin or URL", "zh-CN": "搜索应用，支持拼音、英文名或网址" },
  searchLabel: { en: "Search apps", "zh-CN": "搜索应用" },
  noMatch: { en: "No apps match this search.", "zh-CN": "未找到匹配的应用。" },
  addedCount: { en: "{count} added", "zh-CN": "已添加 {count}" },
  customSub: { en: "Add any URL", "zh-CN": "添加任意网址" },
  name: { en: "Name", "zh-CN": "名称" },
  address: { en: "Address", "zh-CN": "地址" },
  customColor: { en: "Custom colour", "zh-CN": "自定义颜色" },
  back: { en: "Back", "zh-CN": "返回" },
  addWebsite: { en: "Add website", "zh-CN": "添加网站" },
  networkMenu: { en: "Network and proxy…", "zh-CN": "网络与代理…" },
  networkTitle: { en: "Network for {name}", "zh-CN": "{name} 的网络设置" },
  networkLead: { en: "Assign this app its own proxy or static IP. Other apps are not affected.", "zh-CN": "可为本应用单独设置代理或静态 IP，不影响其他应用。" },
  "proxyMode.system": { en: "Use system proxy", "zh-CN": "使用系统代理" },
  "proxyMode.direct": { en: "Direct (no proxy)", "zh-CN": "直连（不使用代理）" },
  "proxyMode.http": { en: "HTTP proxy", "zh-CN": "HTTP 代理" },
  "proxyMode.https": { en: "HTTPS proxy", "zh-CN": "HTTPS 代理" },
  "proxyMode.socks5": { en: "SOCKS5 proxy", "zh-CN": "SOCKS5 代理" },
  "proxyModeHint.system": { en: "Same as Windows settings (for example, Clash).", "zh-CN": "与 Windows 系统代理一致（例如 Clash）。" },
  "proxyModeHint.direct": { en: "Ignore any system proxy for this app.", "zh-CN": "此应用不使用系统代理。" },
  "proxyModeHint.http": { en: "Standard HTTP proxy, with optional credentials.", "zh-CN": "标准 HTTP 代理，可选填账号和密码。" },
  "proxyModeHint.https": { en: "HTTP proxy reached over TLS.", "zh-CN": "通过 TLS 连接的 HTTP 代理。" },
  "proxyModeHint.socks5": { en: "SOCKS5, with optional username and password.", "zh-CN": "SOCKS5 代理，可选填用户名和密码。" },
  proxyHost: { en: "Host or IP", "zh-CN": "主机或 IP" },
  proxyPort: { en: "Port", "zh-CN": "端口" },
  proxyUser: { en: "Username", "zh-CN": "用户名" },
  proxyPass: { en: "Password", "zh-CN": "密码" },
  optional: { en: "Optional", "zh-CN": "可选" },
  proxyPassStored: { en: "Saved (leave empty to keep)", "zh-CN": "已保存（留空则保持不变）" },
  proxyClearPass: { en: "Remove the saved password", "zh-CN": "删除已保存的密码" },
  proxyNeedHost: { en: "Enter the proxy host or IP address.", "zh-CN": "请填写代理主机或 IP 地址。" },
  proxyNeedPort: { en: "Enter a port between 1 and 65535.", "zh-CN": "请填写 1–65535 之间的端口。" },
  proxyTest: { en: "Test connection", "zh-CN": "测试连接" },
  proxyTesting: { en: "Testing…", "zh-CN": "正在测试…" },
  proxySave: { en: "Save and reload", "zh-CN": "保存并重新加载" },
  proxySaving: { en: "Saving…", "zh-CN": "正在保存…" },
  proxySaved: { en: "Network settings saved. The app reloaded with the new route.", "zh-CN": "网络设置已保存，应用已按新线路重新加载。" },
  proxyExit: { en: "Connected. Exit IP {ip}{country} · {ms} ms", "zh-CN": "连接成功。出口 IP：{ip}{country} · {ms} 毫秒" },
  proxyFailed: { en: "Connection failed: {error}", "zh-CN": "连接失败：{error}" },
  networkNote: { en: "Saving reloads this app. Sign-ins are kept. Passwords are stored in Windows Credential Manager, not in ChatNest files.", "zh-CN": "保存后将重新加载此应用，登录状态不受影响。密码保存在 Windows 凭据管理器中，不会写入 ChatNest 文件。" },
  "group.all": { en: "All", "zh-CN": "全部" },
  "group.messages": { en: "Chat", "zh-CN": "聊天" },
  "group.mail": { en: "Mail", "zh-CN": "邮件" },
  "group.work": { en: "Work", "zh-CN": "办公协作" },
  "group.ai": { en: "AI", "zh-CN": "AI 助手" },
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
  "group.shopping": { en: "Shopping", "zh-CN": "购物零售" },
  "group.sports": { en: "Sports", "zh-CN": "体育" },
  "group.bank": { en: "Banking & insurance", "zh-CN": "银行保险" },
  "group.health": { en: "Health", "zh-CN": "医疗健康" },
  "group.auto": { en: "Automotive", "zh-CN": "汽车" },
  "group.realestate": { en: "Real estate & home", "zh-CN": "房产家居" },
  "group.gov": { en: "Government & public services", "zh-CN": "政务与公共服务" },
  "group.tech": { en: "Technology", "zh-CN": "科技数码" },
  "group.business": { en: "Company sites", "zh-CN": "企业官网" },
  "group.other": { en: "Other", "zh-CN": "其他" },
  catalogCount: { en: "{n} apps", "zh-CN": "共 {n} 款" },
  catalogColType: { en: "Categories", "zh-CN": "分类" },
  catalogColApps: { en: "Apps", "zh-CN": "具体的应用" },
  publishApp: { en: "Publish as a desktop app", "zh-CN": "发布为桌面应用" },
  publishedTo: { en: "Published to {path}", "zh-CN": "已发布到 {path}" },
  publishFailed: { en: "Could not publish this app: {error}", "zh-CN": "无法发布该应用：{error}" },
  popOut: { en: "Open in its own window", "zh-CN": "在独立窗口中打开" },
  dockBack: { en: "Return to the main window", "zh-CN": "返回主窗口" },
  poppedHint: { en: "Open in its own window", "zh-CN": "已在独立窗口中运行" },

  mute: { en: "Mute", "zh-CN": "静音" },
  unmute: { en: "Unmute", "zh-CN": "取消静音" },
  allowSleep: { en: "Allow sleep", "zh-CN": "允许休眠" },
  keepAwake: { en: "Keep awake", "zh-CN": "保持唤醒" },
  ignoreQuiet: { en: "Ignore quiet hours", "zh-CN": "不受免打扰时段限制" },
  includeQuiet: { en: "Include in quiet hours", "zh-CN": "纳入免打扰时段" },
  reset: { en: "Reset", "zh-CN": "重置" },
  reload: { en: "Reload page", "zh-CN": "重新加载" },
  fresh: { en: "Start over", "zh-CN": "重新开始" },
  sleepNow: { en: "Sleep now", "zh-CN": "立即休眠" },
  openBrowserMenu: { en: "Open in your browser", "zh-CN": "在浏览器中打开" },
  memoryAbout: { en: "About {mb} MB", "zh-CN": "约 {mb} MB" },
  memoryUnknown: { en: "Memory is counted per session when the system reports it.", "zh-CN": "在系统可统计时，按会话计算内存占用。" },
  save: { en: "Save", "zh-CN": "保存" },
  remove: { en: "Remove", "zh-CN": "移除" },
  confirmRemove: { en: "Confirm removal", "zh-CN": "确认移除" },
  emoji: { en: "Emoji tag", "zh-CN": "表情标签" },
  swapTitle: { en: "Basic keeps two apps", "zh-CN": "基础版同时保留两个应用" },
  swapBody: {
    en: "{name} is on the sidebar, but only two tiles can run. Turn one off to use it, or unlock Pro.",
    "zh-CN": "{name} 已在侧栏中，但基础版同时只能运行两个应用。请关闭其中一个后再使用，或升级专业版。",
  },
  swapFor: { en: "Use {incoming} instead of {current}", "zh-CN": "用 {incoming} 替换 {current}" },
  lru: { en: "least recently used", "zh-CN": "最久未使用" },
  seePro: { en: "View Pro", "zh-CN": "查看专业版" },
  leaveOff: { en: "Leave it turned off", "zh-CN": "保持停用" },
  tabGeneral: { en: "General", "zh-CN": "通用" },
  tabNotifications: { en: "Notifications", "zh-CN": "通知" },
  tabAppearance: { en: "Appearance", "zh-CN": "外观" },
  tabPlan: { en: "Your plan", "zh-CN": "方案" },
  tabAbout: { en: "About", "zh-CN": "关于" },
  general: { en: "General", "zh-CN": "通用" },
  launch: { en: "Start when the computer starts", "zh-CN": "开机时启动" },
  tray: { en: "Keep running in the tray when the window closes", "zh-CN": "关闭窗口后继续在托盘中运行" },
  sleepMinutes: { en: "Unload an app after this many minutes idle (0 keeps them awake)", "zh-CN": "空闲达到指定分钟后卸载应用（0 表示保持运行）" },
  memoryLimit: { en: "Restart a background app that exceeds this many megabytes", "zh-CN": "后台应用内存超过该阈值时自动重启" },
  sleepExplain: {
    en: "Open tiles stay loaded so badges can update, until they fall asleep. Keep-awake tiles never sleep. A background tile past the memory limit is closed and reopened; its login stays in its private folder.",
    "zh-CN": "已打开的应用会保持加载，以便更新未读标记，直至进入休眠。设为保持唤醒的应用不会休眠。后台应用超出内存上限时将关闭并重新打开，登录状态仍保留在其独立目录中。",
  },
  shortcuts: { en: "Shortcuts", "zh-CN": "快捷键" },
  key19: { en: "Ctrl+1 through Ctrl+9 switch tiles", "zh-CN": "Ctrl+1 至 Ctrl+9 切换应用" },
  keyZoom: { en: "Ctrl+plus and Ctrl+minus zoom the active app", "zh-CN": "Ctrl+加号 / 减号缩放当前应用" },
  keyZero: { en: "Ctrl+0 resets zoom", "zh-CN": "Ctrl+0 恢复默认缩放" },
  keyComma: { en: "Ctrl+comma opens settings", "zh-CN": "Ctrl+逗号打开设置" },
  keyDrag: { en: "Drag a tile to reorder it. Right-click for mute, emoji, and sleep.", "zh-CN": "拖动应用可调整顺序。右键可设置静音、表情和休眠。" },
  notifLead: { en: "Unread counts still update while notifications are quiet. Pop-ups and the chime do not.", "zh-CN": "免打扰期间未读数字仍会更新，弹窗和提示音不会发出。" },
  resumeEverything: { en: "Resume all notifications", "zh-CN": "恢复全部通知" },
  pauseEverything: { en: "Pause all notifications", "zh-CN": "暂停全部通知" },
  pauseHour: { en: "Pause for one hour", "zh-CN": "暂停一小时" },
  fitWidth: { en: "Fit wide pages to the window (zoom out slightly instead of a horizontal scrollbar)", "zh-CN": "宽页面自动适应窗口宽度（略微缩小，避免出现横向滚动条）" },
  chime: { en: "Play a short chime", "zh-CN": "播放短提示音" },

  inboxTitle: { en: "Messages", "zh-CN": "消息" },
  inboxLead: { en: "{n} unread across your apps.", "zh-CN": "各应用未读合计 {n} 条。" },
  inboxEmpty: { en: "No messages yet. Notifications from every app will appear here.", "zh-CN": "暂无消息。各应用的通知将汇总于此。" },
  messagesTitle: { en: "Messages", "zh-CN": "消息" },
  messagesLead: { en: "{n} unread. Notifications and in-app messages, grouped by type and account.", "zh-CN": "未读 {n} 条。通知与站内信按应用类型和账号排列。" },
  messagesEmpty: { en: "Nothing has been captured yet. When an app posts a notification or an in-app message, it will appear here.", "zh-CN": "尚未捕获到消息。应用发出的通知或站内信会显示在这里。" },
  messagesEmptyAccount: { en: "No messages for this account yet.", "zh-CN": "此账号暂无消息。" },
  messagesPickAccount: { en: "Select an account to see its messages.", "zh-CN": "请选择一个账号以查看消息。" },
  messagesNoAccount: { en: "No accounts in this category yet. Add an app from the catalog.", "zh-CN": "此分类下还没有账号。请先从目录添加应用。" },
  messagesColType: { en: "App type", "zh-CN": "应用类型" },
  messagesColAccount: { en: "Account", "zh-CN": "账号" },
  messagesColBody: { en: "Messages", "zh-CN": "具体消息" },
  messagesSourceNotification: { en: "Desktop notification", "zh-CN": "桌面通知" },
  messagesSourceInpage: { en: "In-app message", "zh-CN": "站内信" },
  messagesSourcePush: { en: "Push", "zh-CN": "推送" },
  markAllRead: { en: "Mark all as read", "zh-CN": "全部标为已读" },
  clearInbox: { en: "Clear", "zh-CN": "清空" },
  aiDigest: { en: "AI digest", "zh-CN": "智能摘要" },
  retryDirect: { en: "Retry without a proxy", "zh-CN": "使用直连重试" },
  assistant: { en: "Page assistant", "zh-CN": "页面助手" },
  assistantLead: { en: "Working on {name}. Summarize, translate, or draft a reply.", "zh-CN": "当前应用：{name}。可总结页面、翻译或起草回复。" },
  assistantSetup: { en: "Turn on AI in Settings and add an API key to generate text. These actions stay visible so you can set this up when you are ready.", "zh-CN": "请在设置中启用 AI 并填写密钥后再生成文字。功能入口已就绪，可随时配置。" },
  assistantPlaceholder: { en: "The result will appear here. You can copy it or insert it into the page.", "zh-CN": "结果将显示在此处，可复制或插入到当前页面。" },
  assistantNoTile: { en: "Open an app first.", "zh-CN": "请先打开一个应用。" },
  summarizePage: { en: "Summarize this page", "zh-CN": "总结此页" },
  translatePage: { en: "Translate", "zh-CN": "翻译" },
  draftReply: { en: "Draft a reply", "zh-CN": "起草回复" },
  copy: { en: "Copy", "zh-CN": "复制" },
  copied: { en: "Copied.", "zh-CN": "已复制。" },
  insertPage: { en: "Insert into the page", "zh-CN": "插入到页面" },
  inserted: { en: "Inserted, or copied if the page has no text field.", "zh-CN": "已插入；若页面没有输入框，则已复制到剪贴板。" },
  tabAi: { en: "AI", "zh-CN": "AI" },
  aiLead: { en: "Optional. Works with any OpenAI-compatible API (OpenAI, DeepSeek, a local Ollama server, and others). It stays off until you add a key.", "zh-CN": "可选功能。兼容 OpenAI 接口（OpenAI、DeepSeek、本地 Ollama 等）。默认关闭，填写密钥后启用。" },
  aiEnabled: { en: "Enable the AI assistant", "zh-CN": "启用 AI 助手" },
  aiBaseUrl: { en: "API base URL", "zh-CN": "接口地址" },
  aiModel: { en: "Model", "zh-CN": "模型" },
  aiKey: { en: "API key", "zh-CN": "API 密钥" },
  aiKeySet: { en: "A key is already saved. Enter a new one to replace it.", "zh-CN": "已保存密钥。输入新密钥即可替换。" },
  aiKeyPlaceholder: { en: "Stored in Windows Credential Manager", "zh-CN": "将保存在 Windows 凭据管理器中" },
  aiPrivacy: { en: "The key is never written to state.json or the log. ChatNest sends page or notification text only when you click a button.", "zh-CN": "密钥不会写入配置文件或日志。仅在点击相应按钮时，才会向接口发送页面或通知文本。" },
  quietHours: { en: "Quiet hours", "zh-CN": "免打扰时段" },
  useQuiet: { en: "Use quiet hours", "zh-CN": "启用免打扰时段" },
  from: { en: "From", "zh-CN": "开始" },
  until: { en: "Until", "zh-CN": "结束" },
  weekends: { en: "Also stay quiet all weekend", "zh-CN": "周末全天免打扰" },
  quietApps: { en: "Apps that go quiet", "zh-CN": "适用的应用" },
  addFirst: { en: "Add an app first.", "zh-CN": "请先添加一个应用。" },
  sidebarColor: { en: "Sidebar colour", "zh-CN": "侧栏颜色" },
  themeLead: { en: "Click the sidebar logo to cycle themes, or pick one here. Websites keep their own appearance.", "zh-CN": "点击侧栏标志可循环切换主题，也可在此直接选择。各网站仍保持原有外观。" },
  language: { en: "Language", "zh-CN": "语言" },
  languageLead: { en: "Follows this computer unless you choose one here.", "zh-CN": "默认跟随系统语言，亦可在此手动选择。" },
  planPro: { en: "Pro is active on this computer.", "zh-CN": "本机已启用专业版。" },
  planTrial: { en: "Trial · {days} remaining. No account or payment required.", "zh-CN": "试用中，剩余 {days}。无需注册账号或绑定支付方式。" },
  planBasic: { en: "Basic · 2 apps, Classic theme.", "zh-CN": "基础版 · 2 个应用，经典主题。" },
  basic: { en: "Basic", "zh-CN": "基础版" },
  free: { en: "Free", "zh-CN": "免费" },
  pro: { en: "Pro", "zh-CN": "专业版" },
  offline: { en: "Offline unlock", "zh-CN": "离线激活" },
  b1: { en: "2 apps of your choice", "zh-CN": "任选 2 个应用" },
  b2: { en: "Notifications and unread counts", "zh-CN": "通知与未读计数" },
  b3: { en: "Mute, pause, and quiet hours", "zh-CN": "静音、暂停与免打扰时段" },
  b4: { en: "Smart sleep", "zh-CN": "智能休眠" },
  b5: { en: "Classic theme", "zh-CN": "经典主题" },
  p1: { en: "Unlimited apps and accounts", "zh-CN": "不限应用与账号数量" },
  p2: { en: "All 6 colour themes", "zh-CN": "全部 6 种颜色主题" },
  p3: { en: "Everything in Basic", "zh-CN": "包含基础版全部功能" },
  licenseNote: {
    en: "Licensing here is a local stub. A key that starts with {prefix} unlocks Pro on this computer only. There is no payment, and nothing leaves the machine.",
    "zh-CN": "此处许可为本地占位实现。以 {prefix} 开头的密钥仅在本机解锁专业版。无需付款，也不会向外部发送任何信息。",
  },
  removeLicense: { en: "Remove from this computer", "zh-CN": "从本机移除" },
  licenseKey: { en: "License key", "zh-CN": "许可密钥" },
  activate: { en: "Activate", "zh-CN": "激活" },
  previewBasic: { en: "Preview Basic limits", "zh-CN": "预览基础版限制" },
  restoreTrial: { en: "Restore the 30-day trial", "zh-CN": "恢复 30 天试用" },
  aboutVersion: { en: "Version {version}. No account required. Tiles, settings, and each site’s cookies stay in this computer’s app data.", "zh-CN": "版本 {version}。无需账号。应用、设置及各网站 Cookie 均保存在本机应用数据中。" },
  aboutIcons: {
    en: "Built with Tauri 2, so Windows uses WebView2 and Mac uses WebKit. Each app uses that service’s own icon, bundled with ChatNest. A website you add keeps a copy of its icon, or a letter if none is available. {brand} is not affiliated with those services. The catalog is ranked by the Tranco research list, supplemented with a China traffic ranking.",
    "zh-CN": "基于 Tauri 2 构建：Windows 使用系统 WebView2，Mac 使用 WebKit。各应用使用其官方或站点图标，并随软件提供。自行添加的网站会保存其站点图标；如无图标则显示字母。{brand} 与这些服务无隶属关系。应用目录按 Tranco 综合访问量排名，并补充国内常用站点。",
  },
  aboutDrop: { en: "Drag photos and files straight into a chat. The site receives the drop; {brand} does not upload it.", "zh-CN": "可将照片和文件直接拖入聊天。文件由网站接收，{brand} 不会上传。" },
  added: { en: "Added {name}. Sign in on its own page — the login stays on this computer.", "zh-CN": "已添加 {name}。请在该应用页面登录，登录信息仅保存在本机。" },
  proTheme: { en: "That colour theme is included with Pro. Classic remains available on every plan.", "zh-CN": "该颜色主题为专业版功能。经典主题在各方案中均可使用。" },
  proRemoved: { en: "Pro was removed from this computer.", "zh-CN": "已从本机移除专业版。" },
  day: { en: "1 day", "zh-CN": "1 天" },
  days: { en: "{n} days", "zh-CN": "{n} 天" },
  "theme.classic": { en: "Classic", "zh-CN": "经典" },
  "theme.ocean": { en: "Ocean", "zh-CN": "海洋" },
  "theme.forest": { en: "Forest", "zh-CN": "森林" },
  "theme.lavender": { en: "Lavender", "zh-CN": "薰衣草" },
  "theme.sakura": { en: "Sakura", "zh-CN": "樱花" },
  "theme.paper": { en: "Paper", "zh-CN": "纸本" },
  "feel.classic": { en: "Dark & orange", "zh-CN": "深色与橙色" },
  "feel.ocean": { en: "Calm blue", "zh-CN": "沉静蓝" },
  "feel.forest": { en: "Soft green", "zh-CN": "柔和绿" },
  "feel.lavender": { en: "Gentle purple", "zh-CN": "淡雅紫" },
  "feel.sakura": { en: "Light pink", "zh-CN": "浅粉" },
  "feel.paper": { en: "Light", "zh-CN": "浅色" },

  errorTitle: { en: "Something went wrong", "zh-CN": "出现异常" },
  errorClose: { en: "Close", "zh-CN": "关闭" },
  catalogLoading: { en: "Loading the catalog…", "zh-CN": "正在加载应用目录…" },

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

export function currentLang(): Lang {
  return current;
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
