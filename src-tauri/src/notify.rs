//! Web notifications → native desktop toasts.
//!
//! Two ways in: the page script replaces `Notification` and wraps
//! `ServiceWorkerRegistration.showNotification` (kind "notification"), and on Windows the
//! WebView2 `NotificationReceived` event catches whatever the page script could not reach,
//! e.g. a push handled inside the service worker. Both go through `incoming`, which applies
//! mute / pause / quiet hours (session::notification_gate), shows a toast with the tile's
//! name and icon, and on click brings ChatNest back, focuses the tile (or its pop-out
//! window) and fires the page's own click handler so the right chat opens.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

static SHOWN: AtomicU64 = AtomicU64::new(0);
static CLICKED: AtomicU64 = AtomicU64::new(0);
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn shown_count() -> u64 {
    SHOWN.load(Ordering::Relaxed)
}
pub fn clicked_count() -> u64 {
    CLICKED.load(Ordering::Relaxed)
}
/// Recent deliveries as "source|tile|title|shown-or-blocked", for the selftest.
pub fn recent() -> Vec<String> {
    LOG.lock().map(|log| log.clone()).unwrap_or_default()
}
fn note(line: String) {
    crate::diag::line(&format!("notify {line}"));
    if let Ok(mut log) = LOG.lock() {
        log.push(line);
        let excess = log.len().saturating_sub(40);
        log.drain(..excess);
    }
}

/// Is the user looking at this tile right now?
fn in_front(app: &AppHandle, id: &str) -> bool {
    if let Some(window) = app.get_webview_window(&crate::tiles::label(id)) {
        if crate::session::is_popped(id) {
            return window.is_focused().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
        }
    }
    let active = crate::session::active_id().as_deref() == Some(id);
    let Some(window) = crate::tiles::main_window(app) else { return false };
    active && !crate::session::shell_hidden() && window.is_focused().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
}

/// A page (or WebView2) notification for tile `id`.
static DEDUPE: Mutex<Vec<(String, String, String, i64)>> = Mutex::new(Vec::new());

pub fn incoming(app: &AppHandle, id: &str, heading: &str, body: &str, nid: Option<String>, source: &str) {
    let heading: String = heading.chars().take(120).collect();
    let body: String = body.chars().take(240).collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    if let Ok(mut seen) = DEDUPE.lock() {
        seen.retain(|(_, _, _, at)| now - *at < 2000);
        if seen.iter().any(|(tid, h, b, _)| tid == id && h == &heading && b == &body) {
            return;
        }
        seen.push((id.to_string(), heading.clone(), body.clone(), now));
    }
    crate::session::inbox_push(id, &heading, &body, source);
    let front = in_front(app, id);
    let Some((label, sound)) = crate::session::notification_gate(id, &format!("{heading}\n{body}"), front) else {
        note(format!("{source}|{id}|{heading}|blocked"));
        let _ = crate::session::publish(app);
        return;
    };
    note(format!("{source}|{id}|{heading}|shown front={front}"));
    show(app, id, &label, &heading, &body, nid, sound);
    let _ = crate::session::publish(app);
}

/// Unread-count toasts ("3 unread") from title / DOM counters.
pub fn count_toast(app: &AppHandle, id: &str, title: &str, body: &str) {
    let sound = crate::session::get_state(app).settings.notify_sound;
    note(format!("count|{id}|{body}|shown"));
    show(app, id, title, body, "", None, sound);
}

static LAST_NID: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// The click id of the latest toast for a tile (selftest drives clicks with it).
pub fn last_nid(id: &str) -> Option<String> {
    LAST_NID.lock().ok()?.iter().rev().find(|(tile, _)| tile == id).map(|(_, nid)| nid.clone())
}

