# ChatNest

**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

A desktop app that gathers the websites you already use in one window. Each site is an isolated webview with its own cookies. There is no ChatNest account and no ChatNest server.

**Latest release:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest puts sites such as WeChat, WhatsApp, Gmail, ChatGPT, and thousands more in one desktop window. Anything you type is not sent to a ChatNest server — the existing README states there is no ChatNest account and no ChatNest server. ChatNest is not affiliated with Zinbo or with any of the services in the catalog. The latest GitHub release at the time this document was written is v0.8.1.

## Screenshots

![Home and plan](docs/screenshots/plan.png)

*Home and plan*

![App catalog](docs/screenshots/catalog.png)

*App catalog*

![Settings](docs/screenshots/settings.png)

*Settings*

![Classic sidebar](docs/screenshots/sidebar-classic.png)

*Classic sidebar*

![Sakura theme sidebar](docs/screenshots/sidebar-sakura.png)

*Sakura theme sidebar*

![Basic plan view](docs/screenshots/basic-plan.png)

*Basic plan view*

## Features

- A catalog of 20,000+ widely used sites (China and worldwide), ranked by traffic, with search by name, pinyin, or URL.
- Isolated sessions; you can add the same app more than once.
- Custom websites and per-app proxies (system proxy or a dedicated proxy).
- Desktop notifications and a unified inbox.
- Pop-out windows that can run side by side, including maximized windows.
- Sidebar themes (dark / light and others); sites keep their own look.
- All data stays on this computer.

## Requirements

The Windows installer needs the Evergreen WebView2 runtime (usually already present on Windows 11; the installer can bootstrap it if missing). Building from source requires Node 22+ and Rust. Installers are unsigned. macOS packages, if built, are also described as unsigned.

## Installation

Download the Windows NSIS installer (`ChatNest_*_x64-setup.exe`) from [Releases](https://github.com/gatesenman/ChatNest/releases). Builds are unsigned.

To build from source you need Node 22+ and Rust. The icon pack ships as `src-tauri/resources/icons.pack.gz` and is decompressed by `node scripts/prepare-icons.mjs` (also run automatically from `npm run dist:*`).

CI runs tests on `main` and pull requests. Tag `v*` (or run the workflow manually) to build installers, attach them to a GitHub Release, and publish the SHA-256 in the release notes.

## Documentation

- [Changelog](CHANGELOG.md)
- [License file](LICENSE)

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md). Please report security issues privately as described in [SECURITY.md](SECURITY.md), and follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) when participating.

## Security

Please report vulnerabilities privately via [GitHub Security Advisories](https://github.com/gatesenman/ChatNest/security/advisories/new). Do not open public issues for security reports. See [SECURITY.md](SECURITY.md).

## License

This project is licensed under the MIT license. See the [LICENSE](LICENSE) file for details.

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

