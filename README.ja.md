# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

すでに使っているウェブサイトを一つのウィンドウに集めるデスクトップアプリです。各サイトは独自の Cookie を持つ隔離された webview です。ChatNest アカウントも ChatNest サーバもありません。

**最新リリース:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest は WeChat、WhatsApp、Gmail、ChatGPT など数千のサイトを一つのデスクトップウィンドウにまとめます。入力した内容は ChatNest サーバへ送られません。既存の README は、ChatNest アカウントも ChatNest サーバもないと述べています。ChatNest は Zinbo やカタログ内の各サービスとは提携していません。本稿執筆時点の最新 GitHub リリースは v0.8.1 です。

## スクリーンショット

![ホームとプラン](docs/screenshots/plan.png)

*ホームとプラン*

![アプリカタログ](docs/screenshots/catalog.png)

*アプリカタログ*

![設定](docs/screenshots/settings.png)

*設定*

![クラシックサイドバー](docs/screenshots/sidebar-classic.png)

*クラシックサイドバー*

![桜テーマのサイドバー](docs/screenshots/sidebar-sakura.png)

*桜テーマのサイドバー*

![基本プラン表示](docs/screenshots/basic-plan.png)

*基本プラン表示*

## 機能

- 中国と世界の広く使われるサイト 20,000 以上のカタログ。トラフィック順で、名前、ピンイン、URL で検索できます。
- 隔離されたセッション。同じアプリを複数回追加できます。
- カスタムサイトとアプリごとのプロキシ（システムプロキシ、または専用プロキシ）。
- デスクトップ通知と統合受信箱。
- 並べて置けるポップアウトウィンドウ。最大化ウィンドウも含みます。
- サイドバーのテーマ（ダーク / ライトなど）。サイトは独自の見た目を保ちます。
- データはこのコンピューター上だけに残ります。

## 動作環境

Windows インストーラーには Evergreen WebView2 ランタイムが必要です（通常は Windows 11 にすでにあります。なければインストーラーが導入できます）。ソースからの構築には Node 22+ と Rust が必要です。インストーラーは未署名です。macOS パッケージを構築した場合も、未署名と説明されています。

## インストール

[Releases](https://github.com/gatesenman/ChatNest/releases) から Windows NSIS インストーラー（`ChatNest_*_x64-setup.exe`）をダウンロードしてください。ビルドは署名されていません。

ソースから構築するには Node 22 以上と Rust が必要です。アイコンパックは `src-tauri/resources/icons.pack.gz` として同梱され、`node scripts/prepare-icons.mjs` で展開されます（`npm run dist:*` からも自動実行されます）。

CI は `main` とプルリクエストで試験を実行します。`v*` をタグ付けする（またはワークフローを手動実行する）と、インストーラーを構築し、GitHub Release に添付し、リリースノートに SHA-256 を掲載します。

## 関連ドキュメント

- [変更履歴](CHANGELOG.md)
- [ライセンスファイル](LICENSE)

## 貢献

Issue とプルリクエストを歓迎します。リポジトリに CONTRIBUTING.md、SECURITY.md、または CODE_OF_CONDUCT.md がある場合は、それらに従ってください。

## ライセンス

このプロジェクトは MIT ライセンスです。詳細は [LICENSE](LICENSE) を参照してください。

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

