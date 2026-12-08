# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Português** · [Русский](README.ru.md)

Uma aplicação de ambiente de trabalho que reúne numa janela os sítios Web que já usa. Cada sítio é um webview isolado com as suas próprias cookies. Não há conta nem servidor ChatNest.

**Última versão:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

O ChatNest reúne sítios como o WeChat, o WhatsApp, o Gmail, o ChatGPT e milhares de outros numa só janela de ambiente de trabalho. O que escrever não é enviado para um servidor ChatNest — o README existente indica que não há conta nem servidor ChatNest. O ChatNest não está afiliado à Zinbo nem a nenhum dos serviços do catálogo. A versão mais recente do GitHub no momento em que este documento foi escrito é a v0.8.1.

## Capturas de ecrã

![Início e plano](docs/screenshots/plan.png)

*Início e plano*

![Catálogo de aplicações](docs/screenshots/catalog.png)

*Catálogo de aplicações*

![Definições](docs/screenshots/settings.png)

*Definições*

![Barra lateral clássica](docs/screenshots/sidebar-classic.png)

*Barra lateral clássica*

![Barra lateral tema sakura](docs/screenshots/sidebar-sakura.png)

*Barra lateral tema sakura*

![Vista do plano básico](docs/screenshots/basic-plan.png)

*Vista do plano básico*

## Funcionalidades

- Um catálogo de mais de 20 000 sítios amplamente usados (China e o mundo), ordenados por tráfego, com pesquisa por nome, pinyin ou URL.
- Sessões isoladas; pode adicionar a mesma aplicação mais de uma vez.
- Sítios Web personalizados e proxies por aplicação (proxy do sistema ou um proxy dedicado).
- Notificações no ambiente de trabalho e caixa unificada.
- Janelas destacadas que podem funcionar lado a lado, incluindo janelas maximizadas.
- Temas da barra lateral (escuro / claro e outros); os sítios conservam o seu próprio aspeto.
- Todos os dados ficam neste computador.

## Requisitos

O instalador do Windows precisa do runtime Evergreen WebView2 (normalmente já presente no Windows 11; o instalador pode instalá-lo se faltar). Compilar a partir do código requer Node 22+ e Rust. Os instaladores não estão assinados. Os pacotes macOS, se compilados, também são descritos como não assinados.

## Instalação

Transfira o instalador NSIS do Windows (`ChatNest_*_x64-setup.exe`) a partir de [Releases](https://github.com/gatesenman/ChatNest/releases). As compilações não estão assinadas.

Para compilar a partir do código precisa de Node 22+ e Rust. O pacote de ícones é fornecido como `src-tauri/resources/icons.pack.gz` e é descomprimido por `node scripts/prepare-icons.mjs` (também executado automaticamente a partir de `npm run dist:*`).

O CI corre testes em `main` e nos pedidos de incorporação. Etiquete `v*` (ou execute o fluxo de trabalho manualmente) para compilar instaladores, anexá-los a uma publicação no GitHub e publicar o SHA-256 nas notas da publicação.

## Documentação

- [Registo de alterações](CHANGELOG.md)
- [Ficheiro de licença](LICENSE)

## Contribuir

Issues e pull requests são bem-vindos. Se o repositório incluir CONTRIBUTING.md, SECURITY.md ou CODE_OF_CONDUCT.md, siga esses documentos.

## Licença

Este projeto é licenciado sob a licença MIT. Consulte o ficheiro [LICENSE](LICENSE) para mais pormenores.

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

