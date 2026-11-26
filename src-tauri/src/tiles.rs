use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

pub static NEEDS_LAYOUT: AtomicBool = AtomicBool::new(false);
static TILE_OP: Mutex<()> = Mutex::new(());
static PLACE: Mutex<()> = Mutex::new(());

pub fn request_layout() {
    NEEDS_LAYOUT.store(true, Ordering::Relaxed);
}

use tauri::{
    webview::{DownloadEvent, NewWindowResponse, PageLoadEvent},
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Rect,
    WebviewUrl,
};
#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
use tauri::webview::WebviewBuilder;
use url::Url;

use crate::logic::profile_bytes;
use crate::model::brand;
use crate::session::{self, ReportEffect};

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
    crate::diag::line(&format!("ensure {id} create {}", tile.url));
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "The main window is not open.".to_string())?;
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
            ensure_child(app, &window, id, &tile, url, directory)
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
    window: &tauri::WebviewWindow,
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
    let builder = WebviewBuilder::new(label(id), WebviewUrl::External(url))
        .initialization_script_for_all_frames(&script)
        .data_directory(directory)
        .data_store_identifier(bytes)
        .disable_drag_drop_handler()
        .enable_clipboard_access()
        .zoom_hotkeys_enabled(false)
        .devtools(cfg!(debug_assertions))
        .on_document_title_changed(move |_webview, title| {
            dispatch(app_title.clone(), session::handle_title(&app_title, &id_title, &title));
        })
        .on_page_load(move |webview, payload| {
            crate::diag::line(&format!(
                "load {id_page} {:?} {}",
                payload.event(),
                payload.url()
            ));
            if payload.event() == PageLoadEvent::Finished {
                let _ = webview.set_zoom(zoom);
                note_finished(&app_page, &id_page, payload.url());
            }
        })
        .on_download(move |webview, event| handle_download(&webview, event))
        .on_new_window(move |target, _features| open_popup(&app_popup, target, &directory_popup, bytes))
        .on_permission_request(|_webview, kind| permission_response(kind));
    let (position, size) = content_logical(window);
    let parent = window.as_ref().window();
    parent
        .add_child(builder, position, size)
        .map_err(|error| error.to_string())?;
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
    window: &tauri::WebviewWindow,
    id: &str,
    tile: &session::TileBrief,
    url: Url,
    directory: std::path::PathBuf,
) -> Result<(), String> {
    let bytes = profile_bytes(id);
    let script = tile_script(id, &tile.token);
    let (x, y, width, height) = pane_screen(window);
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
        .zoom_hotkeys_enabled(false)
        .devtools(cfg!(debug_assertions))
        .on_document_title_changed(move |_webview, title| {
            dispatch(app_title.clone(), session::handle_title(&app_title, &id_title, &title));
        })
        .on_page_load(move |webview, payload| {
            crate::diag::line(&format!(
                "load {id_page} {:?} {}",
                payload.event(),
                payload.url()
            ));
            if payload.event() == PageLoadEvent::Finished {
                let _ = webview.set_zoom(zoom);
                note_finished(&app_page, &id_page, payload.url());
            }
        })
        .on_download(|webview, event| handle_download(&webview, event))
        .on_new_window(move |target, _features| open_popup(&app_popup, target, &directory_popup, bytes))
        .on_permission_request(|_webview, kind| permission_response(kind))
        .build()
        .map_err(|error| error.to_string())?;
    // position() above is logical. Pin the satellite in physical screen pixels.
    let _ = built.set_position(PhysicalPosition::new(x, y));
    let _ = built.set_size(PhysicalSize::new(width, height));
    let _ = set_zoom(app, id, tile.zoom);
    Ok(())
}

