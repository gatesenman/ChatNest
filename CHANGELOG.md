# Changelog

## 0.8.1 — 2026-11-27

UI walk of the 0.8.0 chrome, in Paper and classic, with real window shots.

- **First-run.** The intro line no longer splits 登录 across two lines. The six starter apps fit on one row instead of leaving 支付宝 alone on a second row.
- **Accounts.** Hooked vs not-hooked protocol flags (including cookie sessions, SAML, and WebAuthn) sit in the page header, so they are visible without scrolling the detail column.
- **Copy.** Settings → About uses the localized tagline instead of the English `brand.json` description. The theme-card plan badge reads 专业版 in the Chinese UI.
- **Typography.** App and dialog copy uses `word-break: keep-all`, so short words such as 密码 in the network dialog do not wrap mid-character.


## 0.8.0 — 2026-11-27

Unified account and authorization manager, with the authorization protocols that actually work in this Tauri 2 + WebView2 shell hooked for real.

- **Accounts page.** A first-class 账号与授权 pane (dock button, not only a settings line) lists every authorized account across apps: platform, protocol, sign-in status, and name / email / avatar when those can be read. Actions: open the app window, add another account of the same app (a fresh isolated WebView2 profile), sign out, revoke a token, or remove the row.
- **OAuth 2.0 Authorization Code + PKCE.** The shell binds a loopback listener on `127.0.0.1`, uses PKCE S256, exchanges the code, refreshes, and revokes. Access and refresh tokens go to Windows Credential Manager (the same vault already used for proxy passwords and the AI key), never into `state.json`. Google, Microsoft, GitHub and Slack authorization / token / revoke / UserInfo endpoints are built in. ChatNest does not ship client IDs or secrets for those platforms; you can paste a client ID from your own developer console (optional, also stored in Credential Manager). The 20,010 catalog sites are not each given a custom OAuth app.
- **OpenID Connect.** When a provider is marked OIDC, the authorize request includes the `openid` scope and a nonce, and the name and email are taken from the UserInfo endpoint (ID token display claims are a fallback only; there is no JWKS verification in this version).
- **Cookie-profile accounts.** Every tile’s isolated WebView2 profile is a real account and appears in the same list. In-page identity adapters (fixture `data-chatnest-identity`, plus conservative WeChat / Gmail / GitHub host detectors) fill in the signed-in name when the page exposes it.
- **SAML and WebAuthn are not ChatNest-level protocols.** ChatNest is not a SAML service provider and not a WebAuthn relying party. If a `SAMLResponse` is visible in the page or URL, the account is labelled as a site-handled SAML session — detection, not a SAML integration. Sites may still use WebAuthn inside WebView2 when the OS and runtime allow it; ChatNest does not emulate an authenticator. The protocol notes on the Accounts page mark these two as unavailable, with no green “connected” badge.
- **Selftest.** A local fixture OpenID Provider (used only by `--selftest`) proves the PKCE loopback, UserInfo name, refresh and revoke. Throwaway identity and SAML pages prove cookie-identity detection and SAMLResponse labelling. Live Shopee / WeChat / Gmail tiles are not used as fixtures.


## 0.7.1 — 2026-11-27

- Message unread counts are compact pills again. They no longer inherit the catalog card `.count { width: 100% }` rule that stretched them into full-width orange bars. Category counts in the Add App sidebar (`.chip-n`) are unchanged, and the “already added” line on catalog cards still uses the wide `.count` style.
- Selftest `push-api-unavailable` now waits for `probePush()` to settle instead of treating `[object Promise]` as the result.

## 0.7.0 — 2026-11-27

Real message capture and a first-class three-column Messages page, plus catalog layout and standalone desktop apps.

- **Messages page.** The bell opens a full-pane page with three columns: app type, account, and the captured messages for that account. Clicking a message focuses its tile and, when the adapter provides a link or thread, opens that thread in the page. Toasts, the tray badge and the taskbar overlay still use the same event stream. The old overlay inbox is replaced by this page.
- **Protocols.** Page `Notification` and service-worker `showNotification` are stored for real (the existing WebView2 `NotificationReceived` hook plus a reporting shim; the host dedupes). `ServiceWorkerRegistration.showNotification` now calls through to the original API so a native click can still reach `notificationclick`. Web Push (`PushManager.subscribe`) remains unavailable in WebView2 — Microsoft documents this, and the selftest records the actual subscribe error instead of faking a delivery.
- **In-app adapters.** WeChat, WhatsApp, Telegram, Gmail, Outlook, Messenger, Instagram, Facebook, X, QQ, 钉钉, 飞书 and 微博 have DOM adapters that read visible unread conversations. Every other site uses a generic adapter (Notifications API, title/badge unread, and `[data-chatnest-inbox]` rows). Selftest fixtures fire real notifications or render real DOM; nothing is pre-seeded into the inbox.
- **Add App layout.** Categories are a left-hand list with counts; the virtualized card grid is the right-hand pane. Search and 任意网站 remain. The two-line ranking description under the title is removed.
- **Publish as a desktop app.** A catalog card or a tile menu can publish that app as a standalone Windows app: a `.lnk` shortcut, a `.cmd` launcher, its brand icon, its own window (no catalog sidebar), and an isolated profile under `%APPDATA%\\app.chatnest.desktop\\standalone\\`. Launch with `chatnest.exe --standalone <id>`. Shortcuts land in `GrokBot-Apps\\ChatNest\\published\\` when that folder exists.

