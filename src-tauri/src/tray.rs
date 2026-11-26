use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

use crate::model::Snapshot;
use crate::session::{self, window_title};

pub fn install(app: &AppHandle) -> Result<(), String> {
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| "The window icon is missing.".to_string())?;
    let paused = session::get_state(app).paused;
    let menu = menu(app, paused)?;
    let _ = TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip(window_title(&session::get_state(app)))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => crate::tiles::present(app),
            "pause" => {
                let _ = session::set_pause(app, "toggle");
                let _ = session::publish(app);
            }
            "quit" => {
                session::set_quitting(app, true);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::tiles::present(tray.app_handle());
                crate::tiles::layout(tray.app_handle());
            }
        })
        .build(app)
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn refresh(app: &AppHandle, snapshot: &Snapshot) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    let _ = tray.set_tooltip(Some(window_title(snapshot)));
    if let Ok(menu) = menu(app, snapshot.paused) {
        let _ = tray.set_menu(Some(menu));
    }
}

static CHINESE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The shell tells us its language so the tray matches it.
pub fn set_language(app: &AppHandle, lang: &str) {
    CHINESE.store(lang.starts_with("zh"), std::sync::atomic::Ordering::Relaxed);
    refresh(app, &session::get_state(app));
}

fn menu(app: &AppHandle, paused: bool) -> Result<Menu<tauri::Wry>, String> {
    let zh = CHINESE.load(std::sync::atomic::Ordering::Relaxed);
    let name = &crate::model::brand().name;
    let open_text = if zh { format!("打开 {name}") } else { format!("Open {name}") };
    let open = MenuItem::with_id(app, "show", open_text, true, None::<&str>).map_err(|error| error.to_string())?;
    let pause = CheckMenuItem::with_id(app, "pause", if zh { "暂停全部通知" } else { "Pause everything" }, true, paused, None::<&str>)
        .map_err(|error| error.to_string())?;
    let separator = PredefinedMenuItem::separator(app).map_err(|error| error.to_string())?;
    let quit = MenuItem::with_id(app, "quit", if zh { "退出" } else { "Quit" }, true, None::<&str>).map_err(|error| error.to_string())?;
    Menu::with_items(app, &[&open, &pause, &separator, &quit]).map_err(|error| error.to_string())
}
