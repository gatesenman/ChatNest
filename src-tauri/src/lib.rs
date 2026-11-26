mod diag;
mod favicon;
#[cfg(windows)]
mod hotkeys;
mod logic;
mod model;
mod session;
mod tiles;
mod tray;

use std::time::Duration;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::model::{AddTile, AddTileResult, Settings, Snapshot, TilePatch};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            crate::diag::line("single-instance reveal");
            session::set_shell_hidden(false);
            tiles::present(app);
            tiles::layout(app);
        }))
        .setup(|app| {
            session::install(app.handle())?;
            #[cfg(windows)]
            hotkeys::install(app.handle().clone());
            if let Err(error) = tray::install(app.handle()) {
                eprintln!("chatnest tray: {error}");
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
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let to_tray = session::close_to_tray(&handle) && !session::is_quitting(&handle);
                    if to_tray {
                        api.prevent_close();
                        crate::diag::line("close to tray");
                        session::set_shell_hidden(true);
                        tiles::layout(&handle);
                        let _ = watched.hide();
                    } else {
                        session::set_quitting(&handle, true);
                    }
                }
                if matches!(
                    event,
                    WindowEvent::Resized(_) | WindowEvent::Moved(_) | WindowEvent::ScaleFactorChanged { .. }
                ) {
                    tiles::layout(&handle);
                }
            });
            let worker = app.handle().clone();
            std::thread::spawn(move || {
                let tick = std::env::var("CHATNEST_TICK_SECS")
                    .ok()
                    .and_then(|value| value.parse::<u64>().ok())
                    .filter(|value| *value > 0)
                    .unwrap_or(20);
                std::thread::sleep(Duration::from_millis(600));
                let _ = tiles::sync(&worker);
                let _ = session::publish(&worker);
                for _ in 0..20 {
                    std::thread::sleep(Duration::from_secs(2));
                    tiles::watchdog(&worker);
                }
                loop {
                    std::thread::sleep(Duration::from_secs(tick));
                    maintenance(&worker);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            sync_tiles,
            add_tile,
            remove_tile,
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
            cache_site_icon
        ])
        .build(tauri::generate_context!())
        .expect("failed to start ChatNest")
        .run(|app, event| {
            if let RunEvent::ExitRequested { api, .. } = event {
                if !session::is_quitting(app) {
                    api.prevent_exit();
                }
            }
        });
}

fn anyhow_missing(what: &str) -> Box<dyn std::error::Error> {
    what.into()
}

fn maintenance(app: &tauri::AppHandle) {
    let open = app
        .get_webview_window("main")
        .map(|window| window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false))
        .unwrap_or(false);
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

#[tauri::command]
async fn sync_tiles(app: tauri::AppHandle) -> Result<Snapshot, String> {
    tiles::sync(&app)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn add_tile(app: tauri::AppHandle, input: AddTile) -> Result<AddTileResult, String> {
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
}

#[tauri::command]
async fn remove_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    tiles::close(&app, &id);
    let next = session::remove_tile(&app, &id)?;
    if let Some(next) = next {
        if session::brief(&app, &next).is_some_and(|tile| tile.enabled && !tile.sleeping) {
            let _ = tiles::ensure(&app, &next);
        }
    }
    tiles::layout(&app);
    Ok(session::publish(&app))
}

#[tauri::command]
fn reorder_tiles(app: tauri::AppHandle, ids: Vec<String>) -> Snapshot {
    session::reorder(&app, ids);
    session::publish(&app)
}

#[tauri::command]
async fn focus_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    tiles::focus(&app, &id)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn update_tile(app: tauri::AppHandle, id: String, patch: TilePatch) -> Result<Snapshot, String> {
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
}

#[tauri::command]
async fn swap_slots(app: tauri::AppHandle, enable_id: String, disable_id: String) -> Result<Snapshot, String> {
    session::swap_slots(&app, &enable_id, &disable_id)?;
    tiles::close(&app, &disable_id);
    tiles::ensure(&app, &enable_id)?;
    tiles::present(&app);
    tiles::layout(&app);
    Ok(session::publish(&app))
}

#[tauri::command]
fn set_theme(app: tauri::AppHandle, theme: String) -> Result<Snapshot, String> {
    session::set_theme(&app, theme)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn update_settings(app: tauri::AppHandle, settings: Settings) -> Result<Snapshot, String> {
    session::update_settings(&app, settings)?;
    apply_autostart(&app);
    tiles::sync(&app)?;
    Ok(session::publish(&app))
}

#[tauri::command]
fn set_pause(app: tauri::AppHandle, mode: String) -> Result<Snapshot, String> {
    session::set_pause(&app, &mode)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn activate_license(app: tauri::AppHandle, key: String) -> Result<Snapshot, String> {
    session::activate(&app, key)?;
    tiles::sync(&app)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn deactivate_license(app: tauri::AppHandle) -> Result<Snapshot, String> {
    session::deactivate(&app);
    tiles::sync(&app)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn end_trial(app: tauri::AppHandle) -> Result<Snapshot, String> {
    session::end_trial(&app);
    tiles::sync(&app)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn restore_trial(app: tauri::AppHandle) -> Result<Snapshot, String> {
    session::restore_trial(&app);
    tiles::sync(&app)?;
    Ok(session::publish(&app))
}

#[tauri::command]
async fn set_overlay(app: tauri::AppHandle, open: bool) {
    session::set_overlay(&app, open);
    // Child webviews sit above this HTML. Move them away before the dialog is covered.
    tiles::layout(&app);
}

#[tauri::command]
fn reload_tile(app: tauri::AppHandle, id: String) {
    tiles::reload(&app, &id);
}

#[tauri::command]
async fn restart_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    tiles::restart(&app, &id)?;
    Ok(session::publish(&app))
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

