# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

이미 쓰는 웹사이트를 한 창에 모으는 데스크톱 앱입니다. 각 사이트는 자체 쿠키를 가진 격리된 webview입니다. ChatNest 계정도 ChatNest 서버도 없습니다.

**최신 릴리스:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest는 WeChat, WhatsApp, Gmail, ChatGPT 등 수천 개의 사이트를 하나의 데스크톱 창에 넣습니다. 입력한 내용은 ChatNest 서버로 보내지지 않습니다. 기존 README는 ChatNest 계정과 ChatNest 서버가 없다고 명시합니다. ChatNest는 Zinbo나 목록의 어떤 서비스와도 제휴하지 않습니다. 이 문서를 작성할 당시 최신 GitHub 릴리스는 v0.8.1입니다.

## 스크린샷

![홈과 플랜](docs/screenshots/plan.png)

*홈과 플랜*

![앱 카탈로그](docs/screenshots/catalog.png)

*앱 카탈로그*

![설정](docs/screenshots/settings.png)

*설정*

![클래식 사이드바](docs/screenshots/sidebar-classic.png)

*클래식 사이드바*

![벚꽃 테마 사이드바](docs/screenshots/sidebar-sakura.png)

*벚꽃 테마 사이드바*

![기본 플랜 보기](docs/screenshots/basic-plan.png)

*기본 플랜 보기*

## 기능

- 중국과 전 세계의 널리 쓰이는 사이트 2만 개 이상 목록. 트래픽순이며 이름, 병음, URL로 검색할 수 있습니다.
- 격리된 세션. 같은 앱을 두 번 이상 추가할 수 있습니다.
- 사용자 지정 웹사이트와 앱별 프록시(시스템 프록시 또는 전용 프록시).
- 데스크톱 알림과 통합 받은편지함.
- 나란히 둘 수 있는 팝아웃 창. 최대화된 창도 포함합니다.
- 사이드바 테마(어두움 / 밝음 등). 사이트는 자체 모양을 유지합니다.
- 모든 데이터는 이 컴퓨터에만 남습니다.

## 요구 사항

Windows 설치 프로그램에는 Evergreen WebView2 런타임이 필요합니다(보통 Windows 11에 이미 있습니다. 없으면 설치 프로그램이 준비할 수 있습니다). 소스에서 빌드하려면 Node 22+와 Rust가 필요합니다. 설치 프로그램은 서명되지 않았습니다. macOS 패키지를 빌드한 경우에도 서명되지 않았다고 설명됩니다.

## 설치

[Releases](https://github.com/gatesenman/ChatNest/releases)에서 Windows NSIS 설치 프로그램(`ChatNest_*_x64-setup.exe`)을 내려받으세요. 빌드는 서명되어 있지 않습니다.

소스에서 빌드하려면 Node 22 이상과 Rust가 필요합니다. 아이콘 팩은 `src-tauri/resources/icons.pack.gz`로 제공되며 `node scripts/prepare-icons.mjs`가 압축을 풉니다(`npm run dist:*`에서도 자동 실행됩니다).

CI는 `main`과 끌어오기 요청에서 테스트를 실행합니다. `v*` 태그를 달거나 워크플로를 수동으로 실행하면 설치 프로그램을 빌드하고, GitHub Release에 첨부하며, 릴리스 노트에 SHA-256을 게시합니다.

## 관련 문서

- [변경 기록](CHANGELOG.md)
- [라이선스 파일](LICENSE)

## 기여

이슈와 풀 리퀘스트를 환영합니다. 저장소에 CONTRIBUTING.md, SECURITY.md 또는 CODE_OF_CONDUCT.md가 있으면 해당 문서를 따라 주세요.

## 라이선스

이 프로젝트는 MIT 라이선스입니다. 자세한 내용은 [LICENSE](LICENSE) 파일을 참고하세요.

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

