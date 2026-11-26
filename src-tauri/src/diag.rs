use std::fs::{self, OpenOptions};
use std::io::Write;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static GATE: Mutex<()> = Mutex::new(());

pub fn line(message: &str) {
    let Ok(dir) = crate::session::log_dir() else {
        return;
    };
    let _guard = GATE.lock().unwrap_or_else(|poison| poison.into_inner());
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("chatnest.log");
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > 1_500_000 {
            let _ = fs::rename(&path, dir.join("chatnest.log.1"));
        }
    }
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let _ = writeln!(file, "{millis} {message}");
}
