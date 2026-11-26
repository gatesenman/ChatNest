use chrono::{Datelike, Timelike, Weekday};

use crate::model::{License, Settings, Tile};

pub const BASIC_LIMIT: usize = 2;
const TRIAL_MS: i64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Trial,
    Basic,
    Pro,
}

impl Plan {
    pub fn as_str(self) -> &'static str {
        match self {
            Plan::Trial => "trial",
            Plan::Basic => "basic",
            Plan::Pro => "pro",
        }
    }
}

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

pub fn parse_hhmm(value: &str) -> Option<u32> {
    let (hours, minutes) = value.trim().split_once(':')?;
    let hours: u32 = hours.parse().ok()?;
    let minutes: u32 = minutes.parse().ok()?;
    if hours > 23 || minutes > 59 || minutes > 99 {
        return None;
    }
    if hours.to_string().len() > 2 {
        return None;
    }
    Some(hours * 60 + minutes)
}

pub fn in_quiet_range(now: u32, start: u32, end: u32) -> bool {
    if start == end {
        return true;
    }
    if start < end {
        now >= start && now < end
    } else {
        now >= start || now < end
    }
}

pub fn parse_unread_title(title: &str) -> Option<u32> {
    let trimmed = title.trim();
    if trimmed.is_empty() || trimmed.starts_with('\u{2060}') {
        return None;
    }
    if let Some(count) = first_paren(trimmed) {
        return Some(count);
    }
    // Byte offsets must come from the same string and land on char boundaries; a
    // Chinese title sliced mid-character would panic (and panic = abort).
    if let Some(at) = find_ascii_ci(trimmed, "unread") {
        let mut before_start = at.saturating_sub(8);
        while !trimmed.is_char_boundary(before_start) {
            before_start += 1;
        }
        let mut after_end = (at + "unread".len() + 12).min(trimmed.len());
        while !trimmed.is_char_boundary(after_end) {
            after_end -= 1;
        }
        let before = trimmed.get(before_start..at).unwrap_or_default();
        let after = trimmed.get(at + "unread".len()..after_end).unwrap_or_default();
        if let Some(count) = trailing_number(before).or_else(|| leading_number(after)) {
            return Some(count);
        }
    }
    if let Some(at) = trimmed.find("条未读") {
        if let Some(count) = trailing_number(&trimmed[..at]) {
            return Some(count);
        }
    }
    None
}

fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    let hay = haystack.as_bytes();
    let pin = needle.as_bytes();
    (0..hay.len().saturating_sub(pin.len() - 1)).find(|&start| {
        hay[start..start + pin.len()].eq_ignore_ascii_case(pin)
    })
}

fn first_paren(value: &str) -> Option<u32> {
    for (open, close) in [('(', ')'), ('（', '）'), ('[', ']')] {
        if let Some(start) = value.find(open) {
            let inner_start = start + open.len_utf8();
            if let Some(end) = value[inner_start..].find(close) {
                if let Some(count) = clamp_count(value[inner_start..inner_start + end].trim()) {
                    return Some(count);
                }
            }
        }
    }
    None
}

fn clamp_count(value: &str) -> Option<u32> {
    if value.is_empty() || value.len() > 4 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let parsed: u32 = value.parse().ok()?;
    if parsed > 9999 {
        return None;
    }
    Some(parsed)
}

fn trailing_number(value: &str) -> Option<u32> {
    let bytes = value.as_bytes();
    let mut end = bytes.len();
    while end > 0 && !bytes[end - 1].is_ascii_digit() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && bytes[start - 1].is_ascii_digit() && end - start < 4 {
        start -= 1;
    }
    if start == end {
        return None;
    }
    clamp_count(&value[start..end])
}

fn leading_number(value: &str) -> Option<u32> {
    let bytes = value.as_bytes();
    let mut start = 0;
    while start < bytes.len() && !bytes[start].is_ascii_digit() {
        start += 1;
    }
    let mut end = start;
    while end < bytes.len() && bytes[end].is_ascii_digit() && end - start < 4 {
        end += 1;
    }
    if start == end {
        return None;
    }
    clamp_count(&value[start..end])
}

