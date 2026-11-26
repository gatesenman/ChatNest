//! Ctrl+1–9 inside a WebView2 page never reaches the shell window.
//! A low-level hook sees those keys while ChatNest is in front and does not
//! steal them from any other program.

use std::sync::OnceLock;

use tauri::{AppHandle, Emitter};

static HOOK_APP: OnceLock<AppHandle> = OnceLock::new();

pub fn install(app: AppHandle) {
    if HOOK_APP.set(app).is_err() {
        return;
    }
    std::thread::spawn(|| unsafe { pump() });
}

unsafe fn pump() {
    use windows_sys::Win32::{
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, MSG, WH_KEYBOARD_LL,
        },
    };
    let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), GetModuleHandleW(std::ptr::null()), 0);
    if hook.is_null() {
        return;
    }
    let mut message = MSG::default();
    while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    let _ = hook;
}

unsafe extern "system" fn proc(code: i32, wparam: usize, lparam: isize) -> isize {
    use windows_sys::Win32::UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LCONTROL, VK_RCONTROL},
        WindowsAndMessaging::{
            CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_SYSKEYDOWN,
        },
    };
    if code == HC_ACTION as i32 && (wparam == WM_KEYDOWN as usize || wparam == WM_SYSKEYDOWN as usize) && ours() {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let ctrl = (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_LCONTROL as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RCONTROL as i32) as u16 & 0x8000) != 0;
        if ctrl {
            if let Some(action) = action_for(info.vkCode) {
                if let Some(app) = HOOK_APP.get().cloned() {
                    std::thread::spawn(move || run_action(app, action));
                }
                return 1;
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

fn ours() -> bool {
    use windows_sys::Win32::{
        System::Threading::GetCurrentProcessId,
        UI::WindowsAndMessaging::{GetAncestor, GetForegroundWindow, GetParent, GetWindowThreadProcessId, GA_ROOT},
    };
    unsafe {
        let mut hwnd = GetForegroundWindow();
        let us = GetCurrentProcessId();
        for _ in 0..8 {
            if hwnd.is_null() {
                return false;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == us {
                return true;
            }
            let parent = GetParent(hwnd);
            if parent.is_null() {
                hwnd = GetAncestor(hwnd, GA_ROOT);
                if hwnd.is_null() {
                    return false;
                }
                let mut root_pid = 0;
                GetWindowThreadProcessId(hwnd, &mut root_pid);
                return root_pid == us;
            }
            hwnd = parent;
        }
        false
    }
}

enum Action {
    Focus(usize),
    Zoom(f64),
    ResetZoom,
    Settings,
}

fn action_for(vk: u32) -> Option<Action> {
    match vk {
        0x31..=0x39 => Some(Action::Focus((vk - 0x31) as usize)),
        0x30 => Some(Action::ResetZoom),
        0xBB | 0x6B => Some(Action::Zoom(0.1)),
        0xBD | 0x6D => Some(Action::Zoom(-0.1)),
        0xBC => Some(Action::Settings),
        _ => None,
    }
}

fn run_action(app: AppHandle, action: Action) {
    match action {
        Action::Focus(index) => {
            if let Some(id) = crate::session::id_at(&app, index) {
                let _ = crate::tiles::focus(&app, &id);
                let _ = crate::session::publish(&app);
            }
        }
        Action::Zoom(delta) => {
            let Some(id) = crate::session::active_id() else {
                return;
            };
            if let Some(zoom) = crate::session::bump_zoom(&app, &id, delta) {
                let _ = crate::tiles::set_zoom(&app, &id, zoom);
                let _ = crate::session::publish(&app);
            }
        }
        Action::ResetZoom => {
            let Some(id) = crate::session::active_id() else {
                return;
            };
            if let Some(zoom) = crate::session::assign_zoom(&app, &id, 1.0) {
                let _ = crate::tiles::set_zoom(&app, &id, zoom);
                let _ = crate::session::publish(&app);
            }
        }
        Action::Settings => {
            let _ = app.emit("open-settings", ());
        }
    }
}
