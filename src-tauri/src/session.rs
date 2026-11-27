#![allow(unused_variables)]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::logic::{
    self, aggregate_unread, clamp_zoom, display_unread, effective_plan, enforce, is_paused, is_pro_key,
    next_copy_name, normalize_url, notifications_blocked, now_ms, quiet_schedule_active, refresh_unread,
    theme_allowed, trial_ends_at, Plan, BASIC_LIMIT,
};
use crate::model::{
    brand, AddTile, AddTileResult, InboxItem, License, Model, Settings, Snapshot, Tile, TilePatch,
};

static SESSION: OnceLock<Mutex<Session>> = OnceLock::new();

pub struct Session {
    pub model: Model,
    pub path: PathBuf,
    pub root: PathBuf,
    pub dirty: bool,
    pub quitting: bool,
    pub overlay: bool,
    /// True only after we hid the shell to the tray. `is_visible()` is not reliable on Windows.
    pub shell_hidden: bool,
    /// Tiles whose page is not allowed on screen yet (first load, or a retry).
    pub holding: HashSet<String>,
    pub shot: Option<String>,
    pub autostart_error: Option<String>,
    last_payload: HashMap<String, (String, i64)>,
    last_rich: HashMap<String, i64>,
    last_notify: HashMap<String, i64>,
    last_notify_text: HashMap<String, (String, i64)>,
    /// Temporary route (e.g. "direct") when the configured proxy could not open the page.
    route_override: HashMap<String, String>,
    retried_direct: HashSet<String>,
    route_notes: HashMap<String, String>,
    pub assistant_open: bool,
}

#[derive(Deserialize)]
struct Report {
    id: String,
    token: String,
    kind: String,
    title: Option<String>,
    body: Option<String>,
    key: Option<String>,
    count: Option<u32>,
    #[serde(default)]
    need: Option<u32>,
    #[serde(default)]
    have: Option<u32>,
    #[serde(default)]
    host: Option<String>,
    #[serde(default)]
    nid: Option<String>,
    #[serde(default)]
    items: Option<Vec<InpageItem>>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    avatar: Option<String>,
    #[serde(default)]
    platform: Option<String>,
    #[serde(default)]
    protocol: Option<String>,
}

#[derive(Deserialize, Clone)]
struct InpageItem {
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    link: String,
    #[serde(default)]
    thread: String,
    #[serde(default)]
    unread: Option<u32>,
}

pub enum ReportEffect {
    None,
    Refit(String),
    FocusIndex(usize),
    ZoomBy { id: String, delta: f64 },
    ZoomSet { id: String, zoom: f64 },
    OpenSettings,
}

pub fn install(app: &AppHandle) -> Result<(), String> {
    crate::diag::line("install enter");
    let root = std::env::var("CHATNEST_STATE")
        .ok()
        .map(PathBuf::from)
        .unwrap_or(app.path().app_data_dir().map_err(|error| error.to_string())?);
    let path = if root.extension().and_then(|ext| ext.to_str()) == Some("json") {
        root
    } else {
        root.join("state.json")
    };
    let storage_root = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    fs::create_dir_all(&storage_root).map_err(|error| error.to_string())?;
    let mut model = load_model(&path);
    if model.trial_started_at == 0 {
        model.trial_started_at = now_ms();
    }
    if let Ok(theme) = std::env::var("CHATNEST_THEME") {
        if logic::theme_allowed(Plan::Pro, &theme) {
            model.theme = theme;
        }
    }
    let _ = enforce(&mut model, now_ms());
    if let Some(spec) = crate::publish::load_spec() {
        if model.tiles.is_empty() {
            let now = now_ms();
            let id = new_id();
            model.tiles.push(Tile {
                id: id.clone(),
                token: new_token(),
                catalog_id: spec.catalog_id,
                name: spec.name,
                url: spec.url,
                color: spec.color,
                icon: spec.icon,
                emoji: None,
                muted: false,
                quiet: false,
                keep_awake: true,
                zoom: 1.0,
                unread: 0,
                title_unread: 0,
                dom_unread: 0,
                dom_unread_at: 0,
                notify_unread: 0,
                last_used: now,
                sleeping: false,
                enabled: true,
                last_restart_at: 0,
                memory_mb: None,
                last_error: None,
                sample: false,
                proxy: Default::default(),
                popped: false,
            });
            model.active_id = Some(id);
        }
    }
    let mut cleared = 0u32;
    for tile in &mut model.tiles {
        if tile.unread != 0 || tile.title_unread != 0 || tile.dom_unread != 0 {
            cleared += 1;
        }
        tile.unread = 0;
        tile.title_unread = 0;
        tile.dom_unread = 0;
        tile.dom_unread_at = 0;
    }
    let shot = std::env::var("CHATNEST_SHOT").ok();
    let _ = SESSION.set(Mutex::new(Session {
            model,
            path,
            root: storage_root,
            dirty: true,
            quitting: false,
            overlay: false,
            shell_hidden: false,
            holding: HashSet::new(),
            shot,
            autostart_error: None,
            last_payload: HashMap::new(),
            last_rich: HashMap::new(),
            last_notify: HashMap::new(),
            last_notify_text: HashMap::new(),
            route_override: HashMap::new(),
            retried_direct: HashSet::new(),
            route_notes: HashMap::new(),
            assistant_open: false,
        }));
    {
        let mut session = lock();
        if session.dirty {
            if let Err(error) = save(&session.path, &session.model) {
                crate::diag::line(&format!("state save error {error}"));
            } else {
                session.dirty = false;
            }
        }
    }
    let (tile_count, active) = {
        let session = lock();
        (session.model.tiles.len(), session.model.active_id.clone().unwrap_or_default())
    };
    crate::diag::line(&format!("state loaded tiles={tile_count} cleared_unread={cleared} active={active}"));
    let _ = app;
    Ok(())
}

