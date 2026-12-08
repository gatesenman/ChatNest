# ChatNest

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

Una aplicación de escritorio que reúne en una ventana los sitios web que ya usa. Cada sitio es un webview aislado con sus propias cookies. No hay cuenta ni servidor de ChatNest.

**Última versión:** [v0.8.1](https://github.com/gatesenman/ChatNest/releases/tag/v0.8.1)

ChatNest reúne sitios como WeChat, WhatsApp, Gmail, ChatGPT y miles más en una sola ventana de escritorio. Lo que escriba no se envía a un servidor de ChatNest: el README existente indica que no hay cuenta ni servidor de ChatNest. ChatNest no está afiliado a Zinbo ni a ninguno de los servicios del catálogo. La última versión de GitHub en el momento de redactar este documento es la v0.8.1.

## Capturas de pantalla

![Inicio y plan](docs/screenshots/plan.png)

*Inicio y plan*

![Catálogo de apps](docs/screenshots/catalog.png)

*Catálogo de apps*

![Ajustes](docs/screenshots/settings.png)

*Ajustes*

![Barra lateral clásica](docs/screenshots/sidebar-classic.png)

*Barra lateral clásica*

![Barra lateral tema sakura](docs/screenshots/sidebar-sakura.png)

*Barra lateral tema sakura*

![Vista del plan básico](docs/screenshots/basic-plan.png)

*Vista del plan básico*

## Funciones

- Un catálogo de más de 20 000 sitios de uso amplio (China y el mundo), ordenados por tráfico, con búsqueda por nombre, pinyin o URL.
- Sesiones aisladas; puede añadir la misma aplicación más de una vez.
- Sitios web personalizados y proxies por aplicación (proxy del sistema o un proxy dedicado).
- Notificaciones de escritorio y bandeja unificada.
- Ventanas emergentes que pueden funcionar juntas, incluidas las maximizadas.
- Temas de la barra lateral (oscuro / claro y otros); los sitios conservan su propio aspecto.
- Todos los datos permanecen en este equipo.

## Requisitos

El instalador de Windows necesita el runtime Evergreen WebView2 (normalmente ya presente en Windows 11; el instalador puede instalarlo si falta). Compilar desde el código requiere Node 22+ y Rust. Los instaladores no están firmados. Los paquetes de macOS, si se compilan, también se describen como no firmados.

## Instalación

Descargue el instalador NSIS de Windows (`ChatNest_*_x64-setup.exe`) desde [Releases](https://github.com/gatesenman/ChatNest/releases). Las compilaciones no están firmadas.

Para construir desde el código necesita Node 22+ y Rust. El paquete de iconos se entrega como `src-tauri/resources/icons.pack.gz` y lo descomprime `node scripts/prepare-icons.mjs` (también se ejecuta automáticamente desde `npm run dist:*`).

CI ejecuta pruebas en `main` y en las solicitudes de incorporación. Etiquete `v*` (o ejecute el flujo de trabajo manualmente) para construir instaladores, adjuntarlos a una publicación de GitHub y publicar el SHA-256 en las notas de la publicación.

## Documentación

- [Registro de cambios](CHANGELOG.md)
- [Archivo de licencia](LICENSE)

## Contribuir

Se aceptan incidencias y solicitudes de incorporación. Si el repositorio incluye CONTRIBUTING.md, SECURITY.md o CODE_OF_CONDUCT.md, sígalos.

## Licencia

Este proyecto se publica bajo la licencia MIT. Consulte el archivo [LICENSE](LICENSE) para más detalles.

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

