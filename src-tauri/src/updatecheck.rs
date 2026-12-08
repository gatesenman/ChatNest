//! Version check against GitHub Releases.
//! Copyright © 2026 gaosichun540（ken · https://x.com/gaosichun540）
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct UpdateInfo {
  pub ok: bool,
  pub current: String,
  pub latest: Option<String>,
  pub available: bool,
  pub message: String,
  pub release_url: Option<String>,
  pub download_url: Option<String>,
}

fn normalize(v: &str) -> String {
  let v = v.trim().trim_start_matches('v').trim_start_matches('V');
  v.split(['+', '-']).next().unwrap_or(v).to_string()
}

fn cmp(a: &str, b: &str) -> i32 {
  let pa: Vec<u64> = normalize(a).split('.').filter_map(|x| x.parse().ok()).collect();
  let pb: Vec<u64> = normalize(b).split('.').filter_map(|x| x.parse().ok()).collect();
  let n = pa.len().max(pb.len());
  for i in 0..n {
    let x = *pa.get(i).unwrap_or(&0);
    let y = *pb.get(i).unwrap_or(&0);
    if x != y { return if x > y { 1 } else { -1 }; }
  }
  0
}

#[tauri::command]
pub async fn check_for_update(current: String) -> UpdateInfo {
  let current = normalize(&current);
  let url = format!("https://api.github.com/repos/gatesenman/ChatNest/releases/latest");
  let client = reqwest::Client::builder().user_agent("ChatNest-update-check").build();
  let Ok(client) = client else {
    return UpdateInfo { ok:false, current, latest:None, available:false, message:"http client error".into(), release_url:None, download_url:None };
  };
  let resp = client.get(&url).header("Accept", "application/vnd.github+json").send().await;
  let Ok(resp) = resp else {
    return UpdateInfo { ok:false, current, latest:None, available:false, message:"network error".into(), release_url:None, download_url:None };
  };
  if resp.status().as_u16() == 404 {
    return UpdateInfo { ok:false, current, latest:None, available:false, message:"尚未发布 GitHub Release".into(), release_url:None, download_url:None };
  }
  if !resp.status().is_success() {
    return UpdateInfo { ok:false, current, latest:None, available:false, message:format!("HTTP {}", resp.status()), release_url:None, download_url:None };
  }
  let Ok(v) = resp.json::<serde_json::Value>().await else {
    return UpdateInfo { ok:false, current, latest:None, available:false, message:"invalid json".into(), release_url:None, download_url:None };
  };
  let latest = normalize(v.get("tag_name").and_then(|x| x.as_str()).unwrap_or(""));
  if latest.is_empty() {
    return UpdateInfo { ok:false, current, latest:None, available:false, message:"最新 Release 缺少版本号".into(), release_url:None, download_url:None };
  }
  let available = cmp(&latest, &current) > 0;
  let release_url = v.get("html_url").and_then(|x| x.as_str()).map(|s| s.to_string());
  let mut download_url = None;
  if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
    for a in assets {
      let name = a.get("name").and_then(|x| x.as_str()).unwrap_or("").to_lowercase();
      if name.ends_with(".exe") || name.ends_with(".msi") || name.ends_with(".dmg") {
        download_url = a.get("browser_download_url").and_then(|x| x.as_str()).map(|s| s.to_string());
        if name.contains("setup") || name.contains("installer") { break; }
      }
    }
  }
  UpdateInfo {
    ok: true,
    current: current.clone(),
    latest: Some(latest.clone()),
    available,
    message: if available { format!("发现新版本 {latest}（当前 {current}）") } else { format!("已是最新版本（{current}）") },
    release_url,
    download_url,
  }
}

pub const COPYRIGHT: &str = "Copyright © 2026 gaosichun540（ken · https://x.com/gaosichun540）";
