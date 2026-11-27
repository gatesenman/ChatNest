//! Publish a catalog app (or an existing tile) as a standalone desktop app:
//! a shortcut and a launcher that start ChatNest in `--standalone` mode with
//! its own window, icon, name, and isolated profile.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::diag;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishSpec {
    pub catalog_id: String,
    pub name: String,
    pub url: String,
    pub color: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishResult {
    pub ok: bool,
    pub folder: String,
    pub shortcut: String,
    pub launcher: String,
    pub error: Option<String>,
}

pub fn standalone_id() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if let Some(rest) = arg.strip_prefix("--standalone=") {
            let id = rest.trim();
            if !id.is_empty() {
                return Some(sanitize(id));
            }
        } else if arg == "--standalone" {
            if let Some(id) = args.next() {
                let id = id.trim();
                if !id.is_empty() {
                    return Some(sanitize(id));
                }
            }
        }
    }
    None
}

pub fn requested() -> bool {
    standalone_id().is_some()
}

/// Point data and state at an isolated folder *before* `diag::init` / session load.
pub fn prepare_env() {
    let Some(id) = standalone_id() else { return };
    let root = crate::diag::main_data_root().join("standalone").join(&id);
    let _ = fs::create_dir_all(&root);
    std::env::set_var("CHATNEST_DATA", &root);
    std::env::set_var("CHATNEST_STATE", root.join("state.json"));
}

pub fn load_spec() -> Option<PublishSpec> {
    let id = standalone_id()?;
    let path = spec_path(&id);
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn registry_root() -> PathBuf {
    if standalone_id().is_some() {
        return crate::diag::main_data_root().join("published");
    }
    crate::diag::data_root().join("published")
}

fn spec_path(id: &str) -> PathBuf {
    registry_root().join(id).join("app.json")
}

fn sanitize(id: &str) -> String {
    let mut out = String::new();
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('-');
        }
        if out.len() >= 80 {
            break;
        }
    }
    if out.is_empty() { "app".into() } else { out }
}

