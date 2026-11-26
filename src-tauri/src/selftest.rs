//! `chatnest.exe --selftest` drives the real window on a throwaway profile and
//! writes `%APPDATA%\\app.chatnest.desktop\\selftest-report.json`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

use crate::model::AddTile;

pub static BEAT: AtomicU64 = AtomicU64::new(0);

pub fn requested() -> bool {
    std::env::args().any(|arg| arg == "--selftest") || std::env::var("CHATNEST_SELFTEST").ok().as_deref() == Some("1")
}

pub fn prepare_env() {
    let root = crate::diag::data_root();
    let dir = root.join("selftest");
    let _ = std::fs::create_dir_all(&dir);
    let state = dir.join("state.json");
    let _ = std::fs::remove_file(&state);
    let _ = std::fs::remove_dir_all(dir.join("profiles"));
    std::env::set_var("CHATNEST_STATE", &state);
    std::env::set_var("CHATNEST_SELFTEST", "1");
    crate::diag::line(&format!("selftest profile {}", state.display()));
}

pub fn report_path() -> std::path::PathBuf {
    crate::diag::data_root().join("selftest-report.json")
}

struct Step {
    name: &'static str,
    ok: bool,
    detail: String,
}

pub fn run(app: AppHandle) {
    std::thread::spawn(move || {
        let code = execute(&app);
        crate::diag::line(&format!("selftest exit {code}"));
        let _ = std::io::Write::flush(&mut std::io::stdout());
        std::process::exit(code);
    });
}

fn execute(app: &AppHandle) -> i32 {
    let mut steps = Vec::new();
    if !wait_heartbeat(app, Duration::from_secs(8)) {
        steps.push(fail("heartbeat", "main thread did not tick"));
        write_report(false, &steps);
        return 1;
    }
    steps.push(pass("heartbeat", &format!("beat {}", BEAT.load(Ordering::Relaxed))));

    if !wait_shell(app, Duration::from_secs(8)) {
        steps.push(fail("shell", "sidebar did not render"));
        write_report(false, &steps);
        return 1;
    }
    steps.push(pass("shell", "sidebar rendered"));

    let port = match serve_title_page() {
        Ok(port) => port,
        Err(error) => {
            steps.push(fail("local-page", &error));
            write_report(false, &steps);
            return 1;
        }
    };
    let local = format!("http://127.0.0.1:{port}/");
    let first = match add(app, "Example", "https://example.com/") {
        Ok(id) => id,
        Err(error) => {
            steps.push(fail("create-tiles", &error));
            write_report(false, &steps);
            return 1;
        }
    };
    let second = match add(app, "Local", &local) {
        Ok(id) => id,
        Err(error) => {
            steps.push(fail("create-tiles", &error));
            write_report(false, &steps);
            return 1;
        }
    };
    steps.push(pass("create-tiles", &format!("{first} {second}")));

    if let Err(error) = show_tile(app, &first) {
        steps.push(fail("show-first", &error));
        write_report(false, &steps);
        return 1;
    }
    std::thread::sleep(Duration::from_millis(700));
    let bounds_a = child_report(app);
    steps.push(Step { name: "show-first", ok: bounds_look_shown(&bounds_a), detail: bounds_a });

    if let Err(error) = show_tile(app, &second) {
        steps.push(fail("switch-second", &error));
        write_report(false, &steps);
        return 1;
    }
    std::thread::sleep(Duration::from_millis(700));
    let bounds_b = child_report(app);
    steps.push(Step { name: "switch-second", ok: bounds_look_shown(&bounds_b), detail: bounds_b });

    steps.push(exercise_overlay(
        app,
        "catalog",
        "var b=document.querySelector('.tile.add'); if(!b) return 'missing'; b.click(); return 'catalog';",
    ));
    steps.push(exercise_overlay(
        app,
        "settings",
        "var b=[].find.call(document.querySelectorAll('.dock-btn'), function(el){return /settings|设置/i.test(el.getAttribute('aria-label')||'');}); if(!b) return 'missing'; b.click(); return 'settings';",
    ));
    steps.push(exercise_overlay(
        app,
        "tile-menu",
        "var el=document.querySelector('[data-tile-id]'); if(!el) return 'missing'; el.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:40,clientY:160})); return 'menu';",
    ));

    let badge = wait_unread(app, &second, Duration::from_secs(8));
    steps.push(Step { name: "badge", ok: badge == Some(3), detail: format!("{badge:?}") });

    let restored = wait_bounds(app, true, Duration::from_secs(2));
    steps.push(Step { name: "visible-after", ok: bounds_look_shown(&restored), detail: restored });

    let alive = BEAT.load(Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(600));
    let later = BEAT.load(Ordering::Relaxed);
    steps.push(Step {
        name: "heartbeat-after",
        ok: later > alive,
        detail: format!("{alive}->{later}"),
    });

    let ok = steps.iter().all(|step| step.ok);
    write_report(ok, &steps);
    if ok { 0 } else { 1 }
}

