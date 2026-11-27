# ChatNest

**中文** | [English](#chatnest-english)

ChatNest 把常用网站放进同一个桌面窗口：微信、WhatsApp、淘宝、Gmail、ChatGPT 等。每个应用是独立的网页视图，有自己的登录和 Cookie，互不共享。没有 ChatNest 账号，也没有 ChatNest 服务器——你输入的内容不会发到我们这边。

本项目与 Zinbo 及目录中的各服务均无关联。

## 功能

- 超过 20,000 个常用网站目录（国内外），按访问量排序，支持拼音、英文名和网址搜索
- 每个应用独立会话；同一应用可添加多次（例如两个微信）
- 也可自行添加任意网站
- 为单个应用设置系统代理或独立代理
- 浏览器通知可传到桌面，并汇总在消息中心
- 把某个应用弹出为独立窗口，多窗口并行，支持最大化
- 深色 / 浅色等侧栏主题（网站本身的外观不变）

数据只保存在这台电脑上。

## 安装

从 [GitHub Releases](https://github.com/PLACEHOLDER/chatnest/releases) 下载 Windows 安装包（`ChatNest_*_x64-setup.exe`，NSIS）。安装包未签名。首次运行需要系统已安装 WebView2（Windows 11 通常已自带；安装器会在缺失时尝试引导安装）。

macOS 构建为未签名包，仅供自行构建或从 CI 产物获取。

## 从源码构建

需要 Node 22+ 和 Rust。图标包以压缩文件 `src-tauri/resources/icons.pack.gz` 随仓库提供，构建前会自动解压：

```bash
npm ci
node scripts/prepare-icons.mjs   # 若 icons.pack 尚不存在
npm test
npx tsc --noEmit
npm run dist:win    # Windows NSIS
# npm run dist:mac  # 未签名的 macOS 包
# npm run dist:linux
```

目录与图标包由 `tools/catalog/` 生成；日常构建不需要重跑该流水线。

## 持续集成

`.github/workflows/build.yml`：

- 在 `main` 和 Pull Request 上运行 `tsc`、`npm test` 和 `cargo test`
- 在 `v*` 标签或手动触发时构建 Windows 安装包（及未签名的 macOS 包），把 SHA-256 写入 Release 说明，并作为 Release 附件上传

请使用 `v0.6.0` 这样的标签发布。不要把登录态、Cookie、代理密码或个人配置提交进仓库。

## 许可

[MIT](LICENSE)

---

## ChatNest (English)

ChatNest puts the websites you already use — WeChat, WhatsApp, Gmail, ChatGPT, and thousands more — in one desktop window. Each tile is that site in its own webview, with its own cookies. There is no ChatNest account and no ChatNest server.

ChatNest is not affiliated with Zinbo or with any of the services in the catalog.

**Features.** A catalog of 20,000+ widely used sites (China and worldwide), ranked by traffic, with search by name, pinyin, or URL. Isolated sessions (you can add the same app twice). Custom websites. Per-app proxies. Desktop notifications and a unified inbox. Pop-out windows, running side by side. Sidebar themes; sites keep their own look. All data stays on this computer.

**Install.** Download the Windows NSIS installer from [Releases](https://github.com/PLACEHOLDER/chatnest/releases). Builds are unsigned. Windows needs the Evergreen WebView2 runtime (included on Windows 11; the installer can bootstrap it if missing).

**Build.** Node 22+ and Rust. The icon pack ships as `src-tauri/resources/icons.pack.gz` and is decompressed by `node scripts/prepare-icons.mjs` (also run automatically from `npm run dist:*`).

**CI.** Tests run on `main` and pull requests. Tag `v*` (or run the workflow manually) to build installers, attach them to a GitHub Release, and publish the SHA-256 in the release notes.

**License.** [MIT](LICENSE)
