//! `chatnest.exe --selftest` drives the real window on a throwaway profile and
//! writes `%APPDATA%\\app.chatnest.desktop\\selftest-report.json`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::{AppHandle, PhysicalPosition, PhysicalSize};
use tauri::Manager;

use crate::model::AddTile;

pub static BEAT: AtomicU64 = AtomicU64::new(0);
/// Times something outside the app minimized the window mid-run (a user, Win+D...).
pub static EXTERNAL_MINIMIZE: AtomicU64 = AtomicU64::new(0);

/// Measurements on a minimized window are meaningless; put it back and count it.
pub(crate) fn restore_if_minimized(app: &AppHandle, at: &str) {
    let Some(window) = crate::tiles::main_window(app) else { return };
    if window.is_minimized().unwrap_or(false) {
        EXTERNAL_MINIMIZE.fetch_add(1, Ordering::Relaxed);
        crate::diag::line(&format!("selftest: window was minimized externally before {at}; restoring"));
        let _ = window.unminimize();
        crate::tiles::present(app);
        std::thread::sleep(Duration::from_millis(500));
        crate::tiles::request_layout();
        std::thread::sleep(Duration::from_millis(300));
    }
}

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

pub(crate) struct Step {
    pub name: &'static str,
    pub ok: bool,
    pub detail: String,
}

pub fn run(app: AppHandle) {
    std::thread::spawn(move || {
        let code = execute(&app);
        crate::diag::line(&format!("selftest exit {code}"));
        let _ = std::io::Write::flush(&mut std::io::stdout());
        std::process::exit(code);
    });
}

static APP: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();

fn execute(app: &AppHandle) -> i32 {
    let _ = APP.set(app.clone());
    let mut steps = Vec::new();
    let started = Instant::now();
    if !wait_heartbeat(app, Duration::from_secs(8)) {
        steps.push(fail("heartbeat", "main thread did not tick"));
        write_report(false, &steps, started);
        return 1;
    }
    steps.push(pass("heartbeat", &format!("beat {}", BEAT.load(Ordering::Relaxed))));

    if !wait_shell(app, Duration::from_secs(8)) {
        steps.push(fail("shell", "sidebar did not render"));
        write_report(false, &steps, started);
        return 1;
    }
    steps.push(pass("shell", "sidebar rendered"));

    // Empty window (no tiles yet): hero + starter suggestions, for first-run evidence.
    std::thread::sleep(Duration::from_millis(800));
    let empty = eval_text(app, "var h=document.querySelector('[data-empty]'); var s=[].slice.call(document.querySelectorAll('[data-starter]')).map(function(b){return b.getAttribute('data-starter');}); var t=h?((h.querySelector('h1')||{}).textContent||''):''; return (h?'hero':'missing')+' starters='+s.join(',')+' title='+t;");
    shot_point("empty-state");
    steps.push(Step {
        name: "empty-state",
        ok: empty.contains("hero") && (empty.contains("wechat") || empty.contains("whatsapp")) && !empty.contains("missing"),
        detail: empty,
    });

    let port = match serve_title_page() {
        Ok(port) => port,
        Err(error) => {
            steps.push(fail("local-page", &error));
            write_report(false, &steps, started);
            return 1;
        }
    };
    let local = format!("http://127.0.0.1:{port}/");
    let first = match add(app, "Example", "https://example.com/") {
        Ok(id) => id,
        Err(error) => {
            steps.push(fail("create-tiles", &error));
            write_report(false, &steps, started);
            return 1;
        }
    };
    let second = match add(app, "Local", &local) {
        Ok(id) => id,
        Err(error) => {
            steps.push(fail("create-tiles", &error));
            write_report(false, &steps, started);
            return 1;
        }
    };
    steps.push(pass("create-tiles", &format!("{first} {second}")));

    let shown = show_tile(app, &first);
    std::thread::sleep(Duration::from_millis(700));
    let fill = wait_fill(app, Duration::from_secs(3));
    steps.push(Step { name: "show-first", ok: shown.is_ok() && fill.ok, detail: format!("{} {}", shown.err().unwrap_or_default(), fill.detail) });

    let shown = show_tile(app, &second);
    std::thread::sleep(Duration::from_millis(700));
    restore_if_minimized(app, "switch-second");
    let fill = wait_fill(app, Duration::from_secs(3));
    steps.push(Step { name: "switch-second", ok: shown.is_ok() && fill.ok, detail: format!("{} {}", shown.err().unwrap_or_default(), fill.detail) });

    steps.extend(exercise_messages_empty(app));
    steps.extend(exercise_accounts_empty(app));

    // Pane fill after programmatic resizes, maximize and restore (the 0.2.x blank strips).
    for step in exercise_resize(app) {
        steps.push(step);
    }

    shot_point("first-tile");
    steps.push(exercise_overlay(
        app,
        "catalog",
        "var b=document.querySelector('.tile.add'); if(!b) return 'missing'; b.click(); return 'catalog';",
    ));
    steps.push(catalog_size(app));
    steps.push(catalog_panes(app));
    steps.push(exercise_publish());
    steps.extend(catalog_icon_audit(app));
    steps.extend(appearance_paper(app));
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

    steps.push(exercise_network_dialog(app));
    shot_point("tile-second");

    let badge = wait_unread(app, &second, Duration::from_secs(8));
    steps.push(Step { name: "badge", ok: badge == Some(3), detail: format!("{badge:?}") });

    // Tray: hide like the close button does, then come back like a second launch would.
    steps.push(exercise_tray(app));

    let fill = wait_fill(app, Duration::from_secs(3));
    steps.push(Step { name: "visible-after", ok: fill.ok, detail: fill.detail });

    let errors = eval_text(app, "return JSON.stringify(window.__chatnestUiErrors||[]) + (document.querySelector('.tile.add') ? ' shell=ok' : ' shell=gone');");
    steps.push(Step { name: "ui-errors", ok: errors.starts_with("[]") && errors.contains("shell=ok"), detail: errors });

    match add(app, "Wide", "https://example.com/") {
        Ok(wide) => {
            for step in crate::selftest_page::run(app, &wide, &second) {
                steps.push(step);
            }
            crate::tiles::close(app, &wide);
            crate::fit::forget(&wide);
            let _ = crate::session::remove_tile(app, &wide);
            let _ = show_tile(app, &second);
        }
        Err(error) => steps.push(fail("fit-wide", &error)),
    }

    for step in exercise_windows(app, &first, &second) {
        steps.push(step);
    }

    if std::env::var("CHATNEST_SELFTEST_NOPROXY").ok().as_deref() != Some("1") {
        for step in crate::selftest_proxy::run(app, &first) {
            steps.push(step);
        }
        let fill = wait_fill(app, Duration::from_secs(4));
        steps.push(Step { name: "fill-after-proxy", ok: fill.ok, detail: fill.detail });
    }

    let alive = BEAT.load(Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(600));
    let later = BEAT.load(Ordering::Relaxed);
    steps.push(Step {
        name: "heartbeat-after",
        ok: later > alive,
        detail: format!("{alive}->{later}"),
    });

    let outside = EXTERNAL_MINIMIZE.load(Ordering::Relaxed);
    steps.push(pass("external-minimize", &format!("{outside} (window minimized by something outside the app and restored by the test)")));
    let ok = steps.iter().all(|step| step.ok);
    write_report(ok, &steps, started);
    for tile in crate::session::briefs(app) {
        crate::vault::delete(&tile.id);
    }
    if ok { 0 } else { 1 }
}

