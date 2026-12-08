mod updatecheck;
use updatecheck::check_for_update;
pub mod diag;
mod ai;
mod favicon;
mod icon_pack;
use crate::icon_pack::{catalog_icon_missing, catalog_icon_stats, catalog_icons};
use crate::publish::publish_app;
mod fit;
mod logic;
mod model;
mod notify;
mod proxy;
pub mod publish;
pub mod accounts;
pub mod oauth;
mod selftest;
mod selftest_page;
mod selftest_proxy;
mod session;
mod tiles;
mod tray;
mod vault;

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::model::{AddTile, AddTileResult, ProxyInput, ProxyTest, Settings, Snapshot, TilePatch, TileProxy};

pub fn run() {
    diag::line("run");
    if selftest::requested() {
        selftest::prepare_env();
    }
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ));
    // The self-test runs on its own profile next to the user's real window; it must not
    // hand itself to (or steal) the running instance.
    let builder = if selftest::requested() || publish::requested() {
        builder
    } else {
        builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            diag::line("single-instance signal");
            session::set_shell_hidden(false);
            tiles::request_layout();
            let app = app.clone();
            std::thread::spawn(move || tiles::present(&app));
        }))
    };
    builder
        .setup(|app| {
            diag::line("setup enter");
            session::install(app.handle())?;
            diag::line("setup state saved");
            publish::apply_window(app.handle());
            if !publish::requested() {
                if let Err(error) = tray::install(app.handle()) {
                    eprintln!("chatnest tray: {error}");
                }
            }
            let window = app
                .get_webview_window("main")
                .ok_or_else(|| anyhow_missing("main window"))?;
            if std::env::args().any(|arg| arg == "--autostart") && session::shot(app.handle()).is_none() {
                session::set_shell_hidden(true);
                let _ = window.hide();
            } else if session::shot(app.handle()).is_some() {
                let _ = window.set_position(tauri::PhysicalPosition::new(0, 0));
                let _ = window.set_size(tauri::PhysicalSize::new(1280, 800));
            }
            let handle = app.handle().clone();
            let watched = window.clone();
            let bare = window.as_ref().window();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let to_tray = session::close_to_tray(&handle) && !session::is_quitting(&handle);
                    if to_tray {
                        api.prevent_close();
                        diag::line("close to tray");
                        session::set_shell_hidden(true);
                        tiles::request_layout();
                        let _ = watched.hide();
                    } else {
                        session::set_quitting(&handle, true);
                    }
                }
                match event {
                    // Fit the visible page right here so it tracks the frame while the
                    // user drags, maximizes, snaps or moves to a monitor with another
                    // scale. This runs on the UI thread, where Tauri applies webview
                    // calls synchronously; fit_now takes no lock another thread can hold
                    // while waiting for the UI thread. The orchestrator re-checks after.
                    WindowEvent::Resized(size) => {
                        let scale = bare.scale_factor().unwrap_or(1.0);
                        tiles::fit_now(&handle, &bare, *size, scale);
                        tiles::request_layout();
                    }
                    WindowEvent::ScaleFactorChanged { scale_factor, new_inner_size, .. } => {
                        tiles::fit_now(&handle, &bare, *new_inner_size, *scale_factor);
                        tiles::request_layout();
                    }
                    WindowEvent::Moved(_) => tiles::request_layout(),
                    _ => {}
                }
            });
            let worker = app.handle().clone();
            std::thread::spawn({
                let worker = worker.clone();
                move || orchestrate(worker)
            });
            if selftest::requested() {
                diag::line("setup selftest");
                selftest::run(worker);
            }
            diag::line("setup return");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_for_update,
            get_state,
            sync_tiles,
            add_tile,
            remove_tile,
            set_toast_icon,
            reorder_tiles,
            focus_tile,
            update_tile,
            swap_slots,
            set_theme,
            update_settings,
            set_pause,
            activate_license,
            deactivate_license,
            end_trial,
            restore_trial,
            set_overlay,
            reload_tile,
            restart_tile,
            open_external,
            report_tile,
            cache_site_icon,
            set_tile_proxy,
            test_proxy,
            set_language,
            pop_out_tile,
            dock_tile,
            retry_tile,
            inbox_mark,
            inbox_clear,
            inbox_open,
            publish_app,
            oauth_start,
            oauth_refresh,
            oauth_revoke,
            account_sign_out,
            account_remove,
            account_add_another,
            oauth_set_client,
            set_assistant,
            set_ai_key,
            assistant_run,
            page_text,
            page_insert,
            catalog_icons,
            catalog_icon_missing,
            catalog_icon_stats
        ])
        .build(tauri::generate_context!())
        .expect("failed to start ChatNest")
        .run(|app, event| {
            if let RunEvent::Ready = event {
                diag::line("event loop ready");
                icon_pack::warmup(app);
            }
            if let RunEvent::ExitRequested { api, .. } = event {
                if !session::is_quitting(app) {
                    api.prevent_exit();
                }
            }
        });
}

