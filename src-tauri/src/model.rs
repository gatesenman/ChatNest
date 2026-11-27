use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Brand {
    pub name: String,
    pub identifier: String,
    pub version: String,
    pub description: String,
    pub sidebar_width: f64,
    pub titlebar_height: f64,
    pub license_prefix: String,
}

pub fn brand() -> &'static Brand {
    static BRAND: OnceLock<Brand> = OnceLock::new();
    BRAND.get_or_init(|| {
        let value: serde_json::Value =
            serde_json::from_str(include_str!("../../brand.json")).expect("brand.json");
        Brand {
            name: value["name"].as_str().unwrap_or("ChatNest").to_string(),
            identifier: value["identifier"]
                .as_str()
                .unwrap_or("app.chatnest.desktop")
                .to_string(),
            version: value["version"].as_str().unwrap_or("0.1.0").to_string(),
            description: value["description"].as_str().unwrap_or("").to_string(),
            sidebar_width: value["sidebarWidth"].as_f64().unwrap_or(68.0),
            titlebar_height: value["titlebarHeight"].as_f64().unwrap_or(40.0),
            license_prefix: value["licensePrefix"]
                .as_str()
                .unwrap_or("CHATNEST-PRO")
                .to_string(),
        }
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tile {
    pub id: String,
    pub token: String,
    pub catalog_id: String,
    pub name: String,
    pub url: String,
    pub color: String,
    pub icon: String,
    #[serde(default)]
    pub emoji: Option<String>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub quiet: bool,
    #[serde(default)]
    pub keep_awake: bool,
    #[serde(default = "default_zoom")]
    pub zoom: f64,
    #[serde(default)]
    pub unread: u32,
    #[serde(default)]
    pub title_unread: u32,
    #[serde(default)]
    pub dom_unread: u32,
    #[serde(default)]
    pub dom_unread_at: i64,
    /// Notifications that arrived while the tile was not in front; cleared on focus.
    #[serde(default)]
    pub notify_unread: u32,
    #[serde(default)]
    pub last_used: i64,
    #[serde(default)]
    pub sleeping: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub last_restart_at: i64,
    #[serde(default)]
    pub memory_mb: Option<u64>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub sample: bool,
    /// Per-tile network route. The password never lives here; see `vault.rs`.
    #[serde(default)]
    pub proxy: TileProxy,
    /// Open in its own decorated window, not in the main pane.
    #[serde(default)]
    pub popped: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TileProxy {
    /// "system" | "direct" | "http" | "https" | "socks5"
    #[serde(default = "default_proxy_mode")]
    pub mode: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub has_password: bool,
}

impl Default for TileProxy {
    fn default() -> Self {
        Self { mode: default_proxy_mode(), host: String::new(), port: 0, username: String::new(), has_password: false }
    }
}

fn default_proxy_mode() -> String {
    "system".into()
}

impl TileProxy {
    pub fn is_custom(&self) -> bool {
        matches!(self.mode.as_str(), "http" | "https" | "socks5")
    }
}

/// What the tile network dialog sends. `password: None` keeps the stored one.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyInput {
    pub mode: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyTest {
    pub ok: bool,
    pub ip: Option<String>,
    pub country: Option<String>,
    pub ms: u64,
    pub error: Option<String>,
}

fn default_zoom() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub launch_at_startup: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default = "default_sleep")]
    pub sleep_minutes: u32,
    #[serde(default = "default_memory")]
    pub memory_limit_mb: u64,
    #[serde(default)]
    pub pause_until: Option<i64>,
    #[serde(default)]
    pub pause_indefinite: bool,
    #[serde(default)]
    pub quiet_enabled: bool,
    #[serde(default = "default_quiet_start")]
    pub quiet_start: String,
    #[serde(default = "default_quiet_end")]
    pub quiet_end: String,
    #[serde(default = "default_true")]
    pub quiet_weekends: bool,
    #[serde(default = "default_true")]
    pub notify_sound: bool,
    /// Zoom a tile out a little when the site's layout is wider than the pane.
    #[serde(default = "default_true")]
    pub fit_width: bool,
    #[serde(default)]
    pub ai_enabled: bool,
    #[serde(default)]
    pub ai_base_url: String,
    #[serde(default = "default_ai_model")]
    pub ai_model: String,
}

