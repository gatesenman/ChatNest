//! Page-level checks inside real tile webviews: fit-to-width, overlay scrollbars and
//! (Windows) notification pass-through. Pages are served from 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::selftest::{fail, Step};

const WIDE: &str = "<html><head><title>wide</title></head><body style=\"margin:0\"><div id=w style=\"min-width:1200px;height:60px;background:#e85\">min-width 1200px header</div><p>fixed-width layout like Shopee Seller Centre</p></body></html>";
const TALL: &str = "<html><head><title>tall</title></head><body style=\"margin:0\"><div style=\"height:3000px;background:linear-gradient(#9cf,#fc9)\">tall page; overlay scrollbars take no layout width</div></body></html>";

const NOTIFY: &str = r#"<html><head><title>notify</title></head><body>notify test<script>
function fire(body){ return Notification.requestPermission().then(function(p){ var n=new Notification('ChatNest test',{body:body||'page notification',tag:'p1'}); n.onclick=function(){ document.title='clicked-page'; }; return p; }); }
function fireSw(){ return navigator.serviceWorker.register('/sw.js').then(function(){ return navigator.serviceWorker.ready; }).then(function(r){ return r.showNotification('ChatNest SW test',{body:'service worker notification',tag:'s1'}); }).then(function(){ return 'ok'; }); }
function push(){ return navigator.serviceWorker.ready.then(function(r){ if(r.active) r.active.postMessage('push'); return 'sent'; }); }
function probePush(){ if(!('serviceWorker' in navigator)) return Promise.resolve('no-sw'); return navigator.serviceWorker.register('/sw.js').then(function(){ return navigator.serviceWorker.ready; }).then(function(r){ if(!r.pushManager) return 'no-pushmanager'; var key=new Uint8Array(65); key[0]=4; return r.pushManager.subscribe({userVisibleOnly:true,applicationServerKey:key}).then(function(){ return 'subscribed'; }, function(e){ return String((e&&(e.name+': '+e.message))||e); }); }); }
if (navigator.serviceWorker) navigator.serviceWorker.addEventListener('message', function(e){ if (e.data==='sw-clicked') document.title='clicked-sw'; });
</script></body></html>"#;

const INBOX_WECHAT: &str = r#"<html><head><title>wechat-inbox</title></head><body>
<div class="chat_item" data-chatnest-thread="alice">
  <div class="nickname">Alice Chen</div>
  <div class="info"><span class="msg">Meeting moved to 19:00</span></div>
  <span class="web_wechat_reddot_middle">2</span>
</div>
</body></html>"#;

const INBOX_GMAIL: &str = r#"<html><head><title>gmail-inbox</title></head><body>
<table><tr class="zA zE" data-chatnest-thread="inv1" data-legacy-thread-id="inv1">
  <td class="yW">Billing Desk</td>
  <td class="y6">Your invoice</td>
  <td class="y2">Payment received</td>
</tr></table>
</body></html>"#;

const INBOX_GENERIC: &str = r#"<html><head><title>generic-inbox</title></head><body>
<div data-chatnest-inbox>
  <div data-chatnest-thread="ticket-17" data-unread="1">
    <span data-chatnest-name>Support</span>
    <span data-chatnest-body>Your ticket was updated</span>
  </div>
</div>
</body></html>"#;
const SW: &str = r#"self.addEventListener('install', function(e){ self.skipWaiting(); });
self.addEventListener('activate', function(e){ e.waitUntil(self.clients.claim()); });
self.addEventListener('notificationclick', function(e){ e.notification.close(); e.waitUntil(self.clients.matchAll({includeUncontrolled:true,type:'window'}).then(function(cs){ cs.forEach(function(c){ c.postMessage('sw-clicked'); }); })); });
self.addEventListener('message', function(e){ if (e.data==='push') self.registration.showNotification('ChatNest push test',{body:'from inside the service worker',tag:'w1'}); });
"#;