pub fn tile_unread(id: &str) -> Option<u32> {
    lock().model.tiles.iter().find(|tile| tile.id == id).map(|tile| tile.unread)
}

pub fn log_dir() -> Result<PathBuf, String> {
    Ok(lock().root.join("logs"))
}

pub fn set_shell_hidden(hidden: bool) {
    lock().shell_hidden = hidden;
}

pub fn shell_hidden() -> bool {
    lock().shell_hidden
}

fn load_model(path: &Path) -> Model {
    let Ok(text) = fs::read_to_string(path) else {
        return Model::fresh(now_ms());
    };
    match serde_json::from_str(&text) {
        Ok(model) => model,
        Err(error) => {
            let _ = fs::write(path.with_extension("json.bak"), text);
            eprintln!("chatnest state was unreadable ({error}); starting fresh");
            Model::fresh(now_ms())
        }
    }
}

fn try_session() -> Option<std::sync::MutexGuard<'static, Session>> {
    Some(
        SESSION
            .get()?
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()),
    )
}

fn lock() -> std::sync::MutexGuard<'static, Session> {
    try_session().expect("session")
}

pub fn publish(app: &AppHandle) -> Snapshot {
    let snapshot = {
        let mut session = lock();
        let now = now_ms();
        if enforce(&mut session.model, now) {
            session.dirty = true;
        }
        for tile in &mut session.model.tiles {
            let next = display_unread(tile, now);
            if tile.unread != next {
                tile.unread = next;
            }
        }
        if session.dirty {
            if let Err(error) = save(&session.path, &session.model) {
                eprintln!("chatnest save: {error}");
            } else {
                session.dirty = false;
            }
        }
        snapshot_of(&session)
    };
    if let Some(window) = app.get_window("main") {
        let _ = window.set_title(&window_title(&snapshot));
    }
    crate::tray::refresh(app, &snapshot);
    crate::notify::refresh_badges(app, aggregate_unread(&snapshot.tiles));
    let _ = app.emit("state", &snapshot);
    snapshot
}

fn save(path: &Path, model: &Model) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(model).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text).map_err(|error| error.to_string())?;
    fs::rename(&temporary, path).map_err(|error| error.to_string())?;
    Ok(())
}

fn snapshot_of(session: &Session) -> Snapshot {
    let now = now_ms();
    let (weekday, minutes) = logic::local_clock();
    let plan = effective_plan(&session.model.license, session.model.trial_started_at, now);
    let mut tiles = session.model.tiles.clone();
    for tile in &mut tiles {
        refresh_unread(tile, now);
    }
    Snapshot {
        tiles,
        active_id: session.model.active_id.clone(),
        theme: session.model.theme.clone(),
        settings: session.model.settings.clone(),
        license: session.model.license.clone(),
        trial_started_at: session.model.trial_started_at,
        plan: plan.as_str().to_string(),
        trial_ends_at: trial_ends_at(session.model.trial_started_at),
        quiet_now: quiet_schedule_active(&session.model.settings, weekday, minutes),
        paused: is_paused(&session.model.settings, now),
        brand_name: if crate::publish::requested() {
            session.model.tiles.first().map(|tile| tile.name.clone()).unwrap_or_else(|| brand().name.clone())
        } else {
            brand().name.clone()
        },
        version: brand().version.clone(),
        desktop: true,
        shot: session.shot.clone(),
        basic_limit: BASIC_LIMIT,
        autostart_error: session.autostart_error.clone(),
        inbox: session.model.inbox.clone(),
        inbox_unread: session.model.inbox.iter().filter(|item| !item.read).count() as u32,
        ai_has_key: crate::vault::get("ai").is_some_and(|key| !key.is_empty()),
        assistant_open: session.assistant_open,
        route_note: session.model.active_id.as_ref().and_then(|id| session.route_notes.get(id).cloned()),
        standalone: crate::publish::requested(),
        accounts: crate::accounts::list(&session.model.tiles, &session.model.accounts),
        protocol_notes: crate::accounts::protocol_notes(),
    }
}

pub fn window_title(snapshot: &Snapshot) -> String {
    let count = aggregate_unread(&snapshot.tiles);
    if count > 0 {
        format!("{} ({count})", snapshot.brand_name)
    } else {
        snapshot.brand_name.clone()
    }
}

pub fn profile_dir(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    if !id.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return Err("Invalid tile id.".into());
    }
    let root = lock().root.join("profiles").join(id);
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    Ok(root)
}

pub fn overlay_open(app: &AppHandle) -> bool {
    lock().overlay
}

pub fn set_overlay(app: &AppHandle, open: bool) {
    lock().overlay = open;
}

pub fn hold(app: &AppHandle, id: &str) {
    lock().holding.insert(id.to_string());
}

/// Drops the hold. True when this tile was actually waiting.
pub fn release_hold(app: &AppHandle, id: &str) -> bool {
    lock().holding.remove(id)
}

pub fn is_held(app: &AppHandle, id: &str) -> bool {
    lock().holding.contains(id)
}

pub fn is_quitting(app: &AppHandle) -> bool {
    lock().quitting
}

pub fn set_quitting(app: &AppHandle, quitting: bool) {
    lock().quitting = quitting;
}

pub fn close_to_tray(app: &AppHandle) -> bool {
    if crate::publish::requested() {
        return false;
    }
    lock().model.settings.close_to_tray
}

pub fn shot(app: &AppHandle) -> Option<String> {
    lock().shot.clone()
}

#[derive(Clone)]
pub struct TileBrief {
    pub id: String,
    pub url: String,
    pub token: String,
    pub zoom: f64,
    pub name: String,
    pub emoji: Option<String>,
    pub enabled: bool,
    pub sleeping: bool,
    pub keep_awake: bool,
    pub active: bool,
    pub failed: bool,
    pub proxy: crate::model::TileProxy,
    pub popped: bool,
}