pub fn effective_plan(license: &License, trial_started_at: i64, now: i64) -> Plan {
    if license.pro {
        return Plan::Pro;
    }
    if now < trial_started_at.saturating_add(TRIAL_MS) {
        Plan::Trial
    } else {
        Plan::Basic
    }
}

pub fn trial_ends_at(trial_started_at: i64) -> i64 {
    trial_started_at.saturating_add(TRIAL_MS)
}

pub fn theme_allowed(plan: Plan, theme: &str) -> bool {
    const ALL: [&str; 6] = ["classic", "ocean", "forest", "lavender", "sakura", "paper"];
    if !ALL.contains(&theme) {
        return false;
    }
    match plan {
        Plan::Basic => theme == "classic",
        Plan::Trial | Plan::Pro => true,
    }
}

pub fn is_paused(settings: &Settings, now: i64) -> bool {
    if settings.pause_indefinite {
        return true;
    }
    matches!(settings.pause_until, Some(until) if now < until)
}

pub fn local_clock() -> (Weekday, u32) {
    let now = chrono::Local::now();
    (now.weekday(), now.hour() * 60 + now.minute())
}

pub fn quiet_schedule_active(settings: &Settings, weekday: Weekday, minutes: u32) -> bool {
    if !settings.quiet_enabled {
        return false;
    }
    if settings.quiet_weekends && matches!(weekday, Weekday::Sat | Weekday::Sun) {
        return true;
    }
    let Some(start) = parse_hhmm(&settings.quiet_start) else {
        return false;
    };
    let Some(end) = parse_hhmm(&settings.quiet_end) else {
        return false;
    };
    in_quiet_range(minutes, start, end)
}

pub fn notifications_blocked(settings: &Settings, tile: &Tile, now: i64, weekday: Weekday, minutes: u32) -> bool {
    if tile.muted || is_paused(settings, now) {
        return true;
    }
    tile.quiet && quiet_schedule_active(settings, weekday, minutes)
}

pub fn display_unread(tile: &Tile, now: i64) -> u32 {
    let dom = if now.saturating_sub(tile.dom_unread_at) < 20_000 {
        tile.dom_unread
    } else {
        0
    };
    tile.title_unread.max(dom).max(tile.notify_unread)
}

pub fn refresh_unread(tile: &mut Tile, now: i64) {
    tile.unread = display_unread(tile, now);
}

pub fn aggregate_unread(tiles: &[Tile]) -> u32 {
    tiles.iter().filter(|tile| tile.enabled).map(|tile| tile.unread).sum()
}

pub fn normalize_url(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Enter a full http or https address.".into());
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let url = url::Url::parse(&with_scheme).map_err(|_| "Enter a full http or https address.".to_string())?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("Only http and https addresses can be added.".into());
    }
    Ok(url.to_string())
}

pub fn is_pro_key(key: &str, prefix: &str) -> bool {
    let normalized = key.trim().to_ascii_uppercase();
    let expected = prefix.trim().to_ascii_uppercase();
    normalized == expected || normalized.starts_with(&format!("{expected}-"))
}

pub fn clamp_zoom(value: f64) -> f64 {
    let stepped = (value * 10.0).round() / 10.0;
    stepped.clamp(0.5, 2.5)
}

pub fn next_copy_name(base: &str, existing: &[String]) -> String {
    if !existing.iter().any(|name| name == base) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base} {n}");
        if !existing.iter().any(|name| name == &candidate) {
            return candidate;
        }
        n += 1;
    }
}

pub fn enforce(model: &mut crate::model::Model, now: i64) -> bool {
    let plan = effective_plan(&model.license, model.trial_started_at, now);
    let mut changed = false;
    if plan != Plan::Basic {
        for tile in &mut model.tiles {
            if !tile.enabled {
                tile.enabled = true;
                changed = true;
            }
        }
        return changed;
    }
    if model.theme != "classic" {
        model.theme = "classic".into();
        changed = true;
    }
    let mut enabled: Vec<usize> = model
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, tile)| tile.enabled)
        .map(|(index, _)| index)
        .collect();
    if enabled.len() > BASIC_LIMIT {
        enabled.sort_by_key(|index| std::cmp::Reverse(model.tiles[*index].last_used));
        for index in enabled.into_iter().skip(BASIC_LIMIT) {
            model.tiles[index].enabled = false;
            model.tiles[index].sleeping = true;
            changed = true;
        }
    }
    if let Some(active) = &model.active_id {
        let usable = model.tiles.iter().any(|tile| &tile.id == active && tile.enabled);
        if !usable {
            model.active_id = model.tiles.iter().find(|tile| tile.enabled).map(|tile| tile.id.clone());
            changed = true;
        }
    }
    changed
}

