use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{
    webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, WebviewBuilder},
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Rect,
    WebviewUrl,
};
use url::Url;

use crate::logic::profile_bytes;
use crate::model::brand;
use crate::session::{self, ReportEffect};

pub fn label(id: &str) -> String {
    format!("tile-{id}")
}

pub fn sync(app: &AppHandle) -> Result<(), String> {
    let briefs = session::briefs(app);
    for tile in &briefs {
        if tile.enabled && !tile.sleeping && (tile.keep_awake || tile.active) {
            ensure(app, &tile.id)?;
        } else {
            close(app, &tile.id);
        }
    }
    layout(app);
    Ok(())
}

pub fn focus(app: &AppHandle, id: &str) -> Result<(), String> {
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
    let Some(tile) = session::brief(app, id) else {
        return Err("That tile is already gone.".into());
    };
    if app.get_webview(&label(id)).is_some() {
        let _ = set_zoom(app, id, tile.zoom);
        return Ok(());
    }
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
            session::clear_error(app, id);
            Ok(())
        }
        Err(error) => {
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
        .initialization_script(&script)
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
            if payload.event() == PageLoadEvent::Finished {
                let _ = webview.set_zoom(zoom);
                session::clear_error(&app_page, &id_page);
                let _ = app_page.emit("tile-status", serde_json::json!({ "id": id_page, "status": "ready" }));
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
    let show = tile.active && tile.enabled && !tile.sleeping;
    let built = tauri::WebviewWindowBuilder::new(app, label(id), WebviewUrl::External(url))
        .title(&tile.name)
        .decorations(false)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(show)
        .shadow(false)
        .inner_size(width as f64, height as f64)
        .position(x as f64, y as f64)
        .initialization_script(&script)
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
            if payload.event() == PageLoadEvent::Finished {
                let _ = webview.as_ref().set_zoom(zoom);
                session::clear_error(&app_page, &id_page);
                let _ = app_page.emit("tile-status", serde_json::json!({ "id": id_page, "status": "ready" }));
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
    if let Some(webview) = app.get_webview(&label(id)) {
        let _ = webview.eval("location.reload()");
    }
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
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
    let overlay = session::overlay_open(app);
    for tile in session::briefs(app) {
        let show = visible && !overlay && tile.active && tile.enabled && !tile.sleeping;
        #[cfg(any(
            target_os = "linux",
            target_os = "dragonfly",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "openbsd"
        ))]
        {
            if let Some(satellite) = app.get_webview_window(&label(&tile.id)) {
                if show {
                    let (x, y, width, height) = pane_screen(&window);
                    let _ = satellite.set_position(PhysicalPosition::new(x, y));
                    let _ = satellite.set_size(PhysicalSize::new(width, height));
                    let _ = satellite.show();
                } else {
                    // Unmap it. Leaving it mapped stacks every tile on the same rectangle.
                    let _ = satellite.hide();
                }
                continue;
            }
        }
        let Some(webview) = app.get_webview(&label(&tile.id)) else {
            continue;
        };
        if show {
            let (position, size) = content_logical(&window);
            let _ = webview.set_bounds(Rect {
                position: position.into(),
                size: size.into(),
            });
            let _ = webview.show();
        } else {
            let _ = webview.hide();
        }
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
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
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
