//! Self-test for per-tile routes. Runs two tiny proxies on 127.0.0.1 that answer for
//! the made-up host `chatnest-selftest` themselves, so it needs no internet:
//!   * a closed port  -> the page must fail with a proxy error (the flag is applied),
//!   * HTTP proxy, no login        -> Chromium talks to it directly,
//!   * HTTP proxy with a login     -> through ChatNest's local forwarder (adds Basic auth),
//!   * SOCKS5 with a login         -> through the forwarder (Chromium can't do SOCKS auth),
//! then reads the real exit IP for "system" and "direct" (informational).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use base64::Engine;
use tauri::{AppHandle, Manager};

use crate::model::{ProxyInput, TileProxy};
use crate::selftest::{fail, Step};

const HOST: &str = "chatnest-selftest";
const USER: &str = "st-user";
const PASS: &str = "st-p@ss:word";

#[derive(Default)]
struct Counters {
    served: AtomicUsize,
    rejected: AtomicUsize,
}

pub fn run(app: &AppHandle, id: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let _ = crate::tiles::focus(app, id);

    // 1. Closed port: proves the route really reaches WebView2.
    let closed = TcpListener::bind("127.0.0.1:0").ok().and_then(|l| l.local_addr().ok()).map(|a| a.port()).unwrap_or(9);
    match route(app, id, "http", closed, "", None) {
        Ok(()) => {
            let text = load_text(app, id, &format!("http://{HOST}/closed"), |text| text.contains("ERR_") || text.contains("proxied"), Duration::from_secs(15));
            let error = crate::session::tile_error(id).unwrap_or_default();
            let ok = (text.contains("ERR_PROXY") || error.contains("ERR_PROXY") || error.contains("ERR_TUNNEL") || text.contains("ERR_TUNNEL")) && !text.contains("proxied");
            steps.push(Step { name: "proxy-closed-port", ok, detail: format!("page={} error={error}", short(&text)) });
        }
        Err(error) => steps.push(fail("proxy-closed-port", &error)),
    }

    // 2. HTTP proxy without login (Chromium -> proxy directly).
    let open = Arc::new(Counters::default());
    let port = serve_http(open.clone(), None);
    steps.push(check(app, id, "proxy-http", "http", port, "", None, &open, "proxied-http"));

    // 3. HTTP proxy with login (Chromium -> forwarder -> proxy with Basic auth).
    let authed = Arc::new(Counters::default());
    let port = serve_http(authed.clone(), Some((USER, PASS)));
    steps.push(check(app, id, "proxy-http-auth", "http", port, USER, Some(PASS), &authed, "proxied-http"));

    // 4. SOCKS5 with login (Chromium -> forwarder -> SOCKS5 user/pass).
    let socks = Arc::new(Counters::default());
    let port = serve_socks(socks.clone(), Some((USER, PASS)));
    steps.push(check(app, id, "proxy-socks5-auth", "socks5", port, USER, Some(PASS), &socks, "proxied-socks"));

    // 5. Password must not be in state.json or the log.
    let state = std::env::var("CHATNEST_STATE").ok().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let log = std::fs::read_to_string(crate::diag::data_root().join("logs").join("chatnest.log")).unwrap_or_default();
    let vault = crate::vault::get(id).unwrap_or_default();
    steps.push(Step {
        name: "proxy-secret-storage",
        ok: !state.contains(PASS) && !log.contains(PASS) && vault == PASS,
        detail: format!("in_state={} in_log={} in_vault={}", state.contains(PASS), log.contains(PASS), vault == PASS),
    });

    // 6. Real exit IPs, tile by tile (informational: needs internet).
    let mut ips = Vec::new();
    for mode in ["system", "direct"] {
        let _ = route(app, id, mode, 0, "", None);
        let text = load_text(app, id, "https://api.ipify.org/", looks_like_ip, Duration::from_secs(15));
        ips.push(format!("{mode}={}", if looks_like_ip(&text) { text.trim().to_string() } else { short(&text) }));
    }
    let tests = tauri::async_runtime::block_on(async {
        let mut out = Vec::new();
        for (mode, host, port) in [("system", "", 0u16), ("direct", "", 0), ("http", "127.0.0.1", 7897), ("socks5", "127.0.0.1", 7897)] {
            let result = crate::proxy::test(None, TileProxy { mode: mode.into(), host: host.into(), port, username: String::new(), has_password: false }, None).await;
            out.push(format!("{mode}{}={}", if port > 0 { format!("@{port}") } else { String::new() }, result.ip.unwrap_or_else(|| format!("fail({})", short(&result.error.unwrap_or_default())))));
        }
        out
    });
    let any = ips.iter().any(|item| item.split('=').nth(1).is_some_and(looks_like_ip));
    steps.push(Step { name: "exit-ip", ok: true, detail: format!("tile[{}] check[{}] reachable={any}", ips.join(" "), tests.join(" ")) });

    let _ = route(app, id, "system", 0, "", None);
    if let Some(webview) = app.get_webview(&crate::tiles::label(id)) {
        if let Ok(url) = "https://example.com/".parse() {
            let _ = webview.navigate(url);
        }
    }
    steps
}

