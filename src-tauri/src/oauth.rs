//! OAuth 2.0 Authorization Code + PKCE and OpenID Connect (UserInfo).
//!
//! Tokens are stored in the OS vault, never in state.json. Public providers
//! need a client ID the user supplies. A loopback listener on 127.0.0.1
//! receives the authorization redirect (RFC 8252). The selftest fixture IdP
//! is the only bundled client, and only when `--selftest` is set.

use base64::Engine;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use url::Url;

use crate::model::AuthAccount;
use tauri::AppHandle;

const SELFTEST_CLIENT_ID: &str = "chatnest-selftest";
const SELFTEST_CLIENT_SECRET: &str = "chatnest-selftest-secret";

#[derive(Clone)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub auth_url: String,
    pub token_url: String,
    pub revoke_url: Option<String>,
    pub userinfo_url: Option<String>,
    pub scopes: &'static str,
    pub oidc: bool,
    pub needs_client: bool,
}

#[derive(Clone)]
struct Pending {
    id: String,
    provider: String,
    client_id: String,
    client_secret: Option<String>,
    verifier: String,
    state: String,
    nonce: String,
    redirect: String,
    token_url: String,
    revoke_url: Option<String>,
    userinfo_url: Option<String>,
    oidc: bool,
    scopes: String,
    started: Instant,
}

#[derive(Clone)]
struct IssuedCode {
    challenge: String,
    redirect: String,
    nonce: String,
}

#[derive(Clone)]
struct FixtureToken {
    refresh: String,
    sub: String,
    revoked: bool,
}

struct FixtureState {
    codes: HashMap<String, IssuedCode>,
    tokens: HashMap<String, FixtureToken>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartResult {
    pub authorize_url: String,
    pub redirect_uri: String,
    pub pending_id: String,
    pub protocol: String,
}

fn pending() -> &'static Mutex<HashMap<String, Pending>> {
    static MAP: OnceLock<Mutex<HashMap<String, Pending>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

fn fixture() -> &'static Mutex<FixtureState> {
    static STATE: OnceLock<Mutex<FixtureState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(FixtureState {
            codes: HashMap::new(),
            tokens: HashMap::new(),
        })
    })
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn random_bytes(len: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; len];
    getrandom::getrandom(&mut buf).map_err(|error| format!("Couldn't read random bytes: {error}"))?;
    Ok(buf)
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn pkce_pair() -> Result<(String, String), String> {
    let verifier = b64url(&random_bytes(32)?);
    let digest = Sha256::digest(verifier.as_bytes());
    Ok((verifier, b64url(&digest)))
}

pub fn providers(idp_base: Option<&str>) -> Vec<Provider> {
    let mut list = vec![
        Provider {
            id: "google",
            name: "Google",
            auth_url: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token_url: "https://oauth2.googleapis.com/token".into(),
            revoke_url: Some("https://oauth2.googleapis.com/revoke".into()),
            userinfo_url: Some("https://openidconnect.googleapis.com/v1/userinfo".into()),
            scopes: "openid email profile",
            oidc: true,
            needs_client: true,
        },
        Provider {
            id: "microsoft",
            name: "Microsoft",
            auth_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".into(),
            token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token".into(),
            revoke_url: None,
            userinfo_url: Some("https://graph.microsoft.com/oidc/userinfo".into()),
            scopes: "openid email profile offline_access",
            oidc: true,
            needs_client: true,
        },
        Provider {
            id: "github",
            name: "GitHub",
            auth_url: "https://github.com/login/oauth/authorize".into(),
            token_url: "https://github.com/login/oauth/access_token".into(),
            revoke_url: Some("https://api.github.com/applications".into()),
            userinfo_url: Some("https://api.github.com/user".into()),
            scopes: "read:user user:email",
            oidc: false,
            needs_client: true,
        },
        Provider {
            id: "slack",
            name: "Slack",
            auth_url: "https://slack.com/openid/connect/authorize".into(),
            token_url: "https://slack.com/api/openid.connect.token".into(),
            revoke_url: None,
            userinfo_url: Some("https://slack.com/api/openid.connect.userInfo".into()),
            scopes: "openid profile email",
            oidc: true,
            needs_client: true,
        },
    ];
    if let Some(base) = idp_base {
        let base = base.trim_end_matches('/');
        list.insert(
            0,
            Provider {
                id: "chatnest-selftest",
                name: "ChatNest selftest",
                auth_url: format!("{base}/oauth/authorize"),
                token_url: format!("{base}/oauth/token"),
                revoke_url: Some(format!("{base}/oauth/revoke")),
                userinfo_url: Some(format!("{base}/oauth/userinfo")),
                scopes: "openid profile email",
                oidc: true,
                needs_client: false,
            },
        );
    }
    list
}

