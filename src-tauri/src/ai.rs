//! Optional OpenAI-compatible assistant (digest, summarize, translate, draft).
//! Off by default. The key lives in the vault, never in state.json.

use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct AiConfig {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub has_key: bool,
}

pub fn config() -> AiConfig {
    let settings = crate::session::ai_settings();
    AiConfig {
        enabled: settings.0,
        base_url: settings.1,
        model: settings.2,
        has_key: crate::vault::get("ai").is_some_and(|key| !key.is_empty()),
    }
}

/// Returns the model text, or an error the UI can show as-is.
pub fn complete(system: &str, user: &str) -> Result<String, String> {
    let cfg = config();
    if !cfg.enabled {
        return Err("AI 助手未启用。请在设置中开启并填写接口信息。".into());
    }
    if cfg.base_url.trim().is_empty() || cfg.model.trim().is_empty() {
        return Err("请先在设置中填写接口地址和模型名称。".into());
    }
    let key = crate::vault::get("ai").filter(|key| !key.is_empty()).ok_or_else(|| "请先在设置中保存 API 密钥。".to_string())?;
    let url = format!("{}/chat/completions", cfg.base_url.trim().trim_end_matches('/'));
    let body = serde_json::json!({
        "model": cfg.model,
        "temperature": 0.3,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    });
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .post(&url)
        .header("authorization", format!("Bearer {key}"))
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .map_err(|error| format!("无法连接 AI 接口：{error}"))?;
    let status = response.status();
    let text = response.text().map_err(|error| error.to_string())?;
    if !status.is_success() {
        let snippet: String = text.chars().take(240).collect();
        return Err(format!("AI 接口返回 {status}: {snippet}"));
    }
    let parsed: ChatResponse = serde_json::from_str(&text).map_err(|error| format!("AI 返回无法解析：{error}"))?;
    let content = parsed
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .unwrap_or_default()
        .trim()
        .to_string();
    if content.is_empty() {
        return Err("AI 接口未返回内容。".into());
    }
    Ok(content)
}

#[derive(Deserialize)]
struct ChatResponse {
    #[serde(default)]
    choices: Vec<Choice>,
}
#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    message: ChatMessage,
}
#[derive(Default, Deserialize)]
struct ChatMessage {
    #[serde(default)]
    content: Option<String>,
}

pub fn local_digest(items: &[(String, String, String)]) -> String {
    if items.is_empty() {
        return "暂无未读消息。".into();
    }
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (app, title, body) in items {
        groups.entry(app.clone()).or_default().push((title.clone(), body.clone()));
    }
    let mut out = String::from("本地摘要（未启用 AI 时根据未读通知整理，并非模型生成）：\n");
    for (app, rows) in groups {
        out.push_str(&format!("\n{app} · {} 条\n", rows.len()));
        for (title, body) in rows.into_iter().take(4) {
            let line = if body.is_empty() { title } else if title.is_empty() { body } else { format!("{title} — {body}") };
            let line: String = line.chars().take(80).collect();
            out.push_str(&format!("· {line}\n"));
        }
    }
    out
}