pub fn briefs(app: &AppHandle) -> Vec<TileBrief> {
    let session = lock();
    let active = session.model.active_id.clone();
    session
        .model
        .tiles
        .iter()
        .map(|tile| TileBrief {
            id: tile.id.clone(),
            url: tile.url.clone(),
            token: tile.token.clone(),
            zoom: tile.zoom,
            name: tile.name.clone(),
            emoji: tile.emoji.clone(),
            enabled: tile.enabled,
            sleeping: tile.sleeping,
            keep_awake: tile.keep_awake,
            active: active.as_deref() == Some(tile.id.as_str()),
            failed: tile.last_error.is_some(),
            proxy: tile.proxy.clone(),
            popped: tile.popped,
        })
        .collect()
}

pub fn brief(app: &AppHandle, id: &str) -> Option<TileBrief> {
    briefs(app).into_iter().find(|tile| tile.id == id)
}

pub fn id_at(app: &AppHandle, index: usize) -> Option<String> {
    lock().model.tiles.get(index).map(|tile| tile.id.clone())
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn active_id() -> Option<String> {
    lock().model.active_id.clone()
}

pub fn tile_name(app: &AppHandle, id: &str) -> String {
    lock()
        .model
        .tiles
        .iter()
        .find(|tile| tile.id == id)
        .map(|tile| tile.name.clone())
        .unwrap_or_else(|| "App".into())
}

pub fn set_memory(app: &AppHandle, id: &str, memory: Option<u64>) -> bool {
    let mut session = lock();
    let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) else {
        return false;
    };
    if tile.memory_mb == memory {
        return false;
    }
    tile.memory_mb = memory;
    true
}

pub fn mark_error(app: &AppHandle, id: &str, message: String) {
    let mut session = lock();
    if let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) {
        tile.last_error = Some(message);
        session.dirty = true;
    }
}

pub fn clear_error(app: &AppHandle, id: &str) -> bool {
    let mut session = lock();
    let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) else {
        return false;
    };
    if tile.last_error.take().is_some() {
        session.dirty = true;
        true
    } else {
        false
    }
}

pub struct TickPlan {
    pub sleep: Vec<String>,
    pub memory: Vec<String>,
    pub limit_mb: u64,
    pub changed: bool,
}

pub fn prepare_tick(app: &AppHandle, window_open: bool) -> TickPlan {
    let mut session = lock();
    let now = now_ms();
    let active = session.model.active_id.clone();
    let sleep_minutes = session.model.settings.sleep_minutes;
    let limit = session.model.settings.memory_limit_mb;
    let mut sleep = Vec::new();
    let mut memory = Vec::new();
    let mut changed = false;
    for tile in &mut session.model.tiles {
        let before = tile.unread;
        refresh_unread(tile, now);
        if tile.unread != before {
            changed = true;
        }
        if !tile.enabled || tile.sleeping {
            continue;
        }
        let is_active = active.as_deref() == Some(tile.id.as_str());
        if sleep_minutes > 0 && !tile.keep_awake && !is_active && now - tile.last_used > i64::from(sleep_minutes) * 60_000 {
            tile.sleeping = true;
            tile.memory_mb = None;
            sleep.push(tile.id.clone());
            changed = true;
            continue;
        }
        let background = !window_open || !is_active;
        if background && limit > 0 && now - tile.last_restart_at > 10 * 60_000 {
            memory.push(tile.id.clone());
        }
    }
    if changed {
        session.dirty = true;
    }
    TickPlan {
        sleep,
        memory,
        limit_mb: limit,
        changed,
    }
}

pub fn mark_restart(app: &AppHandle, id: &str) {
    let mut session = lock();
    if let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) {
        tile.last_restart_at = now_ms();
        tile.memory_mb = None;
        session.dirty = true;
    }
}

pub fn get_state(app: &AppHandle) -> Snapshot {
    let session = lock();
    snapshot_of(&session)
}

pub fn add_tile(app: &AppHandle, input: AddTile) -> Result<(AddTileResult, bool), String> {
    let url = normalize_url(&input.url)?;
    let mut session = lock();
    let now = now_ms();
    enforce(&mut session.model, now);
    let plan = effective_plan(&session.model.license, session.model.trial_started_at, now);
    let enabled_count = session.model.tiles.iter().filter(|tile| tile.enabled).count();
    let limited = plan == Plan::Basic && enabled_count >= BASIC_LIMIT;
    let base = {
        let trimmed = input.name.trim();
        if trimmed.is_empty() {
            "Website".to_string()
        } else {
            trimmed.chars().take(60).collect()
        }
    };
    let existing: Vec<String> = session.model.tiles.iter().map(|tile| tile.name.clone()).collect();
    let name = next_copy_name(&base, &existing);
    let id = new_id();
    let tile = Tile {
        id: id.clone(),
        token: new_token(),
        catalog_id: input.catalog_id,
        name,
        url,
        color: input.color,
        icon: input.icon,
        emoji: clean_emoji(input.emoji),
        muted: false,
        quiet: input.quiet,
        keep_awake: input.keep_awake,
        zoom: 1.0,
        unread: 0,
        title_unread: 0,
        dom_unread: 0,
        dom_unread_at: 0,
        notify_unread: 0,
        last_used: now,
        sleeping: limited,
        enabled: !limited,
        last_restart_at: 0,
        memory_mb: None,
        last_error: None,
        sample: false,
        proxy: Default::default(),
        popped: false,
    };
    let wake = tile.enabled;
    if wake {
        session.model.active_id = Some(id.clone());
    }
    session.model.tiles.push(tile);
    session.dirty = true;
    drop(session);
    let snapshot = publish(app);
    Ok((
        AddTileResult {
            limited,
            tile_id: id,
            snapshot,
        },
        wake,
    ))
}

