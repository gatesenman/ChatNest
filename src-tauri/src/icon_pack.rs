use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use base64::Engine;
use tauri::{AppHandle, Manager, Runtime};

const MAGIC: &[u8] = b"CNIC1\0";

struct Pack {
    data: Vec<u8>,
    index: HashMap<String, (u32, u32)>,
    blob_start: usize,
}

static PACK: OnceLock<Option<Pack>> = OnceLock::new();

fn load_from(path: &Path) -> Option<Pack> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 10 || !data.starts_with(MAGIC) {
        return None;
    }
    let mut offset = MAGIC.len();
    let count = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
    offset += 4;
    let mut index = HashMap::with_capacity(count);
    for _ in 0..count {
        if offset + 2 > data.len() {
            return None;
        }
        let id_len = u16::from_le_bytes(data[offset..offset + 2].try_into().ok()?) as usize;
        offset += 2;
        if offset + id_len + 8 > data.len() {
            return None;
        }
        let id = String::from_utf8(data[offset..offset + id_len].to_vec()).ok()?;
        offset += id_len;
        let off = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?);
        let len = u32::from_le_bytes(data[offset + 4..offset + 8].try_into().ok()?);
        offset += 8;
        index.insert(id, (off, len));
    }
    Some(Pack { data, index, blob_start: offset })
}

fn candidates(app: Option<&AppHandle<impl Runtime>>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(app) = app {
        if let Ok(dir) = app.path().resource_dir() {
            out.push(dir.join("icons.pack"));
            out.push(dir.join("resources/icons.pack"));
        }
    }
    out.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/icons.pack"));
    out.push(PathBuf::from("/opt/chatnest/icon-pack/icons.pack"));
    out
}

fn pack(app: Option<&AppHandle<impl Runtime>>) -> Option<&'static Pack> {
    PACK.get_or_init(|| {
        for path in candidates(app) {
            if path.exists() {
                if let Some(pack) = load_from(&path) {
                    crate::diag::line(&format!("icon pack {} entries from {}", pack.index.len(), path.display()));
                    return Some(pack);
                }
            }
        }
        crate::diag::line("icon pack missing");
        None
    })
    .as_ref()
}

fn data_url(pack: &Pack, id: &str) -> Option<String> {
    let (off, len) = pack.index.get(id)?;
    let start = pack.blob_start + *off as usize;
    let end = start + *len as usize;
    let slice = pack.data.get(start..end)?;
    if slice.is_empty() {
        return None;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(slice);
    Some(format!("data:image/webp;base64,{b64}"))
}

/// Load the pack early so the first catalog open does not pay the disk cost.
pub fn warmup(app: &AppHandle<impl Runtime>) {
    let _ = pack(Some(app));
}

#[tauri::command]
pub fn catalog_icons(app: AppHandle, ids: Vec<String>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(pack) = pack(Some(&app)) else {
        return out;
    };
    for id in ids {
        if let Some(url) = data_url(pack, &id) {
            out.insert(id, url);
        }
    }
    out
}

#[tauri::command]
pub fn catalog_icon_stats(app: AppHandle) -> HashMap<String, u32> {
    let mut out = HashMap::new();
    if let Some(pack) = pack(Some(&app)) {
        out.insert("packed".into(), pack.index.len() as u32);
    } else {
        out.insert("packed".into(), 0);
    }
    out
}
