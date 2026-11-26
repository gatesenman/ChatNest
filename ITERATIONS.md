# ChatNest iteration log

Each round builds the desktop app, runs it, and records what a person would actually hit.

## Round 1 — the page only filled the bottom half

The shell looked right, but a tile pointed at example.com drew only in the lower half of the window. The sidebar was still there; the page started at y=400 in an 800px window.

Cause: on Linux, Tauri does not position a child webview. It packs every webview into the main window’s vertical box, so the shell and the site each get half. Windows and macOS use a real child webview (`build_as_child`).

Fix: on Linux each tile is its own borderless window, parked over the pane (x=68, y=40, 1212×760 on a 1280×800 window). It is not a GTK transient, because that kept inactive tiles mapped. Closing the main window hides those windows first. Focusing a tile focuses its window. Windows and macOS still use child webviews in device pixels.

Checked on Linux: example.com fills the pane, the sidebar stays clickable, and `xwininfo` shows `Example 1212x760+68+40`.

![Pane filled](docs/iterations/01-pane.png)

## Round 2 — two accounts, two cookie jars

A local page sets `home=1` or `work=1` and prints every cookie it can see. Home showed only `home=1 isolated`. After clicking the second tile, Work showed only `work=1 isolated`. The profiles are separate directories. The window title became `ChatNest (2)` from the home page title `(2) home`.

Clicking the tile works. Ctrl+1 also switches, once the key goes to the tile’s window (there is no window manager under the test display, so a bare `xdotool key` never arrived). Inactive tiles are unmapped; `xwininfo` still lists them, but their map state is `IsUnMapped`.

The native `title` tooltip on a tile popped a second window over the page. Tiles now use `aria-label` only.

![Home session](docs/iterations/02-home.png)

![Work session](docs/iterations/02-work.png)

## Round 3 — unread counts follow the page

The lab page starts as `(2) home` and a red badge. Clicking “Add an unread” changed the page badge, the tile badge, and the window title together to 3. That path is the document-title callback, the same one WhatsApp uses when the title becomes `(3) WhatsApp`.

![Unread 3](docs/iterations/03-unread.png)

## Round 4 — quiet, mute, and pause stay quiet

With quiet hours set to the whole day, with the tile muted, and with pause-everything, an automatic `new Notification(...)` produced no `chatnest notify` line. The same page without those gates logged both the synthetic “2 unread” notice and “Automatic notification”. The title bar shows a Quiet hours chip while the count stays visible.

![Quiet hours](docs/iterations/04-quiet.png)

Service-worker `showNotification` is not hooked. The page script only wraps `window.Notification`. A worker notification is a remaining limit on every platform.

## Round 5 — reorder and the tile menu

A pointer drag (not only the HTML5 drag event, which the test display never synthesized) moved Work above Home. Relaunching the same state file kept that order, so the drag was saved.

Right-click opens the tile menu: name, emoji, mute, sleep, quiet hours, zoom, reload, fresh start, and remove. The menu used to run off the bottom of the window, so Save and Remove were clipped. It now scrolls inside the space under the cursor.

![Tile menu](docs/iterations/05-menu.png)

![Order kept after restart](docs/iterations/09-persist.png)

## Round 6 — the six themes

Classic, Ocean, Forest, Lavender, Sakura, and Paper all paint the sidebar and title bar. Sakura and Paper stay light; the page underneath is unchanged. The active mark is a slightly thicker accent, and a locked tile draws a small lock instead of a dot.

![Sakura](docs/iterations/06-sakura.png)

![Paper](docs/iterations/06-paper.png)

## Round 7 — smart sleep

Home was marked keep-awake. Work was not, and its last use was already in the past. After the maintenance tick, Work’s saved state was `sleeping: true` and the sidebar showed the crescent. Home stayed open. The tick interval is 20 seconds, or `CHATNEST_TICK_SECS` when set.

![Work asleep](docs/iterations/07-sleep.png)

## Round 8 — settings

The gear opens General: launch at startup, close to tray, sleep minutes, and the 1024 MB restart line. Notifications, appearance, your plan, and about are the other tabs. Closing the window is handled as hide-to-tray; tile windows are hidden first so a Linux satellite cannot stay on screen after the shell is gone.

![Settings](docs/iterations/08-settings.png)

## Round 9 — Basic after the trial