pub fn profile_bytes(id: &str) -> [u8; 16] {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in id.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&hash.to_le_bytes());
    out[8..].copy_from_slice(&hash.rotate_left(17).to_le_bytes());
    if out == [0u8; 16] {
        out[0] = 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unread_title_handles_chinese_without_panicking() {
        assert_eq!(parse_unread_title("微信（3）"), Some(3));
        assert_eq!(parse_unread_title("钉钉 [12]"), Some(12));
        assert_eq!(parse_unread_title("你有 5 条未读消息"), Some(5));
        assert_eq!(parse_unread_title("中文中文unread中文中文中文中文"), None);
        assert_eq!(parse_unread_title("ÄÖÜ 7 unread"), Some(7));
    }

    #[test]
    fn reads_counts_from_titles() {
        assert_eq!(parse_unread_title("(3) WhatsApp"), Some(3));
        assert_eq!(parse_unread_title("Inbox (12) - Gmail"), Some(12));
        assert_eq!(parse_unread_title("Discord | 4 unread"), Some(4));
        assert_eq!(parse_unread_title("5 unread messages"), Some(5));
        assert_eq!(parse_unread_title("WhatsApp"), None);
        assert_eq!(parse_unread_title("\u{2060}CN|abcd"), None);
    }

    #[test]
    fn quiet_hours_cross_midnight_and_weekends() {
        let mut settings = Settings::default();
        settings.quiet_enabled = true;
        settings.quiet_start = "19:00".into();
        settings.quiet_end = "08:00".into();
        settings.quiet_weekends = true;
        assert!(quiet_schedule_active(&settings, Weekday::Mon, 19 * 60));
        assert!(quiet_schedule_active(&settings, Weekday::Tue, 7 * 60));
        assert!(!quiet_schedule_active(&settings, Weekday::Wed, 12 * 60));
        assert!(quiet_schedule_active(&settings, Weekday::Sat, 12 * 60));
        settings.quiet_weekends = false;
        assert!(!quiet_schedule_active(&settings, Weekday::Sun, 12 * 60));
    }

    #[test]
    fn trial_then_basic_and_pro_key() {
        let license = License::default();
        let start = 1_000_000;
        assert_eq!(effective_plan(&license, start, start + 1_000), Plan::Trial);
        assert_eq!(
            effective_plan(&license, start, start + 31 * 24 * 60 * 60 * 1000),
            Plan::Basic
        );
        assert!(is_pro_key("chatnest-pro", "CHATNEST-PRO"));
        assert!(is_pro_key("CHATNEST-PRO-LOCAL", "CHATNEST-PRO"));
        assert!(!is_pro_key("nope", "CHATNEST-PRO"));
        assert!(theme_allowed(Plan::Trial, "sakura"));
        assert!(!theme_allowed(Plan::Basic, "sakura"));
        assert!(theme_allowed(Plan::Basic, "classic"));
    }
}

#[cfg(test)]
mod acl_tests {
    /// Every command in generate_handler! must be in build.rs and the default capability,
    /// otherwise the UI gets "Command X not allowed by ACL" at runtime (bit us in 0.3.0).
    #[test]
    fn every_handler_is_allowed() {
        let lib = include_str!("lib.rs");
        let start = lib.find("generate_handler![").unwrap() + "generate_handler![".len();
        let end = start + lib[start..].find(']').unwrap();
        let build = include_str!("../build.rs");
        let caps = include_str!("../capabilities/default.json");
        for name in lib[start..end].split(',').map(str::trim).filter(|name| !name.is_empty()) {
            assert!(build.contains(&format!("\"{name}\"")), "{name} missing from build.rs");
            let perm = format!("\"allow-{}\"", name.replace('_', "-"));
            assert!(caps.contains(&perm), "{perm} missing from capabilities/default.json");
        }
    }
}
