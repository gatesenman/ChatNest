# ChatNest iteration log

Each round builds the desktop app, runs it, and records what a person would actually hit.

## Round 1 — the page only filled the bottom half

The shell looked right, but a tile pointed at example.com drew only in the lower half of the window. The sidebar was still there; the page started at y=400 in an 800px window.

Cause: on Linux, Tauri does not position a child webview. It packs every webview into the main window’s vertical box, so the shell and the site each get half. Windows and macOS use a real child webview (`build_as_child`).

Fix: on Linux each tile is a borderless window, transient for the main window, parked over the pane (x=68, y=40, 1212×760 on a 1280×800 window). Closing the main window hides those windows too. Focusing a tile focuses its window. Windows and macOS still use child webviews in device pixels.

Checked on Linux: example.com fills the pane, the sidebar stays clickable, and `xwininfo` shows `Example 1212x760+68+40`.

![Pane filled](docs/iterations/01-pane.png)

## Round 2 — two accounts, two cookie jars

A local page sets `home=1` or `work=1` and prints every cookie it can see. Home showed only `home=1 isolated`. After clicking the second tile, Work showed only `work=1 isolated`. The profiles are separate directories. The window title became `ChatNest (2)` from the home page title `(2) home`.

Clicking the tile works. Ctrl+1 also switches, once the key goes to the tile’s window (there is no window manager under the test display, so a bare `xdotool key` never arrived). Inactive tiles are unmapped; `xwininfo` still lists them, but their map state is `IsUnMapped`.

The native `title` tooltip on a tile popped a second window over the page. Tiles now use `aria-label` only.

![Home session](docs/iterations/02-home.png)

![Work session](docs/iterations/02-work.png)

## Round 3 — unread counts follow the page

The lab page starts as `(2) home` and a red badge. Clicking “Add an unread” changed the page badge, the tile badge, and the window title together to 3. That path is the document-title callback, the same one WhatsApp uses when the title becomes `(3) WhatsApp`.

![Unread 3](docs/iterations/03-unread.png)

## Round 4 — quiet, mute, and pause stay quiet

With quiet hours set to the whole day, with the tile muted, and with pause-everything, an automatic `new Notification(...)` produced no `chatnest notify` line. The same page without those gates logged both the synthetic “2 unread” notice and “Automatic notification”. The title bar shows a Quiet hours chip while the count stays visible.

![Quiet hours](docs/iterations/04-quiet.png)

Service-worker `showNotification` is not hooked. The page script only wraps `window.Notification`. A worker notification is a remaining limit on every platform.

## Round 5 — reorder and the tile menu

A pointer drag (not only the HTML5 drag event, which the test display never synthesized) moved Work above Home. Relaunching the same state file kept that order, so the drag was saved.

Right-click opens the tile menu: name, emoji, mute, sleep, quiet hours, zoom, reload, fresh start, and remove. The menu used to run off the bottom of the window, so Save and Remove were clipped. It now scrolls inside the space under the cursor.

![Tile menu](docs/iterations/05-menu.png)

![Order kept after restart](docs/iterations/09-persist.png)

## Round 6 — the six themes

Classic, Ocean, Forest, Lavender, Sakura, and Paper all paint the sidebar and title bar. Sakura and Paper stay light; the page underneath is unchanged. The active mark is a slightly thicker accent, and a locked tile draws a small lock instead of a dot.

![Sakura](docs/iterations/06-sakura.png)

![Paper](docs/iterations/06-paper.png)

## Round 7 — smart sleep

Home was marked keep-awake. Work was not, and its last use was already in the past. After the maintenance tick, Work’s saved state was `sleeping: true` and the sidebar showed the crescent. Home stayed open. The tick interval is 20 seconds, or `CHATNEST_TICK_SECS` when set.

![Work asleep](docs/iterations/07-sleep.png)

## Round 8 — settings

The gear opens General: launch at startup, close to tray, sleep minutes, and the 1024 MB restart line. Notifications, appearance, your plan, and about are the other tabs. Closing the window is handled as hide-to-tray; tile windows are hidden first so a Linux satellite cannot stay on screen after the shell is gone.

![Settings](docs/iterations/08-settings.png)

## Round 9 — Basic after the trial

With the trial date 40 days in the past and three tiles, the third tile is locked (the lock mark) and its unread count is left out of the window title. The first two keep running. Restoring the trial, or a `CHATNEST-PRO` key, turns them back on. State is the JSON file next to the profile folders; a second launch shows the same tiles, order, emoji, and unread count.

![Basic lock](docs/iterations/09-basic.png)