With the trial date 40 days in the past and three tiles, the third tile is locked (the lock mark) and its unread count is left out of the window title. The first two keep running. Restoring the trial, or a `CHATNEST-PRO` key, turns them back on. State is the JSON file next to the profile folders; a second launch shows the same tiles, order, emoji, and unread count.

![Basic lock](docs/iterations/09-basic.png)

## Round 10 — version 0.2.0 installer

`brand.json` is now 0.2.0, and the Windows NSIS bundle rebuilt with cargo-xwin. The file is a PE32 Nullsoft installer, 1.80 MB, unsigned:

`src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/ChatNest_0.2.0_x64-setup.exe`

No Windows 10/11 machine, no self-hosted worker, and no Wine were available here, so that installer was not launched. The GUI rounds above all ran on Linux WebKit under Xvfb. The Windows binary contains the child-webview path (per-tile user-data folder, DPI layout, tray, notifications, autostart); that path is compiled, not executed.

## 0.2.1 — dialogs sit above the page, and tiles use the real icons

A Windows 10/11 session of 0.2.0 showed the Add-an-app dialog peeking out from behind the WebView2 child. Hiding that child is not enough: the HWND stays in the compositor. While a catalog, settings, menu, plan, or swap dialog is open, and while a tile is showing its own error card, the page is moved to a 1×1 rectangle off the window and hidden. Closing the dialog puts it back. Checked on Linux: the catalog covers the page, and the page is gone until the dialog closes.

`chat.deepseek.com` failed with `ERR_SSL_PROTOCOL_ERROR`. ChatNest does not set a user agent, proxy, or TLS flag, so that handshake is the system webview’s. On the user’s PC, curl through the same proxy fails too. The Edge error sheet is replaced by “did not load”, with Try again and Open in browser.

A later Windows 11 pass (150% DPI, WebView2 151) showed three more things. Inactive tiles were destroyed, so coming back reloaded WhatsApp and badges could not arrive. Every awake tile now keeps its webview; only sleep or remove destroys it, and the selected one is brought back on top. Ctrl+1–9 inside a page are caught with a Windows keyboard hook while ChatNest is the foreground process, and the page script still reports them. Launching the exe again while the window is in the tray calls ShowWindow and SetForegroundWindow on the existing instance. The shell follows zh-CN when Windows does. Tauri 2.12 does not expose WebView2 profile names, so each tile still has its own user-data folder and browser process.

## Polish — the shell while a page is opening

The first screen is the logo, one sentence, and Add an app. Muted body text, a 46-character measure, and the same padding on a narrow window.

![Empty](docs/iterations/12-empty.png)

While a tile’s page has not answered yet, the pane shows that service’s icon, “Opening …”, and a spinner, instead of a blank sentence. The active tile is created first. If the page never reports back, the wait is 1.2 seconds, not four. Dialogs and the tile menu rise in; tiles and catalog cards move a pixel on hover. `prefers-reduced-motion` turns the motion off.

![Opening](docs/iterations/12-loading.png)

A load that reports `ERR_…` stays on this card, with Try again and Open in browser. A short page that says the browser cannot sign in (`ERR_BLOCKED`) uses the same card and tells you to open the site outside the window.

![Did not load](docs/iterations/12-error.png)

![Catalog](docs/iterations/12-catalog.png)

## 0.2.3 — the window thread locked itself

0.2.2 hung about 0.2 s after every launch, including a fresh profile with no tiles. `state.json` was written and the log directory was never created. The new startup log took the session mutex twice in one statement (`lock()` for the tile count, then `lock()` again for the active id). `std::sync::Mutex` is not reentrant, so the UI thread waited on a lock it already held. That matches a Not Responding window, almost no CPU, and no tile process.

The log now opens in `main`, before Tauri, at `%APPDATA%\app.chatnest.desktop\logs\chatnest.log`, and flushes every line. Resize and close only set a flag; a background thread applies `set_bounds` / show / hide. Commands that create or move a webview run off the UI thread. The keyboard hook is gone; Ctrl+1–9 still come from the page script. `chatnest.exe --selftest` writes `selftest-report.json` beside that folder and leaves your `state.json` alone. On Linux under Xvfb the self-test passed: two pages, catalog, settings, tile menu, on-screen bounds, badge 3, and a live heartbeat. It has not been run on Windows.

## 0.2.2 — the page was left parked off-screen