pub fn find_provider(id: &str, idp_base: Option<&str>) -> Option<Provider> {
    providers(idp_base).into_iter().find(|item| item.id == id)
}

fn form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", urlencoding(k), urlencoding(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn urlencoding(value: &str) -> String {
    let mut out = String::new();
    for ch in value.bytes() {
        match ch {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(ch as char),
            _ => out.push_str(&format!("%{ch:02X}")),
        }
    }
    out
}

fn parse_form(body: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for part in body.split('&') {
        if part.is_empty() {
            continue;
        }
        let mut it = part.splitn(2, '=');
        let key = it.next().unwrap_or("");
        let value = it.next().unwrap_or("");
        map.insert(decode_form(key), decode_form(value));
    }
    map
}

fn decode_form(value: &str) -> String {
    let plus = value.replace('+', " ");
    let bytes = plus.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &plus[i + 1..i + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Bind a loopback listener, remember the PKCE flow, and return the authorize URL.
pub fn start(app: AppHandle, provider_id: &str, client_id: Option<String>, client_secret: Option<String>, idp_base: Option<&str>) -> Result<StartResult, String> {
    let provider = find_provider(provider_id, idp_base).ok_or_else(|| "Unknown provider.".to_string())?;
    let client = if provider.needs_client {
        let id = client_id
            .filter(|value| !value.trim().is_empty())
            .or_else(|| crate::vault::take("oauth-client", provider.id))
            .ok_or_else(|| "This platform needs an OAuth client ID from your developer console. Cookie sign-in in the app window does not.".to_string())?;
        id
    } else {
        client_id.unwrap_or_else(|| SELFTEST_CLIENT_ID.to_string())
    };
    let secret = if provider.needs_client {
        client_secret.or_else(|| crate::vault::take("oauth-client", &format!("{}-secret", provider.id)))
    } else {
        Some(SELFTEST_CLIENT_SECRET.to_string())
    };

    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}/oauth/callback");
    let (verifier, challenge) = pkce_pair()?;
    let state = b64url(&random_bytes(16)?);
    let nonce = b64url(&random_bytes(16)?);
    let pending_id = format!("p{:x}", now_secs());
    let mut auth = Url::parse(&provider.auth_url).map_err(|error| error.to_string())?;
    {
        let mut q = auth.query_pairs_mut();
        q.append_pair("response_type", "code");
        q.append_pair("client_id", &client);
        q.append_pair("redirect_uri", &redirect);
        q.append_pair("scope", provider.scopes);
        q.append_pair("state", &state);
        q.append_pair("code_challenge", &challenge);
        q.append_pair("code_challenge_method", "S256");
        if provider.oidc {
            q.append_pair("nonce", &nonce);
        }
    }
    let flow = Pending {
        id: pending_id.clone(),
        provider: provider.id.to_string(),
        client_id: client,
        client_secret: secret,
        verifier,
        state,
        nonce,
        redirect: redirect.clone(),
        token_url: provider.token_url.clone(),
        revoke_url: provider.revoke_url.clone(),
        userinfo_url: provider.userinfo_url.clone(),
        oidc: provider.oidc,
        scopes: provider.scopes.to_string(),
        started: Instant::now(),
    };
    pending().lock().unwrap().insert(pending_id.clone(), flow.clone());
    std::thread::spawn(move || {
        listen_callback(listener, flow);
        let _ = crate::session::publish(&app);
    });
    Ok(StartResult {
        authorize_url: auth.to_string(),
        redirect_uri: redirect,
        pending_id,
        protocol: if provider.oidc { "oidc".into() } else { "oauth2_pkce".into() },
    })
}

fn listen_callback(listener: TcpListener, flow: Pending) {
    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let mut buf = vec![0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]);
                let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
                let url = format!("http://127.0.0.1{path}");
                if let Ok(parsed) = Url::parse(&url) {
                    let pairs: HashMap<_, _> = parsed.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
                    if parsed.path() == "/oauth/callback" {
                        let page = if let Some(err) = pairs.get("error") {
                            format!("<html><body>Authorization failed: {}</body></html>", html_escape(err))
                        } else {
                            "<html><body>You can close this window and return to ChatNest.</body></html>".into()
                        };
                        let header = format!(
                            "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                            page.len()
                        );
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(page.as_bytes());
                        if pairs.get("state").map(String::as_str) != Some(flow.state.as_str()) {
                            crate::diag::line("oauth state mismatch");
                            break;
                        }
                        if let Some(code) = pairs.get("code") {
                            if let Err(error) = finish(&flow, code) {
                                crate::diag::line(&format!("oauth finish {error}"));
                            }
                        }
                        break;
                    }
                }
                let page = "not found";
                let header = format!("HTTP/1.1 404 Not Found\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", page.len());
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(page.as_bytes());
            }
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    pending().lock().unwrap().remove(&flow.id);
}