#[allow(clippy::too_many_arguments)]
fn check(app: &AppHandle, id: &str, name: &'static str, mode: &str, port: u16, user: &str, pass: Option<&str>, counters: &Counters, marker: &str) -> Step {
    if let Err(error) = route(app, id, mode, port, user, pass) {
        return fail(name, &error);
    }
    let text = load_text(app, id, &format!("http://{HOST}/{name}"), |text| text.contains(marker) || text.contains("ERR_"), Duration::from_secs(15));
    let served = counters.served.load(Ordering::Relaxed);
    let rejected = counters.rejected.load(Ordering::Relaxed);
    Step {
        name,
        ok: text.contains(marker) && served > 0,
        detail: format!("page={} served={served} rejected={rejected}", short(&text)),
    }
}

pub(crate) fn route(app: &AppHandle, id: &str, mode: &str, port: u16, user: &str, pass: Option<&str>) -> Result<(), String> {
    let input = ProxyInput {
        mode: mode.into(),
        host: if port > 0 { "127.0.0.1".into() } else { String::new() },
        port,
        username: user.into(),
        password: Some(pass.unwrap_or_default().to_string()),
    };
    let (route, _) = crate::apply_proxy_input(id, input)?;
    crate::session::set_proxy(app, id, route)?;
    crate::tiles::rebuild(app, id)?;
    let _ = crate::session::clear_error(app, id);
    Ok(())
}

fn load_text(app: &AppHandle, id: &str, url: &str, done: impl Fn(&str) -> bool, limit: Duration) -> String {
    let start = Instant::now();
    let label = crate::tiles::label(id);
    while app.get_webview(&label).is_none() && start.elapsed() < limit {
        std::thread::sleep(Duration::from_millis(100));
    }
    let Some(webview) = app.get_webview(&label) else {
        return "no-webview".into();
    };
    if let Ok(parsed) = url.parse() {
        let _ = webview.navigate(parsed);
    }
    std::thread::sleep(Duration::from_millis(400));
    let mut last = String::new();
    while start.elapsed() < limit {
        let (tx, rx) = mpsc::channel();
        let _ = webview.eval_with_callback(
            "(function(){try{var t=(document.body&&document.body.innerText)||'';var m=t.match(/ERR_[A-Z_]+/);return document.title+'|'+(m?m[0]+' ':'')+t.slice(0,160);}catch(e){return 'err';}})()",
            move |raw| {
                let _ = tx.send(raw);
            },
        );
        if let Ok(raw) = rx.recv_timeout(Duration::from_secs(3)) {
            last = serde_json::from_str::<String>(&raw).unwrap_or(raw);
            let body = last.split_once('|').map(|(_, body)| body).unwrap_or(&last);
            if done(&last) || done(body) {
                return if looks_like_ip(body) { body.trim().to_string() } else { last };
            }
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    last
}

fn looks_like_ip(text: &str) -> bool {
    let trimmed = text.trim();
    !trimmed.is_empty() && trimmed.len() <= 45 && trimmed.parse::<std::net::IpAddr>().is_ok()
}

fn short(text: &str) -> String {
    text.chars().take(120).collect::<String>().replace('\n', " ")
}

fn page(stream: &mut TcpStream, marker: &str) {
    let body = format!("<html><head><title>{marker}</title></head><body>{marker}</body></html>");
    let _ = stream.write_all(
        format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes(),
    );
}

fn read_head(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while buf.len() < 65536 {
        match stream.read(&mut byte) {
            Ok(1) => {
                buf.push(byte[0]);
                if buf.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            _ => break,
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

fn serve_http(counters: Arc<Counters>, login: Option<(&'static str, &'static str)>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(400) {
            let Ok(mut stream) = stream else { continue };
            let counters = counters.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let head = read_head(&mut stream);
                let first = head.lines().next().unwrap_or_default().to_string();
                if let Some((user, pass)) = login {
                    let want = format!("basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{user}:{pass}"))).to_ascii_lowercase();
                    let ok = head.lines().any(|line| line.to_ascii_lowercase().starts_with("proxy-authorization:") && line.to_ascii_lowercase().contains(&want));
                    if !ok {
                        counters.rejected.fetch_add(1, Ordering::Relaxed);
                        let _ = stream.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"st\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        return;
                    }
                }
                if first.starts_with("GET ") && first.contains(HOST) {
                    counters.served.fetch_add(1, Ordering::Relaxed);
                    page(&mut stream, "proxied-http");
                } else {
                    let _ = stream.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                }
            });
        }
    });
    port
}