pub fn remove_tile(app: &AppHandle, id: &str) -> Result<Option<String>, String> {
    let mut session = lock();
    let before = session.model.tiles.len();
    session.model.tiles.retain(|tile| tile.id != id);
    if session.model.tiles.len() == before {
        return Err("That tile is already gone.".into());
    }
    if session.model.active_id.as_deref() == Some(id) {
        session.model.active_id = session
            .model
            .tiles
            .iter()
            .find(|tile| tile.enabled)
            .map(|tile| tile.id.clone());
    }
    session.dirty = true;
    let next = session.model.active_id.clone();
    drop(session);
    let _ = fs::remove_dir_all(profile_dir(app, id).unwrap_or_else(|_| PathBuf::new()));
    Ok(next)
}

pub fn reorder(app: &AppHandle, ids: Vec<String>) {
    let mut session = lock();
    let current = std::mem::take(&mut session.model.tiles);
    let mut used = std::collections::HashSet::new();
    let mut next = Vec::new();
    for id in &ids {
        if let Some(tile) = current.iter().find(|tile| &tile.id == id) {
            if used.insert(tile.id.clone()) {
                next.push(tile.clone());
            }
        }
    }
    for tile in current {
        if !used.contains(&tile.id) {
            next.push(tile);
        }
    }
    session.model.tiles = next;
    session.dirty = true;
}

pub fn is_popped(id: &str) -> bool {
    lock().model.tiles.iter().any(|tile| tile.id == id && tile.popped)
}

pub fn set_popped(app: &AppHandle, id: &str, popped: bool) -> Result<(), String> {
    let mut session = lock();
    let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) else {
        return Err("That tile is already gone.".into());
    };
    tile.popped = popped;
    session.dirty = true;
    let _ = app;
    Ok(())
}

/// The tile that should fill the main pane (never a popped-out window).
pub fn pane_id() -> Option<String> {
    let session = lock();
    if let Some(id) = &session.model.active_id {
        if session.model.tiles.iter().any(|tile| tile.id == *id && !tile.popped && tile.enabled && !tile.sleeping) {
            return Some(id.clone());
        }
    }
    session
        .model
        .tiles
        .iter()
        .find(|tile| !tile.popped && tile.enabled && !tile.sleeping)
        .map(|tile| tile.id.clone())
}

pub fn focus(app: &AppHandle, id: &str) -> Result<(), String> {
    let mut session = lock();
    let now = now_ms();
    let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) else {
        return Err("That tile is already gone.".into());
    };
    if !tile.enabled {
        return Err("limit".into());
    }
    tile.sleeping = false;
    tile.last_used = now;
    if tile.notify_unread > 0 {
        tile.notify_unread = 0;
        tile.unread = display_unread(tile, now);
    }
    session.model.active_id = Some(id.to_string());
    session.overlay = false;
    session.dirty = true;
    Ok(())
}

pub fn update_tile(app: &AppHandle, id: &str, patch: TilePatch) -> Result<UpdateEffect, String> {
    let mut session = lock();
    let now = now_ms();
    let plan = effective_plan(&session.model.license, session.model.trial_started_at, now);
    let enabled_count = session.model.tiles.iter().filter(|tile| tile.enabled).count();
    let Some(tile) = session.model.tiles.iter_mut().find(|tile| tile.id == id) else {
        return Err("That tile is already gone.".into());
    };
    let mut effect = UpdateEffect::default();
    if let Some(name) = patch.name {
        let trimmed: String = name.trim().chars().take(60).collect();
        if !trimmed.is_empty() {
            tile.name = trimmed;
        }
    }
    if let Some(url) = patch.url {
        let normalized = normalize_url(&url)?;
        if normalized != tile.url {
            tile.url = normalized;
            effect.recreate = true;
        }
    }
    if let Some(emoji) = patch.emoji {
        tile.emoji = clean_emoji(Some(emoji));
    }
    if let Some(muted) = patch.muted {
        tile.muted = muted;
    }
    if let Some(quiet) = patch.quiet {
        tile.quiet = quiet;
    }
    if let Some(keep) = patch.keep_awake {
        tile.keep_awake = keep;
    }
    if let Some(zoom) = patch.zoom {
        tile.zoom = clamp_zoom(zoom);
        effect.zoom = Some(tile.zoom);
    }
    if let Some(sleeping) = patch.sleeping {
        tile.sleeping = sleeping;
        if sleeping {
            effect.close = true;
        } else {
            effect.recreate = true;
            tile.last_used = now;
        }
    }
    if let Some(enabled) = patch.enabled {
        if enabled && !tile.enabled && plan == Plan::Basic && enabled_count >= BASIC_LIMIT {
            return Err("limit".into());
        }
        tile.enabled = enabled;
        if !enabled {
            tile.sleeping = true;
            effect.close = true;
        }
    }
    session.dirty = true;
    Ok(effect)
}

#[derive(Default)]
pub struct UpdateEffect {
    pub recreate: bool,
    pub close: bool,
    pub zoom: Option<f64>,
}

pub fn swap_slots(app: &AppHandle, enable_id: &str, disable_id: &str) -> Result<(), String> {
    let mut session = lock();
    let now = now_ms();
    if !session.model.tiles.iter().any(|tile| tile.id == enable_id)
        || !session.model.tiles.iter().any(|tile| tile.id == disable_id)
    {
        return Err("Pick two tiles that are still in the sidebar.".into());
    }
    for tile in &mut session.model.tiles {
        if tile.id == disable_id {
            tile.enabled = false;
            tile.sleeping = true;
        } else if tile.id == enable_id {
            tile.enabled = true;
            tile.sleeping = false;
            tile.last_used = now;
            tile.last_error = None;
        }
    }
    session.model.active_id = Some(enable_id.to_string());
    session.overlay = false;
    session.dirty = true;
    Ok(())
}

pub fn set_theme(app: &AppHandle, theme: String) -> Result<(), String> {
    let mut session = lock();
    let now = now_ms();
    let plan = effective_plan(&session.model.license, session.model.trial_started_at, now);
    if !theme_allowed(plan, &theme) {
        return Err("theme".into());
    }
    session.model.theme = theme;
    session.dirty = true;
    Ok(())
}