fn html_escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn finish(flow: &Pending, code: &str) -> Result<(), String> {
    let mut params = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", flow.redirect.as_str()),
        ("client_id", flow.client_id.as_str()),
        ("code_verifier", flow.verifier.as_str()),
    ];
    if let Some(secret) = flow.client_secret.as_deref() {
        params.push(("client_secret", secret));
    }
    let response = reqwest::blocking::Client::new()
        .post(&flow.token_url)
        .header("accept", "application/json")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(form(&params))
        .send()
        .map_err(|error| error.to_string())?;
    let status = response.status();
    let text = response.text().map_err(|error| error.to_string())?;
    if !status.is_success() {
        return Err(format!("token endpoint {status}: {}", text.chars().take(200).collect::<String>()));
    }
    let json: serde_json::Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let access = json.get("access_token").and_then(|v| v.as_str()).ok_or("no access_token")?.to_string();
    let refresh = json.get("refresh_token").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let id_token = json.get("id_token").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let expires_in = json.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(3600);
    let mut name = String::new();
    let mut email = String::new();
    let mut avatar = String::new();
    if let Some(url) = &flow.userinfo_url {
        if let Ok(info) = userinfo(url, &access) {
            name = info.0;
            email = info.1;
            avatar = info.2;
        }
    }
    if name.is_empty() && !id_token.is_empty() {
        if let Some((n, e)) = claims_from_id_token(&id_token) {
            if name.is_empty() {
                name = n;
            }
            if email.is_empty() {
                email = e;
            }
        }
    }
    if name.is_empty() {
        name = if email.is_empty() { flow.provider.clone() } else { email.clone() };
    }
    let account_id = format!(
        "a{:x}",
        now_secs() ^ u64::from(std::process::id())
    );
    let protocol = if flow.oidc { "oidc" } else { "oauth2_pkce" };
    let stored = serde_json::json!({
        "access_token": access,
        "refresh_token": refresh,
        "id_token": id_token,
        "token_url": flow.token_url,
        "revoke_url": flow.revoke_url,
        "userinfo_url": flow.userinfo_url,
        "client_id": flow.client_id,
        "expires_at": now_secs().saturating_add(expires_in),
        "scopes": flow.scopes,
        "nonce": flow.nonce,
    });
    crate::vault::put("oauth", &account_id, &stored.to_string())?;
    crate::accounts::record(AuthAccount {
        id: account_id,
        tile_id: None,
        catalog_id: flow.provider.clone(),
        platform: flow.provider.clone(),
        protocol: protocol.into(),
        name,
        email,
        avatar,
        status: "signed_in".into(),
        has_token: true,
        created_at: crate::logic::now_ms(),
        updated_at: crate::logic::now_ms(),
    });
    Ok(())
}