fn serve_socks(counters: Arc<Counters>, login: Option<(&'static str, &'static str)>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(400) {
            let Ok(mut stream) = stream else { continue };
            let counters = counters.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let mut head = [0u8; 2];
                if stream.read_exact(&mut head).is_err() || head[0] != 5 {
                    return;
                }
                let mut methods = vec![0u8; head[1] as usize];
                let _ = stream.read_exact(&mut methods);
                if let Some((user, pass)) = login {
                    if !methods.contains(&2) {
                        counters.rejected.fetch_add(1, Ordering::Relaxed);
                        let _ = stream.write_all(&[5, 0xff]);
                        return;
                    }
                    let _ = stream.write_all(&[5, 2]);
                    let mut version = [0u8; 2];
                    let _ = stream.read_exact(&mut version);
                    let mut name = vec![0u8; version[1] as usize];
                    let _ = stream.read_exact(&mut name);
                    let mut len = [0u8; 1];
                    let _ = stream.read_exact(&mut len);
                    let mut secret = vec![0u8; len[0] as usize];
                    let _ = stream.read_exact(&mut secret);
                    if name != user.as_bytes() || secret != pass.as_bytes() {
                        counters.rejected.fetch_add(1, Ordering::Relaxed);
                        let _ = stream.write_all(&[1, 1]);
                        return;
                    }
                    let _ = stream.write_all(&[1, 0]);
                } else {
                    let _ = stream.write_all(&[5, 0]);
                }
                let mut request = [0u8; 4];
                if stream.read_exact(&mut request).is_err() {
                    return;
                }
                let host = match request[3] {
                    3 => {
                        let mut len = [0u8; 1];
                        let _ = stream.read_exact(&mut len);
                        let mut name = vec![0u8; len[0] as usize];
                        let _ = stream.read_exact(&mut name);
                        String::from_utf8_lossy(&name).to_string()
                    }
                    1 => {
                        let mut ip = [0u8; 4];
                        let _ = stream.read_exact(&mut ip);
                        format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
                    }
                    _ => return,
                };
                let mut port = [0u8; 2];
                let _ = stream.read_exact(&mut port);
                let port = u16::from_be_bytes(port);
                if host != HOST || port != 80 {
                    let _ = stream.write_all(&[5, 2, 0, 1, 0, 0, 0, 0, 0, 0]);
                    return;
                }
                let _ = stream.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 80]);
                let _ = read_head(&mut stream);
                counters.served.fetch_add(1, Ordering::Relaxed);
                page(&mut stream, "proxied-socks");
            });
        }
    });
    port
}
