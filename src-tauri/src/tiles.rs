use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

pub static NEEDS_LAYOUT: AtomicBool = AtomicBool::new(false);
static TILE_OP: Mutex<()> = Mutex::new(());
static PLACE: Mutex<()> = Mutex::new(());

static WAKE: (Mutex<bool>, std::sync::Condvar) = (Mutex::new(false), std::sync::Condvar::new());

pub fn request_layout() {
    NEEDS_LAYOUT.store(true, Ordering::Relaxed);
    if let Ok(mut flag) = WAKE.0.try_lock() {
        *flag = true;
        WAKE.1.notify_all();
    }
}

/// Orchestrator nap that ends early on `request_layout`.
pub fn wait_for_layout(limit: std::time::Duration) {
    let guard = WAKE.0.lock().unwrap_or_else(|poison| poison.into_inner());
    let (mut guard, _) = WAKE
        .1
        .wait_timeout_while(guard, limit, |flag| !*flag && !NEEDS_LAYOUT.load(Ordering::Relaxed))
        .unwrap_or_else(|poison| poison.into_inner());
    *guard = false;
}

use tauri::{
    webview::{DownloadEvent, NewWindowResponse, PageLoadEvent},
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Rect,
    WebviewUrl, WindowEvent,
};
#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
use tauri::webview::WebviewBuilder;
use tauri::webview::ScrollBarStyle;
use url::Url;

use crate::logic::profile_bytes;
use crate::model::brand;
use crate::session::{self, ReportEffect};

/// The shell window. After the first `add_child` the window holds two webviews, and
/// `get_webview_window("main")` returns None from then on (0.2.3 parked tiles, ignored
/// resizes and failed its self-test because of that). Always look up the bare window.
pub fn main_window(app: &AppHandle) -> Option<tauri::Window> {
    app.get_window("main")
}

/// The shell's own webview (React UI), for eval.
pub fn shell_webview(app: &AppHandle) -> Option<tauri::Webview> {
    app.get_webview("main")
}

/// Label of the tile currently placed in the pane. Only touched with try_lock from the
/// UI thread, and never held across a webview call.
static SHOWN: Mutex<Option<String>> = Mutex::new(None);

fn set_shown(label: Option<String>) {
    *SHOWN.lock().unwrap_or_else(|poison| poison.into_inner()) = label;
}

pub fn shown_label() -> Option<String> {
    SHOWN.lock().unwrap_or_else(|poison| poison.into_inner()).clone()
}

/// Resize fast path. Runs on the UI thread inside the window-event callback with the
/// new client size, so the page follows the frame while it is being dragged instead of
/// waiting for the orchestrator. Tauri handles webview calls made on the main thread
/// synchronously, so nothing here waits on another thread.
pub fn fit_now(app: &AppHandle, window: &tauri::Window, inner: PhysicalSize<u32>, scale: f64) {
    let label = match SHOWN.try_lock() {
        Ok(guard) => guard.clone(),
        Err(_) => None,
    };
    let Some(label) = label else { return };
    if session_try_hidden() {
        return;
    }
    let Some(webview) = app.get_webview(&label) else { return };
    let (position, size) = pane_physical(inner, scale);
    let _ = window;
    let _ = webview.set_bounds(Rect { position: position.into(), size: size.into() });
}

fn session_try_hidden() -> bool {
    OVERLAY_OR_HIDDEN.load(Ordering::Relaxed)
}

/// Mirrors "overlay open or shell hidden" for the UI-thread fast path (no session lock there).
pub static OVERLAY_OR_HIDDEN: AtomicBool = AtomicBool::new(false);
pub static ASSISTANT_OPEN: AtomicBool = AtomicBool::new(false);

/// Desktop Chrome UA without the "Edg/" token. Sites such as Web WeChat treat the
/// default WebView2 UA as an outdated / unsupported browser and abort the load.
pub const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";


/// Pane rectangle in physical client pixels: right of the sidebar, below the title bar,
/// to the exact right and bottom edge. Floor the inset so the page overlaps the shell by
/// a fraction of a pixel instead of leaving a hairline gap at 125 % / 175 %.
pub fn pane_physical(inner: PhysicalSize<u32>, scale: f64) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let x = (brand().sidebar_width * scale).floor() as i32;
    let y = (brand().titlebar_height * scale).floor() as i32;
    let right = if ASSISTANT_OPEN.load(Ordering::Relaxed) {
        (360.0 * scale).floor() as i32
    } else {
        0
    };
    let width = (inner.width as i32 - x - right).max(1) as u32;
    let height = (inner.height as i32 - y).max(1) as u32;
    (PhysicalPosition::new(x, y), PhysicalSize::new(width, height))
}

pub fn label(id: &str) -> String {
    format!("tile-{id}")
}

