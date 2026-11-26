//! Per-tile network routes.
//!
//! * `system`  – WebView2 default: the Windows system proxy (e.g. Clash on 127.0.0.1:7897).
//! * `direct`  – `--no-proxy-server`.
//! * `http` / `https` / `socks5` without a username – passed straight to Chromium
//!   with `--proxy-server=scheme://host:port`.
//! * any of those *with* a username – Chromium cannot answer SOCKS5 auth and asks the
//!   user for HTTP proxy auth, so the tile talks to a tiny local forwarder on
//!   127.0.0.1 that adds the credentials and chains to the real proxy.
//!
//! Each tile already has its own WebView2 user-data folder, so each one gets its own
//! CoreWebView2Environment and its own browser arguments.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::model::{ProxyTest, TileProxy};

/// Edge defaults wry would use if we did not override the argument string.
pub const BASE_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upstream {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

impl Upstream {
    pub fn from_tile(id: &str, proxy: &TileProxy) -> Option<Self> {
        if !proxy.is_custom() || proxy.host.trim().is_empty() || proxy.port == 0 {
            return None;
        }
        let password = if proxy.has_password { crate::vault::get(id).unwrap_or_default() } else { String::new() };
        Some(Self {
            scheme: proxy.mode.clone(),
            host: proxy.host.trim().to_string(),
            port: proxy.port,
            username: proxy.username.trim().to_string(),
            password,
        })
    }
    fn needs_forwarder(&self) -> bool {
        !self.username.is_empty() || !self.password.is_empty()
    }
    fn host_port(&self) -> String {
        if self.host.contains(':') && !self.host.starts_with('[') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

/// Chromium arguments for a tile. Popups that share the tile's profile must use the
/// same string or WebView2 refuses to create them.
pub fn browser_args(id: &str, proxy: &TileProxy) -> Result<String, String> {
    let mut args = String::from(BASE_ARGS);
    let override_mode = crate::session::route_override(id);
    let mode = override_mode.as_deref().unwrap_or(proxy.mode.as_str());
    match mode {
        "direct" => args.push_str(" --no-proxy-server"),
        "http" | "https" | "socks5" => {
            let upstream = Upstream::from_tile(id, proxy).ok_or_else(|| "The proxy needs a host and a port.".to_string())?;
            let server = if upstream.needs_forwarder() {
                let port = forwarder(id, upstream)?;
                format!("http://127.0.0.1:{port}")
            } else {
                format!("{}://{}", upstream.scheme, upstream.host_port())
            };
            args.push_str(&format!(" --proxy-server={server}"));
            // Keep the tile's real address from leaking around the proxy over WebRTC.
            args.push_str(" --force-webrtc-ip-handling-policy=disable_non_proxied_udp");
        }
        _ => {}
    }
    Ok(args)
}

/// Text safe for the log: never includes the password.
pub fn describe(proxy: &TileProxy) -> String {
    match proxy.mode.as_str() {
        "http" | "https" | "socks5" => format!(
            "{}://{}{}:{}",
            proxy.mode,
            if proxy.username.is_empty() { String::new() } else { format!("{}:***@", proxy.username) },
            proxy.host,
            proxy.port
        ),
        other => other.to_string(),
    }
}

struct Forwarder {
    upstream: Upstream,
    port: u16,
    task: tauri::async_runtime::JoinHandle<()>,
}

fn forwarders() -> &'static Mutex<HashMap<String, Forwarder>> {
    static MAP: OnceLock<Mutex<HashMap<String, Forwarder>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Start (or reuse) the local auth-adding forwarder for one tile.
pub fn forwarder(id: &str, upstream: Upstream) -> Result<u16, String> {
    let mut map = forwarders().lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(existing) = map.get(id) {
        if existing.upstream == upstream {
            return Ok(existing.port);
        }
    }
    if let Some(old) = map.remove(id) {
        old.task.abort();
    }
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    std_listener.set_nonblocking(true).map_err(|error| error.to_string())?;
    let port = std_listener.local_addr().map_err(|error| error.to_string())?.port();
    let shared = Arc::new(upstream.clone());
    let task = tauri::async_runtime::spawn(async move {
        let Ok(listener) = TcpListener::from_std(std_listener) else { return };
        loop {
            let Ok((client, _)) = listener.accept().await else { continue };
            let upstream = shared.clone();
            tokio::spawn(async move {
                if let Err(error) = serve_client(client, &upstream).await {
                    crate::diag::line(&format!("forwarder {} {error}", upstream.scheme));
                }
            });
        }
    });
    crate::diag::line(&format!("forwarder {id} on 127.0.0.1:{port} -> {}://{}", upstream.scheme, upstream.host_port()));
    map.insert(id.to_string(), Forwarder { upstream, port, task });
    Ok(port)
}

pub fn stop_forwarder(id: &str) {
    if let Some(old) = forwarders().lock().unwrap_or_else(|poison| poison.into_inner()).remove(id) {
        old.task.abort();
    }
}

trait Stream: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Stream for T {}

async fn read_head<S: AsyncRead + Unpin>(stream: &mut S) -> Result<(Vec<u8>, Vec<u8>), String> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk).await.map_err(|error| error.to_string())?;
        if n == 0 {
            return Err("closed before the request head".into());
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(end) = find(&buf, b"\r\n\r\n") {
            let rest = buf.split_off(end + 4);
            return Ok((buf, rest));
        }
        if buf.len() > 64 * 1024 {
            return Err("request head too large".into());
        }
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

async fn serve_client(mut client: TcpStream, upstream: &Upstream) -> Result<(), String> {
    let (head, rest) = read_head(&mut client).await?;
    let text = String::from_utf8_lossy(&head).to_string();
    let first = text.lines().next().unwrap_or_default().to_string();
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or_default().to_string();
    if method.eq_ignore_ascii_case("CONNECT") {
        let mut tunnel = match open_tunnel(upstream, &target).await {
            Ok(tunnel) => tunnel,
            Err(error) => {
                let _ = client
                    .write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    .await;
                return Err(error);
            }
        };
        client
            .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .await
            .map_err(|error| error.to_string())?;
        if !rest.is_empty() {
            tunnel.write_all(&rest).await.map_err(|error| error.to_string())?;
        }
        let _ = tokio::io::copy_bidirectional(&mut client, &mut tunnel).await;
        return Ok(());
    }
    // Plain http:// request in absolute form.
    let url = url::Url::parse(&target).map_err(|_| format!("unsupported request {first}"))?;
    let host = url.host_str().unwrap_or_default().to_string();
    let port = url.port_or_known_default().unwrap_or(80);
    let mut outgoing: Box<dyn Stream> = match upstream.scheme.as_str() {
        "socks5" => {
            let stream = socks_connect(upstream, &host, port).await?;
            Box::new(stream)
        }
        _ => connect_proxy(upstream).await?,
    };
    let mut lines: Vec<String> = text
        .split("\r\n")
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            !lower.starts_with("proxy-authorization:") && !lower.starts_with("proxy-connection:")
        })
        .map(|line| line.to_string())
        .collect();
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    if upstream.scheme == "socks5" {
        // One origin per tunnel: stop the browser reusing it for another host.
        lines.retain(|line| !line.to_ascii_lowercase().starts_with("connection:"));
        lines.push("Connection: close".into());
    } else if let Some(auth) = basic(upstream) {
        lines.push(format!("Proxy-Authorization: {auth}"));
    }
    let mut rebuilt = lines.join("\r\n");
    rebuilt.push_str("\r\n\r\n");
    outgoing.write_all(rebuilt.as_bytes()).await.map_err(|error| error.to_string())?;
    if !rest.is_empty() {
        outgoing.write_all(&rest).await.map_err(|error| error.to_string())?;
    }
    let _ = tokio::io::copy_bidirectional(&mut client, &mut outgoing).await;
    Ok(())
}

fn basic(upstream: &Upstream) -> Option<String> {
    if upstream.username.is_empty() && upstream.password.is_empty() {
        return None;
    }
    let raw = format!("{}:{}", upstream.username, upstream.password);
    Some(format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(raw)))
}

