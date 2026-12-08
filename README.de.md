# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Português](README.pt.md) · [Русский](README.ru.md)

Eine Desktop-App, die die Websites, die Sie bereits nutzen, in einem Fenster versammelt. Jede Site ist ein isoliertes Webview mit eigenen Cookies. Es gibt kein ChatNest-Konto und keinen ChatNest-Server.

**Aktuelle Version:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest legt Sites wie WeChat, WhatsApp, Gmail, ChatGPT und Tausende weitere in ein Desktop-Fenster. Was Sie eingeben, wird nicht an einen ChatNest-Server gesendet — das vorhandene README stellt fest, dass es kein ChatNest-Konto und keinen ChatNest-Server gibt. ChatNest ist weder mit Zinbo noch mit einem der Dienste im Katalog verbunden. Die neueste GitHub-Version zum Zeitpunkt der Erstellung dieses Dokuments ist v0.8.1.

## Screenshots

![Start und Plan](docs/screenshots/plan.png)

*Start und Plan*

![App-Katalog](docs/screenshots/catalog.png)

*App-Katalog*

![Einstellungen](docs/screenshots/settings.png)

*Einstellungen*

![Klassische Seitenleiste](docs/screenshots/sidebar-classic.png)

*Klassische Seitenleiste*

![Seitenleiste im Sakura-Design](docs/screenshots/sidebar-sakura.png)

*Seitenleiste im Sakura-Design*

![Basisplan-Ansicht](docs/screenshots/basic-plan.png)

*Basisplan-Ansicht*

## Funktionen

- Ein Katalog von über 20.000 weit verbreiteten Sites (China und weltweit), nach Verkehr sortiert, mit Suche nach Name, Pinyin oder URL.
- Isolierte Sitzungen; Sie können dieselbe App mehr als einmal hinzufügen.
- Eigene Websites und Proxys je App (Systemproxy oder ein eigener Proxy).
- Desktop-Benachrichtigungen und ein einheitlicher Posteingang.
- Abgelöste Fenster, die nebeneinander laufen können, einschließlich maximierter Fenster.
- Themen der Seitenleiste (dunkel / hell und andere); Sites behalten ihr eigenes Aussehen.
- Alle Daten bleiben auf diesem Computer.

## Voraussetzungen

Der Windows-Installer benötigt die Evergreen-WebView2-Laufzeit (unter Windows 11 meist schon vorhanden; der Installer kann sie bei Bedarf nachladen). Das Erstellen aus dem Quellcode erfordert Node 22+ und Rust. Die Installer sind unsigniert. macOS-Pakete, falls erstellt, werden ebenfalls als unsigniert beschrieben.

## Installation

Laden Sie den Windows-NSIS-Installer (`ChatNest_*_x64-setup.exe`) von [Releases](https://github.com/gatesenman/ChatNest/releases) herunter. Die Builds sind unsigniert.

Zum Bauen aus dem Quellcode brauchen Sie Node 22+ und Rust. Das Symbolpaket wird als `src-tauri/resources/icons.pack.gz` mitgeliefert und von `node scripts/prepare-icons.mjs` entpackt (wird auch automatisch von `npm run dist:*` ausgeführt).

CI führt Tests auf `main` und bei Pull-Anfragen aus. Markieren Sie `v*` (oder führen Sie den Arbeitsablauf manuell aus), um Installer zu bauen, sie an eine GitHub-Veröffentlichung anzuhängen und den SHA-256 in den Veröffentlichungshinweisen bekanntzugeben.

## Dokumentation

- [Änderungsprotokoll](CHANGELOG.md)
- [Lizenzdatei](LICENSE)

## Mitwirken

Issues und Pull Requests sind willkommen. Wenn das Repository CONTRIBUTING.md, SECURITY.md oder CODE_OF_CONDUCT.md enthält, folgen Sie bitte diesen Dateien.

## Lizenz

Dieses Projekt steht unter der MIT-Lizenz. Details stehen in der Datei [LICENSE](LICENSE).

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