pub fn sync(app: &AppHandle) -> Result<(), String> {
    let mut briefs = session::briefs(app);
    briefs.sort_by_key(|tile| !tile.active);
    let mut later = Vec::new();
    for tile in &briefs {
        // Keep every awake tile's webview. Closing it on blur reloads the page
        // and drops badges. Sleep and a removed tile are the only reasons to destroy one.
        if tile.enabled && !tile.sleeping {
            if tile.active {
                ensure(app, &tile.id)?;
            } else {
                later.push(tile.id.clone());
            }
        } else {
            close(app, &tile.id);
        }
    }
    layout(app);
    if !later.is_empty() {
        let app = app.clone();
        std::thread::spawn(move || {
            for (index, id) in later.into_iter().enumerate() {
                std::thread::sleep(std::time::Duration::from_millis(700 * (index as u64 + 1)));
                crate::diag::line(&format!("stagger ensure {id}"));
                let _ = ensure(&app, &id);
                layout(&app);
            }
        });
    }
    Ok(())
}

pub fn focus(app: &AppHandle, id: &str) -> Result<(), String> {
    crate::diag::line(&format!("focus {id}"));
    session::focus(app, id)?;
    crate::notify::clear_tile(app, id);
    ensure(app, id)?;
    present(app);
    layout(app);
    if let Some(satellite) = app.get_webview_window(&label(id)) {
        let _ = satellite.set_focus();
    }
    Ok(())
}

fn tile_script(id: &str, token: &str) -> String {
    include_str!("inject.js")
        .replace("__CHATNEST_ID__", id)
        .replace("__CHATNEST_TOKEN__", token)
        .replace("\"__CHATNEST_NATIVE__\"", "\"0\"") // shim always on; WebView2 hook still catches SW-only notifications
}

fn permission_response(kind: tauri::webview::PermissionKind) -> tauri::webview::PermissionResponse {
    use tauri::webview::{PermissionKind, PermissionResponse};
    match kind {
        PermissionKind::Microphone | PermissionKind::Camera | PermissionKind::Notifications => PermissionResponse::Allow,
        _ => PermissionResponse::Default,
    }
}

pub fn ensure(app: &AppHandle, id: &str) -> Result<(), String> {
    let _guard = TILE_OP.lock().unwrap_or_else(|poison| poison.into_inner());
    let Some(tile) = session::brief(app, id) else {
        return Err("That tile is already gone.".into());
    };
    if app.get_webview(&label(id)).is_some() {
        let _ = set_zoom(app, id, tile.zoom);
        crate::diag::line(&format!("ensure {id} already open"));
        return Ok(());
    }
    if tile.popped {
        crate::diag::line(&format!("ensure {id} create float {}", tile.url));
        return ensure_float(app, &tile);
    }
    crate::diag::line(&format!("ensure {id} create {}", tile.url));
    let window = main_window(app).ok_or_else(|| "The main window is not open.".to_string())?;
    let url = Url::parse(&tile.url).map_err(|error| error.to_string())?;
    let directory = session::profile_dir(app, id)?;
    let result = {
        #[cfg(any(
            target_os = "linux",
            target_os = "dragonfly",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "openbsd"
        ))]
        {
            ensure_satellite(app, &window, id, &tile, url, directory)
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "dragonfly",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "openbsd"
        )))]
        {
            // A proxy change restarts the tile; the old WebView2 browser process for this
            // profile can take a moment to exit, and a new environment with different
            // arguments fails until it has. Retry instead of showing an error.
            let mut attempt = 0;
            loop {
                match ensure_child(app, &window, id, &tile, url.clone(), directory.clone()) {
                    Ok(()) => break Ok(()),
                    Err(error) if attempt < 8 && app.get_webview(&label(id)).is_none() => {
                        attempt += 1;
                        crate::diag::line(&format!("ensure {id} retry {attempt} after {error}"));
                        std::thread::sleep(std::time::Duration::from_millis(600));
                    }
                    Err(error) => break Err(error),
                }
            }
        }
    };
    match result {
        Ok(()) => {
            crate::diag::line(&format!("ensure {id} created"));
            layout(app);
            Ok(())
        }
        Err(error) => {
            crate::diag::line(&format!("ensure {id} error {error}"));
            session::mark_error(app, id, error.clone());
            let _ = app.emit(
                "tile-status",
                serde_json::json!({ "id": id, "status": "error", "message": error }),
            );
            Err(format!("Couldn't open this page. {error}"))
        }
    }
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
fn ensure_child(
    app: &AppHandle,
    window: &tauri::Window,
    id: &str,
    tile: &session::TileBrief,
    url: Url,
    directory: std::path::PathBuf,
) -> Result<(), String> {
    let bytes = profile_bytes(id);
    let script = tile_script(id, &tile.token);
    let app_title = app.clone();
    let id_title = id.to_string();
    let app_page = app.clone();
    let id_page = id.to_string();
    let zoom = tile.zoom;
    let app_popup = app.clone();
    let directory_popup = directory.clone();
    let args = crate::proxy::browser_args(id, &tile.proxy)?;
    crate::diag::line(&format!("ensure {id} route {}", crate::proxy::describe(&tile.proxy)));
    let args_popup = args.clone();
    let builder = WebviewBuilder::new(label(id), WebviewUrl::External(url))
        .additional_browser_args(&args)
        .initialization_script_for_all_frames(&script)
        .data_directory(directory)
        .data_store_identifier(bytes)
        .disable_drag_drop_handler()
        .enable_clipboard_access()
        .user_agent(CHROME_UA)
        .zoom_hotkeys_enabled(false)
        .scroll_bar_style(bar_style())
        .devtools(cfg!(debug_assertions))
        .on_document_title_changed(move |_webview, title| {
            dispatch(app_title.clone(), session::handle_title(&app_title, &id_title, &title));
        })
        .on_page_load(move |webview, payload| {
            let _ = zoom;
            handle_page_load(webview.app_handle(), &id_page, payload.event(), payload.url());
        })
        .on_download(move |webview, event| handle_download(&webview, event))
        .on_new_window(move |target, _features| open_popup(&app_popup, target, &directory_popup, bytes, Some(args_popup.clone())))
        .on_permission_request(|_webview, kind| permission_response(kind));
    let (position, size) = content_rect(window);
    let webview = window
        .add_child(builder, position, size)
        .map_err(|error| error.to_string())?;
    crate::notify::hook(app, id, &webview);
    let _ = set_zoom(app, id, tile.zoom);
    crate::diag::line(&format!("ensure {id} child bounds set, not parked"));
    Ok(())
}