fn show(app: &AppHandle, id: &str, label: &str, heading: &str, body: &str, nid: Option<String>, sound: bool) {
    SHOWN.fetch_add(1, Ordering::Relaxed);
    let sound = sound && !crate::selftest::requested();
    if let (Some(nid), Ok(mut last)) = (nid.clone(), LAST_NID.lock()) {
        last.push((id.to_string(), nid));
        let excess = last.len().saturating_sub(40);
        last.drain(..excess);
    }
    #[cfg(windows)]
    {
        let icon = icon_path(app, id);
        let app_click = app.clone();
        let id_click = id.to_string();
        let result = win::show(&app.config().identifier, id, label, heading, body, icon.as_deref(), sound, move || {
            activate(&app_click, &id_click, nid.as_deref());
        });
        if let Err(error) = result {
            crate::diag::line(&format!("notify toast error {error}"));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = nid;
        use tauri_plugin_notification::NotificationExt;
        let text = if body.is_empty() { heading.to_string() } else if heading.is_empty() { body.to_string() } else { format!("{heading}\n{body}") };
        let mut builder = app.notification().builder().title(label);
        if !text.is_empty() {
            builder = builder.body(text);
        }
        let _ = builder.show();
        if sound {
            use tauri::Emitter;
            let _ = app.emit("chime", serde_json::json!({ "id": id }));
        }
    }
}

/// Toast clicked: bring ChatNest (or the tile's own window) forward, focus the tile and
/// let the page handle the click like a browser would.
pub fn activate(app: &AppHandle, id: &str, nid: Option<&str>) {
    CLICKED.fetch_add(1, Ordering::Relaxed);
    crate::diag::line(&format!("notify click {id} {nid:?}"));
    let app = app.clone();
    let id = id.to_string();
    let nid = nid.map(str::to_string);
    std::thread::spawn(move || {
        if crate::session::is_popped(&id) {
            let _ = crate::session::focus(&app, &id);
            if let Some(window) = app.get_webview_window(&crate::tiles::label(&id)) {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        } else {
            crate::session::set_shell_hidden(false);
            let _ = crate::tiles::focus(&app, &id);
        }
        clear_tile(&app, &id);
        if let Some(nid) = nid {
            click_in_page(&app, &id, &nid);
        }
        let _ = crate::session::publish(&app);
    });
}

fn click_in_page(app: &AppHandle, id: &str, nid: &str) {
    if nid.starts_with('w') {
        #[cfg(windows)]
        win::report_clicked(app, nid);
        return;
    }
    if let Some(webview) = app.get_webview(&crate::tiles::label(id)) {
        let safe: String = nid.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-').collect();
        let _ = webview.eval(format!("window.__chatnestNotifyClick && window.__chatnestNotifyClick('{safe}')"));
    }
}

/// Remove this tile's toasts from Action Center once the user has opened it.
pub fn clear_tile(app: &AppHandle, id: &str) {
    #[cfg(windows)]
    win::clear_group(&app.config().identifier, id);
    #[cfg(not(windows))]
    let _ = (app, id);
}

fn icons_dir(app: &AppHandle) -> Option<PathBuf> {
    let dir = crate::diag::data_root().join("toast-icons");
    let _ = app;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// The shell renders each tile's sidebar icon to a PNG and hands it over once.
pub fn save_icon(app: &AppHandle, id: &str, data_url: &str) -> Result<(), String> {
    use base64::Engine;
    if !id.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return Err("Invalid tile id.".into());
    }
    let raw = data_url.strip_prefix("data:image/png;base64,").ok_or("Expected a PNG data URL.")?;
    if raw.len() > 700_000 {
        return Err("Icon too large.".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(raw).map_err(|error| error.to_string())?;
    let dir = icons_dir(app).ok_or("No icon folder.")?;
    std::fs::write(dir.join(format!("{id}.png")), bytes).map_err(|error| error.to_string())
}

#[cfg_attr(not(windows), allow(dead_code))]
fn icon_path(app: &AppHandle, id: &str) -> Option<PathBuf> {
    let dir = icons_dir(app)?;
    let own = dir.join(format!("{id}.png"));
    if own.exists() {
        return Some(own);
    }
    let fallback = dir.join("app.png");
    if !fallback.exists() {
        std::fs::write(&fallback, include_bytes!("../icons/128x128.png")).ok()?;
    }
    Some(fallback)
}

/// Taskbar overlay badge (Windows) with the total unread count, plus a dot on the tray icon.
pub fn refresh_badges(app: &AppHandle, total: u32) {
    static LAST_TOTAL: AtomicU64 = AtomicU64::new(u64::MAX);
    if LAST_TOTAL.swap(u64::from(total), Ordering::Relaxed) == u64::from(total) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        #[cfg(windows)]
        if let Some(window) = crate::tiles::main_window(&app) {
            let overlay = (total > 0).then(|| badge_image(total));
            let result = window.set_overlay_icon(overlay.as_ref().map(|(rgba, size)| tauri::image::Image::new(rgba, *size, *size)));
            crate::diag::line(&format!("taskbar overlay {total} {:?}", result.err()));
        }
        if let (Some(tray), Some(base)) = (app.tray_by_id("main"), app.default_window_icon()) {
            let icon = if total > 0 { with_dot(base) } else { (base.rgba().to_vec(), base.width(), base.height()) };
            let _ = tray.set_icon(Some(tauri::image::Image::new_owned(icon.0, icon.1, icon.2)));
        }
        OVERLAY_TOTAL.store(u64::from(total), Ordering::Relaxed);
    });
}

pub static OVERLAY_TOTAL: AtomicU64 = AtomicU64::new(0);

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// A 32×32 red disc with the count in white (99 at most).
pub fn badge_image(total: u32) -> (Vec<u8>, u32) {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let center = 15.5f32;
    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 - center).powi(2) + (y as f32 - center).powi(2)).sqrt();
            let alpha = (16.0 - d).clamp(0.0, 1.0);
            if alpha > 0.0 {
                let i = ((y * size + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[0xE5, 0x48, 0x4D, (alpha * 255.0) as u8]);
            }
        }
    }
    let text = total.min(99).to_string();
    let scale = if text.len() == 1 { 4 } else { 3 };
    let glyph_w = 3 * scale;
    let gap = scale;
    let width = text.len() as u32 * glyph_w + (text.len() as u32 - 1) * gap;
    let x0 = (size - width) / 2;
    let y0 = (size - 5 * scale) / 2;
    for (n, ch) in text.chars().enumerate() {
        let glyph = DIGITS[ch.to_digit(10).unwrap_or(0) as usize];
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..3u32 {
                if bits & (0b100 >> col) == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = x0 + n as u32 * (glyph_w + gap) + col * scale + dx;
                        let y = y0 + row as u32 * scale + dy;
                        let i = ((y * size + x) * 4) as usize;
                        rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                    }
                }
            }
        }
    }
    (rgba, size)
}

