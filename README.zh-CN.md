# ChatNest

[English](README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

把常用网站放进同一个桌面窗口。每个应用是独立的网页视图，有自己的登录和 Cookie。没有 ChatNest 账号，也没有 ChatNest 服务器。

**最新发行版:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest 把微信、WhatsApp、Gmail、ChatGPT 等常用网站放进同一个桌面窗口。你输入的内容不会发到 ChatNest 服务器——现有说明写明没有 ChatNest 账号，也没有 ChatNest 服务器。本项目与 Zinbo 及目录中的各服务均无关联。撰写本文时，GitHub 上的最新发行版为 v0.8.1。

## 界面截图

![首页与方案](docs/screenshots/plan.png)

*首页与方案*

![应用目录](docs/screenshots/catalog.png)

*应用目录*

![设置](docs/screenshots/settings.png)

*设置*

![经典侧栏](docs/screenshots/sidebar-classic.png)

*经典侧栏*

![樱花主题侧栏](docs/screenshots/sidebar-sakura.png)

*樱花主题侧栏*

![基础方案视图](docs/screenshots/basic-plan.png)

*基础方案视图*

## 功能特性

- 超过 20,000 个常用网站目录（国内外），按访问量排序，支持按名称、拼音或网址搜索。
- 每个应用独立会话；同一应用可添加多次。
- 可自行添加任意网站，并可为单个应用设置系统代理或独立代理。
- 浏览器通知可传到桌面，并汇总在消息中心。
- 可把某个应用弹出为独立窗口，多窗口并行，支持最大化。
- 深色 / 浅色等侧栏主题（网站本身的外观不变）。
- 数据只保存在这台电脑上。

## 运行环境

Windows 安装包需要 Evergreen WebView2 运行时（Windows 11 通常已自带；安装器会在缺失时尝试引导安装）。从源码构建需要 Node 22+ 和 Rust。安装包未签名。若自行构建 macOS 包，说明中亦为未签名。

## 安装

从 [Releases](https://github.com/gatesenman/ChatNest/releases) 下载 Windows NSIS 安装包（`ChatNest_*_x64-setup.exe`）。安装包未签名。

从源码构建需要 Node 22+ 和 Rust。图标包以 `src-tauri/resources/icons.pack.gz` 提供，由 `node scripts/prepare-icons.mjs` 解压（`npm run dist:*` 也会自动运行该步骤）。

持续集成会在 `main` 和 Pull Request 上运行测试。打 `v*` 标签（或手动运行工作流）可构建安装包、附加到 GitHub Release，并在发行说明中公布 SHA-256。

## 相关文档

- [更新日志](CHANGELOG.md)
- [许可证文件](LICENSE)

## 贡献

欢迎通过 Issue 和 Pull Request 参与，详见 [CONTRIBUTING.md](CONTRIBUTING.md)。安全问题请按 [SECURITY.md](SECURITY.md) 私下报告。参与时请遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 安全

请通过 [GitHub Security Advisories](https://github.com/gatesenman/ChatNest/security/advisories/new) 私下报告安全漏洞，不要在公开 Issue 中报告。详见 [SECURITY.md](SECURITY.md)。

## 许可证

本项目使用 MIT 许可证。详见 [LICENSE](LICENSE) 文件。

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