/// Linux packs child webviews into the main window's vertical box, so the page only
/// receives the leftover half. A borderless window parked over the pane avoids that.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn ensure_satellite(
    app: &AppHandle,
    window: &tauri::Window,
    id: &str,
    tile: &session::TileBrief,
    url: Url,
    directory: std::path::PathBuf,
) -> Result<(), String> {
    let bytes = profile_bytes(id);
    let script = tile_script(id, &tile.token);
    let (x, y, width, height) = pane_screen(window);
    let proxy_url = linux_proxy_url(id, &tile.proxy)?;
    let app_title = app.clone();
    let id_title = id.to_string();
    let app_page = app.clone();
    let id_page = id.to_string();
    let zoom = tile.zoom;
    let app_popup = app.clone();
    let directory_popup = directory.clone();
    let built = tauri::WebviewWindowBuilder::new(app, label(id), WebviewUrl::External(url))
        .title(&tile.name)
        .decorations(false)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .shadow(false)
        .inner_size(width as f64, height as f64)
        .position(x as f64, y as f64)
        .initialization_script_for_all_frames(&script)
        .data_directory(directory)
        .data_store_identifier(bytes)
        .disable_drag_drop_handler()
        .enable_clipboard_access()
        .user_agent(CHROME_UA)
        .zoom_hotkeys_enabled(false)
        .scroll_bar_style(bar_style())
        .devtools(cfg!(debug_assertions))
        .on_document_title_changed(move |_webview, title| {
            dispatch(app_title.clone(), session::handle_title(&app_title, &id_title, &title));
        })
        .on_page_load(move |webview, payload| {
            let _ = zoom;
            handle_page_load(webview.app_handle(), &id_page, payload.event(), payload.url());
        })
        .on_download(|webview, event| handle_download(&webview, event))
        .on_new_window(move |target, _features| open_popup(&app_popup, target, &directory_popup, bytes, None))
        .on_permission_request(|_webview, kind| permission_response(kind));
    let built = match proxy_url {
        Some(proxy) => built.proxy_url(proxy),
        None => built,
    };
    let built = built
        .build()
        .map_err(|error| error.to_string())?;
    // position() above is logical. Pin the satellite in physical screen pixels.
    let _ = built.set_position(PhysicalPosition::new(x, y));
    let _ = built.set_size(PhysicalSize::new(width, height));
    let _ = set_zoom(app, id, tile.zoom);
    Ok(())
}

/// WebKitGTK takes the route as a URL; it has no "direct" switch and no SOCKS auth,
/// so credentials go through the same local forwarder as on Windows.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn linux_proxy_url(id: &str, proxy: &crate::model::TileProxy) -> Result<Option<Url>, String> {
    let Some(upstream) = crate::proxy::Upstream::from_tile(id, proxy) else {
        return Ok(None);
    };
    let text = if !upstream.username.is_empty() || !upstream.password.is_empty() || upstream.scheme == "https" {
        format!("http://127.0.0.1:{}", crate::proxy::forwarder(id, upstream)?)
    } else {
        format!("{}://{}:{}", upstream.scheme, upstream.host, upstream.port)
    };
    Url::parse(&text).map(Some).map_err(|error| error.to_string())
}