fn open_popup<R: tauri::Runtime>(
    app: &AppHandle<R>,
    target: Url,
    directory: &Path,
    bytes: [u8; 16],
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
        .disable_drag_drop_handler()
        .enable_clipboard_access()
        .build();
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

pub fn set_zoom(app: &AppHandle, id: &str, zoom: f64) -> Result<(), String> {
    if let Some(webview) = app.get_webview(&label(id)) {
        webview.set_zoom(zoom).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn layout(app: &AppHandle) {
    let _place = PLACE.lock().unwrap_or_else(|poison| poison.into_inner());
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    // Do not trust is_visible(): on Windows it stayed false while the shell was on screen,
    // so the active page was parked off-screen forever. Hide only when we hid the shell.
    let hidden = session::shell_hidden();
    let overlay = session::overlay_open(app);
    if overlay {
        // The tile webview keeps keyboard focus until we hand it back, so Esc never
        // reached the shell dialog.
        let _ = window.set_focus();
    }
    let tiles = session::briefs(app);
    // Park every hidden tile first, then show the active one so it is the top child.
    for pass in [false, true] {
        for tile in &tiles {
            let show = !hidden
                && !overlay
                && tile.active
                && tile.enabled
                && !tile.sleeping
                && !tile.failed;
            if show != pass {
                continue;
            }
            place(app, &window, &tile.id, show);
        }
    }
}

fn place(app: &AppHandle, window: &tauri::WebviewWindow, id: &str, show: bool) {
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
        return;
    }
    let Some(webview) = app.get_webview(&label(id)) else {
        return;
    };
    if show {
        let (position, size) = content_logical(window);
        crate::diag::line(&format!(
            "show {id} x={} y={} w={} h={}",
            position.x, position.y, size.width, size.height
        ));
        let _ = webview.set_bounds(Rect {
            position: position.into(),
            size: size.into(),
        });
        let _ = webview.show();
    } else {
        crate::diag::line(&format!("park {id}"));
        conceal(&webview);
    }
}

/// WebView2's IsVisible flag does not always take a child HWND out of the compositor.
/// A 1×1 rectangle off the parent window cannot cover a dialog even when hide is ignored.
fn conceal(webview: &tauri::Webview) {
    let parked = Rect {
        position: LogicalPosition::new(-8000.0, -8000.0).into(),
        size: LogicalSize::new(1.0, 1.0).into(),
    };
    // SetIsVisible is not enough on WebView2: the child HWND stays above the shell.
    // Move it off the parent, hide it, then move it again in case hide() shows it.
    let _ = webview.set_bounds(parked);
    let _ = webview.hide();
    let _ = webview.set_bounds(Rect {
        position: LogicalPosition::new(-8000.0, -8000.0).into(),
        size: LogicalSize::new(1.0, 1.0).into(),
    });
}

const LOAD_PROBE: &str = r##"(function(){try{var text=(document.body&&document.body.innerText)||"";var proto=location.protocol||"";if(proto==="chrome-error:"||proto==="edge:")return "ERR_FAILED";var node=document.querySelector(".error-code,#error-code,#main-frame-error,.neterror,.interstitial-wrapper");var blob=(node&&node.innerText)||text;var coded=blob.match(/ERR_[A-Z0-9_]+/);var edge=/Microsoft Edge|连接不安全|您的连接不是专用连接|this site can.t be reached|your connection is not private|NET::ERR_/i.test(text);if(coded&&(edge||node||text.length<5000))return coded[0];if(edge&&text.length<8000)return "ERR_FAILED";if(text.length<2200&&/couldn.t sign you in|this browser or app may not be secure|browser is not supported|sign-in is not supported|不支持此浏览器|请使用浏览器打开/i.test(text))return "ERR_BLOCKED";return "";}catch(e){return "";}})()"##;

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
    code.to_string()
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
    let Some(_window) = app.get_webview_window("main") else {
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

fn content_logical(window: &tauri::WebviewWindow) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or(PhysicalSize::new(1180, 760));
    let logical: LogicalSize<f64> = inner.to_logical(scale);
    let x = brand().sidebar_width;
    let y = brand().titlebar_height;
    (
        LogicalPosition::new(x, y),
        LogicalSize::new((logical.width - x).max(160.0), (logical.height - y).max(160.0)),
    )
}

fn pane_screen(window: &tauri::WebviewWindow) -> (i32, i32, u32, u32) {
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
    crate::diag::line("present shell");
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        #[cfg(windows)]
        force_foreground(&window);
    }
}

#[cfg(windows)]
fn force_foreground(window: &tauri::WebviewWindow) {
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

pub fn content_rect(window: &tauri::WebviewWindow) -> (PhysicalPosition<i32>, PhysicalSize<i32>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or(PhysicalSize::new(1180, 760));
    let x = (brand().sidebar_width * scale).round() as i32;
    let y = (brand().titlebar_height * scale).round() as i32;
    let width = (inner.width as i32 - x).max(160);
    let height = (inner.height as i32 - y).max(160);
    (PhysicalPosition::new(x, y), PhysicalSize::new(width, height))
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
            if let Some(zoom) = session::bump_zoom(app, &id, delta) {
                let _ = set_zoom(app, &id, zoom);
                let _ = session::publish(app);
            }
        }
        ReportEffect::ZoomSet { id, zoom } => {
            if let Some(zoom) = session::assign_zoom(app, &id, zoom) {
                let _ = set_zoom(app, &id, zoom);
                let _ = session::publish(app);
            }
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