async fn connect_proxy(upstream: &Upstream) -> Result<Box<dyn Stream>, String> {
    let tcp = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect((upstream.host.as_str(), upstream.port)))
        .await
        .map_err(|_| "proxy connect timed out".to_string())?
        .map_err(|error| format!("proxy connect: {error}"))?;
    let _ = tcp.set_nodelay(true);
    if upstream.scheme == "https" {
        let connector = tls_connector();
        let name = rustls_pki_types::ServerName::try_from(upstream.host.clone()).map_err(|error| error.to_string())?;
        let tls = connector.connect(name, tcp).await.map_err(|error| format!("proxy TLS: {error}"))?;
        Ok(Box::new(tls))
    } else {
        Ok(Box::new(tcp))
    }
}

fn tls_connector() -> tokio_rustls::TlsConnector {
    static CONFIG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    let config = CONFIG.get_or_init(|| {
        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        Arc::new(
            rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
                .with_safe_default_protocol_versions()
                .expect("tls versions")
                .with_root_certificates(roots)
                .with_no_client_auth(),
        )
    });
    tokio_rustls::TlsConnector::from(config.clone())
}

async fn open_tunnel(upstream: &Upstream, target: &str) -> Result<Box<dyn Stream>, String> {
    let (host, port) = split_host_port(target).ok_or_else(|| format!("bad CONNECT target {target}"))?;
    if upstream.scheme == "socks5" {
        return Ok(Box::new(socks_connect(upstream, &host, port).await?));
    }
    let mut stream = connect_proxy(upstream).await?;
    let mut request = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
    if let Some(auth) = basic(upstream) {
        request.push_str(&format!("Proxy-Authorization: {auth}\r\n"));
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).await.map_err(|error| error.to_string())?;
    let (head, rest) = read_head(&mut stream).await?;
    let status = String::from_utf8_lossy(&head).lines().next().unwrap_or_default().to_string();
    if !status.split_whitespace().nth(1).is_some_and(|code| code.starts_with('2')) {
        return Err(format!("upstream refused CONNECT: {status}"));
    }
    if !rest.is_empty() {
        return Err("upstream sent data before the tunnel opened".into());
    }
    Ok(stream)
}