fn open_popup<R: tauri::Runtime>(
    app: &AppHandle<R>,
    target: Url,
    directory: &Path,
    bytes: [u8; 16],
    #[allow(unused_variables)] args: Option<String>,
) -> NewWindowResponse<R> {
    if target.scheme() != "https" && target.scheme() != "http" {
        return NewWindowResponse::Deny;
    }
    static POPUPS: AtomicU64 = AtomicU64::new(1);
    let label = format!("pop-{}", POPUPS.fetch_add(1, Ordering::Relaxed));
    let window = tauri::WebviewWindowBuilder::new(app, &label, WebviewUrl::External(target))
        .title(&brand().name)
        .inner_size(960.0, 720.0)
        .data_directory(directory.to_path_buf())
        .data_store_identifier(bytes)
        .scroll_bar_style(bar_style())
        .user_agent(CHROME_UA)
        .disable_drag_drop_handler()
        .enable_clipboard_access();
    #[cfg(windows)]
    let window = match args {
        Some(args) => window.additional_browser_args(&args),
        None => window,
    };
    let window = window.build();
    match window {
        Ok(window) => NewWindowResponse::Create { window },
        Err(error) => {
            eprintln!("chatnest popup: {error}");
            NewWindowResponse::Deny
        }
    }
}

fn handle_download<R: tauri::Runtime>(webview: &tauri::Webview<R>, event: DownloadEvent<'_>) -> bool {
    if let DownloadEvent::Requested { destination, .. } = event {
        if let Ok(dir) = webview.app_handle().path().download_dir() {
            let name = destination
                .file_name()
                .map(|name| name.to_os_string())
                .unwrap_or_else(|| "download".into());
            let mut path = dir.join(&name);
            let mut suffix = 1;
            while path.exists() {
                let file_name = name.to_string_lossy();
                let (stem, ext) = file_name
                    .rsplit_once('.')
                    .map(|(stem, ext)| (stem.to_string(), format!(".{ext}")))
                    .unwrap_or_else(|| (file_name.to_string(), String::new()));
                path = dir.join(format!("{stem}-{suffix}{ext}"));
                suffix += 1;
            }
            *destination = path;
        }
    }
    true
}

pub fn hide_tiles(app: &AppHandle) {
    for tile in session::briefs(app) {
        if let Some(satellite) = app.get_webview_window(&label(&tile.id)) {
            let _ = satellite.hide();
        } else if let Some(webview) = app.get_webview(&label(&tile.id)) {
            let _ = webview.hide();
        }
    }
}

pub fn close(app: &AppHandle, id: &str) {
    crate::fit::invalidate(id);
    if let Some(window) = app.get_webview_window(&label(id)) {
        let _ = window.close();
        return;
    }
    if let Some(webview) = app.get_webview(&label(id)) {
        let _ = webview.close();
    }
}

pub fn reload(app: &AppHandle, id: &str) {
    crate::diag::line(&format!("reload {id}"));
    let _ = session::clear_error(app, id);
    if app.get_webview(&label(id)).is_none() {
        let _ = ensure(app, id);
    } else if let Some(tile) = session::brief(app, id) {
        if let (Some(webview), Ok(literal)) = (app.get_webview(&label(id)), serde_json::to_string(&tile.url)) {
            let _ = webview.eval(format!("location.replace({literal})"));
        }
    }
    layout(app);
    let _ = session::publish(app);
}

pub fn restart(app: &AppHandle, id: &str) -> Result<(), String> {
    close(app, id);
    session::mark_restart(app, id);
    ensure(app, id)?;
    layout(app);
    Ok(())
}

/// Rebuild a tile's webview after its network route changed. Each route needs a new
/// WebView2 environment, which only takes effect once the old browser process is gone.
pub fn rebuild(app: &AppHandle, id: &str) -> Result<(), String> {
    crate::diag::line(&format!("rebuild {id}"));
    close(app, id);
    crate::proxy::stop_forwarder(id);
    LAST_SHOW.lock().unwrap_or_else(|poison| poison.into_inner()).remove(id);
    let awake = session::brief(app, id).is_some_and(|tile| tile.enabled && !tile.sleeping);
    if awake {
        std::thread::sleep(std::time::Duration::from_millis(900));
        ensure(app, id)?;
    }
    layout(app);
    Ok(())
}

/// Zoom goes through fit::apply so a page wider than the pane is fitted, not scrolled.
pub fn set_zoom(app: &AppHandle, id: &str, _zoom: f64) -> Result<(), String> {
    crate::fit::invalidate(id);
    crate::fit::apply(app, id);
    Ok(())
}

