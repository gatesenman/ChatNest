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

/// Serve `/wide` and `/tall`; returns the port.
pub fn serve() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 2048];
            let n = stream.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]);
            let path = head.split_whitespace().nth(1).unwrap_or("/");
            let body = if path.starts_with("/tall") { TALL } else { WIDE };
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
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
    if let (Some(webview), Ok(parsed)) = (app.get_webview(&crate::tiles::label(id)), url.parse()) {
        let _ = webview.navigate(parsed);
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
pub fn run(app: &AppHandle, id: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let port = match serve() {
        Ok(port) => port,
        Err(error) => return vec![fail("fit-wide", &error)],
    };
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
    out
}