## 0.6.2 — 2026-11-27

Re-audit of the 0.6.1 pack. Every catalog id still has a packed, decodable icon (20,010 / 20,010), and first screens have no letter placeholders. A tighter check found 9 sites shipping a blank white square (including VOA, Radio Free Europe/Radio Liberty, Radio Farda and Radio Svoboda) even though a pack entry existed. Those official marks are now taken from each site’s own web-app icons or favicon. Çiçeksepeti, 37games and Mondosanità were also blank and are replaced. SwiftKey no longer uses the Windows logo (official swoosh from a public-domain Wikimedia file). PlayFab still has the Windows logo, and Rajasthan still has the Angular favicon (no redistributable official emblem). A few long-tail sites (youronlinechoices, antpeak, viadata, jobs2web) remain blank because no official icon was available.
The title-bar close control no longer draws a horizontal bar through the X (the mark itself had been painted as a minus; only the two diagonal strokes remain). Minimize and maximize are unchanged.

## 0.6.1 — 2026-11-27

Brand-logo audit and curation of the 20,010 packed icons.

- Full audit of the 0.6.0 pack: no missing icons and no letter placeholders, but many marks were soft favicon upscales, a few were the wrong brand, and some monochrome marks vanished on dark or light cards.
- High-priority replacements were chosen by hand from official sites (apple-touch, SVG favicon, press/PWA icons), Microsoft Fabric product icons, and Simple Icons 12.4.0 (CC0, irrevocable). Sources that forbid redistribution were used only as a reference.
- Wrong-brand fixes include Microsoft product tiles that had been showing the Windows logo (Azure, OneDrive, Outlook work, SharePoint, Visual Studio, Dynamics, Power Apps, and others), NGINX.com which had been showing the F5 logo, and gov.il / OpenReview generic document icons. 京东 now uses the official Joy mark. YouTube, Amazon, Netflix, Huawei, Tencent, QQ, Wikipedia, WeChat and others are sharper official or CC0 marks.
- Contrast: the Irish harp and the Lowe’s chevron sit on a brand-coloured chip so they stay visible in both themes.
- 67 catalog entries were replaced in the first pass (29 official, 3 Fabric, 2 contrast chips, 33 Simple Icons). PlayFab, SwiftKey and Rajasthan still need a unique official mark (the first two still show the Windows logo; Rajasthan’s site serves the Angular favicon).
- New selftest `icon-quality`: no letters on the first screen, a sharpness sample, and checks that YouTube, Amazon, 京东, Azure, OneDrive and Wikipedia resolve to real images.

## 0.6.0 — 2026-11-27

Ten product rounds after 0.5.2:

1. **Names.** Better typography for long-tail domain-stem names (My Herbalife, Chocolate Platform, FINRA). Hotmail is merged into the Outlook card. The top 5,000 still have no stem-only fallbacks; about 1,859 long-tail names remain outside that cut.
2. **Subtitles.** Every card has a short business-style descriptor. Titles are no longer repeated as the subtitle (e.g. 英国政务服务 now reads 政务服务 underneath).
3. **Taxonomy and first screen.** YouTube is under 视频. 淘宝, 京东, 拼多多 and 天猫 are under 购物零售; seller consoles stay in 电商与客服. The Chinese first screen keeps 抖音 and not TikTok; the English first screen does the reverse.
4. **Light theme.** Settings → Appearance → Paper is a real theme switch, with contrast checked on the Paper catalog.
5. **Search.** Pinyin and initials are indexed from Chinese names. Queries like 微信, weixin, wei xin and wx all find WeChat.
6. **Typography.** Long Chinese titles use balanced two-line wrapping and slightly smaller type. The three known notification selftest failures (service-worker click, Push, Action Center history) are unchanged: WebView2 does not reliably expose those to the host.
7. **First-run.** The empty window offers a short starter set of popular apps, plus a clearer “Add an app” path.
8. **Weight.** Default-false catalog fields are omitted; the catalog is still loaded by URL, not inlined. The icon pack is shipped as `icons.pack.gz` so CI and fresh clones can build a complete installer. The installer is still dominated by the ~11 MB icon pack.
9. **Copy.** Empty state, search, theme and plan-limit wording tightened in Chinese and English.
10. **Release readiness.** Bilingual README, MIT license, this changelog, tighter `.gitignore`, and CI that tests every PR and publishes a GitHub Release (with SHA-256) for `v*` tags.

## 0.5.2 — 2026-11-27

Proper display names from Wikidata, site titles and overrides. Localized card subtitles. Organisation-aware dedupe (nature.org kept distinct from nature.com). Name selftest.

## 0.5.1 — 2026-11-27

Every catalog icon packed; dark logos on a light chip; 其他 reduced; China/global first screen; brand dedupe.

## 0.5.0 — 2026-11-27

20,000-site catalog, business-style copy, icon pack.