pub fn layout(app: &AppHandle) {
    let _place = PLACE.lock().unwrap_or_else(|poison| poison.into_inner());
    let Some(window) = main_window(app) else {
        crate::diag::line("layout no main window");
        return;
    };
    // Do not trust is_visible(): on Windows it stayed false while the shell was on screen,
    // so the active page was parked off-screen forever. Hide only when we hid the shell.
    let hidden = session::shell_hidden();
    let overlay = session::overlay_open(app);
    OVERLAY_OR_HIDDEN.store(hidden || overlay, Ordering::Relaxed);
    let mut placed = None;
    if overlay {
        // The tile webview keeps keyboard focus until we hand it back, so Esc never
        // reached the shell dialog.
        let _ = window.set_focus();
    }
    let tiles = session::briefs(app);
    let pane = session::pane_id();
    for tile in &tiles {
        if tile.popped {
            if let Some(window) = app.get_webview_window(&label(&tile.id)) {
                if hidden {
                    let _ = window.hide();
                } else {
                    let _ = window.show();
                }
            }
        }
    }
    // Park every hidden tile first, then show the pane tile so it is the top child.
    for pass in [false, true] {
        for tile in &tiles {
            if tile.popped {
                continue;
            }
            let show = !hidden
                && !overlay
                && pane.as_deref() == Some(tile.id.as_str())
                && tile.enabled
                && !tile.sleeping
                && !tile.failed;
            if show != pass {
                continue;
            }
            if place(app, &window, &tile.id, show) {
                placed = Some(label(&tile.id));
            }
        }
    }
    set_shown(placed);
}

/// True when the tile ended up visible in the pane.
fn place(app: &AppHandle, window: &tauri::Window, id: &str, show: bool) -> bool {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    if let Some(satellite) = app.get_webview_window(&label(id)) {
        if show {
            let (x, y, width, height) = pane_screen(window);
            crate::diag::line(&format!("show-satellite {id} x={x} y={y} w={width} h={height}"));
            let _ = satellite.set_position(PhysicalPosition::new(x, y));
            let _ = satellite.set_size(PhysicalSize::new(width, height));
            let _ = satellite.show();
        } else {
            crate::diag::line(&format!("park-satellite {id}"));
            let _ = satellite.set_position(PhysicalPosition::new(-8000, -8000));
            let _ = satellite.hide();
        }
        return show;
    }
    let Some(webview) = app.get_webview(&label(id)) else {
        return false;
    };
    if show {
        let (position, size) = content_rect(window);
        let key = (position.x, position.y, size.width, size.height);
        let mut last = LAST_SHOW.lock().unwrap_or_else(|poison| poison.into_inner());
        if last.get(id) != Some(&key) {
            crate::diag::line(&format!(
                "show {id} x={} y={} w={} h={} (physical)",
                position.x, position.y, size.width, size.height
            ));
            last.insert(id.to_string(), key);
        }
        drop(last);
        // Apply on the UI thread with the size it has *now*. Setting bounds from this
        // thread raced the resize fast path: a size read here a moment earlier could
        // land after the UI thread had already fitted the new size, leaving a strip
        // until the next layout. Messages to the UI thread keep their order, so this
        // still lands after the parks above.
        let app_ui = app.clone();
        let label_ui = label(id);
        let posted = app.run_on_main_thread(move || {
            let (Some(window), Some(webview)) = (main_window(&app_ui), app_ui.get_webview(&label_ui)) else {
                return;
            };
            let (position, size) = content_rect(&window);
            let _ = webview.set_bounds(Rect { position: position.into(), size: size.into() });
            let _ = webview.show();
            // Off the UI thread: apply() takes the session lock.
            let id = label_ui.trim_start_matches("tile-").to_string();
            std::thread::spawn(move || crate::fit::apply(&app_ui, &id));
        });
        if posted.is_err() {
            let _ = webview.set_bounds(Rect { position: position.into(), size: size.into() });
            let _ = webview.show();
        }
        let _ = window;
        true
    } else {
        let mut last = LAST_SHOW.lock().unwrap_or_else(|poison| poison.into_inner());
        if last.remove(id).is_some() || !PARKED_ONCE.lock().unwrap_or_else(|p| p.into_inner()).contains(id) {
            crate::diag::line(&format!("park {id}"));
            PARKED_ONCE.lock().unwrap_or_else(|p| p.into_inner()).insert(id.to_string());
        }
        drop(last);
        conceal(&webview);
        false
    }
}

static LAST_SHOW: std::sync::LazyLock<Mutex<std::collections::HashMap<String, (i32, i32, u32, u32)>>> =
    std::sync::LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));
static PARKED_ONCE: std::sync::LazyLock<Mutex<std::collections::HashSet<String>>> =
    std::sync::LazyLock::new(|| Mutex::new(std::collections::HashSet::new()));

/// WebView2's IsVisible flag does not always take a child HWND out of the compositor.
/// A 1×1 rectangle off the parent window cannot cover a dialog even when hide is ignored.
fn conceal(webview: &tauri::Webview) {
    let parked = Rect {
        position: LogicalPosition::new(-8000.0, -8000.0).into(),
        size: LogicalSize::new(1.0, 1.0).into(),
    };
    // Park off the parent so the HWND cannot cover a dialog. Do not hide() —
    // a hidden WebView2 document is frozen, and background notifications never arrive.
    let _ = webview.set_bounds(parked);
    let _ = webview.show();
}