fn userinfo(url: &str, access: &str) -> Result<(String, String, String), String> {
    let response = reqwest::blocking::Client::new()
        .get(url)
        .header("authorization", format!("Bearer {access}"))
        .header("accept", "application/json")
        .send()
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err("userinfo failed".into());
    }
    let json: serde_json::Value = response.json().map_err(|error| error.to_string())?;
    let name = json
        .get("name")
        .or_else(|| json.get("login"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let email = json.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let avatar = json
        .get("picture")
        .or_else(|| json.get("avatar_url"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok((name, email, avatar))
}

fn claims_from_id_token(token: &str) -> Option<(String, String)> {
    let payload = token.split('.').nth(1)?;
    let padded = match payload.len() % 4 {
        0 => payload.to_string(),
        2 => format!("{payload}=="),
        3 => format!("{payload}="),
        _ => payload.to_string(),
    };
    let bytes = base64::engine::general_purpose::URL_SAFE
        .decode(padded.as_bytes())
        .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload.as_bytes()))
        .ok()?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let name = json.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let email = json.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string();
    Some((name, email))
}

pub fn refresh_account(id: &str) -> Result<(), String> {
    let raw = crate::vault::take("oauth", id).ok_or("No token in the vault.")?;
    let mut json: serde_json::Value = serde_json::from_str(&raw).map_err(|error| error.to_string())?;
    let refresh = json.get("refresh_token").and_then(|v| v.as_str()).filter(|v| !v.is_empty()).ok_or("No refresh token.")?.to_string();
    let token_url = json.get("token_url").and_then(|v| v.as_str()).ok_or("No token URL.")?.to_string();
    let client_id = json.get("client_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let response = reqwest::blocking::Client::new()
        .post(&token_url)
        .header("accept", "application/json")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", &refresh),
            ("client_id", &client_id),
        ]))
        .send()
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err("Refresh was refused.".into());
    }
    let next: serde_json::Value = response.json().map_err(|error| error.to_string())?;
    if let Some(access) = next.get("access_token") {
        json["access_token"] = access.clone();
    }
    if let Some(refresh) = next.get("refresh_token") {
        json["refresh_token"] = refresh.clone();
    }
    if let Some(expires) = next.get("expires_in").and_then(|v| v.as_u64()) {
        json["expires_at"] = serde_json::json!(now_secs().saturating_add(expires));
    }
    crate::vault::put("oauth", id, &json.to_string())?;
    crate::accounts::touch(id, "signed_in");
    Ok(())
}

pub fn revoke_account(id: &str) -> Result<(), String> {
    if let Some(raw) = crate::vault::take("oauth", id) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let (Some(url), Some(token)) = (
                json.get("revoke_url").and_then(|v| v.as_str()).filter(|v| !v.is_empty()),
                json.get("access_token").and_then(|v| v.as_str()),
            ) {
                let _ = reqwest::blocking::Client::new()
                    .post(url)
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(form(&[("token", token)]))
                    .send();
            }
        }
    }
    crate::vault::forget("oauth", id);
    crate::accounts::touch(id, "signed_out");
    Ok(())
}

pub fn set_client(platform: &str, client_id: &str, client_secret: Option<&str>) -> Result<(), String> {
    let id = client_id.trim();
    let secret_id = format!("{platform}-secret");
    if id.is_empty() {
        crate::vault::forget("oauth-client", platform);
        crate::vault::forget("oauth-client", &secret_id);
        return Ok(());
    }
    crate::vault::put("oauth-client", platform, id)?;
    if let Some(secret) = client_secret.map(str::trim).filter(|v| !v.is_empty()) {
        crate::vault::put("oauth-client", &secret_id, secret)?;
    }
    Ok(())
}

pub fn has_client(platform: &str) -> bool {
    crate::vault::take("oauth-client", platform).is_some_and(|v| !v.is_empty())
}

/// Local OpenID Provider used only by `--selftest`. Implements authorize, token
/// (authorization_code + refresh_token + PKCE S256), revoke, and UserInfo.
pub fn serve_fixture() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            if let Err(error) = handle_fixture(&mut stream, port) {
                crate::diag::line(&format!("idp {error}"));
            }
        }
    });
    Ok(port)
}

