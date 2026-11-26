# ChatNest

ChatNest puts the websites you already use — WhatsApp, Telegram, Gmail, Teams, ChatGPT, and the rest — into one desktop window. Each tile is that service’s own site, in its own webview, with its own cookies. There is no ChatNest account. Nothing you type is sent to a ChatNest server, because there isn’t one.

The name, colours, and bundle id live in [`brand.json`](brand.json). To rename the product, edit that file and run `node scripts/apply-brand.mjs`.

ChatNest is not affiliated with Zinbo or with any of the services in the catalog.

## Why this stack

The public Windows installer for the app this layout follows is a 2.6 MB NSIS package. Inside it is `nsis_tauri_utils.dll`, and the unpacked executable is a Tauri 2.12 / wry / WebView2 binary of about 7 MB. That is the same shape as a system-webview shell, not an Electron app with a bundled Chromium.

ChatNest uses that approach on purpose:

- **Tauri 2** (Rust) with the `unstable` multi-webview API. One native window, one child webview per tile.
- **WebView2** on Windows and **WebKit** on macOS and Linux. No bundled Chromium, so the installer stays small. Windows installs the Evergreen WebView2 runtime with the NSIS download bootstrapper if it is missing.
- **Isolated sessions.** Each tile gets its own data directory (WebView2 user-data folder on Windows, WebKit data directory on Linux) and a 16-byte profile id (WKWebsiteDataStore on macOS 14+, WebView2 profile name where the runtime supports it). Adding WhatsApp twice creates two logins. Removing a tile deletes that profile folder.
- Popups such as “sign in with Google” open a small window that shares the tile’s profile, so the login cookie lands in the same session.

## What it does

- Sidebar of app tiles. Drag to reorder. Ctrl+1 through Ctrl+9 switch the first nine. Click the logo to cycle the sidebar theme.
- Catalog: WhatsApp, Telegram, Instagram, Messenger, WeChat, Discord, TikTok, X, Google Messages, Gmail, Outlook, Microsoft Teams, Slack, Google Chat, LinkedIn, ChatGPT, Claude, Gemini, Perplexity, Microsoft Copilot, DeepSeek, Grok, Proton Mail, iCloud Mail, WhatsApp Business, Shopee Seller, Lazada Seller, TikTok Shop, Temu Seller, Carousell, Meta Business Suite, and any website.
- Unread badges from the page title (`(3) WhatsApp`, `4 unread`) and from `aria-label` text that says “unread”. The total is the window title (`ChatNest (13)`) and the tray tooltip.
- Native notifications. The tile script replaces `window.Notification` and forwards the title and body. If the count goes up and the page did not just fire a notification, ChatNest shows “N unread” itself. Mute, pause-everything, pause-for-an-hour, and quiet hours (overnight range, optional weekends, per-app checkboxes) suppress popups and the chime. Counts still update.
- Smart sleep. Tiles that are not marked “keep awake” unload after 20 minutes away from the foreground (the number is in Settings). A background tile whose webview processes are reported above 1024 MB is closed and opened again. The login stays in the profile folder.
- Per-tile zoom (Ctrl+plus, Ctrl+minus, Ctrl+0, or the right-click menu), emoji tag, reload, and “fresh start”.
- Closing the window leaves the process in the system tray. Quit is on the tray menu. “Launch when the computer starts” uses the Tauri autostart plugin.
- File and photo drops go to the site. Tauri’s own drag-drop handler is off on each tile webview so the page’s HTML5 drop still works.
- Six sidebar themes: Classic, Ocean, Forest, Lavender, Sakura, Paper. Classic is always available. The other five need the trial or Pro.
- **Your plan** is an offline stub. The first launch starts a 30-day trial of every feature. After that, Basic keeps 2 apps and the Classic theme. A key that starts with `CHATNEST-PRO` (see `licensePrefix` in `brand.json`) unlocks Pro on this computer only. There is no payment processor.