const LOAD_PROBE: &str = r##"(function(){try{var text=(document.body&&document.body.innerText)||"";var proto=location.protocol||"";var href=String(location.href||"");var title=String(document.title||"");var info=" proto="+proto+" href="+href.slice(0,180)+" title="+title.slice(0,80)+" text="+text.replace(/\s+/g," ").slice(0,160);if(proto==="chrome-error:"||proto==="edge:")return "ERR_FAILED"+info;var node=document.querySelector(".error-code,#error-code,#main-frame-error,.neterror,.interstitial-wrapper");var blob=(node&&node.innerText)||text;var coded=blob.match(/ERR_[A-Z0-9_]+/);var interstitial=!!node||/连接不安全|您的连接不是专用连接|this site can.t be reached|your connection is not private|NET::ERR_|嗯… 无法访问|无法访问此页面/i.test(text);if(coded&&interstitial)return coded[0]+info;if(interstitial&&text.length<8000)return "ERR_FAILED"+info;if(text.length<2200&&/couldn.t sign you in|this browser or app may not be secure|browser is not supported|sign-in is not supported|不支持此浏览器|请使用浏览器打开/i.test(text))return "ERR_BLOCKED"+info;return "ok"+info;}catch(e){return "err:"+e;}})()"##;

fn classify_probe(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let value = if trimmed.starts_with('"') {
        serde_json::from_str::<String>(trimmed).unwrap_or_default()
    } else if trimmed.is_empty() || trimmed == "null" {
        String::new()
    } else {
        trimmed.trim_matches('"').to_string()
    };
    value.starts_with("ERR_").then_some(value)
}

fn friendly_load_error(code: &str) -> String {
    code.split_whitespace().next().unwrap_or(code).to_string()
}

/// Rebuild this tile using a temporary route (does not change the saved proxy).
pub fn retry_route(app: &AppHandle, id: &str, mode: Option<&str>) -> Result<(), String> {
    crate::session::set_route_override(id, mode);
    if let Some(mode) = mode {
        crate::session::note_route(id, &format!("已切换为{mode}并重试。"));
    }
    crate::session::clear_error(app, id);
    rebuild(app, id)
}


fn handle_page_load(app: &AppHandle, id: &str, event: PageLoadEvent, url: &Url) {
    crate::diag::line(&format!("load {id} {event:?} {url}"));
    if event == PageLoadEvent::Started {
        watch_load(app, id, url);
        return;
    }
    if event == PageLoadEvent::Finished {
        finish_load_watch(id);
        crate::fit::page_host(id, url.host_str().unwrap_or(""));
        crate::fit::invalidate(id);
        let (app_fit, id_fit) = (app.clone(), id.to_string());
        std::thread::spawn(move || crate::fit::apply(&app_fit, &id_fit));
        note_finished(app, id, url);
    }
}

static LOAD_GEN: std::sync::LazyLock<Mutex<std::collections::HashMap<String, u64>>> =
    std::sync::LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

/// If a system-proxy navigation never finishes (Clash CONNECT hang / 502 loop),
/// switch that tile to a one-shot direct route instead of waiting forever.
fn watch_load(app: &AppHandle, id: &str, url: &Url) {
    let gen = {
        let mut map = LOAD_GEN.lock().unwrap_or_else(|poison| poison.into_inner());
        let slot = map.entry(id.to_string()).or_insert(0);
        *slot += 1;
        *slot
    };
    let app = app.clone();
    let id = id.to_string();
    let url = url.to_string();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(8));
        let current = LOAD_GEN
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(&id)
            .copied()
            .unwrap_or(0);
        if current != gen {
            return;
        }
        if !crate::session::should_retry_direct(&id) {
            return;
        }
        crate::diag::line(&format!("load {id} timeout {url} → retry direct"));
        crate::session::set_route_override(&id, Some("direct"));
        crate::session::note_route(&id, "系统代理长时间无响应，已切换为直连。");
        let _ = crate::tiles::rebuild(&app, &id);
        let _ = crate::session::publish(&app);
    });
}

fn finish_load_watch(id: &str) {
    let mut map = LOAD_GEN.lock().unwrap_or_else(|poison| poison.into_inner());
    let slot = map.entry(id.to_string()).or_insert(0);
    *slot += 1;
}

fn note_finished(app: &AppHandle, id: &str, url: &Url) {
    let scheme = url.scheme();
    if scheme == "chrome-error" || scheme == "edge" {
        settle_probe(app, id, "\"ERR_FAILED\"".into());
        return;
    }
    let Some(webview) = app.get_webview(&label(id)) else {
        settle_probe(app, id, "\"\"".into());
        return;
    };
    let app_probe = app.clone();
    let id_probe = id.to_string();
    if webview
        .eval_with_callback(LOAD_PROBE, move |raw| settle_probe(&app_probe, &id_probe, raw))
        .is_err()
    {
        settle_probe(app, id, "\"\"".into());
    }
}