pub fn update_settings(app: &AppHandle, settings: Settings) -> Result<(), String> {
    if logic::parse_hhmm(&settings.quiet_start).is_none() || logic::parse_hhmm(&settings.quiet_end).is_none() {
        return Err("Quiet hours need times like 19:00 and 08:00.".into());
    }
    let mut session = lock();
    let mut settings = settings;
    settings.sleep_minutes = settings.sleep_minutes.min(24 * 60);
    settings.memory_limit_mb = settings.memory_limit_mb.clamp(256, 8192);
    session.model.settings = settings;
    session.dirty = true;
    Ok(())
}

pub fn settings_launch(app: &AppHandle) -> bool {
    lock().model.settings.launch_at_startup
}

pub fn set_autostart_error(app: &AppHandle, error: Option<String>) {
    let mut session = lock();
    if error.is_some() {
        session.model.settings.launch_at_startup = false;
        session.dirty = true;
    }
    session.autostart_error = error;
}

pub fn set_pause(app: &AppHandle, mode: &str) -> Result<(), String> {
    let mut session = lock();
    let now = now_ms();
    match mode {
        "off" => {
            session.model.settings.pause_indefinite = false;
            session.model.settings.pause_until = None;
        }
        "hour" => {
            session.model.settings.pause_indefinite = false;
            session.model.settings.pause_until = Some(now + 60 * 60 * 1000);
        }
        "toggle" => {
            if is_paused(&session.model.settings, now) {
                session.model.settings.pause_indefinite = false;
                session.model.settings.pause_until = None;
            } else {
                session.model.settings.pause_indefinite = true;
                session.model.settings.pause_until = None;
            }
        }
        _ => return Err("Unknown pause mode.".into()),
    }
    session.dirty = true;
    Ok(())
}

pub fn activate(app: &AppHandle, key: String) -> Result<(), String> {
    if !is_pro_key(&key, &brand().license_prefix) {
        return Err(format!(
            "That key is not recognized. Offline keys start with {}.",
            brand().license_prefix
        ));
    }
    let mut session = lock();
    session.model.license = License {
        pro: true,
        key: Some(key.trim().to_string()),
    };
    session.dirty = true;
    drop(session);
    let _ = enforce(&mut lock().model, now_ms());
    Ok(())
}

pub fn deactivate(app: &AppHandle) {
    let mut session = lock();
    session.model.license = License::default();
    session.dirty = true;
}

pub fn end_trial(app: &AppHandle) {
    let mut session = lock();
    session.model.trial_started_at = now_ms() - 31 * 24 * 60 * 60 * 1000;
    session.dirty = true;
}

pub fn restore_trial(app: &AppHandle) {
    let mut session = lock();
    session.model.trial_started_at = now_ms();
    session.dirty = true;
}

pub fn handle_title(app: &AppHandle, id: &str, title: &str) -> ReportEffect {
    if let Some(payload) = decode_bus(title) {
        return handle_report(app, &payload);
    }
    let Some(count) = logic::parse_unread_title(title) else {
        if title.trim().is_empty() {
            return ReportEffect::None;
        }
        return set_title_unread(app, id, 0);
    };
    set_title_unread(app, id, count)
}

fn set_title_unread(app: &AppHandle, id: &str, count: u32) -> ReportEffect {
    let mut session = lock();
    let now = now_ms();
    let (weekday, minutes) = logic::local_clock();
    let settings = session.model.settings.clone();
    let Some(index) = session.model.tiles.iter().position(|tile| tile.id == id) else {
        return ReportEffect::None;
    };
    if session.model.tiles[index].title_unread == count {
        return ReportEffect::None;
    }
    let previous = display_unread(&session.model.tiles[index], now);
    if count == 0 && session.model.tiles[index].title_unread > 0 {
        // The site says everything is read (e.g. read on the phone): drop toast counts too.
        session.model.tiles[index].notify_unread = 0;
    }
    session.model.tiles[index].title_unread = count;
    refresh_unread(&mut session.model.tiles[index], now);
    let current = session.model.tiles[index].unread;
    let blocked = notifications_blocked(&settings, &session.model.tiles[index], now, weekday, minutes);
    let name = session.model.tiles[index].name.clone();
    let emoji = session.model.tiles[index].emoji.clone();
    session.dirty = true;
    let should_notify = current > previous && !blocked && recently_rich(&session, id, now);
    drop(session);
    if should_notify {
        let label = match emoji {
            Some(emoji) => format!("{emoji} {name}"),
            None => name,
        };
        notify(app, id, &label, &format!("{current} unread"));
    }
    ReportEffect::None
}

fn recently_rich(session: &Session, id: &str, now: i64) -> bool {
    session
        .last_rich
        .get(id)
        .map(|stamp| now - stamp > 4_000)
        .unwrap_or(true)
}