fn split_host_port(target: &str) -> Option<(String, u16)> {
    if let Some(stripped) = target.strip_prefix('[') {
        let (host, rest) = stripped.split_once(']')?;
        let port = rest.strip_prefix(':')?.parse().ok()?;
        return Some((host.to_string(), port));
    }
    let (host, port) = target.rsplit_once(':')?;
    Some((host.to_string(), port.parse().ok()?))
}

async fn socks_connect(upstream: &Upstream, host: &str, port: u16) -> Result<TcpStream, String> {
    let mut stream = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect((upstream.host.as_str(), upstream.port)))
        .await
        .map_err(|_| "SOCKS5 connect timed out".to_string())?
        .map_err(|error| format!("SOCKS5 connect: {error}"))?;
    let _ = stream.set_nodelay(true);
    let with_auth = !upstream.username.is_empty() || !upstream.password.is_empty();
    let greeting: &[u8] = if with_auth { &[5, 2, 0, 2] } else { &[5, 1, 0] };
    stream.write_all(greeting).await.map_err(|error| error.to_string())?;
    let mut reply = [0u8; 2];
    stream.read_exact(&mut reply).await.map_err(|error| error.to_string())?;
    if reply[0] != 5 {
        return Err("not a SOCKS5 proxy".into());
    }
    match reply[1] {
        0 => {}
        2 => {
            let user = upstream.username.as_bytes();
            let pass = upstream.password.as_bytes();
            if user.len() > 255 || pass.len() > 255 {
                return Err("SOCKS5 username or password too long".into());
            }
            let mut auth = vec![1, user.len() as u8];
            auth.extend_from_slice(user);
            auth.push(pass.len() as u8);
            auth.extend_from_slice(pass);
            stream.write_all(&auth).await.map_err(|error| error.to_string())?;
            let mut status = [0u8; 2];
            stream.read_exact(&mut status).await.map_err(|error| error.to_string())?;
            if status[1] != 0 {
                return Err("SOCKS5 rejected the username or password".into());
            }
        }
        _ => return Err("SOCKS5 proxy accepted none of our login methods".into()),
    }
    let host_bytes = host.as_bytes();
    if host_bytes.len() > 255 {
        return Err("host name too long".into());
    }
    let mut request = vec![5, 1, 0, 3, host_bytes.len() as u8];
    request.extend_from_slice(host_bytes);
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request).await.map_err(|error| error.to_string())?;
    let mut head = [0u8; 4];
    stream.read_exact(&mut head).await.map_err(|error| error.to_string())?;
    if head[1] != 0 {
        return Err(format!("SOCKS5 connect to {host}:{port} failed (code {})", head[1]));
    }
    let skip = match head[3] {
        1 => 4,
        4 => 16,
        3 => {
            let mut len = [0u8; 1];
            stream.read_exact(&mut len).await.map_err(|error| error.to_string())?;
            len[0] as usize
        }
        _ => return Err("SOCKS5 sent an unknown address type".into()),
    };
    let mut sink = vec![0u8; skip + 2];
    stream.read_exact(&mut sink).await.map_err(|error| error.to_string())?;
    Ok(stream)
}

/// Fetch the exit IP the way the tile would leave the machine.
pub async fn test(id: Option<String>, proxy: TileProxy, password: Option<String>) -> ProxyTest {
    let started = Instant::now();
    let result = test_inner(id, proxy, password).await;
    let ms = started.elapsed().as_millis() as u64;
    match result {
        Ok((ip, country)) => ProxyTest { ok: true, ip: Some(ip), country, ms, error: None },
        Err(error) => ProxyTest { ok: false, ip: None, country: None, ms, error: Some(error) },
    }
}

