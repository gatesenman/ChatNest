# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

Une application bureau qui rassemble dans une fenêtre les sites Web que vous utilisez déjà. Chaque site est une webview isolée avec ses propres cookies. Il n'y a ni compte ni serveur ChatNest.

**Dernière version:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest rassemble des sites tels que WeChat, WhatsApp, Gmail, ChatGPT et des milliers d'autres dans une seule fenêtre de bureau. Ce que vous saisissez n'est pas envoyé à un serveur ChatNest — le README existant indique qu'il n'y a ni compte ni serveur ChatNest. ChatNest n'est affilié ni à Zinbo ni à aucun des services du catalogue. La dernière version GitHub au moment de la rédaction de ce document est la v0.8.1.

## Captures d'écran

![Accueil et plan](docs/screenshots/plan.png)

*Accueil et plan*

![Catalogue d'applications](docs/screenshots/catalog.png)

*Catalogue d'applications*

![Paramètres](docs/screenshots/settings.png)

*Paramètres*

![Barre latérale classique](docs/screenshots/sidebar-classic.png)

*Barre latérale classique*

![Barre latérale thème sakura](docs/screenshots/sidebar-sakura.png)

*Barre latérale thème sakura*

![Vue du plan de base](docs/screenshots/basic-plan.png)

*Vue du plan de base*

## Fonctionnalités

- Un catalogue de plus de 20 000 sites largement utilisés (Chine et monde), classés par trafic, avec recherche par nom, pinyin ou URL.
- Sessions isolées ; vous pouvez ajouter la même application plus d'une fois.
- Sites Web personnalisés et proxys par application (proxy système ou un proxy dédié).
- Notifications bureau et boîte de réception unifiée.
- Fenêtres détachées pouvant fonctionner côte à côte, y compris les fenêtres agrandies.
- Thèmes de la barre latérale (sombre / clair et autres) ; les sites gardent leur propre apparence.
- Toutes les données restent sur cet ordinateur.

## Prérequis

L'installeur Windows a besoin du runtime Evergreen WebView2 (généralement déjà présent sous Windows 11 ; l'installeur peut l'installer s'il manque). Construire depuis les sources exige Node 22+ et Rust. Les installeurs ne sont pas signés. Les paquets macOS, s'ils sont construits, sont aussi décrits comme non signés.

## Installation

Téléchargez l'installeur NSIS Windows (`ChatNest_*_x64-setup.exe`) depuis [Releases](https://github.com/gatesenman/ChatNest/releases). Les constructions ne sont pas signées.

Pour construire depuis les sources, il vous faut Node 22+ et Rust. Le pack d'icônes est livré sous le nom `src-tauri/resources/icons.pack.gz` et est décompressé par `node scripts/prepare-icons.mjs` (également exécuté automatiquement depuis `npm run dist:*`).

La CI exécute les tests sur `main` et les demandes de tirage. Étiquetez `v*` (ou exécutez le flux de travail manuellement) pour construire les installeurs, les joindre à une publication GitHub et publier le SHA-256 dans les notes de publication.

## Documentation

- [Journal des modifications](CHANGELOG.md)
- [Fichier de licence](LICENSE)

## Contribution

Les issues et les pull requests sont les bienvenues. Si le dépôt contient CONTRIBUTING.md, SECURITY.md ou CODE_OF_CONDUCT.md, merci de les suivre.

## Licence

Ce projet est placé sous licence MIT. Voir le fichier [LICENSE](LICENSE) pour les détails.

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