fn pass(name: &'static str, detail: &str) -> Step {
    Step { name, ok: true, detail: detail.into() }
}

fn fail(name: &'static str, detail: &str) -> Step {
    Step { name, ok: false, detail: detail.into() }
}

fn exercise_overlay(app: &AppHandle, name: &'static str, open_js: &str) -> Step {
    let opened = eval_text(app, open_js);
    let ui = wait_ui(app, "open", Duration::from_secs(2));
    let parked = wait_bounds(app, false, Duration::from_secs(2));
    let covered = ui.contains("open") && !bounds_look_shown(&parked);
    let _ = eval_text(
        app,
        "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';",
    );
    let ui_after = wait_ui(app, "closed", Duration::from_secs(2));
    let shown = wait_bounds(app, true, Duration::from_secs(2));
    let ok = covered && ui_after.contains("closed") && bounds_look_shown(&shown);
    Step {
        name,
        ok,
        detail: format!("click={opened} ui={ui} parked={parked} after={ui_after} shown={shown}"),
    }
}

fn add(app: &AppHandle, name: &str, url: &str) -> Result<String, String> {
    let (result, _) = crate::session::add_tile(
        app,
        AddTile {
            catalog_id: "custom".into(),
            name: name.into(),
            url: url.into(),
            color: "#4cc2ff".into(),
            icon: "".into(),
            keep_awake: true,
            quiet: false,
            emoji: None,
        },
    )?;
    crate::diag::line(&format!("selftest added {} {}", result.tile_id, url));
    Ok(result.tile_id)
}

fn show_tile(app: &AppHandle, id: &str) -> Result<(), String> {
    crate::tiles::focus(app, id)?;
    crate::tiles::layout(app);
    Ok(())
}

fn wait_heartbeat(app: &AppHandle, limit: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        let _ = app.run_on_main_thread(|| {
            BEAT.fetch_add(1, Ordering::Relaxed);
        });
        std::thread::sleep(Duration::from_millis(250));
        let now = BEAT.load(Ordering::Relaxed);
        crate::diag::line(&format!("heartbeat {now}"));
        if now >= 2 {
            return true;
        }
    }
    false
}