On Windows 11 at 150% the second WhatsApp’s WebView2 process was running, but its child window stayed at about (-11274, -11594), which is the -8000 logical park times the scale factor plus the window origin. The shell kept showing “正在打开 WhatsApp…”. Showing the tile had been waiting on a page-load probe. That probe does not have to arrive from a remote page, and `is_visible()` was not a safe signal either. The active tile is positioned on the pane as soon as it is created. A load error can still park it afterwards. A watchdog lays the active tile out again every two seconds for the first forty seconds and writes `%APPDATA%\app.chatnest.desktop\logs\chatnest.log`. Saved unread counts from 0.2.0 are cleared on launch so a sleeping tile does not keep a stale badge. Other awake tiles start a moment after the active one.

Every catalog tile now uses a bundled full-color icon from that service (apple-touch icon, product PNG, or favicon), not a white glyph or a letter. Any website stores a copy of the site’s favicon when it is added, or a letter if the site has none.

### Still open

- Service-worker `showNotification` is not wrapped. Page `Notification` is.
- Memory restart was not observed. Linux WebKit processes often do not carry the profile path, so the 1 GB check has nothing to match.
- Ctrl+= zoom did not change the saved zoom under Xvfb. Ctrl+1 did switch tiles with the same key path, so this looks like the keysym, and it still needs a real keyboard.
- OS file drag into a chat was not synthesized. The tile disables the native download-style drag handler so an HTML5 drop can land.
- Launch at startup was not toggled. The switch is in Settings and reports an error if the desktop session cannot write an autostart file.
- Close-to-tray was implemented (hide tiles, then hide the window). A click on the 16×16 tray icon was not a reliable restore without a window manager.
- macOS below 14 cannot keep two accounts of the same site apart. The Mac build is unsigned.
- Some sites refuse to log in inside an embedded webview. Seller links are regional. There is no payment flow.

## 0.3.0 – 0.3.5 (built on the box, tested on Sarah's Windows 11 PC, 150 % + 100 % monitors)

- Pane fill: the tile is sized in physical pixels (x=floor(68·s), y=floor(40·s), to the exact right/bottom edge) on the UI thread inside the resize event, and every later layout is applied through `run_on_main_thread`, so a stale size can no longer land last. Selftest measures the child HWND against the client rect within ±1 px after grow, shrink, odd sizes, a 12-step drag burst (sampled mid-burst too), maximize, restore and a move to the 100 % monitor and back.
- The selftest "no-main" bug: `get_webview_window("main")` returns None once child webviews exist; lookups now use `get_window`/`get_webview`.
- Catalog: 195 services + Any website in 聊天/邮件/办公协作/社交/AI/电商与客服/其他 with Chinese names and search; bundled brand icons; skipped-app list in catalog-data.ts.
- Per-tile network: system / direct / HTTP / HTTPS / SOCKS5 with optional login, saved per tile, password in Windows Credential Manager. 测试连接 shows the exit IP (several IP services raced in parallel).
- 0.3.0/0.3.1 shipped without ACL entries for the new commands (the test button answered "not allowed by ACL"); the new network-dialog selftest step caught it, and a unit test now enforces it.
- Tray menu in Chinese.

## 0.4.x — PM rounds on Sarah's Windows 11 PC (SD-20250722DZPD, 150 %)