pub fn handle_report(app: &AppHandle, raw: &str) -> ReportEffect {
    let Ok(report) = serde_json::from_str::<Report>(raw) else {
        return ReportEffect::None;
    };
    let mut session = lock();
    let now = now_ms();
    let duplicate = session
        .last_payload
        .get(&report.id)
        .map(|(payload, stamp)| payload == raw && now - stamp < 800)
        .unwrap_or(false);
    if duplicate {
        return ReportEffect::None;
    }
    let known = session
        .model
        .tiles
        .iter()
        .any(|tile| tile.id == report.id && tile.token == report.token);
    if !known {
        return ReportEffect::None;
    }
    session.last_payload.insert(report.id.clone(), (raw.to_string(), now));
    match report.kind.as_str() {
        "notification" => {
            drop(session);
            let heading = report.title.unwrap_or_default();
            let body = report.body.unwrap_or_default();
            crate::notify::incoming(app, &report.id, &heading, &body, report.nid, "page");
            ReportEffect::None
        }
        "inpage" => {
            let id = report.id.clone();
            let items = report.items.unwrap_or_default();
            drop(session);
            inbox_upsert_inpage(app, &id, &items);
            ReportEffect::None
        }
        "dom" => {
            let Some(count) = report.count else {
                return ReportEffect::None;
            };
            let (weekday, minutes) = logic::local_clock();
            let settings = session.model.settings.clone();
            let Some(index) = session.model.tiles.iter().position(|tile| tile.id == report.id) else {
                return ReportEffect::None;
            };
            let previous = display_unread(&session.model.tiles[index], now);
            session.model.tiles[index].dom_unread = count.min(9999);
            session.model.tiles[index].dom_unread_at = now;
            refresh_unread(&mut session.model.tiles[index], now);
            let current = session.model.tiles[index].unread;
            let blocked = notifications_blocked(&settings, &session.model.tiles[index], now, weekday, minutes);
            let name = session.model.tiles[index].name.clone();
            let id = session.model.tiles[index].id.clone();
            if current != previous {
                session.dirty = true;
            }
            let notify_now = current > previous && !blocked && recently_rich(&session, &id, now);
            drop(session);
            if notify_now {
                notify(app, &id, &name, &format!("{current} unread"));
            }
            ReportEffect::None
        }
        "overflow" => {
            drop(session);
            let (Some(need), Some(host)) = (report.need, report.host) else {
                return ReportEffect::None;
            };
            crate::diag::line(&format!("overflow {} host={host} need={need} have={:?}", report.id, report.have));
            if report.have.unwrap_or(0) < 320 {
                return ReportEffect::None;
            }
            if crate::fit::report(&report.id, &host, need, report.have.unwrap_or(0)) {
                return ReportEffect::Refit(report.id);
            }
            ReportEffect::None
        }
        "page" => {
            drop(session);
            if let Some(host) = report.host {
                crate::fit::page_host(&report.id, &host);
                return ReportEffect::Refit(report.id);
            }
            ReportEffect::None
        }
        "identity" | "saml" => {
            let tile_id = report.id.clone();
            let platform = report.platform.unwrap_or_default();
            let name = report.name.unwrap_or_default();
            let email = report.email.unwrap_or_default();
            let avatar = report.avatar.unwrap_or_default();
            let protocol = if report.kind == "saml" {
                "saml-site".to_string()
            } else {
                let proto = report.protocol.unwrap_or_default();
                if proto.is_empty() { "cookie".into() } else { proto }
            };
            drop(session);
            if crate::accounts::upsert_identity(&tile_id, &platform, &name, &email, &avatar, &protocol) {
                let _ = crate::session::publish(app);
            }
            ReportEffect::None
        }
        "hotkey" => {
            let key = report.key.unwrap_or_default();
            let id = report.id.clone();
            drop(session);
            match key.as_str() {
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    let index = key.parse::<usize>().unwrap_or(1) - 1;
                    ReportEffect::FocusIndex(index)
                }
                "+" | "=" => ReportEffect::ZoomBy { id, delta: 0.1 },
                "-" | "_" => ReportEffect::ZoomBy { id, delta: -0.1 },
                "0" => ReportEffect::ZoomSet { id, zoom: 1.0 },
                "," => ReportEffect::OpenSettings,
                _ => ReportEffect::None,
            }
        }
        _ => ReportEffect::None,
    }
}

/// Should a page notification for this tile reach the desktop? Applies mute, pause and
/// quiet hours, drops an identical repeat within 1.2 s, and counts it on the tile's
/// badge when the tile is not in front. Returns the toast heading and the sound flag.
pub fn notification_gate(id: &str, content: &str, in_front: bool) -> Option<(String, bool)> {
    let mut session = lock();
    let now = now_ms();
    let (weekday, minutes) = logic::local_clock();
    let settings = session.model.settings.clone();
    let index = session.model.tiles.iter().position(|tile| tile.id == id)?;
    let fingerprint = format!("{id}|{content}");
    let repeat = session.last_notify_text.get(id).is_some_and(|(text, stamp)| *text == fingerprint && now - stamp < 1_200);
    if repeat {
        return None;
    }
    session.last_notify_text.insert(id.to_string(), (fingerprint, now));
    session.last_notify.insert(id.to_string(), now);
    session.last_rich.insert(id.to_string(), now);
    if !in_front {
        let tile = &mut session.model.tiles[index];
        tile.notify_unread = (tile.notify_unread + 1).min(999);
        tile.unread = display_unread(tile, now);
        session.dirty = true;
    }
    let tile = &session.model.tiles[index];
    if notifications_blocked(&settings, tile, now, weekday, minutes) {
        return None;
    }
    let label = match &tile.emoji {
        Some(emoji) => format!("{emoji} {}", tile.name),
        None => tile.name.clone(),
    };
    Some((label, settings.notify_sound))
}

pub fn tile_zoom(id: &str) -> Option<f64> {
    lock().model.tiles.iter().find(|tile| tile.id == id).map(|tile| tile.zoom)
}

pub fn fit_width_enabled() -> bool {
    lock().model.settings.fit_width
}

pub fn ai_settings() -> (bool, String, String) {
    let settings = lock().model.settings.clone();
    (settings.ai_enabled, settings.ai_base_url, settings.ai_model)
}

pub fn set_ai_key(key: &str) -> Result<(), String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        crate::vault::delete("ai");
    } else {
        crate::vault::set("ai", trimmed)?;
    }
    Ok(())
}

pub fn assistant_open() -> bool {
    lock().assistant_open
}

pub fn set_assistant(open: bool) {
    lock().assistant_open = open;
    crate::tiles::ASSISTANT_OPEN.store(open, std::sync::atomic::Ordering::Relaxed);
}

pub fn route_override(id: &str) -> Option<String> {
    try_session()?.route_override.get(id).cloned()
}

