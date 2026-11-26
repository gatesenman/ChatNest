pub mod diag;
mod favicon;
mod logic;
mod model;
mod selftest;
mod session;
mod tiles;
mod tray;

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::model::{AddTile, AddTileResult, Settings, Snapshot, TilePatch};

pub fn run() {
    diag::line("run");
    if selftest::requested() {
        selftest::prepare_env();
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            diag::line("single-instance signal");
            session::set_shell_hidden(false);
            tiles::request_layout();
            let app = app.clone();
            std::thread::spawn(move || tiles::present(&app));
        }))
        .setup(|app| {
            diag::line("setup enter");
            session::install(app.handle())?;
            diag::line("setup state saved");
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
                        diag::line("close to tray");
                        session::set_shell_hidden(true);
                        tiles::request_layout();
                        let _ = watched.hide();
                    } else {
                        session::set_quitting(&handle, true);
                    }
                }
                if matches!(
                    event,
                    WindowEvent::Resized(_) | WindowEvent::Moved(_) | WindowEvent::ScaleFactorChanged { .. }
                ) {
                    // Do not touch webviews here. This callback can run inside the window
                    // procedure, and a blocking webview call on that stack deadlocks WebView2.
                    tiles::request_layout();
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
            if let RunEvent::Ready = event {
                diag::line("event loop ready");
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
    let mut since_beat = 0u32;
    let mut loops = 0u64;
    loop {
        if tiles::NEEDS_LAYOUT.swap(false, Ordering::Relaxed) {
            diag::line("orchestrator layout");
            tiles::layout(&app);
            let _ = session::publish(&app);
        }
        let app_beat = app.clone();
        let _ = app_beat.run_on_main_thread(|| {
            selftest::BEAT.fetch_add(1, Ordering::Relaxed);
        });
        std::thread::sleep(Duration::from_millis(500));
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
        loops += 1;
        if loops % (tick * 2) == 0 {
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
async fn remove_tile(app: tauri::AppHandle, id: String) -> Result<Snapshot, String> {
    off_ui(move || {
        tiles::close(&app, &id);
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