Evidence for each run is in `/workspace/chatnest/win-test-04x/<ver>/` (selftest-report.json, selftest.log, window-only PrintWindow shots), and on the PC in `C:\Users\Administrator\GrokBot-Apps\ChatNest\wintest<ver>\`. Her `state.json` is backed up before every install and hash-checked across the selftest.

### Baseline — 0.4.0 installed (21:26, UTC+8)

- 28 of 33 steps passed: resize/maximize/pop-out/float-maximize/two-windows/dock/proxy/exit-IP.
- catalog, catalog-entries, settings, tile-menu and network-dialog failed. `shot-catalog.png` shows the shell blank, without even a sidebar. `Catalog()` called `useMemo` after `if (... ) return null`, so React threw "Rendered more hooks…" the first time the catalog opened. Because nothing caught it, the whole shell unmounted. Her own 0.4.0 instance had the same crash from 21:29 to 21:41.

### Round 1 — 0.4.1 → 0.4.2: the crash, ugly scrollbars, and the sideways scrollbar

The evidence was Sarah's screenshot: Shopee Seller had a thick grey vertical bar and a horizontal bar with arrows. Headless Chrome at her pane width (956 CSS px) measured `scrollWidth 1200 / clientWidth 956`. Shopee's header and wrapper are `min-width:1200px`. Our bounds were exact (pane-fill steps pass), so the overflow is the site's fixed layout.

- **Catalog crash:** the hook moved above the early return. `tests/hooks.test.ts` fails if any component calls a hook after an early return; it was confirmed red on 0.4.0. Overlays and the sidebar sit in `Guard` error boundaries, so one broken dialog shows a notice instead of blanking the window. A `ui-errors` selftest step checks that.
- **Scrollbars:** every tile webview, pop-out and popup uses WebView2's supported Fluent overlay scrollbar (`ScrollBarStyle::FluentOverlay`, runtime 125+), not the classic bar. The bar is slim and auto-hides, takes no layout width, and follows light/dark. The `scrollbar-overlay` step checks it on a tall page: `innerWidth − clientWidth = 0` (a classic bar takes about 17 px).
- **Fit to width:** new `fit.rs` plus the page script. When the document is wider than the pane, the tile zooms out just enough to fit, never below 67 % and never above the user's zoom. A wider window brings the user's zoom back. Pages whose overflow grows with the viewport are left alone. Settings → 常规 has "页面自动适应窗口宽度", on by default. The `fit-wide` step uses a min-width:1200px page: `scrollWidth 1212 = clientWidth 1212` at zoom 0.93 in a 1690 px pane. For Sarah's ~956 CSS px pane, Shopee will sit at about 0.79.
- **Real bug found by 0.4.1:** the page→host title bus restored a stale cached title, which is "" at document-start. That wiped "(3) …" unread titles and failed `badge`. It now restores the live title.
- **Harness:** 0.4.1's run was minimized by something outside the app mid-test (outer size 237×39). The selftest now restores the window, counts the event (`external-minimize`) and ignores overflow reports from viewports under 320 px.
- **Result:** 0.4.2 passed all 38 steps on her PC. Her tiles are unchanged (Shopee Seller, 微信网页版), and 0.4.2 was relaunched for her at 21:47.
- **Seen in `042/shot-catalog.png` (next round):** group chips wrap one character per line ("电商与客服" stacked), the chip row still shows a classic thin scrollbar with arrows, and "其他" holds 1,743 of 2,500 entries.

### Round 2 — 0.4.3: notification pass-through (built on the box; first run on her PC was with 0.4.4/0.4.5)

WebView2 `NotificationReceived` (ICoreWebView2_24) on Windows, with the JS Notification shim kept for other platforms. Incoming notices are recorded, a native WinRT toast shows the tile name and icon, a click focuses that tile or its pop-out, and the taskbar overlay plus a tray dot follow the unread count. Mute, pause, and quiet hours still gate the toast. The 0.4.3 installer was built on the box (sha256 `7d3b516508daba9cc03f26da00a74f5b9b8bb94196cd89062f39e62510bbd6a4`) but a large CopyFromBox failed, so it was never installed alone.

On 0.4.4 and 0.4.5 the hook registers (`notify hook NotificationReceived ok`) and `toast-icon` / title-bus `badge` pass, but the eight `notify-page` / `notify-sw` / `notify-push` / click / muted / toast-history steps still fail: `fire()` runs on the test page and `recent()` never records `webview2|…|ChatNest test|shown`. Page-origin notifications are therefore not yet proven on this PC. The inbox UI for this work landed in 0.4.4.

### Round 3 — 0.4.4 + 0.4.5: Lucide chrome, message center, AI, catalog/sidebar styles, and WeChat ERR_FAILED

Sarah's 22:09 screenshots (described by the parent; private attachment files were not opened): WeChat web `ERR_FAILED`; thin, uneven pause/settings icons in a tall empty dock column; category chips so narrow that Chinese labels wrapped one character per line, "其他 1743" clipped to "174:", and a chunky native horizontal scrollbar under the chips; awkward mixed-language card titles.

**0.4.4** (installed 22:38 UTC+8, evidence `/workspace/chatnest/win-test-04x/044/`, sha256 `02a274eabe14fb7adb49513c66846e7774eae8bf350d636012aad4331a5be938`):

- Chrome icons (sidebar add, inbox, assistant, pause, settings, dialog close, etc.) are Lucide (`ICON_SIZE` 20, stroke 1.75). Official app brand logos are unchanged.
- Unified inbox: one list of notices from every tile (app, title, body, time); click focuses the tile or pop-out; sidebar badge; mark read / clear; mute and quiet hours still apply; persisted in `state.json` (cap 300).
- AI, default off: Settings → AI for an OpenAI-compatible base URL (placeholder `https://api.deepseek.com/v1`), model (`deepseek-chat`), and API key stored in Windows Credential Manager (`vault` account `proxy:ai`), not in `state.json`. Message-center digest and a 360 px page-side assistant (summarize / translate / draft, copy or insert) work against that endpoint. With no key, a local extractive digest still runs so the rest of the release is usable.
- Catalog chips wrap as single-line pills; counts are not clipped (`其他 1743` is fully visible); no native chip scrollbar. Dock icons sit on a 40 px grid with a separator. Card names clamp to two lines. `shot-catalog.png` and `shot-dock.png` in `044/` show this.
- WeChat diagnosis (her PC, Clash system proxy `127.0.0.1:7897`): direct `wx.qq.com` and `web.weixin.qq.com` return HTTP 200; explicit proxy to 7897 often 502s then eventually 200; WebView2 with system proxy finished in milliseconds with `ERR_FAILED` on 0.4.2, and on 0.4.4 a launch could hang for minutes with no `Finished`. Auto-retry on `ERR_*` plus a Chrome UA (no `Edg/`) and a "用直连重试" button landed here. Selftest `wechat-load` still failed in 0.4.4 because an in-flight Shopee navigation swallowed the jump to `wx.qq.com` (metrics stayed on `accounts.shopee.sg`). Her tiles and `lastError=ERR_FAILED` were left as they were.