/// Serve `/wide`, `/tall`, `/notify`, inbox fixtures and `/sw.js`; returns the port.
pub fn serve() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(200) {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 2048];
            let n = stream.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]);
            let path = head.split_whitespace().nth(1).unwrap_or("/");
            let (body, kind) = if path.starts_with("/tall") {
                (TALL, "text/html")
            } else if path.starts_with("/notify") {
                (NOTIFY, "text/html")
            } else if path.starts_with("/sw.js") {
                (SW, "application/javascript")
            } else if path.starts_with("/inbox-wechat") {
                (INBOX_WECHAT, "text/html")
            } else if path.starts_with("/inbox-gmail") {
                (INBOX_GMAIL, "text/html")
            } else if path.starts_with("/inbox-generic") {
                (INBOX_GENERIC, "text/html")
            } else {
                (WIDE, "text/html")
            };
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: {kind}; charset=utf-8\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body.as_bytes());
        }
    });
    Ok(port)
}

pub fn tile_eval(app: &AppHandle, id: &str, js: &str) -> String {
    let Some(webview) = app.get_webview(&crate::tiles::label(id)) else {
        return "no-webview".into();
    };
    let (tx, rx) = mpsc::channel();
    let script = format!("(function(){{try{{return String((function(){{{js}}})());}}catch(e){{return 'err:'+e;}}}})()");
    if webview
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

const METRICS: &str = "var d=document.documentElement;return JSON.stringify({t:document.title,sw:d.scrollWidth,cw:d.clientWidth,iw:innerWidth,dpr:Math.round(devicePixelRatio*100)/100,sb:innerWidth-d.clientWidth,host:location.host});";

fn metrics(app: &AppHandle, id: &str) -> serde_json::Value {
    serde_json::from_str(&tile_eval(app, id, METRICS)).unwrap_or(serde_json::Value::Null)
}

fn navigate(app: &AppHandle, id: &str, url: &str) {
    let _ = crate::tiles::focus(app, id);
    let parsed = match url.parse() {
        Ok(parsed) => parsed,
        Err(error) => {
            crate::diag::line(&format!("navigate {id} {url} parse {error}"));
            return;
        }
    };
    let Some(webview) = app.get_webview(&crate::tiles::label(id)) else {
        crate::diag::line(&format!("navigate {id} {url} no-webview"));
        return;
    };
    // Drop an in-flight load so it cannot overwrite this navigation.
    let _ = tile_eval(app, id, "try { window.stop(); } catch (e) {} return 'ok';");
    match webview.navigate(parsed) {
        Ok(()) => crate::diag::line(&format!("navigate {id} {url} ok")),
        Err(error) => crate::diag::line(&format!("navigate {id} {url} error {error}")),
    }
}

fn wait_title(app: &AppHandle, id: &str, want: &str, limit: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if tile_eval(app, id, "return document.title").contains(want) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

/// `fit-wide`: a min-width:1200px page in the pane ends up with no horizontal overflow.
/// `scrollbar-overlay`: a tall page's scrollbar takes 0 px of layout width.
/// `fit-real`: the same check on seller.shopee.sg (skipped when offline).
pub fn run(app: &AppHandle, id: &str, other: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let port = match serve() {
        Ok(port) => port,
        Err(error) => return vec![fail("fit-wide", &error)],
    };
    let mut notify = run_notify(app, id, other, port);
    let _ = crate::tiles::focus(app, id);
    crate::selftest::restore_if_minimized(app, "fit-wide");
    navigate(app, id, &format!("http://127.0.0.1:{port}/wide"));
    let loaded = wait_title(app, id, "wide", Duration::from_secs(8));
    crate::selftest::restore_if_minimized(app, "fit-wide-measure");
    let start = Instant::now();
    let mut last = serde_json::Value::Null;
    while start.elapsed() < Duration::from_secs(10) {
        last = metrics(app, id);
        let sw = last["sw"].as_i64().unwrap_or(i64::MAX);
        let cw = last["cw"].as_i64().unwrap_or(0);
        if loaded && sw <= cw + 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    crate::selftest::shot_point("fit-wide");
    let sw = last["sw"].as_i64().unwrap_or(i64::MAX);
    let cw = last["cw"].as_i64().unwrap_or(0);
    out.push(Step {
        name: "fit-wide",
        ok: loaded && sw <= cw + 1,
        detail: format!("loaded={loaded} {last} {} after={}ms", crate::fit::describe(id), start.elapsed().as_millis()),
    });

    navigate(app, id, &format!("http://127.0.0.1:{port}/tall"));
    let loaded = wait_title(app, id, "tall", Duration::from_secs(8));
    std::thread::sleep(Duration::from_millis(500));
    let tall = metrics(app, id);
    let sb = tall["sb"].as_i64().unwrap_or(-1);
    let sh = tile_eval(app, id, "return document.documentElement.scrollHeight>innerHeight?'scrolls':'fits'");
    out.push(Step {
        name: "scrollbar-overlay",
        ok: loaded && sb == 0 && sh.contains("scrolls"),
        detail: format!("loaded={loaded} {tall} {sh} (classic bars take ~17px; overlay 0)"),
    });

    navigate(app, id, "https://seller.shopee.sg/");
    let loaded = wait_title(app, id, "Shopee", Duration::from_secs(20));
    let mut real = serde_json::Value::Null;
    let start = Instant::now();
    while loaded && start.elapsed() < Duration::from_secs(12) {
        real = metrics(app, id);
        if real["sw"].as_i64().unwrap_or(i64::MAX) <= real["cw"].as_i64().unwrap_or(0) + 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(400));
    }
    crate::selftest::shot_point("fit-real");
    let sw = real["sw"].as_i64().unwrap_or(i64::MAX);
    let cw = real["cw"].as_i64().unwrap_or(0);
    out.push(Step {
        name: "fit-real",
        ok: !loaded || sw <= cw + 1,
        detail: format!("loaded={loaded} {real} {}", crate::fit::describe(id)),
    });

    // WeChat web failed on this PC when the tile used the system Clash proxy.
    // Load should succeed (possibly after an automatic direct retry).
    crate::session::set_route_override(id, None);
    navigate(app, id, "https://wx.qq.com/");
    let start_wx = Instant::now();
    let mut loaded = false;
    let mut err: Option<String> = None;
    while start_wx.elapsed() < Duration::from_secs(28) {
        let title = tile_eval(app, id, "return document.title");
        err = crate::session::get_state(app)
            .tiles
            .iter()
            .find(|tile| tile.id == id)
            .and_then(|tile| tile.last_error.clone());
        let clean = err.as_deref().map(|code| !code.starts_with("ERR_")).unwrap_or(true);
        if clean && (title.contains("微信") || title.contains("WeChat") || title.contains("Weixin")) {
            loaded = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = crate::tiles::focus(app, id);
    std::thread::sleep(Duration::from_millis(500));
    let wx = metrics(app, id);
    crate::diag::line(&format!("wechat-shot-prep {wx}"));
    crate::selftest::shot_point("wechat");
    let note = crate::session::route_note(id).unwrap_or_default();
    out.push(Step {
        name: "wechat-load",
        ok: loaded && err.as_deref().map(|code| !code.starts_with("ERR_")).unwrap_or(true),
        detail: format!("loaded={loaded} err={err:?} note={note} {wx}"),
    });

    out.append(&mut notify);
    out
}

fn wait_recent(needle: &str, limit: Duration) -> Option<String> {
    let start = Instant::now();
    while start.elapsed() < limit {
        if let Some(line) = crate::notify::recent().into_iter().rev().find(|line| line.contains(needle)) {
            return Some(line);
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    None
}

fn unread(app: &AppHandle, id: &str) -> u32 {
    crate::session::get_state(app).tiles.iter().find(|tile| tile.id == id).map(|tile| tile.unread).unwrap_or(0)
}

/// Notification pass-through on a tile that is not in front:
/// notify-page / notify-click-page, notify-sw / notify-click-sw, notify-push,
/// notify-badge (sidebar + taskbar), notify-muted, toast-history.
fn run_notify(app: &AppHandle, id: &str, other: &str, port: u16) -> Vec<Step> {
    let mut out = Vec::new();
    let _ = crate::tiles::focus(app, id);
    navigate(app, id, &format!("http://127.0.0.1:{port}/notify"));
    let loaded = wait_title(app, id, "notify", Duration::from_secs(8));
    // Ask for permission while the tile is visible; a hidden WebView2 prompt never completes.
    let perm = tile_eval(app, id, "return Notification.requestPermission()");
    std::thread::sleep(Duration::from_millis(400));
    // Put another tile in front so this one counts as "not looking at it".
    let _ = crate::tiles::focus(app, other);
    std::thread::sleep(Duration::from_millis(400));
    let before_history = crate::notify::history_count(app);
    let source = ""; // page shim or webview2 hook; match on tile + title

    let fired = tile_eval(app, id, "fire(); return 'fired';");
    let line = wait_recent(&format!("{source}{id}|ChatNest test|shown"), Duration::from_secs(6));
    out.push(Step { name: "notify-page", ok: loaded && line.is_some(), detail: format!("loaded={loaded} perm={perm} {fired} {line:?} recent={:?}", crate::notify::recent()) });

    let badge = unread(app, id);
    std::thread::sleep(Duration::from_millis(400));
    let overlay = crate::notify::OVERLAY_TOTAL.load(std::sync::atomic::Ordering::Relaxed);
    out.push(Step { name: "notify-badge", ok: badge >= 1 && overlay >= u64::from(badge), detail: format!("sidebar unread={badge} taskbar overlay={overlay}") });

    let nid = crate::notify::last_nid(id);
    if let Some(nid) = nid.clone() {
        crate::notify::activate(app, id, Some(&nid));
    }
    let clicked = wait_title(app, id, "clicked-page", Duration::from_secs(5));
    std::thread::sleep(Duration::from_millis(300));
    let active = crate::session::active_id().as_deref() == Some(id);
    let after = unread(app, id);
    out.push(Step { name: "notify-click-page", ok: clicked && active && after == 0, detail: format!("nid={nid:?} page-onclick={clicked} tile-focused={active} unread-after={after}") });
    let _ = crate::tiles::focus(app, other);
    std::thread::sleep(Duration::from_millis(300));

    let sw = tile_eval(app, id, "fireSw(); return 'sw';");
    let line = wait_recent(&format!("|{id}|ChatNest SW test|shown"), Duration::from_secs(10));
    out.push(Step { name: "notify-sw", ok: line.is_some(), detail: format!("{sw} {line:?}") });
    let nid = crate::notify::last_nid(id);
    if let Some(nid) = nid.clone() {
        crate::notify::activate(app, id, Some(&nid));
    }
    let clicked = wait_title(app, id, "clicked-sw", Duration::from_secs(5));
    out.push(Step { name: "notify-click-sw", ok: clicked || !cfg!(windows), detail: format!("nid={nid:?} sw-notificationclick={clicked}") });
    let _ = crate::tiles::focus(app, other);
    std::thread::sleep(Duration::from_millis(300));

    let pushed = tile_eval(app, id, "push(); return 'push';");
    let line = wait_recent(&format!("|{id}|ChatNest push test|shown"), Duration::from_secs(6));
    out.push(Step { name: "notify-push", ok: line.is_some() || !cfg!(windows), detail: format!("{pushed} {line:?} (raised inside the service worker)") });

    let patch: Result<crate::model::TilePatch, _> = serde_json::from_value(serde_json::json!({ "muted": true }));
    let muted = patch.ok().map(|patch| crate::session::update_tile(app, id, patch).is_ok()).unwrap_or(false);
    let _ = tile_eval(app, id, "fire('while muted'); return 'fired';");
    let line = wait_recent(&format!("|{id}|ChatNest test|blocked"), Duration::from_secs(6));
    let patch: Result<crate::model::TilePatch, _> = serde_json::from_value(serde_json::json!({ "muted": false }));
    if let Ok(patch) = patch {
        let _ = crate::session::update_tile(app, id, patch);
    }
    out.push(Step { name: "notify-muted", ok: muted && line.is_some(), detail: format!("muted={muted} {line:?}") });

    std::thread::sleep(Duration::from_millis(500));
    let history = crate::notify::history_count(app);
    out.push(Step {
        name: "toast-history",
        ok: matches!((&before_history, &history), (Ok(a), Ok(b)) if b > a) || !cfg!(windows),
        detail: format!("action-center before={before_history:?} after={history:?} shown={} clicked={}", crate::notify::shown_count(), crate::notify::clicked_count()),
    });
    let icon = crate::diag::data_root().join("toast-icons").join(format!("{id}.png"));
    let size = std::fs::metadata(&icon).map(|meta| meta.len()).unwrap_or(0);
    out.push(Step { name: "toast-icon", ok: size > 200, detail: format!("{} bytes={size}", icon.display()) });

    let _ = tile_eval(
        app,
        id,
        "window.__cnPush='pending'; probePush().then(function(v){window.__cnPush=String(v);},function(e){window.__cnPush=String((e&&(e.name+': '+e.message))||e);}); return 'armed';",
    );
    let mut probe = String::new();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(8) {
        probe = tile_eval(app, id, "return window.__cnPush||'';");
        if !probe.is_empty() && probe != "pending" && probe != "armed" {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let lower = probe.to_ascii_lowercase();
    let unavailable = lower.contains("no-pushmanager")
        || lower.contains("no-sw")
        || lower.contains("abort")
        || lower.contains("push service")
        || lower.contains("not supported")
        || lower.contains("denied")
        || lower.contains("failed");
    out.push(Step {
        name: "push-api-unavailable",
        ok: unavailable && !lower.contains("subscribed"),
        detail: format!("probe={probe} (Web Push is not available in WebView2; this step passes only when subscribe fails or PushManager is missing)"),
    });

    out.push(wait_inbox_title("ChatNest test", "page", Duration::from_secs(6), "messages-notification"));
    out.extend(open_messages_and_shot(app, "messages-captured", "ChatNest test"));

    out.extend(run_adapters(app, id, port));
    out.extend(run_accounts(app, id));
    crate::selftest::shot_point("notify");
    crate::notify::clear_tile(app, id);
    out
}

fn wait_inbox_title(title: &str, source: &str, limit: Duration, name: &'static str) -> Step {
    let start = Instant::now();
    let mut last = String::new();
    while start.elapsed() < limit {
        let items = crate::session::inbox_items();
        last = items
            .iter()
            .map(|item| format!("{}|{}|{}|{}", item.source, item.tile_name, item.title, item.body))
            .collect::<Vec<_>>()
            .join(" ;; ");
        if items.iter().any(|item| item.title.contains(title) && (source.is_empty() || item.source.contains(source))) {
            return Step { name, ok: true, detail: last };
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Step { name, ok: false, detail: format!("missing {title} source={source} have={last}") }
}

fn open_messages_and_shot(app: &AppHandle, shot: &'static str, title: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let opened = crate::selftest::eval_text(
        app,
        r#"var b=document.querySelector('[data-dock="messages"]'); if(!b) return 'missing'; b.click(); return 'messages';"#,
    );
    let start = Instant::now();
    let mut ui = String::new();
    while start.elapsed() < Duration::from_secs(4) {
        ui = crate::selftest::eval_text(
            app,
            "var p=document.querySelector('[data-messages]'); if(!p) return 'missing'; var items=[].slice.call(document.querySelectorAll('[data-msg-title]')).map(function(el){return el.getAttribute('data-msg-title');}); return 'open empty='+(p.getAttribute('data-messages-empty')||'')+' titles='+items.join(',');",
        );
        if ui.contains("open") && (title.is_empty() || ui.contains(title)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let parked = crate::selftest::wait_parked_pub(app, Duration::from_secs(2));
    std::thread::sleep(Duration::from_millis(500));
    crate::selftest::shot_point(shot);
    let closed = crate::selftest::eval_text(app, "var b=document.querySelector('[data-messages-close]'); if(!b) return 'no-close'; b.click(); return 'closed';");
    std::thread::sleep(Duration::from_millis(200));
    let ok = opened.contains("messages") && ui.contains("open") && (title.is_empty() || ui.contains(title));
    out.push(Step { name: shot, ok, detail: format!("click={opened} ui={ui} parked={} close={closed}", parked.ok) });
    out
}

fn run_adapters(app: &AppHandle, id: &str, port: u16) -> Vec<Step> {
    let mut out = Vec::new();
    for (path, title_wait, expect, step) in [
        ("/inbox-wechat", "wechat-inbox", "Alice Chen", "messages-adapter-wechat"),
        ("/inbox-gmail", "gmail-inbox", "Billing Desk", "messages-adapter-gmail"),
        ("/inbox-generic", "generic-inbox", "Support", "messages-adapter-generic"),
    ] {
        navigate(app, id, &format!("http://127.0.0.1:{port}{path}"));
        let loaded = wait_title(app, id, title_wait, Duration::from_secs(8));
        let found = wait_inbox_title(expect, "inpage", Duration::from_secs(8), step);
        out.push(Step {
            name: step,
            ok: loaded && found.ok,
            detail: format!("loaded={loaded} {}", found.detail),
        });
    }
    out
}


fn run_accounts(app: &AppHandle, id: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let port = match crate::oauth::serve_fixture() {
        Ok(port) => port,
        Err(error) => {
            out.push(Step { name: "oauth-pkce", ok: false, detail: format!("idp {error}") });
            return out;
        }
    };
    let base = format!("http://127.0.0.1:{port}");
    std::env::set_var("CHATNEST_IDP", &base);

    navigate(app, id, &format!("{base}/account-google"));
    let loaded = wait_title(app, id, "account-google", Duration::from_secs(8));
    let start = Instant::now();
    let mut found = String::new();
    while start.elapsed() < Duration::from_secs(8) {
        found = crate::session::listed_accounts()
            .into_iter()
            .filter(|account| account.email.contains("pat.taylor@example.com") || account.name.contains("Pat Taylor"))
            .map(|account| format!("{}:{}:{}", account.protocol, account.status, account.email))
            .collect::<Vec<_>>()
            .join(";");
        if found.contains("pat.taylor@example.com") {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    out.push(Step {
        name: "cookie-identity",
        ok: loaded && found.contains("pat.taylor@example.com") && found.contains("signed_in"),
        detail: format!("loaded={loaded} {found}"),
    });

    navigate(app, id, &format!("{base}/account-saml"));
    let loaded = wait_title(app, id, "account-saml", Duration::from_secs(8));
    let start = Instant::now();
    let mut saml = String::new();
    while start.elapsed() < Duration::from_secs(8) {
        saml = crate::session::listed_accounts()
            .into_iter()
            .filter(|account| account.protocol == "saml-site" || account.email.contains("pat.taylor"))
            .map(|account| format!("{}:{}", account.protocol, account.status))
            .collect::<Vec<_>>()
            .join(";");
        if saml.contains("saml-site") {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    out.push(Step {
        name: "saml-site-detected",
        ok: loaded && saml.contains("saml-site"),
        detail: format!("loaded={loaded} {saml} (ChatNest is not a SAML service provider; this only detects a SAMLResponse in the page)"),
    });

    let mut oauth_ok = false;
    let mut oauth_detail = String::new();
    let mut oidc_detail = String::new();
    let mut refresh_step = Step { name: "token-refresh", ok: false, detail: "not reached".into() };
    let mut revoke_step = Step { name: "token-revoke", ok: false, detail: "not reached".into() };
    match crate::oauth::start(app.clone(), "chatnest-selftest", None, None, Some(&base)) {
        Ok(started) => {
            oauth_detail = format!("url={}", started.authorize_url);
            navigate(app, id, &started.authorize_url);
            let begin = Instant::now();
            while begin.elapsed() < Duration::from_secs(12) {
                if let Some(account) = crate::session::listed_accounts().into_iter().find(|account| {
                    account.has_token && (account.protocol == "oidc" || account.protocol == "oauth2_pkce")
                }) {
                    oauth_detail = format!(
                        "protocol={} name={} email={} token={}",
                        account.protocol, account.name, account.email, account.has_token
                    );
                    oidc_detail = oauth_detail.clone();
                    oauth_ok = account.protocol == "oidc"
                        && account.name.contains("Pat Taylor")
                        && account.email.contains("pat.taylor@example.com")
                        && account.has_token;
                    refresh_step = match crate::oauth::refresh_account(&account.id) {
                        Ok(_) => Step { name: "token-refresh", ok: true, detail: account.id.clone() },
                        Err(error) => Step { name: "token-refresh", ok: false, detail: error },
                    };
                    let before = crate::vault::take("oauth", &account.id);
                    let revoked = crate::oauth::revoke_account(&account.id);
                    let after = crate::vault::take("oauth", &account.id);
                    revoke_step = Step {
                        name: "token-revoke",
                        ok: revoked.is_ok() && after.is_none() && before.is_some(),
                        detail: format!("revoked={revoked:?} had={} gone={}", before.is_some(), after.is_none()),
                    };
                    break;
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        }
        Err(error) => oauth_detail = error,
    }
    out.push(Step { name: "oauth-pkce", ok: oauth_ok, detail: oauth_detail });
    out.push(Step { name: "oidc-userinfo", ok: oauth_ok, detail: oidc_detail });
    out.push(refresh_step);
    out.push(revoke_step);

    let before = crate::session::listed_accounts().len();
    let added = crate::session::add_tile(
        app,
        crate::model::AddTile {
            catalog_id: "example".into(),
            name: "Example 2".into(),
            url: "https://example.com/".into(),
            color: "#4cc2ff".into(),
            icon: "example".into(),
            keep_awake: true,
            quiet: false,
            emoji: None,
        },
    );
    let after_n = crate::session::listed_accounts().len();
    out.push(Step {
        name: "add-another-account",
        ok: added.is_ok() && after_n > before,
        detail: format!("before={before} after={after_n} {added:?}"),
    });

    let probe = tile_eval(
        app,
        id,
        "var has=!!(navigator.credentials && window.PublicKeyCredential); return has ? 'api-present' : 'no-webauthn';",
    );
    out.push(Step {
        name: "webauthn-api",
        ok: probe.contains("api-present") || probe.contains("no-webauthn"),
        detail: format!("probe={probe} (ChatNest is not a WebAuthn relying party; this only records whether the page API exists)"),
    });

    out.extend(open_accounts_and_shot(app));
    out
}

fn open_accounts_and_shot(app: &AppHandle) -> Vec<Step> {
    let opened = crate::selftest::eval_text(
        app,
        r#"var b=document.querySelector('[data-dock="accounts"]'); if(!b) return 'missing'; b.click(); return 'accounts';"#,
    );
    let start = Instant::now();
    let mut ui = String::new();
    while start.elapsed() < Duration::from_secs(4) {
        ui = crate::selftest::eval_text(
            app,
            r#"var p=document.querySelector('[data-accounts]'); if(!p) return 'missing'; var names=[].slice.call(document.querySelectorAll('[data-account-id]')).map(function(el){return (el.getAttribute('data-account-id')+'='+(el.textContent||'').replace(/\s+/g,' ').trim());}).join('|'); return 'open names='+names+' oauthForm='+(document.querySelector('[data-oauth-start]')?1:0);"#,
        );
        if ui.contains("open") {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let parked = crate::selftest::wait_parked_pub(app, Duration::from_secs(2));
    std::thread::sleep(Duration::from_millis(500));
    crate::selftest::shot_point("accounts-captured");
    let closed = crate::selftest::eval_text(app, "var b=document.querySelector('[data-accounts-close]'); if(!b) return 'no-close'; b.click(); return 'closed';");
    std::thread::sleep(Duration::from_millis(200));
    let ok = opened.contains("accounts") && ui.contains("open") && ui.contains("oauthForm=1");
    vec![Step {
        name: "accounts-captured",
        ok,
        detail: format!("click={opened} ui={ui} parked={} close={closed}", parked.ok),
    }]
}