fn settle_probe(app: &AppHandle, id: &str, raw: String) {
    crate::diag::line(&format!("probe {id} {raw}"));
    let held = session::release_hold(app, id);
    let changed = if let Some(code) = classify_probe(&raw) {
        if crate::session::should_retry_direct(id) {
            crate::diag::line(&format!("probe {id} {code} → retry direct (system proxy failed)"));
            crate::session::set_route_override(id, Some("direct"));
            crate::session::note_route(id, "系统代理无法打开此页面，已切换为直连。");
            let app = app.clone();
            let id = id.to_string();
            std::thread::spawn(move || {
                let _ = crate::tiles::rebuild(&app, &id);
                let _ = crate::session::publish(&app);
            });
            return;
        }
        session::mark_error(app, id, friendly_load_error(&code));
        true
    } else {
        session::clear_error(app, id)
    };
    if held || changed {
        request_layout();
    }
}

pub fn watchdog(app: &AppHandle) {
    let Some(_window) = main_window(app) else {
        crate::diag::line("watchdog no main window");
        return;
    };
    let hidden = session::shell_hidden();
    let overlay = session::overlay_open(app);
    let active = session::active_id().unwrap_or_default();
    crate::diag::line(&format!("watchdog hidden={hidden} overlay={overlay} active={active}"));
    if !hidden && !overlay {
        layout(app);
    }
}

fn pane_screen(window: &tauri::Window) -> (i32, i32, u32, u32) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let origin = window
        .inner_position()
        .or_else(|_| window.outer_position())
        .unwrap_or(PhysicalPosition::new(0, 0));
    let inner = window.inner_size().unwrap_or(PhysicalSize::new(1180, 760));
    let x = origin.x + (brand().sidebar_width * scale).round() as i32;
    let y = origin.y + (brand().titlebar_height * scale).round() as i32;
    let width = (inner.width as i32 - (brand().sidebar_width * scale).round() as i32).max(160) as u32;
    let height = (inner.height as i32 - (brand().titlebar_height * scale).round() as i32).max(160) as u32;
    (x, y, width, height)
}

pub fn present(app: &AppHandle) {
    session::set_shell_hidden(false);
    request_layout();
    crate::diag::line("present shell");
    if let Some(window) = main_window(app) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        #[cfg(windows)]
        force_foreground(&window);
    }
}

#[cfg(windows)]
fn force_foreground(window: &tauri::Window) {
    let Ok(handle) = window.hwnd() else {
        return;
    };
    let hwnd = handle.0 as windows_sys::Win32::Foundation::HWND;
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };
        ShowWindow(hwnd, SW_RESTORE);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

pub fn content_rect(window: &tauri::Window) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or(PhysicalSize::new(1180, 760));
    pane_physical(inner, scale)
}

pub fn dispatch(app: AppHandle, effect: ReportEffect) {
    std::thread::spawn(move || apply_effect(&app, effect));
}

fn apply_effect(app: &AppHandle, effect: ReportEffect) {
    match effect {
        ReportEffect::None => {
            let _ = session::publish(app);
        }
        ReportEffect::OpenSettings => {
            let _ = app.emit("open-settings", ());
        }
        ReportEffect::FocusIndex(index) => {
            if let Some(id) = session::id_at(app, index) {
                let _ = focus(app, &id);
                let _ = session::publish(app);
            }
        }
        ReportEffect::ZoomBy { id, delta } => {
            if session::bump_zoom(app, &id, delta).is_some() {
                crate::fit::apply(app, &id);
                let _ = session::publish(app);
            }
        }
        ReportEffect::ZoomSet { id, zoom } => {
            if session::assign_zoom(app, &id, zoom).is_some() {
                crate::fit::apply(app, &id);
                let _ = session::publish(app);
            }
        }
        ReportEffect::Refit(id) => {
            crate::fit::apply(app, &id);
        }
    }
}

pub fn memory_mb(dir: &Path, needle: &str) -> Option<u64> {
    use sysinfo::{ProcessesToUpdate, System};
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let mut total = 0u64;
    let mut hits = 0u32;
    for process in system.processes().values() {
        let command = process
            .cmd()
            .iter()
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        let mut matched = command.contains(needle) || command.contains(&*dir.to_string_lossy());
        #[cfg(target_os = "linux")]
        if !matched {
            matched = linux_mentions(process.pid().as_u32(), needle);
        }
        if matched {
            total += process.memory();
            hits += 1;
        }
    }
    if hits == 0 {
        None
    } else {
        Some(total / 1024 / 1024)
    }
}

#[cfg(target_os = "linux")]
fn linux_mentions(pid: u32, needle: &str) -> bool {
    let command = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    let environment = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
    String::from_utf8_lossy(&command).contains(needle) || String::from_utf8_lossy(&environment).contains(needle)
}

#[cfg(test)]
mod tests {
    use super::classify_probe;

    #[test]
    fn probe_reads_an_edge_error_code() {
        assert_eq!(classify_probe("\"ERR_SSL_PROTOCOL_ERROR\"").as_deref(), Some("ERR_SSL_PROTOCOL_ERROR"));
        assert_eq!(classify_probe("\"\""), None);
        assert_eq!(classify_probe("null"), None);
        assert_eq!(classify_probe("\"hello\""), None);
    }
}