**0.4.5** (installed 22:53 UTC+8, evidence `/workspace/chatnest/win-test-04x/045/`, sha256 `da6b8ec72c1bdc1d4ea55ae79c548644d20e42580b45654245c6135722001fa9`, left running as pid 100236):

- If a system-proxy navigation does not finish in 8 seconds, the tile is rebuilt once with a temporary `--no-proxy-server` override (not written to `state.json`). Parked background tiles stay "shown" at 1×1 off the parent so the document is not frozen (needed for notifications). Selftest navigation now focuses the tile, `window.stop()`s an in-flight load, and logs the result.
- Selftest: **40/48 passed**. `wechat-load` passed: `host=wx.qq.com` title=`微信网页版`, `err=None`. The eight notify steps still fail, as in Round 2.
- Her real 微信网页版 tile: after the 8 s timeout the log shows `retry direct`, then `probe … "ok … title=微信网页版 text=使用手机微信扫码登录 …"`. `lastError` is empty. Shopee Seller is unchanged (`proxy=system`, no error). Tile ids are the same. `state.json` hash is now `E72B535E2EE7297EBCBEEEA305EBF1F0865A5D88C6C445E0FA20F46741466E32` (new `inbox` / AI settings fields plus the cleared WeChat error; the two tiles were not replaced). Foreign pid 83532 was left alone.

### Still open after 0.4.5

- Page-notification selftests fail, so 消息穿透 from a real site is not yet proven on this PC.
- "其他" still has 1,743 of 2,500 apps; lookalike/junk cleanup and PM rounds 4–10 are not done.
- Some catalog card titles still wrap awkwardly (`谷歌云端硬盘`, `Google AI…`, `NotebookLM`).
- AI needs a key the user can paste in Settings; there is no bundled backend.
- The installer is unsigned. Direct `api.ipify.org` often hits `ERR_CONNECTION_RESET` (the exit-IP check still passes through the system proxy).

### Round 4 — 0.4.6: shrink the oversized「其他」group

「其他」was 1,743 of 2,500. The classifier gained two standard groups, **搜索** and **软件工具**, plus a much larger domain map (Google/Bing/Baidu/Yahoo/Yandex regionals, Azure, QQ, WordPress, vendor home pages, `.edu`/`.gov`). Only rows already in「其他」were retagged, so curated chat/mail/selling assignments were not demoted. After this and rounds 5's pruning: **2,411** apps (still above 2,000).

| group | before | after |
| --- | --- | --- |
| other | 1743 | 1247 |
| search (new) | 0 | 30 |
| tools (new) | 0 | 70 |
| education | 21 | 92 |
| news | 39 | 122 |
| dev | 42 | 84 |
| selling | 138 | 153 |
| mail | 49 | 66 |