fn with_dot(base: &tauri::image::Image<'_>) -> (Vec<u8>, u32, u32) {
    let (w, h) = (base.width(), base.height());
    let mut rgba = base.rgba().to_vec();
    let r = (w.min(h) as f32) * 0.22;
    let (cx, cy) = (w as f32 - r - 1.0, h as f32 - r - 1.0);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            let i = ((y * w + x) * 4) as usize;
            if d <= r {
                rgba[i..i + 4].copy_from_slice(&[0xE5, 0x48, 0x4D, 255]);
            } else if d <= r + 1.5 {
                rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }
    (rgba, w, h)
}

/// Register the WebView2 NotificationReceived hook on a freshly created tile webview.
pub fn hook(app: &AppHandle, id: &str, webview: &tauri::Webview) {
    #[cfg(windows)]
    {
        let app = app.clone();
        let id = id.to_string();
        let _ = webview.with_webview(move |platform| win::hook(app, id, platform));
    }
    #[cfg(not(windows))]
    let _ = (app, id, webview);
}

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::collections::{HashMap, VecDeque};
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;

    use tauri::AppHandle;
    use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Notification, ICoreWebView2_24};
    use webview2_com::{take_pwstr, NotificationReceivedEventHandler};
    use windows::core::{Interface, HSTRING, PWSTR};
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

    static LIVE: Mutex<VecDeque<ToastNotification>> = Mutex::new(VecDeque::new());
    static NEXT: AtomicU64 = AtomicU64::new(1);
    thread_local! {
        /// WebView2 notification objects live on the UI thread that raised them.
        static NATIVE: RefCell<HashMap<String, ICoreWebView2Notification>> = RefCell::new(HashMap::new());
    }

    fn esc(text: &str) -> String {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        aumid: &str,
        group: &str,
        label: &str,
        heading: &str,
        body: &str,
        icon: Option<&Path>,
        sound: bool,
        on_click: impl Fn() + Send + Sync + 'static,
    ) -> Result<(), String> {
        let mut lines = format!("<text>{}</text>", esc(label));
        if !heading.is_empty() {
            lines.push_str(&format!("<text>{}</text>", esc(heading)));
        }
        if !body.is_empty() && body != heading {
            lines.push_str(&format!("<text>{}</text>", esc(body)));
        }
        let image = icon
            .map(|path| {
                let uri = format!("file:///{}", path.display().to_string().replace('\\', "/"));
                format!("<image placement=\"appLogoOverride\" hint-crop=\"circle\" src=\"{}\"/>", esc(&uri))
            })
            .unwrap_or_default();
        let audio = if sound { "<audio src=\"ms-winsoundevent:Notification.IM\"/>" } else { "<audio silent=\"true\"/>" };
        let xml = format!("<toast launch=\"chatnest:{}\" activationType=\"foreground\"><visual><binding template=\"ToastGeneric\">{lines}{image}</binding></visual>{audio}</toast>", esc(group));
        let run = || -> windows::core::Result<()> {
            let doc = XmlDocument::new()?;
            doc.LoadXml(&HSTRING::from(xml.as_str()))?;
            let toast = ToastNotification::CreateToastNotification(&doc)?;
            toast.SetGroup(&HSTRING::from(group))?;
            toast.SetTag(&HSTRING::from(format!("n{}", NEXT.fetch_add(1, Ordering::Relaxed))))?;
            toast.Activated(&TypedEventHandler::new(move |_, _| {
                on_click();
                Ok(())
            }))?;
            let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))?;
            notifier.Show(&toast)?;
            if let Ok(mut live) = LIVE.lock() {
                live.push_back(toast);
                while live.len() > 30 {
                    live.pop_front();
                }
            }
            Ok(())
        };
        run().map_err(|error| error.to_string())
    }

    pub fn history_count(aumid: &str) -> Result<u32, String> {
        let run = || -> windows::core::Result<u32> { ToastNotificationManager::History()?.GetHistoryWithId(&HSTRING::from(aumid))?.Size() };
        run().map_err(|error| error.to_string())
    }

    pub fn clear_group(aumid: &str, group: &str) {
        if let Ok(history) = ToastNotificationManager::History() {
            let _ = history.RemoveGroupWithId(&HSTRING::from(group), &HSTRING::from(aumid));
        }
    }

    pub fn report_clicked(app: &AppHandle, nid: &str) {
        let nid = nid.to_string();
        let _ = app.run_on_main_thread(move || {
            NATIVE.with(|map| {
                if let Some(notification) = map.borrow_mut().remove(&nid) {
                    let _ = unsafe { notification.ReportClicked() };
                }
            });
        });
    }

    pub fn hook(app: AppHandle, id: String, platform: tauri::webview::PlatformWebview) {
        let run = || -> windows::core::Result<()> {
            let core = unsafe { platform.controller().CoreWebView2()? };
            let core: ICoreWebView2_24 = core.cast()?;
            let handler = NotificationReceivedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else { return Ok(()) };
                let notification = unsafe { args.Notification()? };
                let read = |getter: &dyn Fn(*mut PWSTR) -> windows::core::Result<()>| {
                    let mut raw = PWSTR::null();
                    if getter(&mut raw).is_ok() { take_pwstr(raw) } else { String::new() }
                };
                let title = read(&|out| unsafe { notification.Title(out) });
                let body = read(&|out| unsafe { notification.Body(out) });
                unsafe {
                    args.SetHandled(true)?;
                    let _ = notification.ReportShown();
                }
                let nid = format!("w{}", NEXT.fetch_add(1, Ordering::Relaxed));
                NATIVE.with(|map| {
                    let mut map = map.borrow_mut();
                    if map.len() > 60 {
                        map.clear();
                    }
                    map.insert(nid.clone(), notification.clone());
                });
                let (app, id) = (app.clone(), id.clone());
                std::thread::spawn(move || super::incoming(&app, &id, &title, &body, Some(nid), "webview2"));
                Ok(())
            }));
            let mut token = 0i64;
            unsafe { core.add_NotificationReceived(&handler, &mut token)? };
            Ok(())
        };
        match run() {
            Ok(()) => crate::diag::line("notify hook NotificationReceived ok"),
            Err(error) => crate::diag::line(&format!("notify hook unavailable {error}")),
        }
    }
}

#[cfg(windows)]
pub fn history_count(app: &AppHandle) -> Result<u32, String> {
    win::history_count(&app.config().identifier)
}

#[cfg(not(windows))]
pub fn history_count(_app: &AppHandle) -> Result<u32, String> {
    Ok(shown_count() as u32)
}

#[cfg(test)]
mod tests {
    #[test]
    fn badge_draws_digits_inside_the_disc() {
        let (rgba, size) = super::badge_image(7);
        assert_eq!(size, 32);
        let white = rgba.chunks(4).filter(|px| px == &[255, 255, 255, 255]).count();
        assert!(white > 40, "digit pixels: {white}");
        let (two, _) = super::badge_image(42);
        assert_ne!(rgba, two);
        assert_eq!(super::badge_image(250).0, super::badge_image(99).0);
    }
}
