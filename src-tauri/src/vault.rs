//! Proxy passwords. On Windows they go to Credential Manager ("ChatNest" generic
//! credentials), never into state.json or the log. Elsewhere a 0600 side file is used.

const SERVICE: &str = "ChatNest";

fn account(id: &str) -> String {
    format!("proxy:{id}")
}

#[cfg(windows)]
pub fn set(id: &str, secret: &str) -> Result<(), String> {
    keyring::Entry::new(SERVICE, &account(id))
        .and_then(|entry| entry.set_password(secret))
        .map_err(|error| format!("Couldn't save the password in Windows Credential Manager: {error}"))
}

#[cfg(windows)]
pub fn get(id: &str) -> Option<String> {
    keyring::Entry::new(SERVICE, &account(id)).ok()?.get_password().ok()
}

#[cfg(windows)]
pub fn delete(id: &str) {
    if let Ok(entry) = keyring::Entry::new(SERVICE, &account(id)) {
        let _ = entry.delete_credential();
    }
}

#[cfg(not(windows))]
fn file() -> std::path::PathBuf {
    crate::diag::data_root().join("secrets.json")
}

#[cfg(not(windows))]
fn load() -> serde_json::Map<String, serde_json::Value> {
    std::fs::read_to_string(file())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(not(windows))]
fn store(map: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let path = file();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&path, serde_json::to_string(map).unwrap_or_default()).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set(id: &str, secret: &str) -> Result<(), String> {
    use base64::Engine;
    let mut map = load();
    map.insert(account(id), base64::engine::general_purpose::STANDARD.encode(secret).into());
    let _ = SERVICE;
    store(&map)
}

#[cfg(not(windows))]
pub fn get(id: &str) -> Option<String> {
    use base64::Engine;
    let map = load();
    let raw = map.get(&account(id))?.as_str()?;
    String::from_utf8(base64::engine::general_purpose::STANDARD.decode(raw).ok()?).ok()
}

#[cfg(not(windows))]
pub fn delete(id: &str) {
    let mut map = load();
    if map.remove(&account(id)).is_some() {
        let _ = store(&map);
    }
}