async fn test_inner(id: Option<String>, proxy: TileProxy, password: Option<String>) -> Result<(String, Option<String>), String> {
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("ChatNest proxy check");
    match proxy.mode.as_str() {
        "direct" => builder = builder.no_proxy(),
        "http" | "https" | "socks5" => {
            if proxy.host.trim().is_empty() || proxy.port == 0 {
                return Err("Enter a host and a port first.".into());
            }
            let password = match password {
                Some(password) => password,
                None if proxy.has_password => id.as_deref().and_then(crate::vault::get).unwrap_or_default(),
                None => String::new(),
            };
            let scheme = if proxy.mode == "socks5" { "socks5h" } else { proxy.mode.as_str() };
            let url = format!("{scheme}://{}:{}", proxy.host.trim(), proxy.port);
            let mut route = reqwest::Proxy::all(&url).map_err(|error| error.to_string())?;
            if !proxy.username.is_empty() || !password.is_empty() {
                route = route.basic_auth(proxy.username.trim(), &password);
            }
            builder = builder.proxy(route);
        }
        _ => {
            #[cfg(windows)]
            if let Some(system) = windows_system_proxy() {
                builder = builder.proxy(reqwest::Proxy::all(&system).map_err(|error| error.to_string())?);
            }
        }
    }
    let client = builder.build().map_err(|error| error.to_string())?;
    // Ask several "what is my IP" services at once and take the first answer, so one slow
    // or blocked service (seen: api.ip.sb timing out through Clash) does not stall the button.
    let mut set = tokio::task::JoinSet::new();
    for endpoint in ["https://api.ipify.org?format=json", "https://ipinfo.io/json", "https://api.ip.sb/geoip", "https://ifconfig.co/json"] {
        let client = client.clone();
        set.spawn(async move {
            let body = client.get(endpoint).send().await.map_err(|error| flatten(&error))?.text().await.map_err(|error| error.to_string())?;
            let value = serde_json::from_str::<serde_json::Value>(&body).map_err(|_| format!("{endpoint}: unexpected answer"))?;
            let ip = value["ip"].as_str().ok_or_else(|| format!("{endpoint}: unexpected answer"))?.to_string();
            let country = value["country"].as_str().or(value["country_iso"].as_str()).map(|text| text.to_string());
            Ok::<_, String>((ip, country))
        });
    }
    let mut last = String::from("no answer");
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(Ok(found)) => {
                set.abort_all();
                return Ok(found);
            }
            Ok(Err(error)) => last = error,
            Err(error) => last = error.to_string(),
        }
    }
    Err(last)
}

fn flatten(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(inner) = source {
        text.push_str(": ");
        text.push_str(&inner.to_string());
        source = inner.source();
    }
    text
}

/// `HKCU\...\Internet Settings` ProxyServer when ProxyEnable=1.
#[cfg(windows)]
pub fn windows_system_proxy() -> Option<String> {
    let output = std::process::Command::new("reg")
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings"])
        .creation_flags_no_window()
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let enabled = text
        .lines()
        .find(|line| line.trim_start().starts_with("ProxyEnable"))
        .is_some_and(|line| line.trim_end().ends_with("0x1"));
    if !enabled {
        return None;
    }
    let server = text
        .lines()
        .find(|line| line.trim_start().starts_with("ProxyServer"))?
        .split_whitespace()
        .last()?
        .to_string();
    // "host:port" or "http=host:port;https=host:port"
    let pick = server
        .split(';')
        .find_map(|part| part.strip_prefix("https=").or_else(|| part.strip_prefix("http=")))
        .unwrap_or(&server)
        .to_string();
    Some(if pick.contains("://") { pick } else { format!("http://{pick}") })
}

#[cfg(windows)]
trait NoWindow {
    fn creation_flags_no_window(&mut self) -> &mut Self;
}

#[cfg(windows)]
impl NoWindow for std::process::Command {
    fn creation_flags_no_window(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(0x0800_0000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_port_splits() {
        assert_eq!(split_host_port("example.com:443"), Some(("example.com".into(), 443)));
        assert_eq!(split_host_port("[::1]:8080"), Some(("::1".into(), 8080)));
    }

    #[test]
    fn args_for_modes() {
        let mut proxy = TileProxy::default();
        assert_eq!(browser_args("x", &proxy).unwrap(), BASE_ARGS);
        proxy.mode = "direct".into();
        assert!(browser_args("x", &proxy).unwrap().contains("--no-proxy-server"));
        proxy.mode = "socks5".into();
        proxy.host = "10.0.0.2".into();
        proxy.port = 1080;
        assert!(browser_args("x", &proxy).unwrap().contains("--proxy-server=socks5://10.0.0.2:1080"));
        assert_eq!(describe(&proxy), "socks5://10.0.0.2:1080");
    }
}