fn folder_name(name: &str, id: &str) -> String {
    let trimmed: String = name.chars().filter(|ch| !matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')).collect();
    let trimmed = trimmed.trim();
    if trimmed.is_empty() { id.to_string() } else { trimmed.chars().take(60).collect() }
}

/// Prefer the user's ChatNest deliverable folder when it exists.
pub fn published_apps_root() -> PathBuf {
    if crate::selftest::requested() {
        return crate::diag::data_root().join("published-shortcuts");
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let preferred = PathBuf::from(home).join("GrokBot-Apps").join("ChatNest").join("published");
        if preferred.parent().is_some_and(|p| p.is_dir()) {
            return preferred;
        }
    }
    crate::diag::main_data_root().join("published-shortcuts")
}

fn write_ico_from_png(png: &[u8], path: &Path) -> Result<(), String> {
    // Windows accepts a PNG-compressed image inside an ICO container.
    let w = peek_png_size(png).map(|(w, _)| if w >= 256 { 0u8 } else { w as u8 }).unwrap_or(0);
    let h = peek_png_size(png).map(|(_, h)| if h >= 256 { 0u8 } else { h as u8 }).unwrap_or(0);
    let mut ico = Vec::with_capacity(22 + png.len());
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    ico.push(w);
    ico.push(h);
    ico.extend_from_slice(&[0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(png);
    fs::write(path, ico).map_err(|error| error.to_string())
}

fn peek_png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[1..4] != b"PNG" {
        return None;
    }
    let w = u32::from_be_bytes(png[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(png[20..24].try_into().ok()?);
    Some((w, h))
}

fn escape_ps(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(windows)]
fn write_shortcut(lnk: &Path, target: &Path, args: &str, workdir: &Path, icon: &Path, desc: &str) -> Result<(), String> {
    let script = lnk.with_extension("ps1");
    let body = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}')\n$s.TargetPath = '{}'\n$s.Arguments = '{}'\n$s.WorkingDirectory = '{}'\n$s.WindowStyle = 1\n$s.Description = '{}'\n$s.IconLocation = '{}'\n$s.Save()\n",
        escape_ps(&lnk.to_string_lossy()),
        escape_ps(&target.to_string_lossy()),
        escape_ps(args),
        escape_ps(&workdir.to_string_lossy()),
        escape_ps(desc),
        escape_ps(&format!("{},0", icon.to_string_lossy())),
    );
    fs::write(&script, body).map_err(|error| error.to_string())?;
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .status()
        .map_err(|error| error.to_string())?;
    let _ = fs::remove_file(&script);
    if status.success() && lnk.exists() {
        Ok(())
    } else {
        Err(format!("shortcut exit {status}"))
    }
}

#[cfg(not(windows))]
fn write_shortcut(lnk: &Path, target: &Path, args: &str, workdir: &Path, _icon: &Path, _desc: &str) -> Result<(), String> {
    let body = format!("#!/bin/sh\ncd \"{}\"\nexec \"{}\" {}\n", workdir.display(), target.display(), args);
    fs::write(lnk, body).map_err(|error| error.to_string())
}

fn write_launcher_cmd(path: &Path, exe: &Path, args: &str) -> Result<(), String> {
    let body = format!("@echo off\r\nstart \"\" \"{}\" {}\r\n", exe.display(), args);
    fs::write(path, body).map_err(|error| error.to_string())
}

pub fn publish(spec: PublishSpec, png: Option<Vec<u8>>) -> Result<PublishResult, String> {
    let id = sanitize(&spec.catalog_id);
    if id.is_empty() {
        return Err("Missing app id.".into());
    }
    let registry = registry_root().join(&id);
    fs::create_dir_all(&registry).map_err(|error| error.to_string())?;
    let json = serde_json::to_string_pretty(&spec).map_err(|error| error.to_string())?;
    fs::write(registry.join("app.json"), json).map_err(|error| error.to_string())?;

    let ico = registry.join("app.ico");
    if let Some(png) = png.as_deref().filter(|bytes| !bytes.is_empty()) {
        let _ = fs::write(registry.join("app.png"), png);
        write_ico_from_png(png, &ico)?;
    } else if !ico.exists() {
        // A 1×1 placeholder keeps IconLocation valid; the ChatNest exe icon is the fallback.
        write_ico_from_png(
            &[
                137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196,
                137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 0, 0, 3, 1, 1, 0, 195, 32, 101, 151, 0, 0, 0, 0,
                73, 69, 78, 68, 174, 66, 96, 130,
            ],
            &ico,
        )?;
    }

    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let workdir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let args = format!("--standalone {id}");
    let dest = published_apps_root().join(folder_name(&spec.name, &id));
    fs::create_dir_all(&dest).map_err(|error| error.to_string())?;
    let launcher = dest.join(format!("{}.cmd", folder_name(&spec.name, &id)));
    write_launcher_cmd(&launcher, &exe, &args)?;
    let shortcut = dest.join(format!("{}.lnk", folder_name(&spec.name, &id)));
    let shortcut_result = write_shortcut(&shortcut, &exe, &args, &workdir, &ico, &format!("{} — ChatNest", spec.name));
    if let Err(error) = &shortcut_result {
        diag::line(&format!("publish shortcut warn {error}"));
    }
    // Copy the cmd into the registry folder too, so a published app is findable even
    // when the GrokBot-Apps directory is missing.
    let _ = fs::copy(&launcher, registry.join("launch.cmd"));
    let shortcut_path = if shortcut.exists() { shortcut } else { launcher.clone() };
    Ok(PublishResult {
        ok: true,
        folder: dest.to_string_lossy().into(),
        shortcut: shortcut_path.to_string_lossy().into(),
        launcher: launcher.to_string_lossy().into(),
        error: shortcut_result.err(),
    })
}

#[tauri::command]
pub async fn publish_app(spec: PublishSpec, png: Option<String>) -> Result<PublishResult, String> {
    let bytes = png.and_then(|data| {
        let data = data.strip_prefix("data:image/png;base64,").or_else(|| data.strip_prefix("data:image/webp;base64,")).unwrap_or(&data);
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, data).ok()
    });
    // ICO writer expects PNG; if the client sent raw bytes that aren't PNG, skip the icon.
    let png = bytes.filter(|raw| raw.starts_with(b"\x89PNG"));
    publish(spec, png)
}

pub fn apply_aumid() {
    let Some(id) = standalone_id() else { return };
    #[cfg(windows)]
    {
        let aumid = format!("app.chatnest.desktop.standalone.{id}");
        let wide: Vec<u16> = aumid.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
        }
    }
    #[cfg(not(windows))]
    let _ = id;
}

pub fn apply_window(app: &AppHandle) {
    let Some(spec) = load_spec() else { return };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&spec.name);
    }
}