Service glyphs that [Simple Icons](https://github.com/simple-icons/simple-icons) publishes under CC0-1.0 are generated into `src/lib/icon-paths.ts`. Brands that set does not ship (including several Microsoft marks and LinkedIn) use an original letter tile, not a copied logo.

## Limits

- **Windows memory accounting** looks for the profile path on the webview process command line, which WebView2 includes as `--user-data-dir`. **Linux WebKit** often does not put that path on a child process, so the 1 GB restart may not fire there. Idle sleep still unloads the tile. macOS is the same idea: restart only runs when a process can be tied to that profile.
- On Linux, Tauri packs extra webviews into the main window’s vertical box, so ChatNest opens each tile as its own borderless window parked over the pane. Windows and macOS use a real child webview instead. Awake tiles stay loaded when you switch; only sleep or remove destroys one. Dialogs park those windows off-screen, because a child webview paints above the shell.
- Tauri 2.12 does not expose WebView2 profile names, so each tile still has its own user-data folder. That keeps logins apart and also means each tile is its own browser process. The shell follows Simplified Chinese when Windows does.
- **macOS before Sonoma (14)** cannot create a per-tile `WKWebsiteDataStore`. One account of each service can still be used; two WhatsApps need macOS 14 or newer. This build is unsigned. The first launch is blocked until you choose Open Anyway in Privacy & Security.
- Some sites refuse to sign in inside an embedded webview, or they deliver pushes from a service worker that this page script cannot see. The right-click menu can open the same URL in your normal browser; that login is a different session.
- Seller Centre URLs differ by country. The catalog uses a default and tells you to edit the address.
- The Windows installer from this repo is unsigned, so SmartScreen can say “Windows protected your PC”. That is the usual prompt for a small unsigned NSIS app.

## Develop

Requirements: Node 22, Rust stable, and the system webview libraries.

```bash
npm install
npm test
npm run dev          # shell only, http://127.0.0.1:47321
npm run desktop      # Tauri window
```

In the browser preview, tiles are stored in `localStorage` and the site is not embedded. Isolated sessions, the tray, and native notifications exist in the desktop app.

## Build

```bash
npm run dist:linux   # .deb
npm run dist:win     # NSIS .exe  (Windows, or the workflow below)
npm run dist:mac     # unsigned .dmg
```

Windows and macOS jobs are in [`.github/workflows/build.yml`](.github/workflows/build.yml). They run on a version tag or when you start the workflow by hand, and they upload the installer as an artifact. Mac builds are unsigned.

A Linux host can also cross-build the unsigned NSIS package with `cargo-xwin`:

```bash
npm run tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
```

That produces `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/ChatNest_0.2.3_x64-setup.exe`. The installer is about 3 MB and is not code-signed.

`chatnest.exe --selftest` launches on a throwaway profile (`%APPDATA%\app.chatnest.desktop\selftest\`) and does not touch your tiles. It creates two pages, switches between them, opens and closes the catalog, settings, and tile menu, checks that the active page is on screen, checks a `(3)` badge, and writes `%APPDATA%\app.chatnest.desktop\selftest-report.json`. Exit code 0 means every step passed. The log file `%APPDATA%\app.chatnest.desktop\logs\chatnest.log` is created before the window, and each line is flushed.

On Windows the NSIS script uses the WebView2 **download bootstrapper**, so the installer itself stays small and the runtime is fetched if the PC does not already have it.

Regenerate the CC0 icon paths after a Simple Icons upgrade with `npm run icons`. Regenerate the desktop icon from `app-icon.png` with `npx tauri icon app-icon.png`.

## Screenshots

![Sidebar](docs/screenshots/sidebar-classic.png)

![Catalog](docs/screenshots/catalog.png)

![Settings](docs/screenshots/settings.png)

![Your plan](docs/screenshots/plan.png)

![Sakura](docs/screenshots/sidebar-sakura.png)

![Paper](docs/screenshots/sidebar-paper.png)

---

# ChatNest（中文）

ChatNest 把你已经在用的网站放进同一个桌面窗口：WhatsApp、Telegram、Gmail、Teams、ChatGPT，以及目录里的其他服务。每一格都是该服务自己的网页，跑在独立的 webview 里，Cookie 也各自保存。不需要 ChatNest 账号。你输入的内容不会发到 ChatNest 的服务器，因为根本没有这样的服务器。

产品名称、配色和包名集中在 [`brand.json`](brand.json)。要改名，编辑该文件后运行 `node scripts/apply-brand.mjs`。

ChatNest 与 Zinbo 以及目录中的各项服务均无关联。

## 为什么用这套技术

所参照的那款应用，其公开 Windows 安装包约 2.6 MB，格式为 NSIS。包内有 `nsis_tauri_utils.dll`，解出的主程序约 7 MB，字符串指向 Tauri 2.12、wry 和 WebView2。这是系统 webview 壳，不是内置 Chromium 的 Electron。

ChatNest 采用同一路线：

- **Tauri 2**（Rust），打开 `unstable` 多 webview。一个原生窗口，每个磁贴一个子 webview。
- Windows 用 **WebView2**，macOS 和 Linux 用 **WebKit**。不打包 Chromium，安装包因此很小。若系统没有 WebView2，NSIS 会用下载引导程序安装 Evergreen 运行时。
- **会话隔离。** 每个磁贴有自己的数据目录（Windows 上是 WebView2 用户数据目录，Linux 上是 WebKit 数据目录），以及 16 字节的配置文件标识（macOS 14 及以上的 WKWebsiteDataStore；较新的 WebView2 也会用作配置文件名）。WhatsApp 加两次就是两个登录。删除磁贴会删掉对应目录。
- 登录弹窗（例如用 Google 登录）会打开一个共享该磁贴配置文件的小窗口，Cookie 写回同一会话。

## 功能

- 左侧磁贴栏。拖动排序。Ctrl+1 到 Ctrl+9 切换前九个。点击左上角标志循环切换侧栏主题。
- 目录包含：WhatsApp、Telegram、Instagram、Messenger、微信、Discord、TikTok、X、Google Messages、Gmail、Outlook、Microsoft Teams、Slack、Google Chat、LinkedIn、ChatGPT、Claude、Gemini、Perplexity、Microsoft Copilot、DeepSeek、Grok、Proton Mail、iCloud Mail、WhatsApp Business、Shopee 卖家、Lazada 卖家、TikTok Shop、Temu 卖家、Carousell、Meta Business Suite，以及任意网站。
- 未读角标来自页面标题（`(3) WhatsApp`、`4 unread`）以及带 “unread” 的 `aria-label`。合计显示在窗口标题（`ChatNest (13)`）和托盘提示里。
- 原生通知。注入脚本替换 `window.Notification`，把标题和正文交回主程序。若未读数上升且页面刚才没有发通知，ChatNest 会补一条 “N unread”。静音、一键暂停、暂停一小时、安静时段（可跨夜、可选周末、按应用勾选）会挡住弹窗和提示音，角标仍会更新。
- 智能休眠。没有勾选“保持唤醒”的磁贴，离开前台 20 分钟后卸载（时长在设置里改）。后台磁贴若能统计到超过 1024 MB，会被关掉再打开，登录仍留在配置文件目录里。
- 每个应用可缩放（Ctrl+加、Ctrl+减、Ctrl+0，或右键菜单）、表情标记、重新加载、重新启动进程。
- 关闭窗口后进程留在系统托盘。退出在托盘菜单里。“开机启动”走 Tauri 的 autostart 插件。
- 把照片和文件拖进聊天时，由网站自己接收。每个磁贴关闭了 Tauri 自带的拖放处理，以免挡住网页的 HTML5 拖放。
- 六套侧栏主题：Classic、Ocean、Forest、Lavender、Sakura、Paper。Classic 始终可用，其余五套在试用期和 Pro 中可用。
- **你的方案** 是离线占位，没有支付。第一次打开开始 30 天全功能试用。之后 Basic 保留 2 个应用和 Classic 主题。以 `CHATNEST-PRO` 开头的密钥（见 `brand.json` 的 `licensePrefix`）只在这台电脑上解锁 Pro。

[Simple Icons](https://github.com/simple-icons/simple-icons) 以 CC0-1.0 发布的图标路径生成在 `src/lib/icon-paths.ts`。该图标集未收录的品牌（包括部分 Microsoft 标志和 LinkedIn）使用原创字母块，不复制对方标志。

## 限制

- **Windows** 通过进程命令行里的 `--user-data-dir` 把内存算到对应磁贴。**Linux 的 WebKit** 往往不会把这个路径放进子进程，因此 1 GB 重启在 Linux 上可能不会触发。空闲休眠仍然会卸载磁贴。macOS 同样只在能把进程对应到该配置文件时才重启。
- 在 Linux 上，Tauri 会把额外的 webview 塞进主窗口的纵向盒子里，所以 ChatNest 把每个磁贴做成一个无边框窗口，盖在窗格上。Windows 和 macOS 则使用真正的子 webview。醒着的磁贴在切换时会留着，只有休眠或移除才会关掉。对话框会把这些窗口挪到屏幕外，因为子 webview 画在外壳上面。
- Tauri 2.12 没有暴露 WebView2 的配置文件名，所以每个磁贴仍有自己的用户数据文件夹。登录因此分开，每个磁贴也是单独的浏览器进程。系统是简体中文时，外壳也用简体中文。
- **macOS 14（Sonoma）之前** 不能为每个磁贴建立独立的 `WKWebsiteDataStore`。每种服务一个账号仍然可用；两个 WhatsApp 需要 macOS 14 或更新。本构建未签名。第一次打开时，请到“隐私与安全性”里选择仍要打开。
- 有的网站拒绝在嵌入式 webview 里登录，或用 Service Worker 推送，页面脚本看不到。右键菜单可以用系统浏览器打开同一地址，那是另一套登录。
- 卖家后台的网址因国家而异。目录给了一个默认地址，并提示你可以改。
- 本仓库打出的 Windows 安装包未签名，SmartScreen 可能提示“Windows 已保护你的电脑”。这是未签名 NSIS 安装包的常见提示。

## 开发

需要 Node 22、Rust stable，以及系统自带的 webview 开发库。

```bash
npm install
npm test
npm run dev          # 仅外壳，http://127.0.0.1:47321
npm run desktop      # Tauri 窗口
```

浏览器预览把磁贴存在 `localStorage`，不会嵌入网站。隔离会话、托盘和原生通知只在桌面应用里。

## 构建

```bash
npm run dist:linux   # .deb
npm run dist:win     # NSIS .exe（在 Windows 上，或用下面的工作流）
npm run dist:mac     # 未签名的 .dmg
```

Windows 和 macOS 的任务在 [`.github/workflows/build.yml`](.github/workflows/build.yml)。打版本标签或手动运行工作流时会构建，并把安装包上传为 artifact。Mac 构建不签名。

Linux 上也可以用 `cargo-xwin` 交叉打出未签名的 NSIS 包：

```bash
npm run tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
```

产物在 `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/ChatNest_0.2.3_x64-setup.exe`。安装包大约 3 MB，没有代码签名。

`chatnest.exe --selftest` 用独立配置启动（`%APPDATA%\app.chatnest.desktop\selftest\`），不会动你的磁贴。它会打开两个页面、来回切换、打开并关闭添加、设置和磁贴菜单，检查当前页面是否在屏幕上、角标是否为 `(3)`，并把结果写到 `%APPDATA%\app.chatnest.desktop\selftest-report.json`。退出码 0 表示每一步都通过。日志 `%APPDATA%\app.chatnest.desktop\logs\chatnest.log` 在窗口出现之前就创建，并且每一行都会立刻落盘。

Windows 的 NSIS 使用 WebView2 **下载引导程序**：安装包本身保持较小，若电脑还没有运行时再下载。

升级 Simple Icons 后用 `npm run icons` 重新生成路径。桌面图标用 `npx tauri icon app-icon.png` 从 `app-icon.png` 生成。

## 截图

![侧栏](docs/screenshots/sidebar-classic.png)

![添加应用](docs/screenshots/catalog.png)

![设置](docs/screenshots/settings.png)

![你的方案](docs/screenshots/plan.png)

![Sakura](docs/screenshots/sidebar-sakura.png)

![Paper](docs/screenshots/sidebar-paper.png)