fn default_sleep() -> u32 {
    20
}
fn default_memory() -> u64 {
    1024
}
fn default_quiet_start() -> String {
    "19:00".into()
}
fn default_quiet_end() -> String {
    "08:00".into()
}
fn default_ai_model() -> String {
    "deepseek-chat".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_startup: false,
            close_to_tray: true,
            sleep_minutes: 20,
            memory_limit_mb: 1024,
            pause_until: None,
            pause_indefinite: false,
            quiet_enabled: false,
            quiet_start: "19:00".into(),
            quiet_end: "08:00".into(),
            quiet_weekends: true,
            notify_sound: true,
            fit_width: true,
            ai_enabled: false,
            ai_base_url: String::new(),
            ai_model: default_ai_model(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxItem {
    pub id: String,
    pub tile_id: String,
    pub tile_name: String,
    pub color: String,
    pub icon: String,
    pub catalog_id: String,
    pub title: String,
    pub body: String,
    pub at: i64,
    pub read: bool,
    pub source: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub thread: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthAccount {
    pub id: String,
    #[serde(default)]
    pub tile_id: Option<String>,
    #[serde(default)]
    pub catalog_id: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub has_token: bool,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolNote {
    pub id: String,
    pub available: bool,
    pub title_en: String,
    pub title_zh: String,
    pub detail_en: String,
    pub detail_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct License {
    #[serde(default)]
    pub pro: bool,
    #[serde(default)]
    pub key: Option<String>,
}

impl Default for License {
    fn default() -> Self {
        Self { pro: false, key: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    #[serde(default)]
    pub tiles: Vec<Tile>,
    #[serde(default)]
    pub active_id: Option<String>,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub license: License,
    #[serde(default)]
    pub trial_started_at: i64,
    #[serde(default)]
    pub inbox: Vec<InboxItem>,
    #[serde(default)]
    pub accounts: Vec<AuthAccount>,
}

fn default_theme() -> String {
    "classic".into()
}

impl Model {
    pub fn fresh(now: i64) -> Self {
        Self {
            tiles: Vec::new(),
            active_id: None,
            theme: "classic".into(),
            settings: Settings::default(),
            license: License::default(),
            trial_started_at: now,
            inbox: Vec::new(),
            accounts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub tiles: Vec<Tile>,
    pub active_id: Option<String>,
    pub theme: String,
    pub settings: Settings,
    pub license: License,
    pub trial_started_at: i64,
    pub plan: String,
    pub trial_ends_at: i64,
    pub quiet_now: bool,
    pub paused: bool,
    pub brand_name: String,
    pub version: String,
    pub desktop: bool,
    pub shot: Option<String>,
    pub basic_limit: usize,
    pub autostart_error: Option<String>,
    #[serde(default)]
    pub inbox: Vec<InboxItem>,
    #[serde(default)]
    pub inbox_unread: u32,
    #[serde(default)]
    pub ai_has_key: bool,
    #[serde(default)]
    pub assistant_open: bool,
    #[serde(default)]
    pub route_note: Option<String>,
    #[serde(default)]
    pub standalone: bool,
    #[serde(default)]
    pub accounts: Vec<AuthAccount>,
    #[serde(default)]
    pub protocol_notes: Vec<ProtocolNote>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddTile {
    pub catalog_id: String,
    pub name: String,
    pub url: String,
    pub color: String,
    pub icon: String,
    pub keep_awake: bool,
    pub quiet: bool,
    pub emoji: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TilePatch {
    pub name: Option<String>,
    pub url: Option<String>,
    pub emoji: Option<String>,
    pub muted: Option<bool>,
    pub quiet: Option<bool>,
    pub keep_awake: Option<bool>,
    pub enabled: Option<bool>,
    pub zoom: Option<f64>,
    pub sleeping: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddTileResult {
    pub snapshot: Snapshot,
    pub limited: bool,
    pub tile_id: String,
}