fn wait_shell(app: &AppHandle, limit: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        let text = eval_text(app, "return document.querySelector('.tile.add') ? 'ready' : 'boot';");
        crate::diag::line(&format!("shell {text}"));
        if text.contains("ready") {
            return true;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

fn wait_unread(_app: &AppHandle, id: &str, limit: Duration) -> Option<u32> {
    let start = Instant::now();
    while start.elapsed() < limit {
        if let Some(count) = crate::session::tile_unread(id) {
            if count == 3 {
                return Some(count);
            }
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    crate::session::tile_unread(id)
}

fn eval_text(app: &AppHandle, js: &str) -> String {
    let (tx, rx) = mpsc::channel();
    let Some(window) = app.get_webview_window("main") else {
        return "no-window".into();
    };
    let script = format!("(function(){{try{{return String((function(){{{js}}})());}}catch(e){{return 'err:'+e;}}}})()");
    if window
        .eval_with_callback(script, move |raw| {
            let _ = tx.send(raw);
        })
        .is_err()
    {
        return "eval-failed".into();
    }
    let raw = rx.recv_timeout(Duration::from_secs(3)).unwrap_or_else(|_| "eval-timeout".into());
    serde_json::from_str::<String>(&raw).unwrap_or(raw)
}

fn write_report(ok: bool, steps: &[Step]) {
    let body = json!({
        "ok": ok,
        "version": crate::model::brand().version,
        "steps": steps.iter().map(|step| json!({
            "name": step.name,
            "ok": step.ok,
            "detail": step.detail,
        })).collect::<Vec<_>>(),
    });
    let path = report_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&path, serde_json::to_string_pretty(&body).unwrap_or_else(|_| "{}".into()));
    crate::diag::line(&format!("selftest report {} ok={ok}", path.display()));
}

fn serve_title_page() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    std::thread::spawn(move || {
        for _ in 0..12 {
            let Ok((mut stream, _)) = listener.accept() else { break };
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let body = b"<html><head><title>(3) t</title></head><body>t</body></html>";
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body);
        }
    });
    Ok(port)
}

fn wait_ui(app: &AppHandle, want: &str, limit: Duration) -> String {
    let start = Instant::now();
    let mut last = String::new();
    while start.elapsed() < limit {
        last = eval_text(app, "return document.querySelector('.dialog,.menu') ? 'open' : 'closed';");
        if last.contains(want) {
            return last;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    last
}

fn wait_bounds(app: &AppHandle, shown: bool, limit: Duration) -> String {
    let start = Instant::now();
    let mut last = String::new();
    while start.elapsed() < limit {
        last = child_report(app);
        if bounds_look_shown(&last) == shown {
            return last;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    last
}

fn bounds_look_shown(detail: &str) -> bool {
    detail.contains("onscreen=yes")
}

fn child_report(app: &AppHandle) -> String {
    let (tx, rx) = mpsc::channel();
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = tx.send(child_report_now(&app));
    });
    rx.recv_timeout(Duration::from_secs(3)).unwrap_or_else(|_| "onscreen=no timeout".into())
}

fn child_report_now(app: &AppHandle) -> String {
    let briefs = crate::session::briefs(app);
    let Some(tile) = briefs.iter().find(|tile| tile.active) else {
        return "onscreen=no no-active".into();
    };
    let label = crate::tiles::label(&tile.id);
    if let Some(window) = app.get_webview_window(&label) {
        let visible = window.is_visible().unwrap_or(false);
        let pos = window.outer_position().unwrap_or(PhysicalPosition::new(-9000, -9000));
        let size = window.outer_size().unwrap_or(PhysicalSize::new(0, 0));
        let onscreen = visible && pos.x > -100 && pos.y > -100 && size.width > 200 && size.height > 200;
        return format!(
            "onscreen={} satellite vis={visible} {}x{} @{},{}",
            if onscreen { "yes" } else { "no" },
            size.width,
            size.height,
            pos.x,
            pos.y
        );
    }
    #[cfg(windows)]
    {
        return windows_children(app);
    }
    #[cfg(not(windows))]
    {
        format!("onscreen=no no-window {label}")
    }
}

#[cfg(windows)]
fn windows_children(app: &AppHandle) -> String {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClientRect, GetWindowRect, IsWindowVisible};
    let Some(window) = app.get_webview_window("main") else {
        return "onscreen=no no-main".into();
    };
    let Ok(hwnd) = window.hwnd() else {
        return "onscreen=no no-hwnd".into();
    };
    let parent = hwnd.0 as HWND;
    struct Bag {
        parent_width: i32,
        lines: Vec<String>,
        onscreen: bool,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let bag = &mut *(lparam as *mut Bag);
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(hwnd, &mut rect);
        let visible = IsWindowVisible(hwnd) != 0;
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let inset = width > 200 && height > 200 && width < bag.parent_width - 40;
        let onscreen = visible && inset && rect.left > -100 && rect.top > -100;
        if onscreen {
            bag.onscreen = true;
        }
        bag.lines.push(format!("vis={visible} {width}x{height} @{},{}", rect.left, rect.top));
        1
    }
    let mut client = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(parent, &mut client) };
    let mut bag = Bag {
        parent_width: (client.right - client.left).max(1),
        lines: Vec::new(),
        onscreen: false,
    };
    unsafe { EnumChildWindows(parent, Some(each), &mut bag as *mut Bag as LPARAM) };
    format!("onscreen={} {}", if bag.onscreen { "yes" } else { "no" }, bag.lines.join(" | "))
}
