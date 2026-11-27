//! File log that does not touch Tauri, the session mutex, or the UI thread.
//! `init` runs from `main` before the window exists.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static GATE: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn main_data_root() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("app.chatnest.desktop");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/app.chatnest.desktop");
    }
    std::env::temp_dir().join("chatnest")
}

pub fn data_root() -> PathBuf {
    if let Ok(path) = std::env::var("CHATNEST_DATA") {
        return PathBuf::from(path);
    }
    main_data_root()
}

pub fn init() {
    let path = data_root().join("logs").join("chatnest.log");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut slot) = GATE.lock() {
        *slot = Some(path);
    }
    line("main enter");
}

pub fn line(message: &str) {
    let Ok(slot) = GATE.lock() else {
        return;
    };
    let Some(path) = slot.as_ref() else {
        return;
    };
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() > 1_500_000 {
            let _ = fs::rename(path, path.with_extension("log.1"));
        }
    }
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{millis} {message}");
        let _ = file.flush();
    }
}