pub fn set_route_override(id: &str, mode: Option<&str>) {
    let mut session = lock();
    match mode {
        Some(mode) => {
            session.route_override.insert(id.to_string(), mode.to_string());
        }
        None => {
            session.route_override.remove(id);
            session.route_notes.remove(id);
        }
    }
}

pub fn should_retry_direct(id: &str) -> bool {
    let mut session = lock();
    let Some(tile) = session.model.tiles.iter().find(|tile| tile.id == id) else { return false };
    if tile.proxy.mode != "system" {
        return false;
    }
    if session.route_override.get(id).is_some() || session.retried_direct.contains(id) {
        return false;
    }
    session.retried_direct.insert(id.to_string());
    true
}

pub fn note_route(id: &str, text: &str) {
    lock().route_notes.insert(id.to_string(), text.to_string());
}

pub fn route_note(id: &str) -> Option<String> {
    lock().route_notes.get(id).cloned()
}

pub fn inbox_push(id: &str, title: &str, body: &str, source: &str) {
    inbox_push_full(id, title, body, source, "", "");
}

fn inbox_push_full(id: &str, title: &str, body: &str, source: &str, link: &str, thread: &str) {
    let mut session = lock();
    let Some(tile) = session.model.tiles.iter().find(|tile| tile.id == id).cloned() else { return };
    let title: String = title.chars().take(160).collect();
    let body: String = body.chars().take(400).collect();
    let link: String = link.chars().take(500).collect();
    let thread: String = thread.chars().take(200).collect();
    // Collapse an identical notification that arrived by two paths (page shim + WebView2).
    if session.model.inbox.iter().any(|item| {
        item.tile_id == id && item.title == title && item.body == body && now_ms() - item.at < 2_000
    }) {
        return;
    }
    let item = InboxItem {
        id: format!("n{:x}{:x}", now_ms(), session.model.inbox.len()),
        tile_id: tile.id,
        tile_name: tile.name,
        color: tile.color,
        icon: tile.icon,
        catalog_id: tile.catalog_id,
        title,
        body,
        at: now_ms(),
        read: false,
        source: source.into(),
        link,
        thread,
    };
    session.model.inbox.insert(0, item);
    session.model.inbox.truncate(300);
    session.dirty = true;
}

fn inpage_fingerprint(tile_id: &str, item: &InpageItem) -> String {
    if !item.thread.is_empty() {
        format!("{tile_id}|t|{}", item.thread)
    } else {
        format!("{tile_id}|m|{}|{}", item.title, item.body)
    }
}

/// Merge visible in-app threads from a tile adapter into the inbox.
/// New or changed unread threads are added; existing rows are updated in place.
/// Does not toast (the Notification API path still does); the messages page and
/// unread badge pick these up through the same persisted inbox.
fn inbox_upsert_inpage(app: &AppHandle, id: &str, items: &[InpageItem]) {
    let mut added = 0u32;
    {
        let mut session = lock();
        let Some(tile) = session.model.tiles.iter().find(|tile| tile.id == id).cloned() else { return };
        let now = now_ms();
        for incoming in items.iter().take(40) {
            let title: String = incoming.title.chars().take(160).collect();
            let body: String = incoming.body.chars().take(400).collect();
            if title.is_empty() && body.is_empty() {
                continue;
            }
            let unread = incoming.unread.unwrap_or(1);
            let fp = inpage_fingerprint(id, incoming);
            if let Some(existing) = session.model.inbox.iter_mut().find(|item| {
                inpage_fingerprint(&item.tile_id, &InpageItem {
                    title: item.title.clone(),
                    body: item.body.clone(),
                    link: item.link.clone(),
                    thread: item.thread.clone(),
                    unread: None,
                }) == fp
            }) {
                let changed = existing.body != body || existing.title != title;
                if changed {
                    existing.title = title;
                    existing.body = body;
                    existing.link = incoming.link.chars().take(500).collect();
                    existing.at = now;
                    if unread > 0 {
                        existing.read = false;
                    }
                    session.dirty = true;
                }
                continue;
            }
            if unread == 0 {
                continue;
            }
            let n = session.model.inbox.len();
            session.model.inbox.insert(0, InboxItem {
                id: format!("n{:x}{:x}", now, n),
                tile_id: tile.id.clone(),
                tile_name: tile.name.clone(),
                color: tile.color.clone(),
                icon: tile.icon.clone(),
                catalog_id: tile.catalog_id.clone(),
                title,
                body,
                at: now,
                read: false,
                source: "inpage".into(),
                link: incoming.link.chars().take(500).collect(),
                thread: incoming.thread.chars().take(200).collect(),
            });
            added += 1;
        }
        session.model.inbox.truncate(300);
        if added > 0 {
            session.dirty = true;
        }
    }
    if added > 0 {
        let _ = publish(app);
    }
}

/// Mark a message read, focus its tile, and ask the page to open the thread when a link exists.
pub fn inbox_open(_app: &AppHandle, id: &str) -> Option<(String, String, String)> {
    inbox_mark(Some(id), true);
    let session = lock();
    let item = session.model.inbox.iter().find(|item| item.id == id)?;
    Some((item.tile_id.clone(), item.link.clone(), item.thread.clone()))
}

pub fn inbox_mark(id: Option<&str>, read: bool) {
    let mut session = lock();
    for item in &mut session.model.inbox {
        if id.map(|want| want == item.id).unwrap_or(true) {
            item.read = read;
        }
    }
    session.dirty = true;
}

pub fn inbox_clear() {
    let mut session = lock();
    session.model.inbox.clear();
    session.dirty = true;
}

pub fn inbox_items() -> Vec<crate::model::InboxItem> {
    lock().model.inbox.clone()
}

pub fn inbox_unread_items() -> Vec<(String, String, String)> {
    lock()
        .model
        .inbox
        .iter()
        .filter(|item| !item.read)
        .map(|item| (item.tile_name.clone(), item.title.clone(), item.body.clone()))
        .collect()
}