fn handle_fixture(stream: &mut std::net::TcpStream, port: u16) -> Result<(), String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = vec![0u8; 2048];
    let n = stream.read(&mut buf).unwrap_or(0);
    if n == 0 {
        return Ok(());
    }
    let head = String::from_utf8_lossy(&buf[..n]);
    let mut lines = head.split("\r\n");
    let req = lines.next().unwrap_or("");
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("/");
    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let header_len = head.find("\r\n\r\n").map(|i| i + 4).unwrap_or(n);
    let mut body = if header_len < n { buf[header_len..n].to_vec() } else { Vec::new() };
    let want = headers.get("content-length").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    while body.len() < want {
        let mut more = vec![0u8; want - body.len()];
        let got = stream.read(&mut more).unwrap_or(0);
        if got == 0 {
            break;
        }
        body.extend_from_slice(&more[..got]);
    }
    let body_text = String::from_utf8_lossy(&body).into_owned();
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let q = parse_form(query);
    let form_body = parse_form(&body_text);

    if method == "GET" && path == "/.well-known/openid-configuration" {
        let base = format!("http://127.0.0.1:{port}");
        let json = serde_json::json!({
            "issuer": base,
            "authorization_endpoint": format!("{base}/oauth/authorize"),
            "token_endpoint": format!("{base}/oauth/token"),
            "revocation_endpoint": format!("{base}/oauth/revoke"),
            "userinfo_endpoint": format!("{base}/oauth/userinfo"),
            "response_types_supported": ["code"],
            "code_challenge_methods_supported": ["S256"],
            "grant_types_supported": ["authorization_code", "refresh_token"],
            "id_token_signing_alg_values_supported": ["none"],
        });
        return write_http(stream, 200, "application/json", &json.to_string());
    }
    if method == "GET" && path == "/oauth/authorize" {
        if q.get("client_id").map(String::as_str) != Some(SELFTEST_CLIENT_ID) {
            return write_http(stream, 400, "text/plain", "unknown client");
        }
        if q.get("code_challenge_method").map(String::as_str) != Some("S256") || q.get("code_challenge").is_none() {
            return write_http(stream, 400, "text/plain", "PKCE S256 required");
        }
        if q.get("response_type").map(String::as_str) != Some("code") {
            return write_http(stream, 400, "text/plain", "response_type=code required");
        }
        let redirect = q.get("redirect_uri").cloned().ok_or("missing redirect")?;
        if !redirect.starts_with("http://127.0.0.1:") {
            return write_http(stream, 400, "text/plain", "loopback redirect required");
        }
        let code = b64url(&random_bytes(16)?);
        fixture().lock().unwrap().codes.insert(
            code.clone(),
            IssuedCode {
                challenge: q.get("code_challenge").cloned().unwrap_or_default(),
                redirect: redirect.clone(),
                nonce: q.get("nonce").cloned().unwrap_or_default(),
            },
        );
        let mut loc = Url::parse(&redirect).map_err(|e| e.to_string())?;
        {
            let mut qp = loc.query_pairs_mut();
            qp.append_pair("code", &code);
            if let Some(state) = q.get("state") {
                qp.append_pair("state", state);
            }
        }
        let page = "redirecting";
        let header = format!(
            "HTTP/1.1 302 Found\r\nlocation: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            loc,
            page.len()
        );
        stream.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
        stream.write_all(page.as_bytes()).map_err(|e| e.to_string())?;
        return Ok(());
    }
    if method == "POST" && path == "/oauth/token" {
        return token_endpoint(stream, &form_body, port);
    }
    if method == "POST" && path == "/oauth/revoke" {
        if let Some(token) = form_body.get("token") {
            if let Ok(mut state) = fixture().lock() {
                if let Some(entry) = state.tokens.get_mut(token) {
                    entry.revoked = true;
                }
            }
        }
        return write_http(stream, 200, "application/json", "{}");
    }
    if method == "GET" && path == "/oauth/userinfo" {
        let auth = headers.get("authorization").cloned().unwrap_or_default();
        let token = auth.strip_prefix("Bearer ").unwrap_or("");
        let ok = fixture()
            .lock()
            .ok()
            .and_then(|state| state.tokens.get(token).cloned())
            .is_some_and(|entry| !entry.revoked);
        if !ok {
            return write_http(stream, 401, "application/json", "{\"error\":\"invalid_token\"}");
        }
        let json = serde_json::json!({
            "sub": "selftest-user",
            "name": "Pat Taylor",
            "email": "pat.taylor@example.com",
            "picture": ""
        });
        return write_http(stream, 200, "application/json", &json.to_string());
    }
    if method == "GET" && path == "/account-google" {
        return write_http(stream, 200, "text/html", ACCOUNT_GOOGLE);
    }
    if method == "GET" && path == "/account-saml" {
        return write_http(stream, 200, "text/html", ACCOUNT_SAML);
    }
    if method == "GET" && path == "/account-signed-out" {
        return write_http(stream, 200, "text/html", ACCOUNT_SIGNED_OUT);
    }
    write_http(stream, 404, "text/plain", "not found")
}

