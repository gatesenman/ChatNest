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

fn menu(app: &AppHandle, paused: bool) -> Result<Menu<tauri::Wry>, String> {
    let open = MenuItem::with_id(app, "show", format!("Open {}", crate::model::brand().name), true, None::<&str>)
        .map_err(|error| error.to_string())?;
    let pause = CheckMenuItem::with_id(app, "pause", "Pause everything", true, paused, None::<&str>)
        .map_err(|error| error.to_string())?;
    let separator = PredefinedMenuItem::separator(app).map_err(|error| error.to_string())?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>).map_err(|error| error.to_string())?;
    Menu::with_items(app, &[&open, &pause, &separator, &quit]).map_err(|error| error.to_string())
}