pub fn bump_zoom(app: &AppHandle, id: &str, delta: f64) -> Option<f64> {
    let mut session = lock();
    let tile = session.model.tiles.iter_mut().find(|tile| tile.id == id)?;
    tile.zoom = clamp_zoom(tile.zoom + delta);
    let zoom = tile.zoom;
    session.dirty = true;
    Some(zoom)
}

pub fn assign_zoom(app: &AppHandle, id: &str, zoom: f64) -> Option<f64> {
    let mut session = lock();
    let tile = session.model.tiles.iter_mut().find(|tile| tile.id == id)?;
    tile.zoom = clamp_zoom(zoom);
    let zoom = tile.zoom;
    session.dirty = true;
    Some(zoom)
}

fn notify(app: &AppHandle, id: &str, title: &str, body: &str) {
    crate::notify::count_toast(app, id, title, body);
}

fn clean_emoji(emoji: Option<String>) -> Option<String> {
    emoji.and_then(|value| {
        let trimmed: String = value.trim().chars().take(8).collect();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn new_id() -> String {
    format!("t{:x}{:x}", now_ms(), std::process::id())
}

fn new_token() -> String {
    format!("{:x}{:x}", now_ms().rotate_left(7), std::process::id().wrapping_mul(17))
}

fn decode_bus(title: &str) -> Option<String> {
    let rest = title.trim().strip_prefix('\u{2060}')?.strip_prefix("CN|")?;
    let bytes = decode_hex(rest)?;
    String::from_utf8(bytes).ok()
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    if value.len() % 2 != 0 || value.len() > 8_000 {
        return None;
    }
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(value.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let high = hex_val(bytes[index])?;
        let low = hex_val(bytes[index + 1])?;
        out.push((high << 4) | low);
        index += 2;
    }
    Some(out)
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Store a tile's network route. Returns the previous route so the caller knows
/// whether the webview has to be rebuilt.
pub fn set_proxy(app: &AppHandle, id: &str, proxy: crate::model::TileProxy) -> Result<crate::model::TileProxy, String> {
    let mut session = lock();
    let tile = session
        .model
        .tiles
        .iter_mut()
        .find(|tile| tile.id == id)
        .ok_or_else(|| "That tile is already gone.".to_string())?;
    let before = std::mem::replace(&mut tile.proxy, proxy);
    tile.last_error = None;
    session.dirty = true;
    Ok(before)
}

pub fn tile_proxy(id: &str) -> Option<crate::model::TileProxy> {
    lock().model.tiles.iter().find(|tile| tile.id == id).map(|tile| tile.proxy.clone())
}

pub fn tile_error(id: &str) -> Option<String> {
    lock().model.tiles.iter().find(|tile| tile.id == id).and_then(|tile| tile.last_error.clone())
}


pub fn upsert_account(account: crate::model::AuthAccount) {
    let mut session = lock();
    if let Some(existing) = session.model.accounts.iter_mut().find(|item| item.id == account.id) {
        *existing = account;
    } else {
        session.model.accounts.insert(0, account);
    }
    session.dirty = true;
}

pub fn touch_account(id: &str, status: &str) {
    let mut session = lock();
    if let Some(existing) = session.model.accounts.iter_mut().find(|item| item.id == id) {
        existing.status = status.to_string();
        existing.has_token = status == "signed_in" && existing.has_token;
        if status != "signed_in" {
            existing.has_token = crate::vault::take("oauth", id).is_some();
        }
        existing.updated_at = now_ms();
        session.dirty = true;
    }
}

pub fn remove_account(id: &str) {
    let mut session = lock();
    let before = session.model.accounts.len();
    session.model.accounts.retain(|item| item.id != id);
    if session.model.accounts.len() != before {
        session.dirty = true;
    }
}

pub fn upsert_cookie_identity(tile_id: &str, platform: &str, name: &str, email: &str, avatar: &str, protocol: &str) -> bool {
    let mut session = lock();
    let catalog_id = session
        .model
        .tiles
        .iter()
        .find(|tile| tile.id == tile_id)
        .map(|tile| tile.catalog_id.clone())
        .unwrap_or_default();
    let now = now_ms();
    if let Some(existing) = session
        .model
        .accounts
        .iter_mut()
        .find(|item| item.tile_id.as_deref() == Some(tile_id))
    {
        let mut changed = false;
        if !platform.is_empty() && existing.platform != platform {
            existing.platform = platform.to_string();
            changed = true;
        }
        if !name.is_empty() && existing.name != name {
            existing.name = name.to_string();
            changed = true;
        }
        if !email.is_empty() && existing.email != email {
            existing.email = email.to_string();
            changed = true;
        }
        if !avatar.is_empty() && existing.avatar != avatar {
            existing.avatar = avatar.to_string();
            changed = true;
        }
        if !protocol.is_empty() && existing.protocol != protocol {
            existing.protocol = protocol.to_string();
            changed = true;
        }
        if existing.status != "signed_in" {
            existing.status = "signed_in".into();
            changed = true;
        }
        if changed {
            existing.updated_at = now;
            session.dirty = true;
        }
        return changed;
    }
    session.model.accounts.insert(
        0,
        crate::model::AuthAccount {
            id: format!("c{tile_id}"),
            tile_id: Some(tile_id.to_string()),
            catalog_id,
            platform: if platform.is_empty() { "web".into() } else { platform.to_string() },
            protocol: if protocol.is_empty() { "cookie".into() } else { protocol.to_string() },
            name: name.to_string(),
            email: email.to_string(),
            avatar: avatar.to_string(),
            status: "signed_in".into(),
            has_token: false,
            created_at: now,
            updated_at: now,
        },
    );
    session.dirty = true;
    true
}

pub fn listed_accounts() -> Vec<crate::model::AuthAccount> {
    let session = lock();
    crate::accounts::list(&session.model.tiles, &session.model.accounts)
}
