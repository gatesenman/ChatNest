//! Unified account records: cookie-profile sessions and OAuth/OIDC tokens.

use crate::model::{AuthAccount, ProtocolNote, Tile};

pub fn protocol_notes() -> Vec<ProtocolNote> {
    vec![
        ProtocolNote {
            id: "oauth2".into(),
            available: true,
            title_en: "OAuth 2.0 Authorization Code + PKCE".into(),
            title_zh: "OAuth 2.0 授权码 + PKCE".into(),
            detail_en: "Implemented in this app: a loopback redirect on 127.0.0.1, PKCE S256, token exchange, refresh and revoke. Access tokens are stored in Windows Credential Manager, not in the app state file. Google, Microsoft, GitHub and Slack endpoints are built in; you supply the client ID from that platform’s developer console. ChatNest does not ship client secrets for those platforms.".into(),
            detail_zh: "本程序已实现：在 127.0.0.1 上接收回跳、PKCE S256、换票、刷新与撤销。访问令牌保存在 Windows 凭据管理器，不写入状态文件。已内置 Google、Microsoft、GitHub、Slack 的接口地址；客户端 ID 需由你在对应开放平台申请后自行填写。本程序不内置这些平台的密钥。".into(),
        },
        ProtocolNote {
            id: "oidc".into(),
            available: true,
            title_en: "OpenID Connect".into(),
            title_zh: "OpenID Connect".into(),
            detail_en: "When a provider supports OIDC, ChatNest requests the openid scope, sends a nonce, and reads the name and email from the UserInfo endpoint (the ID token is only a fallback for display claims).".into(),
            detail_zh: "若平台支持 OIDC，本程序会请求 openid 范围、附带 nonce，并从 UserInfo 接口读取姓名和邮箱（ID 令牌仅作为展示声明的备选）。".into(),
        },
        ProtocolNote {
            id: "cookie".into(),
            available: true,
            title_en: "Isolated web session".into(),
            title_zh: "隔离的网页会话".into(),
            detail_en: "Each app tile already has its own WebView2 profile and cookies. Those signed-in sessions are real accounts and appear here. This is the default path for WeChat and other sites that do not use a public OAuth client.".into(),
            detail_zh: "每个应用磁贴都有独立的 WebView2 配置和 Cookie。这些已登录的会话是真实账号，会列在本页。微信等没有公开 OAuth 客户端的网站，默认走这条路径。".into(),
        },
        ProtocolNote {
            id: "saml".into(),
            available: false,
            title_en: "SAML 2.0".into(),
            title_zh: "SAML 2.0".into(),
            detail_en: "ChatNest is not a SAML service provider and does not exchange SAML assertions. If a site runs a SAML sign-in inside its own window, that stays between the site and its identity provider. When a SAMLResponse is visible in the page, the account is labelled as a site-handled SAML session — this is detection, not a SAML integration.".into(),
            detail_zh: "本程序不是 SAML 服务提供方，也不交换 SAML 断言。网站若在自己的窗口里走 SAML 登录，仍由该网站与其身份提供方完成。若页面中出现 SAMLResponse，账号会被标记为“网站内的 SAML 会话”——这是检测，不是 SAML 接入。".into(),
        },
        ProtocolNote {
            id: "webauthn".into(),
            available: false,
            title_en: "WebAuthn / passkeys".into(),
            title_zh: "WebAuthn / 通行密钥".into(),
            detail_en: "ChatNest is not a WebAuthn relying party and does not register or assert passkeys of its own. Sites may use WebAuthn inside WebView2 when the operating system and runtime allow it; ChatNest does not emulate an authenticator.".into(),
            detail_zh: "本程序不是 WebAuthn 依赖方，不会自行注册或校验通行密钥。在操作系统和运行时允许时，网站仍可在 WebView2 内使用 WebAuthn；本程序不会模拟认证器。".into(),
        },
    ]
}

pub fn list(tiles: &[Tile], stored: &[AuthAccount]) -> Vec<AuthAccount> {
    let mut out = stored.to_vec();
    for tile in tiles {
        let already = out.iter().any(|account| account.tile_id.as_deref() == Some(tile.id.as_str()));
        if already {
            continue;
        }
        let platform = platform_of(&tile.catalog_id, &tile.url);
        out.push(AuthAccount {
            id: format!("tile-{}", tile.id),
            tile_id: Some(tile.id.clone()),
            catalog_id: tile.catalog_id.clone(),
            platform,
            protocol: "cookie".into(),
            name: tile.name.clone(),
            email: String::new(),
            avatar: String::new(),
            status: "unknown".into(),
            has_token: false,
            created_at: tile.last_used,
            updated_at: tile.last_used,
        });
    }
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then(a.name.cmp(&b.name)));
    out
}

pub fn platform_of(catalog_id: &str, url: &str) -> String {
    let host = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .unwrap_or_default();
    let key = catalog_id.to_ascii_lowercase();
    if key.contains("gmail") || key.contains("google") || host.contains("google.com") || host.contains("gmail.com") {
        "google".into()
    } else if key.contains("outlook") || key.contains("microsoft") || key.contains("office") || host.contains("live.com") || host.contains("office.com") || host.contains("microsoftonline.com") {
        "microsoft".into()
    } else if key.contains("github") || host.contains("github.com") {
        "github".into()
    } else if key.contains("wechat") || key.contains("weixin") || host.contains("wx.qq.com") || host.contains("wechat.com") {
        "wechat".into()
    } else if key.contains("whatsapp") || host.contains("whatsapp.com") {
        "whatsapp".into()
    } else if key.contains("telegram") || host.contains("telegram.org") || host.contains("t.me") {
        "telegram".into()
    } else if key.contains("facebook") || host.contains("facebook.com") {
        "facebook".into()
    } else if key.contains("instagram") || host.contains("instagram.com") {
        "instagram".into()
    } else if key == "x" || key.contains("twitter") || host.contains("twitter.com") || host.contains("x.com") {
        "x".into()
    } else if key.contains("qq") || host.contains("qq.com") && !host.contains("wx.qq.com") {
        "qq".into()
    } else if key.contains("dingtalk") || key.contains("dingding") || host.contains("dingtalk.com") {
        "dingtalk".into()
    } else if key.contains("feishu") || key.contains("lark") || host.contains("feishu.cn") || host.contains("larksuite.com") {
        "feishu".into()
    } else if key.contains("weibo") || host.contains("weibo.com") {
        "weibo".into()
    } else if key.contains("slack") || host.contains("slack.com") {
        "slack".into()
    } else if !key.is_empty() {
        key
    } else {
        "web".into()
    }
}

pub fn record(account: AuthAccount) {
    crate::session::upsert_account(account);
}

pub fn touch(id: &str, status: &str) {
    crate::session::touch_account(id, status);
}

pub fn upsert_identity(tile_id: &str, platform: &str, name: &str, email: &str, avatar: &str, protocol: &str) -> bool {
    crate::session::upsert_cookie_identity(tile_id, platform, name, email, avatar, protocol)
}

pub fn remove(id: &str) -> Result<(), String> {
    if id.starts_with("tile-") {
        return Err("This is the app’s own window session. Sign out from the site, or remove the app from the sidebar.".into());
    }
    crate::vault::forget("oauth", id);
    crate::session::remove_account(id);
    Ok(())
}