fn token_endpoint(stream: &mut std::net::TcpStream, form: &HashMap<String, String>, port: u16) -> Result<(), String> {
    let grant = form.get("grant_type").map(String::as_str).unwrap_or("");
    if grant == "refresh_token" {
        let presented = form.get("refresh_token").cloned().unwrap_or_default();
        let mut state = fixture().lock().map_err(|e| e.to_string())?;
        let found = state.tokens.iter().find(|(_, v)| v.refresh == presented && !v.revoked).map(|(k, v)| (k.clone(), v.clone()));
        let Some((_old, entry)) = found else {
            return write_http(stream, 400, "application/json", "{\"error\":\"invalid_grant\"}");
        };
        let access = b64url(&random_bytes(24)?);
        state.tokens.insert(
            access.clone(),
            FixtureToken {
                refresh: presented.clone(),
                sub: entry.sub,
                revoked: false,
            },
        );
        let json = serde_json::json!({
            "access_token": access,
            "refresh_token": presented,
            "token_type": "Bearer",
            "expires_in": 3600,
        });
        return write_http(stream, 200, "application/json", &json.to_string());
    }
    if grant != "authorization_code" {
        return write_http(stream, 400, "application/json", "{\"error\":\"unsupported_grant_type\"}");
    }
    let code = form.get("code").cloned().unwrap_or_default();
    let verifier = form.get("code_verifier").cloned().unwrap_or_default();
    let issued = {
        let mut state = fixture().lock().map_err(|e| e.to_string())?;
        state.codes.remove(&code)
    };
    let Some(issued) = issued else {
        return write_http(stream, 400, "application/json", "{\"error\":\"invalid_grant\"}");
    };
    let digest = Sha256::digest(verifier.as_bytes());
    if b64url(&digest) != issued.challenge {
        return write_http(stream, 400, "application/json", "{\"error\":\"invalid_grant\"}");
    }
    if form.get("redirect_uri") != Some(&issued.redirect) {
        return write_http(stream, 400, "application/json", "{\"error\":\"invalid_grant\"}");
    }
    if form.get("client_id").map(String::as_str) != Some(SELFTEST_CLIENT_ID) {
        return write_http(stream, 400, "application/json", "{\"error\":\"invalid_client\"}");
    }
    let access = b64url(&random_bytes(24)?);
    let refresh = b64url(&random_bytes(24)?);
    fixture().lock().map_err(|e| e.to_string())?.tokens.insert(
        access.clone(),
        FixtureToken {
            refresh: refresh.clone(),
            sub: "selftest-user".into(),
            revoked: false,
        },
    );
    let id_token = unsigned_id_token(port, &issued.nonce);
    let json = serde_json::json!({
        "access_token": access,
        "refresh_token": refresh,
        "id_token": id_token,
        "token_type": "Bearer",
        "expires_in": 3600,
        "scope": "openid profile email",
    });
    write_http(stream, 200, "application/json", &json.to_string())
}

fn unsigned_id_token(port: u16, nonce: &str) -> String {
    let header = b64url(br#"{"alg":"none","typ":"JWT"}"#);
    let payload = serde_json::json!({
        "iss": format!("http://127.0.0.1:{port}"),
        "sub": "selftest-user",
        "aud": SELFTEST_CLIENT_ID,
        "name": "Pat Taylor",
        "email": "pat.taylor@example.com",
        "nonce": nonce,
        "exp": now_secs() + 3600,
        "iat": now_secs(),
    });
    let payload = b64url(payload.to_string().as_bytes());
    format!("{header}.{payload}.")
}

fn write_http(stream: &mut std::net::TcpStream, status: u16, kind: &str, body: &str) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        _ => "OK",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\ncontent-type: {kind}; charset=utf-8\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

const ACCOUNT_GOOGLE: &str = r#"<html><head><title>account-google</title></head><body>
<div data-chatnest-identity data-chatnest-platform="google" data-chatnest-name="Pat Taylor" data-chatnest-email="pat.taylor@example.com">
  <img alt="Pat Taylor" data-chatnest-avatar>
  <span>Pat Taylor</span>
  <span>pat.taylor@example.com</span>
</div>
</body></html>"#;

const ACCOUNT_SAML: &str = r#"<html><head><title>account-saml</title></head><body>
<form method="post" action="/acs">
  <input type="hidden" name="SAMLResponse" value="PHNhbWxwOlJlc3BvbnNlIHhtbG5zOnNhbWxwPSJ1cm46b2FzaXM6bmFtZXM6dGM6U0FNTDoyLjA6cHJvdG9jb2wiLz4=">
</form>
<div data-chatnest-identity data-chatnest-platform="saml-site" data-chatnest-name="Pat Taylor" data-chatnest-email="pat.taylor@example.com"></div>
</body></html>"#;

const ACCOUNT_SIGNED_OUT: &str = r#"<html><head><title>account-signed-out</title></head><body>
<p data-chatnest-signed-out="1">Signed out</p>
</body></html>"#;