fn orchestrate(app: tauri::AppHandle) {
    std::thread::sleep(Duration::from_millis(400));
    diag::line("orchestrator sync");
    let _ = tiles::sync(&app);
    let _ = session::publish(&app);
    let tick = std::env::var("CHATNEST_TICK_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(20);
    let mut last_beat = 0u64;
    let mut beat_checked = std::time::Instant::now();
    let mut since_beat = 0u32;
    let mut last_maintenance = std::time::Instant::now();
    let mut last_log = std::time::Instant::now() - Duration::from_secs(5);
    loop {
        if tiles::NEEDS_LAYOUT.swap(false, Ordering::Relaxed) {
            if last_log.elapsed() >= Duration::from_secs(2) {
                diag::line("orchestrator layout");
                last_log = std::time::Instant::now();
            }
            tiles::layout(&app);
            let _ = session::publish(&app);
        }
        if beat_checked.elapsed() >= Duration::from_millis(500) {
            beat_checked = std::time::Instant::now();
            let beat = selftest::BEAT.load(Ordering::Relaxed);
            if beat == last_beat {
                since_beat += 1;
                if since_beat == 6 {
                    diag::line("heartbeat stalled");
                }
            } else {
                since_beat = 0;
                last_beat = beat;
            }
            let app_beat = app.clone();
            let _ = app_beat.run_on_main_thread(|| {
                selftest::BEAT.fetch_add(1, Ordering::Relaxed);
            });
        }
        // Wake as soon as a layout is requested instead of a fixed nap, so a resize
        // settles within a frame or two even if the UI-thread fast path missed it.
        tiles::wait_for_layout(Duration::from_millis(500));
        std::thread::sleep(Duration::from_millis(16));
        if last_maintenance.elapsed() >= Duration::from_secs(tick) {
            last_maintenance = std::time::Instant::now();
            maintenance(&app);
        }
    }
}

fn anyhow_missing(what: &str) -> Box<dyn std::error::Error> {
    what.into()
}

fn maintenance(app: &tauri::AppHandle) {
    let open = !session::shell_hidden();
    let plan = session::prepare_tick(app, open);
    for id in &plan.sleep {
        tiles::close(app, id);
    }
    let mut restarted = Vec::new();
    for id in &plan.memory {
        let Ok(dir) = session::profile_dir(app, id) else {
            continue;
        };
        let measured = tiles::memory_mb(&dir, id);
        let _ = session::set_memory(app, id, measured);
        if let Some(megabytes) = measured {
            if megabytes >= plan.limit_mb {
                tiles::close(app, id);
                session::mark_restart(app, id);
                if tiles::ensure(app, id).is_ok() {
                    restarted.push((id.clone(), megabytes));
                }
            }
        }
    }
    if plan.changed || !plan.sleep.is_empty() || !restarted.is_empty() || !plan.memory.is_empty() {
        tiles::layout(app);
        let _ = session::publish(app);
    }
    for (id, megabytes) in restarted {
        let name = session::tile_name(app, &id);
        let _ = tauri::Emitter::emit(
            app,
            "notice",
            format!("{name} was using {megabytes} MB in the background, so it got a fresh start."),
        );
    }
}

fn apply_autostart(app: &tauri::AppHandle) {
    use tauri_plugin_autostart::ManagerExt;
    let enabled = session::settings_launch(app);
    let result = if enabled {
        app.autolaunch().enable()
    } else {
        app.autolaunch().disable()
    };
    match result {
        Ok(()) => session::set_autostart_error(app, None),
        Err(error) => session::set_autostart_error(app, Some(error.to_string())),
    }
}

#[tauri::command]
fn get_state(app: tauri::AppHandle) -> Snapshot {
    session::get_state(&app)
}

async fn off_ui<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn sync_tiles(app: tauri::AppHandle) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::sync(&app)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn add_tile(app: tauri::AppHandle, input: AddTile) -> Result<AddTileResult, String> {
    off_ui(move || {
        let (result, wake) = session::add_tile(&app, input)?;
        if wake {
            let id = result.tile_id.clone();
            tiles::ensure(&app, &id)?;
            tiles::present(&app);
            tiles::layout(&app);
        }
        Ok(AddTileResult {
            snapshot: session::publish(&app),
            ..result
        })
    })
    .await
}

#[tauri::command]
async fn set_toast_icon(app: tauri::AppHandle, id: String, png: String) -> Result<(), String> {
    off_ui(move || notify::save_icon(&app, &id, &png)).await
}

#[tauri::command]
async fn remove_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::close(&app, &id);
        proxy::stop_forwarder(&id);
        vault::delete(&id);
        let next = session::remove_tile(&app, &id)?;
        if let Some(next) = next {
            if session::brief(&app, &next).is_some_and(|tile| tile.enabled && !tile.sleeping) {
                let _ = tiles::ensure(&app, &next);
            }
        }
        tiles::layout(&app);
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn reorder_tiles(app: tauri::AppHandle, ids: Vec<String>) -> Result<Snapshot, String> {
    off_ui(move || {
        session::reorder(&app, ids);
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn focus_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::focus(&app, &id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn update_tile(app: tauri::AppHandle, id: String, patch: TilePatch) -> Result<Snapshot, String> {
    off_ui(move || {
        let effect = session::update_tile(&app, &id, patch)?;
        if effect.close {
            tiles::close(&app, &id);
        }
        if effect.recreate {
            tiles::close(&app, &id);
            tiles::ensure(&app, &id)?;
        }
        if let Some(zoom) = effect.zoom {
            tiles::set_zoom(&app, &id, zoom)?;
        }
        tiles::layout(&app);
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn swap_slots(app: tauri::AppHandle, enable_id: String, disable_id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        session::swap_slots(&app, &enable_id, &disable_id)?;
        tiles::close(&app, &disable_id);
        tiles::ensure(&app, &enable_id)?;
        tiles::present(&app);
        tiles::layout(&app);
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn set_theme(app: tauri::AppHandle, theme: String) -> Result<Snapshot, String> {
    off_ui(move || {
        session::set_theme(&app, theme)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn update_settings(app: tauri::AppHandle, settings: Settings) -> Result<Snapshot, String> {
    off_ui(move || {
        session::update_settings(&app, settings)?;
        apply_autostart(&app);
        tiles::sync(&app)?;
        for tile in session::briefs(&app) {
            fit::invalidate(&tile.id);
            fit::apply(&app, &tile.id);
        }
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn set_pause(app: tauri::AppHandle, mode: String) -> Result<Snapshot, String> {
    off_ui(move || {
        session::set_pause(&app, &mode)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn activate_license(app: tauri::AppHandle, key: String) -> Result<Snapshot, String> {
    off_ui(move || {
        session::activate(&app, key)?;
        tiles::sync(&app)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn deactivate_license(app: tauri::AppHandle) -> Result<Snapshot, String> {
    off_ui(move || {
        session::deactivate(&app);
        tiles::sync(&app)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn end_trial(app: tauri::AppHandle) -> Result<Snapshot, String> {
    off_ui(move || {
        session::end_trial(&app);
        tiles::sync(&app)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn restore_trial(app: tauri::AppHandle) -> Result<Snapshot, String> {
    off_ui(move || {
        session::restore_trial(&app);
        tiles::sync(&app)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn set_overlay(app: tauri::AppHandle, open: bool) {
    let _ = off_ui(move || {
        session::set_overlay(&app, open);
        tiles::layout(&app);
        Ok(())
    })
    .await;
}

#[tauri::command]
async fn reload_tile(app: tauri::AppHandle, id: String) {
    let _ = off_ui(move || {
        tiles::reload(&app, &id);
        Ok(())
    })
    .await;
}

#[tauri::command]
async fn restart_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::restart(&app, &id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn cache_site_icon(url: String) -> Result<Option<String>, String> {
    favicon::cache_site_icon(url).await
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let normalized = logic::normalize_url(&url)?;
    open::that(normalized).map_err(|error| error.to_string())
}

#[tauri::command]
fn report_tile(app: tauri::AppHandle, payload: String) {
    let effect = session::handle_report(&app, &payload);
    tiles::dispatch(app, effect);
}


/// Turn what the dialog sent into a stored route. Saves or clears the password in
/// the vault. Returns the route and whether the secret changed.
pub(crate) fn apply_proxy_input(id: &str, input: ProxyInput) -> Result<(TileProxy, bool), String> {
    let mode = input.mode.trim().to_ascii_lowercase();
    if !matches!(mode.as_str(), "system" | "direct" | "http" | "https" | "socks5") {
        return Err("Unknown proxy type.".into());
    }
    let host = input.host.trim().trim_start_matches("http://").trim_start_matches("https://").trim_start_matches("socks5://").trim_end_matches('/').to_string();
    let custom = matches!(mode.as_str(), "http" | "https" | "socks5");
    if custom {
        if host.is_empty() || host.contains(char::is_whitespace) {
            return Err("Enter the proxy host or IP address.".into());
        }
        if input.port == 0 {
            return Err("Enter the proxy port (1-65535).".into());
        }
    }
    let previous = session::tile_proxy(id).unwrap_or_default();
    let mut secret_changed = false;
    let has_password = match input.password {
        Some(password) if !password.is_empty() => {
            vault::set(id, &password)?;
            secret_changed = true;
            true
        }
        Some(_) => {
            if previous.has_password {
                secret_changed = true;
            }
            vault::delete(id);
            false
        }
        None => previous.has_password,
    };
    Ok((
        TileProxy { mode, host, port: input.port, username: input.username.trim().to_string(), has_password },
        secret_changed,
    ))
}

#[tauri::command]
fn set_language(app: tauri::AppHandle, lang: String) {
    let app_tray = app.clone();
    std::thread::spawn(move || tray::set_language(&app_tray, &lang));
}

#[tauri::command]
async fn set_tile_proxy(app: tauri::AppHandle, id: String, proxy: ProxyInput) -> Result<Snapshot, String> {
    off_ui(move || {
        let (route, secret_changed) = apply_proxy_input(&id, proxy)?;
        diag::line(&format!("proxy {id} set {}", proxy::describe(&route)));
        let before = session::set_proxy(&app, &id, route.clone())?;
        if before != route || secret_changed {
            tiles::rebuild(&app, &id)?;
        }
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn test_proxy(id: Option<String>, proxy: ProxyInput) -> Result<ProxyTest, String> {
    let route = TileProxy {
        mode: proxy.mode.trim().to_ascii_lowercase(),
        host: proxy.host.trim().to_string(),
        port: proxy.port,
        username: proxy.username.trim().to_string(),
        has_password: proxy.password.is_none() && id.as_deref().and_then(session::tile_proxy).is_some_and(|p| p.has_password),
    };
    let result = proxy::test(id, route.clone(), proxy.password).await;
    diag::line(&format!(
        "proxy test {} ok={} ip={} ms={} err={}",
        proxy::describe(&route),
        result.ok,
        result.ip.as_deref().unwrap_or("-"),
        result.ms,
        result.error.as_deref().unwrap_or("-")
    ));
    Ok(result)
}


#[tauri::command]
async fn pop_out_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::pop_out(&app, &id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn dock_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::dock(&app, &id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn retry_tile(app: tauri::AppHandle, id: String, mode: Option<String>) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::retry_route(&app, &id, mode.as_deref())?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn inbox_mark(app: tauri::AppHandle, id: Option<String>, read: bool) -> Result<Snapshot, String> {
    off_ui(move || {
        session::inbox_mark(id.as_deref(), read);
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn inbox_clear(app: tauri::AppHandle) -> Result<Snapshot, String> {
    off_ui(move || {
        session::inbox_clear();
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn inbox_open(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        let opened = session::inbox_open(&app, &id);
        if let Some((tile_id, link, thread)) = opened {
            let _ = tiles::focus(&app, &tile_id);
            if !link.is_empty() || !thread.is_empty() {
                let safe_link = js_single_arg(&link);
                let safe_thread = js_single_arg(&thread);
                if let Some(webview) = app.get_webview(&tiles::label(&tile_id)) {
                    let _ = webview.eval(format!(
                        "window.__chatnestOpen && window.__chatnestOpen('{safe_link}','{safe_thread}')"
                    ));
                }
            }
        }
        Ok(session::publish(&app))
    })
    .await
}

fn js_single_arg(value: &str) -> String {
    value
        .chars()
        .filter(|ch| *ch != '\\' && *ch != '\'' && *ch != '\n' && *ch != '\r')
        .collect()
}


#[tauri::command]
async fn oauth_start(app: tauri::AppHandle, platform: String, client_id: Option<String>, client_secret: Option<String>) -> Result<crate::oauth::StartResult, String> {
    off_ui(move || {
        let base = oauth_idp_base();
        crate::oauth::start(app, &platform, client_id, client_secret, base.as_deref())
    })
    .await
}

fn oauth_idp_base() -> Option<String> {
    std::env::var("CHATNEST_IDP").ok().filter(|v| !v.is_empty())
}

#[tauri::command]
async fn oauth_refresh(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        crate::oauth::refresh_account(&id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn oauth_revoke(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        crate::oauth::revoke_account(&id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn account_sign_out(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        if id.starts_with("tile-") || id.starts_with("c") {
            crate::accounts::touch(&id, "signed_out");
        } else {
            crate::oauth::revoke_account(&id)?;
        }
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn account_remove(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        crate::accounts::remove(&id)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn account_add_another(app: tauri::AppHandle, input: AddTile) -> Result<AddTileResult, String> {
    off_ui(move || {
        let (result, _) = session::add_tile(&app, input)?;
        let _ = session::publish(&app);
        Ok(result)
    })
    .await
}

#[tauri::command]
async fn oauth_set_client(platform: String, client_id: String, client_secret: Option<String>) -> Result<(), String> {
    off_ui(move || crate::oauth::set_client(&platform, &client_id, client_secret.as_deref())).await
}

#[tauri::command]
async fn set_assistant(app: tauri::AppHandle, open: bool) -> Result<Snapshot, String> {
    off_ui(move || {
        session::set_assistant(open);
        tiles::request_layout();
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn set_ai_key(app: tauri::AppHandle, key: String) -> Result<Snapshot, String> {
    off_ui(move || {
        session::set_ai_key(&key)?;
        Ok(session::publish(&app))
    })
    .await
}

#[tauri::command]
async fn assistant_run(app: tauri::AppHandle, task: String, tile_id: Option<String>, context: Option<String>) -> Result<String, String> {
    off_ui(move || {
        match task.as_str() {
            "digest" => {
                let items = session::inbox_unread_items();
                if !ai::config().enabled || !ai::config().has_key {
                    return Ok(ai::local_digest(&items));
                }
                let mut blob = String::new();
                for (app_name, title, body) in &items {
                    blob.push_str(&format!("[{app_name}] {title} {body}\n"));
                }
                ai::complete(
                    "你是 ChatNest 的消息助手。根据未读通知列出优先事项，用中文，简短分点，指出哪条最紧急。不要编造通知里没有的内容。",
                    &blob,
                )
            }
            "summarize" | "translate" | "draft" => {
                let text = context.unwrap_or_default();
                if text.trim().is_empty() {
                    return Err("当前页面没有可读取的文字。".into());
                }
                let (system, user) = match task.as_str() {
                    "summarize" => (
                        "你是页面助手。用中文给出这段页面的简短摘要，列出要点，不要编造。",
                        text,
                    ),
                    "translate" => (
                        "把下面的页面或草稿译成简洁的中文。若原文已是中文，则译成英文。只输出译文。",
                        text,
                    ),
                    _ => (
                        "你是客服与聊天助手。根据页面内容起草一条可以直接发出的回复，语气得体、简短。只输出回复正文。",
                        text,
                    ),
                };
                let _ = tile_id;
                ai::complete(system, &user)
            }
            _ => Err("未知的助手任务。".into()),
        }
    })
    .await
}

#[tauri::command]
async fn page_text(app: tauri::AppHandle, id: String) -> Result<String, String> {
    off_ui(move || {
        let Some(webview) = app.get_webview(&tiles::label(&id)) else {
            return Err("当前应用尚未打开。".into());
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let script = "(function(){try{var t=(document.body&&document.body.innerText)||'';return t.replace(/\\s+/g,' ').slice(0,12000);}catch(e){return '';}})()";
        webview.eval_with_callback(script, move |raw| { let _ = tx.send(raw); }).map_err(|error| error.to_string())?;
        let raw = rx.recv_timeout(std::time::Duration::from_secs(3)).map_err(|_| "读取页面超时。".to_string())?;
        Ok(serde_json::from_str::<String>(&raw).unwrap_or(raw))
    })
    .await
}

#[tauri::command]
async fn page_insert(app: tauri::AppHandle, id: String, text: String) -> Result<(), String> {
    off_ui(move || {
        let Some(webview) = app.get_webview(&tiles::label(&id)) else {
            return Err("当前应用尚未打开。".into());
        };
        let payload = serde_json::to_string(&text).unwrap_or_default();
        let script = format!(
            "(function(t){{try{{var el=document.activeElement; if(el&&(el.tagName==='TEXTAREA'||el.tagName==='INPUT'||el.isContentEditable)){{document.execCommand('insertText',false,t); return 'inserted';}} if(navigator.clipboard&&navigator.clipboard.writeText){{navigator.clipboard.writeText(t); return 'copied';}} return 'none';}}catch(e){{return 'err';}}}})({payload})"
        );
        let _ = webview.eval(script);
        Ok(())
    })
    .await
}
