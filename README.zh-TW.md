# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

把常用網站放進同一個桌面窗口。每個應用是獨立的網頁視圖，有自己的登入和 Cookie。沒有 ChatNest 賬號，也沒有 ChatNest 伺服器。

**最新發行版:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest 把微信、WhatsApp、Gmail、ChatGPT 等常用網站放進同一個桌面窗口。你輸入的內容不會發到 ChatNest 伺服器——現有說明寫明沒有 ChatNest 賬號，也沒有 ChatNest 伺服器。本項目與 Zinbo 及目錄中的各服務均無關聯。撰寫本文時，GitHub 上的最新發行版爲 v0.8.1。

## 介面截圖

![首頁與方案](docs/screenshots/plan.png)

*首頁與方案*

![應用目錄](docs/screenshots/catalog.png)

*應用目錄*

![設定](docs/screenshots/settings.png)

*設定*

![經典側欄](docs/screenshots/sidebar-classic.png)

*經典側欄*

![櫻花主題側欄](docs/screenshots/sidebar-sakura.png)

*櫻花主題側欄*

![基礎方案視圖](docs/screenshots/basic-plan.png)

*基礎方案視圖*

## 功能特色

- 超過 20,000 個常用網站目錄（國內外），按訪問量排序，支持按名稱、拼音或網址搜尋。
- 每個應用獨立會話；同一應用可添加多次。
- 可自行添加任意網站，並可爲單個應用設定系統代理或獨立代理。
- 瀏覽器通知可傳到桌面，並匯總在消息中心。
- 可把某個應用彈出爲獨立窗口，多窗口並行，支持最大化。
- 深色 / 淺色等側欄主題（網站本身的外觀不變）。
- 資料只保存在這臺電腦上。

## 執行環境

Windows 安裝包需要 Evergreen WebView2 運行時（Windows 11 通常已自帶；安裝器會在缺失時嘗試引導安裝）。從源碼構建需要 Node 22+ 和 Rust。安裝包未籤名。若自行構建 macOS 包，說明中亦爲未籤名。

## 安裝

從 [Releases](https://github.com/gatesenman/ChatNest/releases) 下載 Windows NSIS 安裝包（`ChatNest_*_x64-setup.exe`）。安裝包未籤名。

從源碼構建需要 Node 22+ 和 Rust。圖標包以 `src-tauri/resources/icons.pack.gz` 提供，由 `node scripts/prepare-icons.mjs` 解壓（`npm run dist:*` 也會自動運行該步驟）。

持續集成會在 `main` 和 Pull Request 上運行測試。打 `v*` 標籤（或手動運行工作流）可構建安裝包、附加到 GitHub Release，並在發行說明中公布 SHA-256。

## 相關文件

- [更新日誌](CHANGELOG.md)
- [許可證文件](LICENSE)

## 貢獻

歡迎透過 Issue 和 Pull Request 參與，詳見 [CONTRIBUTING.md](CONTRIBUTING.md)。安全問題請按 [SECURITY.md](SECURITY.md) 私下回報。參與時請遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 安全性

請透過 [GitHub Security Advisories](https://github.com/gatesenman/ChatNest/security/advisories/new) 私下回報安全漏洞，不要在公開 Issue 中回報。詳見 [SECURITY.md](SECURITY.md)。

## 授權條款

本專案使用 MIT 授權條款。詳見 [LICENSE](LICENSE) 檔案。

## 版本检查与更新

- **当前版本**：见本仓库 `package.json` / `VERSION` / 应用关于对话框中的版本号。
- **检查最新版**：打开 [GitHub Releases](https://github.com/gatesenman/ChatNest/releases/latest)，或在桌面应用中使用 **帮助 → 检查更新…**（若提供）。
- **在线更新**：桌面安装版可从关于/帮助入口下载最新 Release 安装包并打开安装；库与 CLI 请使用对应包管理器或 `git pull` 后按文档重新安装。
- **命令行检查（可选）**：

```bash
curl -s https://api.github.com/repos/gatesenman/ChatNest/releases/latest | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('tag_name'), d.get('html_url'))"
```

## 版权说明

Copyright © 2026 gaosichun540（ken · https://x.com/gaosichun540）

