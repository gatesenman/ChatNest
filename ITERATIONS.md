# ChatNest iteration log

Each round builds the desktop app, runs it, and records what a person would actually hit.

## Round 1 — the page only filled the bottom half

The shell looked right, but a tile pointed at example.com drew only in the lower half of the window. The sidebar was still there; the page started at y=400 in an 800px window.

Cause: on Linux, Tauri does not position a child webview. It packs every webview into the main window’s vertical box, so the shell and the site each get half. Windows and macOS use a real child webview (`build_as_child`).

Fix: on Linux each tile is a borderless window, transient for the main window, parked over the pane (x=68, y=40, 1212×760 on a 1280×800 window). Closing the main window hides those windows too. Focusing a tile focuses its window. Windows and macOS still use child webviews in device pixels.

Checked on Linux: example.com fills the pane, the sidebar stays clickable, and `xwininfo` shows `Example 1212x760+68+40`.

![Pane filled](docs/iterations/01-pane.png)