static FLOAT_OFFSET: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn ensure_float(app: &AppHandle, tile: &session::TileBrief) -> Result<(), String> {
    let id = tile.id.as_str();
    let url = Url::parse(&tile.url).map_err(|error| error.to_string())?;
    let directory = session::profile_dir(app, id)?;
    let bytes = crate::logic::profile_bytes(id);
    let script = tile_script(id, &tile.token);
    let args = crate::proxy::browser_args(id, &tile.proxy).unwrap_or_default();
    let app_title = app.clone();
    let id_title = id.to_string();
    let app_page = app.clone();
    let id_page = id.to_string();
    let zoom = tile.zoom;
    let app_popup = app.clone();
    let directory_popup = directory.clone();
    let args_popup = args.clone();
    let offset = FLOAT_OFFSET.fetch_add(1, Ordering::Relaxed) % 8;
    let x = 64.0 + f64::from(offset) * 36.0;
    let y = 48.0 + f64::from(offset) * 28.0;
    let mut builder = tauri::WebviewWindowBuilder::new(app, label(id), WebviewUrl::External(url))
        .title(&format!("{} — {}", tile.name, crate::model::brand().name))
        .inner_size(1100.0, 760.0)
        .position(x, y)
        .resizable(true)
        .maximizable(true)
        .minimizable(true)
        .decorations(true)
        .skip_taskbar(false)
        .visible(true)
        .focused(true)
        .initialization_script_for_all_frames(&script)
        .data_directory(directory)
        .data_store_identifier(bytes)
        .disable_drag_drop_handler()
        .enable_clipboard_access()
        .user_agent(CHROME_UA)
        .zoom_hotkeys_enabled(false)
        .scroll_bar_style(bar_style())
        .devtools(cfg!(debug_assertions))
        .on_document_title_changed(move |_webview, title| {
            dispatch(app_title.clone(), session::handle_title(&app_title, &id_title, &title));
        })
        .on_page_load(move |webview, payload| {
            let _ = zoom;
            handle_page_load(webview.app_handle(), &id_page, payload.event(), payload.url());
        })
        .on_download(|webview, event| handle_download(&webview, event))
        .on_new_window(move |target, _features| open_popup(&app_popup, target, &directory_popup, bytes, Some(args_popup.clone())))
        .on_permission_request(|_webview, kind| permission_response(kind));
    #[cfg(windows)]
    {
        builder = builder.additional_browser_args(&args);
    }
    let window = builder.build().map_err(|error| error.to_string())?;
    crate::notify::hook(app, id, window.as_ref());
    watch_float(app, id, &window);
    let _ = set_zoom(app, id, tile.zoom);
    crate::diag::line(&format!("ensure {id} float open"));
    Ok(())
}

fn watch_float(app: &AppHandle, id: &str, window: &tauri::WebviewWindow) {
    let app = app.clone();
    let id = id.to_string();
    window.on_window_event(move |event| {
        if let WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } = event {
            let (app, id) = (app.clone(), id.clone());
            std::thread::spawn(move || crate::fit::apply(&app, &id));
        }
        if let WindowEvent::CloseRequested { api, .. } = event {
            if session::is_popped(&id) && !session::is_quitting(&app) {
                api.prevent_close();
                crate::diag::line(&format!("float {id} close → dock"));
                let app = app.clone();
                let id = id.clone();
                std::thread::spawn(move || {
                    let _ = dock(&app, &id);
                });
            }
        }
    });
}

pub fn pop_out(app: &AppHandle, id: &str) -> Result<(), String> {
    crate::diag::line(&format!("pop-out {id}"));
    session::set_popped(app, id, true)?;
    close(app, id);
    std::thread::sleep(std::time::Duration::from_millis(700));
    ensure(app, id)?;
    layout(app);
    if let Some(window) = app.get_webview_window(&label(id)) {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    let _ = session::publish(app);
    Ok(())
}

pub fn dock(app: &AppHandle, id: &str) -> Result<(), String> {
    crate::diag::line(&format!("dock {id}"));
    session::set_popped(app, id, false)?;
    close(app, id);
    std::thread::sleep(std::time::Duration::from_millis(700));
    ensure(app, id)?;
    layout(app);
    let _ = session::publish(app);
    Ok(())
}

pub fn float_label(id: &str) -> String {
    label(id)
}

pub fn is_float_open(app: &AppHandle, id: &str) -> bool {
    app.get_webview_window(&label(id)).is_some() && session::is_popped(id)
}

/// Fluent overlay scrollbars (WebView2 125+): slim, auto-hiding, and they take no layout
/// width, so `100vw` elements stop spilling a few pixels sideways. Every webview on a
/// tile's profile (pane, pop-out, popups) must use the same value.
fn bar_style() -> ScrollBarStyle {
    #[cfg(windows)]
    {
        ScrollBarStyle::FluentOverlay
    }
    #[cfg(not(windows))]
    {
        ScrollBarStyle::Default
    }
}