Remaining「其他」are mostly generic company sites that do not fit a chat-aggregator category. Evidence: `046/shot-catalog.png` (chips show 搜索 30, 软件工具 70, 其他 1247, 全部 2411).

### Round 5 — 0.4.6: lookalike / junk / infra leftovers

Removed 89 entries, including `chatgpt.site`, `chatgpt-team.site`, Adobe DTM / app-analytics / vk-analytics, CDN hostnames (steamstatic, yastatic, nflxso, ttvnw, nflxvideo, live-video, byteoversea, …), connectivity probes (msftconnecttest, msftncsi, icanhazip), Azure Front Door / azurewebsites, `example.com`, `forms.gle`, `hcaptcha`, `clarity.ms`, and other tracker or dead endpoints. Official ChatGPT/Claude/PayPal tiles were kept. `dns-shop.ru` (a real shop) was not treated as infra.

### Round 6 — 0.4.6: add-dialog typography

Catalog cards went from `minmax(148px)` to `minmax(176px)`. `.card-name` now uses `word-break: normal; overflow-wrap: break-word` instead of `word-break: break-word`, so English no longer splits mid-word (`NotebookLM`, `Google AI Studio`). Chinese titles wrap at a sensible point (`谷歌云端硬盘`), and `任意网站` fits on one line. `046/shot-catalog.png`.

### Round 7 — 0.4.6: notification pass-through proven on Windows

The JS Notification shim is now also on Windows (the WebView2 hook remains for notifications raised only inside a service worker). `incoming` dedupes the same title/body within 2 s. Selftest results on her PC:

- PASS `notify-page` — `page|…|ChatNest test|shown front=false` (inbox received it)
- PASS `notify-badge` — sidebar unread=1, taskbar overlay=4
- PASS `notify-click-page` — toast click focused the tile and ran the page `onclick`
- PASS `notify-sw` — page-side `showNotification`
- PASS `notify-muted` — `blocked` while muted
- FAIL `notify-click-sw` — nid exists, SW `notificationclick` title did not flip
- FAIL `notify-push` — `showNotification` raised *inside* the worker still does not reach `recent()`
- FAIL `toast-history` — `shown=3 clicked=2` but the Windows Action Center count stayed at 11

Page notifications, the inbox, the badge, mute, and click-to-focus are proven. Worker-internal push and Action Center history are still open.

### Round 8 — 0.4.6: selftest score and the WeChat shot

Selftest went from **40/48** (0.4.5) to **45/48**. `shot_point` now sleeps *before* writing the log line that triggers `go.ps1` PrintWindow, and the WeChat step focuses the tile first. `046/shot-wechat.png` is the real `wx.qq.com` QR page (“使用手机微信扫码登录”), not a leftover example.com buffer. Selftest still uses a throwaway `CHATNEST_STATE` profile; `run.ps1` now clears `CHATNEST_*` env vars before relaunching her instance. After 0.4.6 her sidebar still has only Shopee Seller and 微信网页版 (state hash unchanged: `E72B535E…`).

### Round 9 — 0.4.6: parked-pane fit zoom

A hidden 1×1 tile was reporting `have≈2` CSS px and could shrink the real pane when shown again (`overflow host=chromewebdata need=95 have=2` in earlier logs). `fit::report` now ignores viewports narrower than 80 CSS px. Pane-fill, fit-wide, and overlay-scrollbar steps still pass at 150% DPI.

### Round 10 — 0.4.6 final Windows pass

Installed and left running: pid 83036, v0.4.6, started 23:13:07 (Asia/Shanghai). Installer `C:\Users\Administrator\GrokBot-Apps\ChatNest\ChatNest_0.4.6_x64-setup.exe` (4,913,367 bytes, sha256 `58c6fead902050708018ee14142f511ae5e6d352dd43de8069db95089650c186`). Selftest 45/48 in 114 s. Her two tiles and profile folders were not replaced. Evidence `/workspace/chatnest/win-test-04x/046/`.

### Still open after 0.4.6

- 其他 is still 1,247 of 2,411 — mostly generic company sites.
- Service-worker-internal `showNotification` and SW click, plus Windows Action Center history, are not proven.
- Direct `api.ipify.org` often hits `ERR_CONNECTION_RESET` (exit-IP still passes via the system proxy).
- The installer is unsigned. AI still needs a key in Settings if she wants model-backed digests.
