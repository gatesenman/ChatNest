# Changelog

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
