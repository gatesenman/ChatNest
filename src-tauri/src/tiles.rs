use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{
    webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, WebviewBuilder},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Rect, WebviewUrl,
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
    Ok(())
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
    let bytes = profile_bytes(id);
    let script = include_str!("inject.js")
        .replace("__CHATNEST_ID__", id)
        .replace("__CHATNEST_TOKEN__", &tile.token);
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
            let effect = session::handle_title(&app_title, &id_title, &title);
            dispatch(app_title.clone(), effect);
        })
        .on_page_load(move |webview, payload| {
            match payload.event() {
                PageLoadEvent::Started => {
                    let _ = app_page.emit(
                        "tile-status",
                        serde_json::json!({ "id": id_page, "status": "loading" }),
                    );
                }
                PageLoadEvent::Finished => {
                    let _ = webview.set_zoom(zoom);
                    session::clear_error(&app_page, &id_page);
                    let _ = app_page.emit(
                        "tile-status",
                        serde_json::json!({ "id": id_page, "status": "ready" }),
                    );
                }
            }
        })
        .on_download(move |webview, event| handle_download(&webview, event))
        .on_new_window(move |target, _features| open_popup(&app_popup, target, &directory_popup, bytes))
        .on_permission_request(|_webview, kind| {
            use tauri::webview::{PermissionKind, PermissionResponse};
            match kind {
                PermissionKind::Microphone | PermissionKind::Camera | PermissionKind::Notifications => {
                    PermissionResponse::Allow
                }
                _ => PermissionResponse::Default,
            }
        });
    let (position, size) = content_rect(&window);
    let parent = window.as_ref().window();
    match parent.add_child(builder, position, size) {
        Ok(webview) => {
            let _ = webview.set_zoom(tile.zoom);
            session::clear_error(app, id);
            Ok(())
        }
        Err(error) => {
            let message = error.to_string();
            session::mark_error(app, id, message.clone());
            let _ = app.emit(
                "tile-status",
                serde_json::json!({ "id": id, "status": "error", "message": message }),
            );
            Err(format!("Couldn't open this page. {error}"))
        }
    }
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

pub fn close(app: &AppHandle, id: &str) {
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
    let (position, size) = content_rect(&window);
    for tile in session::briefs(app) {
        let Some(webview) = app.get_webview(&label(&tile.id)) else {
            continue;
        };
        if visible && !overlay && tile.active && tile.enabled && !tile.sleeping {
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
        let mut matched = command.contains(needle) || dir.to_string_lossy().len() > 0 && command.contains(&*dir.to_string_lossy());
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