pub(crate) struct Fill {
    pub ok: bool,
    pub detail: String,
}

/// Poll until the visible tile covers exactly the pane, or the limit passes.
pub(crate) fn wait_fill(app: &AppHandle, limit: Duration) -> Fill {
    let start = Instant::now();
    let mut first: Option<String> = None;
    loop {
        let fill = pane_fill(app);
        if fill.ok || start.elapsed() >= limit {
            let first = first.map(|text| format!(" first-miss=[{text}]")).unwrap_or_default();
            return Fill { ok: fill.ok, detail: format!("{} after={}ms{first}", fill.detail, start.elapsed().as_millis()) };
        }
        if first.is_none() {
            first = Some(fill.detail.clone());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn exercise_resize(app: &AppHandle) -> Vec<Step> {
    let mut out = Vec::new();
    restore_if_minimized(app, "resize");
    let Some(window) = crate::tiles::main_window(app) else {
        out.push(fail("resize", "no main window"));
        return out;
    };
    let original = window.outer_size().unwrap_or(PhysicalSize::new(1600, 1000));
    let scale = window.scale_factor().unwrap_or(1.0);
    let sizes = [
        ("resize-grow", PhysicalSize::new(original.width + 320, original.height + 210)),
        ("resize-shrink", PhysicalSize::new(((900.0 * scale) as u32).max(original.width.saturating_sub(250)), ((600.0 * scale) as u32).max(original.height.saturating_sub(170)))),
        ("resize-odd", PhysicalSize::new(original.width + 37, original.height + 23)),
    ];
    for (name, size) in sizes {
        let _ = window.set_size(size);
        let fill = wait_fill(app, Duration::from_millis(1500));
        out.push(Step { name, ok: fill.ok, detail: format!("target={}x{} {}", size.width, size.height, fill.detail) });
    }
    // A burst of sizes like a drag; the page must keep up (checked right after the last).
    // Sample during the burst too. A sample can catch the window between SetWindowPos
    // and its WM_SIZE, so one-off misses are reported, but the sample after the burst must
    // fit on its first read (the UI thread may be busy, so wall time is informational).
    let mut misses = 0;
    let burst = Instant::now();
    for index in 0..12u32 {
        let _ = window.set_size(PhysicalSize::new(original.width + index * 15, original.height + index * 9));
        std::thread::sleep(Duration::from_millis(16));
        if index % 3 == 2 && !pane_fill(app).ok {
            misses += 1;
        }
    }
    let fill = wait_fill(app, Duration::from_millis(1500));
    let first_read = !fill.detail.contains("first-miss");
    out.push(Step {
        name: "resize-drag",
        ok: fill.ok && first_read,
        detail: format!("{} burst={}ms mid-burst-misses={misses}/4", fill.detail, burst.elapsed().as_millis()),
    });
    shot_point("resize-drag");
    let _ = window.maximize();
    std::thread::sleep(Duration::from_millis(250));
    let fill = wait_fill(app, Duration::from_millis(2000));
    out.push(Step { name: "maximize", ok: fill.ok, detail: fill.detail });
    shot_point("maximize");
    let _ = window.unmaximize();
    std::thread::sleep(Duration::from_millis(250));
    let fill = wait_fill(app, Duration::from_millis(2000));
    out.push(Step { name: "restore", ok: fill.ok, detail: fill.detail });
    let _ = window.set_size(original);
    let fill = wait_fill(app, Duration::from_millis(1500));
    out.push(Step { name: "resize-back", ok: fill.ok, detail: fill.detail });
    out.push(exercise_monitor_move(app, &window));
    out
}

/// Move to a monitor with another scale factor (her PC: 150 % laptop + 100 % screen) and back.
fn exercise_monitor_move(app: &AppHandle, window: &tauri::Window) -> Step {
    let here = window.current_monitor().ok().flatten();
    let scale = window.scale_factor().unwrap_or(1.0);
    let original = window.outer_position().unwrap_or(PhysicalPosition::new(0, 0));
    let monitors = window.available_monitors().unwrap_or_default();
    let Some(other) = monitors.iter().find(|monitor| (monitor.scale_factor() - scale).abs() > 0.01) else {
        return pass("monitor-move", &format!("skipped: {} monitor(s), all at scale {scale}", monitors.len()));
    };
    let _ = here;
    let target = PhysicalPosition::new(other.position().x + 40, other.position().y + 40);
    let _ = window.set_position(target);
    std::thread::sleep(Duration::from_millis(500));
    let there = wait_fill(app, Duration::from_millis(2500));
    let new_scale = window.scale_factor().unwrap_or(0.0);
    shot_point("monitor-other");
    let _ = window.set_position(original);
    std::thread::sleep(Duration::from_millis(500));
    let back = wait_fill(app, Duration::from_millis(2500));
    let ok = there.ok && back.ok && (new_scale - other.scale_factor()).abs() < 0.01;
    Step {
        name: "monitor-move",
        ok,
        detail: format!("to scale {} [{}] back scale {scale} [{}]", new_scale, there.detail, back.detail),
    }
}

/// With CHATNEST_SELFTEST_SHOTS=1 the harness takes a window-only PrintWindow capture
/// when it sees this line in the log.
pub(crate) fn shot_point(name: &str) {
    if let Some(app) = APP.get() {
        restore_if_minimized(app, name);
    }
    if std::env::var("CHATNEST_SELFTEST_SHOTS").ok().as_deref() == Some("1") {
        // Sleep first: go.ps1 PrintWindows the main HWND as soon as it sees this line.
        let pause = if name == "wechat" { 1600 } else { 700 };
        std::thread::sleep(Duration::from_millis(pause));
        crate::diag::line(&format!("shot-point {name}"));
        std::thread::sleep(Duration::from_millis(200));
    }
}

fn exercise_network_dialog(app: &AppHandle) -> Step {
    let _ = eval_text(app, "var el=document.querySelector('[data-tile-id]'); if(!el) return 'missing'; el.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:40,clientY:160})); return 'menu';");
    std::thread::sleep(Duration::from_millis(300));
    let opened = eval_text(app, "var b=document.querySelector('.menu [data-action=\"network\"]'); if(!b) return 'no-button'; b.click(); return 'clicked';");
    std::thread::sleep(Duration::from_millis(400));
    let dialog = eval_text(app, "return document.querySelector('.dialog.network') ? 'open' : 'closed';");
    let parked = wait_parked(app, Duration::from_secs(2));
    let filled = eval_text(app, "var r=document.querySelector('.mode-list input[value=\"http\"]'); if(!r) return 'no-radio'; r.click(); return 'http';");
    std::thread::sleep(Duration::from_millis(250));
    let typed = eval_text(app, "function setv(el,v){var d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');d.set.call(el,v);el.dispatchEvent(new Event('input',{bubbles:true}));} var ins=document.querySelectorAll('.proxy-fields input'); if(ins.length<2) return 'no-fields'; setv(ins[0],'127.0.0.1'); setv(ins[1],'7897'); return 'typed';");
    std::thread::sleep(Duration::from_millis(250));
    shot_point("network-dialog");
    let tested = eval_text(app, "var b=document.querySelector('.dialog.network .row button.ghost'); if(!b) return 'no-test'; b.click(); return 'testing';");
    let start = Instant::now();
    let mut result = String::new();
    while start.elapsed() < Duration::from_secs(20) {
        result = eval_text(app, "var n=document.querySelector('[data-proxy-result]'); return n ? n.getAttribute('data-proxy-result')+': '+n.textContent : '';");
        if !result.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    shot_point("network-result");
    // Save through the real button (exercises set_tile_proxy and its ACL), then verify the route.
    let id = eval_text(app, "var el=document.querySelector('[data-tile-id]'); return el ? el.getAttribute('data-tile-id') : '';");
    let saved = eval_text(app, "var b=document.querySelector('.dialog.network .row button.primary'); if(!b) return 'no-save'; b.click(); return 'saved';");
    let start = Instant::now();
    let mut mode = String::new();
    while start.elapsed() < Duration::from_secs(5) {
        mode = crate::session::tile_proxy(&id).map(|proxy| format!("{}@{}:{}", proxy.mode, proxy.host, proxy.port)).unwrap_or_default();
        if mode.starts_with("http@") {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let _ = eval_text(app, "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    let closed = wait_ui(app, "closed", Duration::from_secs(2));
    let reset = crate::selftest_proxy::route(app, &id, "system", 0, "", None).err().unwrap_or_else(|| "reset".into());
    let shown = wait_fill(app, Duration::from_secs(4));
    let ok = dialog == "open"
        && parked.ok
        // The UI must get an answer through the real command; whether the outside IP
        // services answer depends on her network, so a reported failure still counts
        // unless it is a wiring error.
        && !result.is_empty()
        && !result.contains("not allowed")
        && mode == "http@127.0.0.1:7897"
        && closed.contains("closed")
        && shown.ok;
    Step {
        name: "network-dialog",
        ok,
        detail: format!(
            "{opened} {dialog} parked={} {filled} {typed} {tested} result=[{result}] {saved} route={mode} after={closed} {reset} shown={}",
            parked.ok, shown.ok
        ),
    }
}

fn catalog_layout_js() -> &'static str {
    "var g=document.querySelector('.grid.virt'); var w=document.querySelector('.virt-window'); var c=document.querySelector('.card'); var m=c&&c.querySelector('.mark'); if(!g||!w||!c||!m) return 'missing'; var cs=getComputedStyle(g); var pad=(parseFloat(cs.paddingLeft)||0)+(parseFloat(cs.paddingRight)||0); var inner=g.clientWidth-pad; var gridW=w.getBoundingClientRect().width; var cols=(getComputedStyle(w).gridTemplateColumns||'').trim().split(/\\s+/).filter(Boolean).length; var attr=g.getAttribute('data-catalog-cols')||''; var cr=c.getBoundingClientRect(); var mr=m.getBoundingClientRect(); var mid=Math.abs((mr.left+mr.right)/2-(cr.left+cr.right)/2); var fill=Math.abs(gridW-inner)<=4; return 'inner='+Math.round(inner)+' grid='+Math.round(gridW)+' cols='+cols+' attr='+attr+' fill='+fill+' iconOff='+mid.toFixed(1);"
}

fn parse_catalog_cols(layout: &str) -> u32 {
    layout
        .split("cols=")
        .nth(1)
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn catalog_filled(layout: &str) -> bool {
    layout.contains("fill=true") && layout.contains("iconOff=") && !layout.contains("missing")
        && layout
            .split("iconOff=")
            .nth(1)
            .and_then(|rest| rest.split(|c: char| c == ' ' || c == ',').next())
            .and_then(|n| n.parse::<f32>().ok())
            .map(|off| off <= 2.0)
            .unwrap_or(false)
}

fn appearance_paper(app: &AppHandle) -> Vec<Step> {
    let mut out = Vec::new();
    let _ = eval_text(app, "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    std::thread::sleep(Duration::from_millis(300));
    let opened = eval_text(app, "var b=document.querySelector('[data-dock=\"settings\"]'); if(!b) return 'missing'; b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(400));
    let tab = eval_text(app, "var b=document.querySelector('[data-settings-tab=\"appearance\"]'); if(!b) return 'missing'; b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(300));
    let pick = eval_text(app, "var b=document.querySelector('[data-theme-id=\"paper\"]'); if(!b) return 'missing'; b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(500));
    let theme = eval_text(app, "var a=document.querySelector('.app'); return a ? (a.getAttribute('data-theme')||'') : '';");
    shot_point("theme-paper");
    out.push(Step {
        name: "theme-paper-switch",
        ok: opened == "ok" && tab == "ok" && pick == "ok" && theme == "paper",
        detail: format!("open={opened} tab={tab} pick={pick} theme={theme}"),
    });
    let _ = eval_text(app, "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    std::thread::sleep(Duration::from_millis(300));
    let _ = eval_text(app, "var b=document.querySelector('.tile.add'); if(b) b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(500));
    shot_point("catalog-light");
    let contrast = eval_text(app, "function lum(c){var m=(c||'').match(/[\\d.]+/g); if(!m) return -1; return (0.299*m[0]+0.587*m[1]+0.114*m[2])/255;} var card=document.querySelector('.card'); if(!card) return 'no-card'; var text=lum(getComputedStyle(card.querySelector('.card-name')||card).color); var bg=lum(getComputedStyle(card).backgroundColor); var weak=[].slice.call(document.querySelectorAll('img.brand-icon.tone-dark')).filter(function(i){return lum(getComputedStyle(i).backgroundColor)<0.7;}).length; return 'text='+text.toFixed(2)+' card='+bg.toFixed(2)+' weak='+weak+' theme='+(document.querySelector('.app').getAttribute('data-theme')||'');");
    let is_paper = contrast.contains("theme=paper");
    let weak = contrast.contains("weak=0");
    out.push(Step {
        name: "theme-paper-contrast",
        ok: is_paper && weak,
        detail: contrast,
    });
    let _ = eval_text(app, "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    std::thread::sleep(Duration::from_millis(200));
    let _ = eval_text(app, "var b=document.querySelector('[data-dock=\"settings\"]'); if(b) b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(300));
    let _ = eval_text(app, "var b=document.querySelector('[data-settings-tab=\"appearance\"]'); if(b) b.click(); var t=document.querySelector('[data-theme-id=\"classic\"]'); if(t) t.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(300));
    let _ = eval_text(app, "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    let _ = wait_ui(app, "closed", Duration::from_secs(2));
    out
}

fn catalog_panes(app: &AppHandle) -> Step {
    let opened = eval_text(app, "var b=document.querySelector('.tile.add'); if(!b) return 'missing'; b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(400));
    let ui = eval_text(
        app,
        r#"var p=document.querySelector('[data-catalog-panes]'); var nav=document.querySelector('.catalog-nav [data-group="all"]'); var apps=document.querySelector('.catalog-apps .grid.virt'); var title=document.querySelector('#catalog-title'); var groups=document.querySelectorAll('.catalog-nav [data-group]').length; var hasLead=!!document.querySelector('.catalog header p'); return 'panes='+(p?1:0)+' nav='+(nav?1:0)+' grid='+(apps?1:0)+' groups='+groups+' title='+(title?title.textContent.trim():'')+' leadP='+hasLead;"#,
    );
    shot_point("catalog-panes");
    Step {
        name: "catalog-panes",
        ok: opened.contains("ok") && ui.contains("panes=1") && ui.contains("nav=1") && ui.contains("grid=1") && ui.contains("leadP=false") && ui.contains("groups=") && !ui.contains("groups=0"),
        detail: format!("click={opened} {ui}"),
    }
}

fn exercise_publish() -> Step {
    let spec = crate::publish::PublishSpec {
        catalog_id: "example".into(),
        name: "ChatNest Example".into(),
        url: "https://example.com/".into(),
        color: "#4cc2ff".into(),
        icon: "example".into(),
    };
    match crate::publish::publish(spec, None) {
        Ok(result) => {
            let launcher = std::path::PathBuf::from(&result.launcher);
            let shortcut = std::path::PathBuf::from(&result.shortcut);
            let ok = result.ok && (launcher.exists() || shortcut.exists());
            Step {
                name: "publish-app",
                ok,
                detail: format!(
                    "folder={} shortcut={} launcher={} launcherExists={} shortcutExists={} err={:?}",
                    result.folder,
                    result.shortcut,
                    result.launcher,
                    launcher.exists(),
                    shortcut.exists(),
                    result.error
                ),
            }
        }
        Err(error) => Step { name: "publish-app", ok: false, detail: error },
    }
}

fn catalog_size(app: &AppHandle) -> Step {
    let opened = eval_text(app, "var b=document.querySelector('.tile.add'); if(!b) return 'missing'; b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(400));
    let mut narrow = String::new();
    let mut wide = String::new();
    let mut resized = false;
    let window = crate::tiles::main_window(app);
    let original = window.as_ref().and_then(|w| w.outer_size().ok());
    let scale = window.as_ref().and_then(|w| w.scale_factor().ok()).unwrap_or(1.0);
    if let (Some(window), Some(original)) = (window.as_ref(), original) {
        let wide_size = PhysicalSize::new(((1280.0 * scale) as u32).max(original.width), original.height.max((800.0 * scale) as u32));
        let _ = window.set_size(wide_size);
        let _ = window.unmaximize();
        std::thread::sleep(Duration::from_millis(500));
        resized = true;
    }
    wide = eval_text(app, catalog_layout_js());
    shot_point("catalog");
    if let (Some(window), Some(original)) = (window.as_ref(), original) {
        let slim = PhysicalSize::new(((560.0 * scale) as u32).max(600), original.height);
        let _ = window.set_size(slim);
        std::thread::sleep(Duration::from_millis(600));
        narrow = eval_text(app, catalog_layout_js());
        shot_point("catalog-narrow");
        let _ = window.set_size(original);
        std::thread::sleep(Duration::from_millis(400));
    }
    std::thread::sleep(Duration::from_millis(800));
    let icons = eval_text(app, "var cards=[].slice.call(document.querySelectorAll('[data-catalog-id]')); var imgs=0, letters=0, custom=0; cards.forEach(function(c){ if(c.getAttribute('data-catalog-id')==='custom'){custom++; return;} if(c.querySelector('img.brand-icon')) imgs++; else letters++; }); return 'imgs='+imgs+' letters='+letters+' custom='+custom;");
    let declared = eval_text(app, "var g=document.querySelector('[data-catalog-count]'); return g ? g.getAttribute('data-catalog-count') : '';");
    let count = eval_text(app, "return String(document.querySelectorAll('[data-catalog-id]').length) + ' broken=' + [].filter.call(document.querySelectorAll('[data-catalog-id] img'), function(i){return i.complete && i.naturalWidth===0;}).length;");
    let _ = eval_text(app, "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    let _ = wait_ui(app, "closed", Duration::from_secs(2));
    let total: usize = declared.parse().ok().unwrap_or(0);
    let broken = count.contains("broken=0");
    let img_n = icons.split("imgs=").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
    let letter_n = icons.split("letters=").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse::<u32>().ok()).unwrap_or(99);
    let icons_ok = img_n >= 16 && letter_n <= 8;
    let wide_cols = parse_catalog_cols(&wide);
    let narrow_cols = parse_catalog_cols(&narrow);
    let layout_ok = catalog_filled(&wide)
        && (!resized || (catalog_filled(&narrow) && narrow_cols > 0 && narrow_cols < wide_cols));
    Step {
        name: "catalog-entries",
        ok: total >= 20000 && broken && icons_ok && layout_ok,
        detail: format!(
            "click={opened} declared={declared} visible={count} icons=[{icons}] wide=[{wide}] narrow=[{narrow}] resized={resized} cols={wide_cols}->{narrow_cols}"
        ),
    }
}

fn num_after(text: &str, key: &str) -> Option<u64> {
    text.split(key).nth(1)?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

fn visible_icon_counts(app: &AppHandle) -> String {
    eval_text(app, "var cards=[].slice.call(document.querySelectorAll('[data-catalog-id]')); var imgs=0, letters=0, custom=0, dark=0, light=0, ids=[]; cards.forEach(function(c){ var id=c.getAttribute('data-catalog-id'); if(id==='custom'){custom++; return;} var i=c.querySelector('img.brand-icon'); if(i && i.complete && i.naturalWidth>0){imgs++; if(i.classList.contains('tone-dark')) dark++; if(i.classList.contains('tone-light')) light++;} else {letters++; ids.push(id);} }); return 'imgs='+imgs+' letters='+letters+' custom='+custom+' dark='+dark+' light='+light+' missingIds='+ids.slice(0,6).join(',');")
}

/// Every catalog row ships a packed icon; first screens of several groups show
/// no letter placeholders; dark monochrome logos sit on a light chip.
fn catalog_icon_audit(app: &AppHandle) -> Vec<Step> {
    let mut out = Vec::new();
    let opened = eval_text(app, "var b=document.querySelector('.tile.add'); if(!b) return 'missing'; b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(600));
    // 1) packed == total, via the same command the UI uses.
    let _ = eval_text(app, "window.__iconAudit='pending'; var ids=window.__chatnestCatalogIds||[]; var inv=window.__TAURI_INTERNALS__&&window.__TAURI_INTERNALS__.invoke; if(!inv){window.__iconAudit='no-invoke'; return 'x';} Promise.all([inv('catalog_icon_missing',{ids:ids}), inv('catalog_icon_stats',{})]).then(function(r){ var m=r[0]||[]; var s=r[1]||{}; window.__iconAudit='total='+ids.length+' packed='+(s.packed||0)+' missing='+m.length+' darkTone='+(s.dark||0)+' lightTone='+(s.light||0)+' first='+m.slice(0,10).join(','); }, function(e){ window.__iconAudit='err:'+e; }); return 'started';");
    let mut coverage = String::from("pending");
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(150));
        coverage = eval_text(app, "return String(window.__iconAudit||'');");
        if coverage != "pending" {
            break;
        }
    }
    let total = num_after(&coverage, "total=").unwrap_or(0);
    let missing = num_after(&coverage, "missing=").unwrap_or(u64::MAX);
    let packed = num_after(&coverage, "packed=").unwrap_or(0);
    out.push(Step {
        name: "icon-coverage",
        ok: opened == "ok" && total >= 20000 && missing == 0 && packed >= total,
        detail: format!("click={opened} {coverage}"),
    });
    // 1b) pinyin / alias search (weixin -> 微信)
    let typed = eval_text(app, "var i=document.querySelector('.filters input'); if(!i) return 'missing'; var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,'weixin'); i.dispatchEvent(new Event('input',{bubbles:true})); return 'ok';");
    std::thread::sleep(Duration::from_millis(700));
    let found = eval_text(app, "var ids=[].slice.call(document.querySelectorAll('[data-catalog-id]')).map(function(c){return c.getAttribute('data-catalog-id');}); return 'n='+ids.length+' first='+ids.slice(0,8).join(',')+' hasWechat='+(ids.indexOf('wechat')>=0);");
    shot_point("catalog-search-weixin");
    out.push(Step {
        name: "catalog-search-pinyin",
        ok: typed == "ok" && found.contains("hasWechat=true"),
        detail: format!("typed={typed} {found}"),
    });
    let _ = eval_text(app, "var i=document.querySelector('.filters input'); if(i){var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,''); i.dispatchEvent(new Event('input',{bubbles:true}));} return 'cleared';");
    std::thread::sleep(Duration::from_millis(400));

    // 2) first screen of several groups: no letters.
    let mut details = Vec::new();
    let mut all_ok = true;
    let mut name_details = Vec::new();
    let mut names_ok = true;
    for group in ["all", "messages", "mail", "work", "ai", "selling", "shopping", "video", "gov", "bank", "news", "education", "business", "other"] {
        let clicked = eval_text(app, &format!("var b=document.querySelector('[data-group=\"{group}\"]'); if(!b) return 'missing'; b.click(); var g=document.querySelector('.grid.virt'); if(g) g.scrollTop=0; return 'ok';"));
        std::thread::sleep(Duration::from_millis(1100));
        let counts = visible_icon_counts(app);
        if group == "all" {
            shot_point("catalog-all-zh");
        } else if group == "selling" {
            shot_point("catalog-china-group");
        } else if group == "gov" {
            shot_point("catalog-gov");
        }
        let imgs = num_after(&counts, "imgs=").unwrap_or(0);
        let letters = num_after(&counts, "letters=").unwrap_or(99);
        let ok = clicked == "ok" && imgs >= 6 && letters == 0;
        all_ok &= ok;
        details.push(format!("{group}:[{counts}]"));
        // Chinese UI: subtitles must be localized (no ASCII-only line), names must not be a bare domain-stem fallback.
        let names = eval_text(app, "var cards=[].slice.call(document.querySelectorAll('[data-catalog-id]')); var ascii=[], stem=[], n=0; cards.forEach(function(c){ var id=c.getAttribute('data-catalog-id'); var h=c.querySelector('.hint'); var t=h?h.textContent.trim():''; n++; if(t && /^[\\x00-\\x7f]*$/.test(t)) ascii.push(id+'='+t); if(c.getAttribute('data-ns')==='f') stem.push(id); }); return 'cards='+n+' asciiSubs='+ascii.length+' stemNames='+stem.length+' eg='+ascii.concat(stem).slice(0,4).join(';');");
        let ascii = num_after(&names, "asciiSubs=").unwrap_or(99);
        let stem = num_after(&names, "stemNames=").unwrap_or(99);
        names_ok &= clicked == "ok" && ascii == 0 && stem == 0;
        name_details.push(format!("{group}:[{names}]"));
    }
    out.push(Step {
        name: "catalog-names-zh",
        ok: names_ok,
        detail: name_details.join(" "),
    });
    let first_ids = eval_text(app, "var b=document.querySelector('[data-group=\"all\"]'); if(b) b.click(); return 'ok';");
    std::thread::sleep(Duration::from_millis(600));
    let lead = eval_text(app, "return [].slice.call(document.querySelectorAll('[data-catalog-id]')).slice(0,14).map(function(c){return c.getAttribute('data-catalog-id');}).join(',');");
    let china_lead = ["wechat", "taobao", "douyin", "alipay"].iter().all(|id| lead.split(',').any(|x| x == *id));
    let google_lead = lead.split(',').filter(|x| x.starts_with("google") || *x == "gemini" || *x == "gmail").count();
    out.push(Step {
        name: "icon-first-screens",
        ok: all_ok && china_lead && google_lead <= 3,
        detail: format!("{first_ids} lead=[{lead}] china-lead={china_lead} google-in-lead={google_lead} {}", details.join(" ")),
    });
    let both_short = lead.contains("douyin") && lead.contains("tiktok");
    let _ = eval_text(app, "var b=document.querySelector('[data-group=\"video\"]'); if(b) b.click(); var g=document.querySelector('.grid.virt'); if(g) g.scrollTop=0; return 'ok';");
    std::thread::sleep(Duration::from_millis(800));
    let video_lead = eval_text(app, "return [].slice.call(document.querySelectorAll('[data-catalog-id]')).slice(0,18).map(function(c){return c.getAttribute('data-catalog-id');}).join(',');");
    shot_point("catalog-video");
    let _ = eval_text(app, "var b=document.querySelector('[data-group=\"shopping\"]'); if(b) b.click(); var g=document.querySelector('.grid.virt'); if(g) g.scrollTop=0; return 'ok';");
    std::thread::sleep(Duration::from_millis(800));
    let shop_lead = eval_text(app, "return [].slice.call(document.querySelectorAll('[data-catalog-id]')).slice(0,18).map(function(c){return c.getAttribute('data-catalog-id');}).join(',');");
    shot_point("catalog-shopping");
    out.push(Step {
        name: "catalog-taxonomy",
        ok: !both_short && video_lead.split(',').any(|id| id == "youtube") && shop_lead.split(',').any(|id| id == "taobao") && shop_lead.split(',').any(|id| id == "jd"),
        detail: format!("all-lead=[{lead}] both-douyin-tiktok={both_short} video=[{video_lead}] shopping=[{shop_lead}]"),
    });
    // 3) first-screen quality: no letter tiles; sampled canvas variance is not a flat/blank mark;
    //    high-priority brands (YouTube, Amazon, 京东, Azure, OneDrive, Wikipedia) show real images.
    let _ = eval_text(app, "var b=document.querySelector('[data-group=\"all\"]'); if(b) b.click(); var i=document.querySelector('.filters input'); if(i){var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,''); i.dispatchEvent(new Event('input',{bubbles:true}));} var g=document.querySelector('.grid.virt'); if(g) g.scrollTop=0; return 'ok';");
    std::thread::sleep(Duration::from_millis(800));
    let quality = eval_text(app, "function var32(img){ var c=document.createElement('canvas'); c.width=32; c.height=32; var g=c.getContext('2d'); g.drawImage(img,0,0,32,32); var d=g.getImageData(0,0,32,32).data; var n=0,s=0,vals=[]; for(var i=0;i<d.length;i+=4){ if(d[i+3]<40) continue; var y=0.299*d[i]+0.587*d[i+1]+0.114*d[i+2]; vals.push(y); s+=y; n++; } if(n<8) return 0; var m=s/n,v=0; for(var k=0;k<vals.length;k++){ var z=vals[k]-m; v+=z*z; } return v/n; } var cards=[].slice.call(document.querySelectorAll('[data-catalog-id]')).filter(function(c){return c.getAttribute('data-catalog-id')!=='custom';}); var sharp=[], letters=0; cards.slice(0,28).forEach(function(c){ var img=c.querySelector('img.brand-icon'); if(!img || !img.complete || img.naturalWidth===0){ letters++; return; } try{ sharp.push(var32(img)); }catch(e){ letters++; } }); sharp.sort(function(a,b){return a-b;}); var median=sharp.length?sharp[Math.floor(sharp.length/2)]:0; var weak=sharp.filter(function(v){return v<30;}).length; return 'n='+Math.min(28,cards.length)+' letters='+letters+' sharpN='+sharp.length+' median='+median.toFixed(1)+' min='+(sharp[0]||0).toFixed(1)+' weak='+weak;");
    shot_point("catalog-icon-quality");
    let q_letters = num_after(&quality, "letters=").unwrap_or(99);
    let q_weak = num_after(&quality, "weak=").unwrap_or(99);
    let q_median = quality
        .split("median=")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse::<f32>().ok())
        .unwrap_or(0.0);

    let mut crit = Vec::new();
    let mut crit_ok = true;
    for (query, id) in [
        ("youtube", "youtube"),
        ("amazon", "amazon"),
        ("京东", "jd"),
        ("Azure", "azure"),
        ("OneDrive", "onedrive"),
        ("Wikipedia", "wikipedia"),
    ] {
        let typed = eval_text(app, &format!("var i=document.querySelector('.filters input'); if(!i) return 'missing'; var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,'{query}'); i.dispatchEvent(new Event('input',{{bubbles:true}})); return 'ok';"));
        std::thread::sleep(Duration::from_millis(700));
        let found = eval_text(app, &format!("var c=document.querySelector('[data-catalog-id=\"{id}\"]'); var img=c&&c.querySelector('img.brand-icon'); return 'has='+(c?1:0)+' img='+(img&&img.complete&&img.naturalWidth>0?1:0)+' w='+(img?img.naturalWidth:0);"));
        let ok = typed == "ok" && found.contains("has=1") && found.contains("img=1");
        crit_ok &= ok;
        crit.push(format!("{id}:[{found}]"));
    }
    let _ = eval_text(app, "var i=document.querySelector('.filters input'); if(i){var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,''); i.dispatchEvent(new Event('input',{bubbles:true}));} return 'cleared';");
    std::thread::sleep(Duration::from_millis(400));
    out.push(Step {
        name: "icon-quality",
        ok: q_letters == 0 && q_weak == 0 && q_median >= 200.0 && crit_ok,
        detail: format!("first=[{quality}] critical={}", crit.join(" ")),
    });

    // 4) dark monochrome logo contrast (WordPress: a black mark flagged tone=dark at pack build), valid in every theme because the chip colour is fixed.
    let _ = eval_text(app, "var b=document.querySelector('[data-group=\"all\"]'); if(b) b.click(); var i=document.querySelector('.filters input'); if(i){var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,''); i.dispatchEvent(new Event('input',{bubbles:true}));} return 'ok';");
    std::thread::sleep(Duration::from_millis(400));
    let typed = eval_text(app, "var i=document.querySelector('.filters input'); if(!i) return 'missing'; var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,'WordPress'); i.dispatchEvent(new Event('input',{bubbles:true})); return 'ok';");
    std::thread::sleep(Duration::from_millis(1100));
    let contrast = eval_text(app, "function lum(c){var m=(c||'').match(/[\\d.]+/g); if(!m) return -1; return (0.299*m[0]+0.587*m[1]+0.114*m[2])/255;} var card=document.querySelector('[data-catalog-id=\"wordpress\"]'); if(!card) return 'no-wordpress'; var img=card.querySelector('img.brand-icon'); if(!img) return 'no-img'; var cs=getComputedStyle(img); var bg=lum(cs.backgroundColor); var dialog=document.querySelector('.dialog.catalog'); var cardBg=lum(getComputedStyle(card).backgroundColor); var all=[].slice.call(document.querySelectorAll('img.brand-icon.tone-dark')); var weak=all.filter(function(i){return lum(getComputedStyle(i).backgroundColor)<0.7;}).length; return 'tone='+(img.getAttribute('data-tone')||'none')+' chip='+bg.toFixed(2)+' card='+cardBg.toFixed(2)+' darkShown='+all.length+' weak='+weak;");
    shot_point("catalog-dark-logo");
    let chip = contrast.split("chip=").nth(1).and_then(|r| r.split(' ').next()).and_then(|n| n.parse::<f32>().ok()).unwrap_or(0.0);
    out.push(Step {
        name: "dark-logo-contrast",
        ok: typed == "ok" && contrast.contains("tone=dark") && chip >= 0.8 && contrast.contains("weak=0"),
        detail: format!("typed={typed} {contrast}"),
    });
    let _ = eval_text(app, "var i=document.querySelector('.filters input'); if(i){var set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; set.call(i,''); i.dispatchEvent(new Event('input',{bubbles:true}));} var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';");
    let _ = wait_ui(app, "closed", Duration::from_secs(2));
    out
}

fn exercise_tray(app: &AppHandle) -> Step {
    let Some(window) = crate::tiles::main_window(app) else {
        return fail("tray", "no main window");
    };
    crate::session::set_shell_hidden(true);
    crate::tiles::request_layout();
    let _ = window.hide();
    std::thread::sleep(Duration::from_millis(600));
    let hidden = !window_visible(app);
    // What the single-instance callback and the tray click do.
    crate::tiles::present(app);
    crate::tiles::request_layout();
    let fill = wait_fill(app, Duration::from_secs(3));
    let visible = window_visible(app);
    Step { name: "tray-restore", ok: hidden && visible && fill.ok, detail: format!("hidden={hidden} visible={visible} {}", fill.detail) }
}

#[cfg(windows)]
fn window_visible(app: &AppHandle) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};
    let Some(window) = crate::tiles::main_window(app) else { return false };
    let Ok(hwnd) = window.hwnd() else { return false };
    unsafe { IsWindowVisible(hwnd.0 as _) != 0 && IsIconic(hwnd.0 as _) == 0 }
}

#[cfg(not(windows))]
fn window_visible(app: &AppHandle) -> bool {
    crate::tiles::main_window(app).and_then(|window| window.is_visible().ok()).unwrap_or(false)
}

pub(crate) fn pass(name: &'static str, detail: &str) -> Step {
    Step { name, ok: true, detail: detail.into() }
}

pub(crate) fn fail(name: &'static str, detail: &str) -> Step {
    Step { name, ok: false, detail: detail.into() }
}

fn exercise_messages_empty(app: &AppHandle) -> Vec<Step> {
    let opened = eval_text(
        app,
        r#"var b=document.querySelector('[data-dock="messages"]'); if(!b) return 'missing'; b.click(); return 'messages';"#,
    );
    let start = Instant::now();
    let mut ui = String::new();
    while start.elapsed() < Duration::from_secs(4) {
        ui = eval_text(app, "var p=document.querySelector('[data-messages]'); if(!p) return 'missing'; return 'open empty='+(p.getAttribute('data-messages-empty')||'')+' cols='+document.querySelectorAll('.messages-col').length;");
        if ui.contains("open") && ui.contains("empty=1") {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let parked = wait_parked(app, Duration::from_secs(2));
    shot_point("messages-empty");
    let closed = eval_text(app, "var b=document.querySelector('[data-messages-close]'); if(!b) return 'no-close'; b.click(); return 'closed';");
    std::thread::sleep(Duration::from_millis(250));
    let shown = wait_fill(app, Duration::from_secs(2));
    let ok = opened.contains("messages") && ui.contains("open") && ui.contains("empty=1") && parked.ok && shown.ok;
    vec![Step { name: "messages-empty", ok, detail: format!("click={opened} ui={ui} parked={} close={closed} shown={}", parked.ok, shown.ok) }]
}

fn exercise_overlay(app: &AppHandle, name: &'static str, open_js: &str) -> Step {

    let opened = eval_text(app, open_js);
    let ui = wait_ui(app, "open", Duration::from_secs(2));
    let parked = wait_parked(app, Duration::from_secs(2));
    let covered = ui.contains("open") && parked.ok;
    let _ = eval_text(
        app,
        "var n=document.querySelector('.scrim'); if(n) n.dispatchEvent(new MouseEvent('mousedown',{bubbles:true})); return 'closed';",
    );
    let ui_after = wait_ui(app, "closed", Duration::from_secs(2));
    let shown = wait_fill(app, Duration::from_secs(2));
    let ok = covered && ui_after.contains("closed") && shown.ok;
    Step {
        name,
        ok,
        detail: format!("click={opened} ui={ui} parked=[{}] after={ui_after} shown=[{}]", parked.detail, shown.detail),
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

pub(crate) fn eval_text(app: &AppHandle, js: &str) -> String {
    let (tx, rx) = mpsc::channel();
    let Some(window) = crate::tiles::shell_webview(app) else {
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

fn write_report(ok: bool, steps: &[Step], started: Instant) {
    let body = json!({
        "ok": ok,
        "version": crate::model::brand().version,
        "seconds": started.elapsed().as_secs(),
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


fn exercise_windows(app: &AppHandle, first: &str, second: &str) -> Vec<Step> {
    let mut out = Vec::new();
    match crate::tiles::pop_out(app, first) {
        Ok(()) => {}
        Err(error) => {
            out.push(fail("pop-out", &error));
            return out;
        }
    }
    std::thread::sleep(Duration::from_millis(900));
    let open = crate::tiles::is_float_open(app, first);
    let fill = wait_float_fill(app, first, Duration::from_secs(3));
    shot_point("pop-out");
    out.push(Step { name: "pop-out", ok: open && fill.ok, detail: format!("open={open} {}", fill.detail) });

    if let Some(window) = app.get_webview_window(&crate::tiles::float_label(first)) {
        let _ = window.maximize();
        std::thread::sleep(Duration::from_millis(400));
        let fill = wait_float_fill(app, first, Duration::from_secs(3));
        let maximized = window.is_maximized().unwrap_or(false);
        shot_point("float-maximize");
        out.push(Step { name: "float-maximize", ok: maximized && fill.ok, detail: format!("maximized={maximized} {}", fill.detail) });
        let _ = window.unmaximize();
        std::thread::sleep(Duration::from_millis(400));
    } else {
        out.push(fail("float-maximize", "no float window"));
    }

    match crate::tiles::pop_out(app, second) {
        Ok(()) => {}
        Err(error) => {
            out.push(fail("two-windows", &error));
            return out;
        }
    }
    std::thread::sleep(Duration::from_millis(900));
    let two = crate::tiles::is_float_open(app, first) && crate::tiles::is_float_open(app, second);
    let a = float_fill(app, first);
    let b = float_fill(app, second);
    shot_point("two-windows");
    out.push(Step { name: "two-windows", ok: two && a.ok && b.ok, detail: format!("both={two} first=[{}] second=[{}]", a.detail, b.detail) });

    match crate::tiles::dock(app, first) {
        Ok(()) => {}
        Err(error) => {
            out.push(fail("dock", &error));
            return out;
        }
    }
    std::thread::sleep(Duration::from_millis(900));
    let docked = !crate::tiles::is_float_open(app, first);
    let still = crate::tiles::is_float_open(app, second);
    let _ = crate::tiles::focus(app, first);
    std::thread::sleep(Duration::from_millis(400));
    let fill = wait_fill(app, Duration::from_secs(3));
    shot_point("dock");
    out.push(Step { name: "dock", ok: docked && still && fill.ok, detail: format!("docked={docked} second-still-out={still} {}", fill.detail) });

    let _ = crate::tiles::dock(app, second);
    std::thread::sleep(Duration::from_millis(800));
    out
}

fn wait_float_fill(app: &AppHandle, id: &str, limit: Duration) -> Fill {
    let start = Instant::now();
    loop {
        let fill = float_fill(app, id);
        if fill.ok || start.elapsed() >= limit {
            return Fill { ok: fill.ok, detail: format!("{} after={}ms", fill.detail, start.elapsed().as_millis()) };
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[cfg(windows)]
fn float_fill(app: &AppHandle, id: &str) -> Fill {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClientRect, GetParent, GetWindowRect, IsWindowVisible};
    let Some(window) = app.get_webview_window(&crate::tiles::float_label(id)) else {
        return Fill { ok: false, detail: "no-float".into() };
    };
    let Ok(hwnd) = window.hwnd() else {
        return Fill { ok: false, detail: "no-hwnd".into() };
    };
    let parent = hwnd.0 as HWND;
    struct Bag { parent: HWND, rects: Vec<(bool, RECT)> }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let bag = &mut *(lparam as *mut Bag);
        if GetParent(hwnd) != bag.parent {
            return 1;
        }
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(hwnd, &mut rect);
        let mut a = POINT { x: rect.left, y: rect.top };
        let mut b = POINT { x: rect.right, y: rect.bottom };
        ScreenToClient(bag.parent, &mut a);
        ScreenToClient(bag.parent, &mut b);
        bag.rects.push((IsWindowVisible(hwnd) != 0, RECT { left: a.x, top: a.y, right: b.x, bottom: b.y }));
        1
    }
    let mut client = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(parent, &mut client) };
    let mut bag = Bag { parent, rects: Vec::new() };
    unsafe { EnumChildWindows(parent, Some(each), &mut bag as *mut Bag as LPARAM) };
    let (cw, ch) = (client.right - client.left, client.bottom - client.top);
    let visible: Vec<&RECT> = bag.rects.iter().filter(|(v, r)| *v && r.right > r.left + 2).map(|(_, r)| r).collect();
    let Some(tile) = visible.first() else {
        return Fill { ok: false, detail: format!("tile=none client={cw}x{ch}") };
    };
    let ok = (tile.left - 0).abs() <= 2 && (tile.top - 0).abs() <= 2
        && (tile.right - cw).abs() <= 2 && (tile.bottom - ch).abs() <= 2;
    Fill { ok, detail: format!("tile=({}, {}, {}, {}) client={cw}x{ch}", tile.left, tile.top, tile.right, tile.bottom) }
}

#[cfg(not(windows))]
fn float_fill(app: &AppHandle, id: &str) -> Fill {
    let open = crate::tiles::is_float_open(app, id);
    Fill { ok: open, detail: format!("open={open}") }
}

pub(crate) fn wait_parked_pub(app: &AppHandle, limit: Duration) -> Fill {
    wait_parked(app, limit)
}

fn wait_parked(app: &AppHandle, limit: Duration) -> Fill {
    let start = Instant::now();
    loop {
        let fill = pane_fill(app);
        let parked = fill.detail.contains("tile=none");
        if parked || start.elapsed() >= limit {
            return Fill { ok: parked, detail: format!("{} after={}ms", fill.detail, start.elapsed().as_millis()) };
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// Compare the visible tile's rectangle with the pane the shell draws around it.
#[cfg(windows)]
pub(crate) fn pane_fill(app: &AppHandle) -> Fill {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClientRect, GetParent, GetWindowRect, IsWindowVisible};
    let Some(window) = crate::tiles::main_window(app) else {
        return Fill { ok: false, detail: "no-main".into() };
    };
    let Ok(hwnd) = window.hwnd() else {
        return Fill { ok: false, detail: "no-hwnd".into() };
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let parent = hwnd.0 as HWND;
    struct Bag {
        parent: HWND,
        rects: Vec<(bool, RECT)>,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let bag = &mut *(lparam as *mut Bag);
        if GetParent(hwnd) != bag.parent {
            return 1;
        }
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(hwnd, &mut rect);
        let mut a = POINT { x: rect.left, y: rect.top };
        let mut b = POINT { x: rect.right, y: rect.bottom };
        ScreenToClient(bag.parent, &mut a);
        ScreenToClient(bag.parent, &mut b);
        bag.rects.push((IsWindowVisible(hwnd) != 0, RECT { left: a.x, top: a.y, right: b.x, bottom: b.y }));
        1
    }
    let mut client = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(parent, &mut client) };
    let mut bag = Bag { parent, rects: Vec::new() };
    unsafe { EnumChildWindows(parent, Some(each), &mut bag as *mut Bag as LPARAM) };
    let (cw, ch) = (client.right - client.left, client.bottom - client.top);
    let (pos, size) = crate::tiles::pane_physical(PhysicalSize::new(cw.max(0) as u32, ch.max(0) as u32), scale);
    let want = (pos.x, pos.y, pos.x + size.width as i32, pos.y + size.height as i32);
    // The shell webview fills the client area; every other visible on-screen child is a tile.
    let tiles: Vec<&RECT> = bag
        .rects
        .iter()
        .filter(|(visible, rect)| {
            *visible
                && rect.right > rect.left + 2
                && rect.left > -1000
                && rect.top > -1000
                && !(rect.left == 0 && rect.top == 0 && rect.right == cw && rect.bottom == ch)
        })
        .map(|(_, rect)| rect)
        .collect();
    let all = bag
        .rects
        .iter()
        .map(|(visible, r)| format!("{}{},{}-{},{}", if *visible { "" } else { "h:" }, r.left, r.top, r.right, r.bottom))
        .collect::<Vec<_>>()
        .join(" ");
    let Some(tile) = tiles.first() else {
        return Fill { ok: false, detail: format!("tile=none client={cw}x{ch} scale={scale} want={want:?} kids=[{all}]") };
    };
    let got = (tile.left, tile.top, tile.right, tile.bottom);
    let close = (got.0 - want.0).abs() <= 1 && (got.1 - want.1).abs() <= 1 && (got.2 - want.2).abs() <= 1 && (got.3 - want.3).abs() <= 1;
    Fill {
        ok: close && tiles.len() == 1,
        detail: format!("tile={got:?} want={want:?} client={cw}x{ch} scale={scale} visible_tiles={}", tiles.len()),
    }
}

#[cfg(not(windows))]
pub(crate) fn pane_fill(app: &AppHandle) -> Fill {
    let briefs = crate::session::briefs(app);
    let Some(tile) = briefs.iter().find(|tile| tile.active) else {
        return Fill { ok: false, detail: "tile=none no-active".into() };
    };
    let label = crate::tiles::label(&tile.id);
    let Some(main) = crate::tiles::main_window(app) else {
        return Fill { ok: false, detail: "no-main".into() };
    };
    if let Some(satellite) = app.get_webview_window(&label) {
        let visible = satellite.is_visible().unwrap_or(false);
        let pos = satellite.outer_position().unwrap_or(PhysicalPosition::new(-9000, -9000));
        let size = satellite.inner_size().unwrap_or(PhysicalSize::new(0, 0));
        let origin = main.inner_position().unwrap_or(PhysicalPosition::new(0, 0));
        let inner = main.inner_size().unwrap_or(PhysicalSize::new(0, 0));
        let scale = main.scale_factor().unwrap_or(1.0);
        let (want_pos, want_size) = crate::tiles::pane_physical(inner, scale);
        if !visible || pos.x < -1000 {
            return Fill { ok: false, detail: format!("tile=none satellite vis={visible} @{},{}", pos.x, pos.y) };
        }
        let got = (pos.x - origin.x, pos.y - origin.y, size.width, size.height);
        let want = (want_pos.x, want_pos.y, want_size.width, want_size.height);
        let ok = (got.0 - want.0).abs() <= 2 && (got.1 - want.1).abs() <= 2 && got.2.abs_diff(want.2) <= 2 && got.3.abs_diff(want.3) <= 2;
        return Fill { ok, detail: format!("satellite tile={got:?} want={want:?}") };
    }
    Fill { ok: false, detail: format!("tile=none {label}") }
}


fn exercise_accounts_empty(app: &AppHandle) -> Vec<Step> {
    let opened = eval_text(
        app,
        r#"var b=document.querySelector('[data-dock="accounts"]'); if(!b) return 'missing'; b.click(); return 'accounts';"#,
    );
    let start = Instant::now();
    let mut ui = String::new();
    while start.elapsed() < Duration::from_secs(4) {
        ui = eval_text(
            app,
            r#"var p=document.querySelector('[data-accounts]'); if(!p) return 'missing'; var oauth=document.querySelector('[data-protocol="oauth2"]'); var oidc=document.querySelector('[data-protocol="oidc"]'); var cookie=document.querySelector('[data-protocol="cookie"]'); var saml=document.querySelector('[data-protocol="saml"]'); var webauthn=document.querySelector('[data-protocol="webauthn"]'); return 'open notes='+document.querySelectorAll('[data-protocol]').length+' oauth='+(oauth&&oauth.getAttribute('data-available')||'')+' oidc='+(oidc&&oidc.getAttribute('data-available')||'')+' cookie='+(cookie&&cookie.getAttribute('data-available')||'')+' saml='+(saml&&saml.getAttribute('data-available')||'')+' webauthn='+(webauthn&&webauthn.getAttribute('data-available')||'');"#,
        );
        if ui.contains("open") && ui.contains("oauth=true") {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let parked = wait_parked(app, Duration::from_secs(2));
    shot_point("accounts-empty");
    let closed = eval_text(app, "var b=document.querySelector('[data-accounts-close]'); if(!b) return 'no-close'; b.click(); return 'closed';");
    std::thread::sleep(Duration::from_millis(250));
    let shown = wait_fill(app, Duration::from_secs(2));
    let ok = opened.contains("accounts")
        && ui.contains("open")
        && ui.contains("oauth=true")
        && ui.contains("oidc=true")
        && ui.contains("cookie=true")
        && ui.contains("saml=false")
        && ui.contains("webauthn=false")
        && parked.ok
        && shown.ok;
    vec![Step {
        name: "accounts-empty",
        ok,
        detail: format!("click={opened} ui={ui} parked={} close={closed} shown={}", parked.ok, shown.ok),
    }]
}
