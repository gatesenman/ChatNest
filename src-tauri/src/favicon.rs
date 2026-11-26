use std::time::Duration;

use base64::Engine;
use url::Url;

/// Download the site's own icon and return a data URL the shell can store.
/// Nothing here is fetched again after the tile is saved.
pub async fn cache_site_icon(page: String) -> Result<Option<String>, String> {
    let normalized = crate::logic::normalize_url(&page)?;
    let page_url = Url::parse(&normalized).map_err(|error| error.to_string())?;
    if page_url.scheme() != "http" && page_url.scheme() != "https" {
        return Ok(None);
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::limited(4))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
        .map_err(|error| error.to_string())?;

    let mut candidates = Vec::new();
    if let Ok(response) = client.get(page_url.clone()).send().await {
        if let Ok(html) = response.text().await {
            candidates.extend(icon_hrefs(&html, &page_url));
        }
    }
    for path in ["/apple-touch-icon.png", "/favicon.ico"] {
        if let Ok(url) = page_url.join(path) {
            candidates.push(url);
        }
    }

    for candidate in candidates {
        if let Some(data_url) = fetch_one(&client, &candidate).await {
            return Ok(Some(data_url));
        }
    }
    Ok(None)
}

fn icon_hrefs(html: &str, base: &Url) -> Vec<Url> {
    let mut found = Vec::new();
    let lower = html.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut start = 0;
    while let Some(rel) = lower[start..].find("<link") {
        let from = start + rel;
        let end = lower[from..].find('>').map(|index| from + index).unwrap_or(lower.len());
        let tag = &html[from..end.min(html.len())];
        let tag_lower = &lower[from..end];
        if tag_lower.contains("icon") {
            if let Some(href) = attribute(tag, "href") {
                if let Ok(url) = base.join(href.trim()) {
                    let rank = if tag_lower.contains("apple-touch") {
                        0
                    } else if href.to_ascii_lowercase().contains(".png") || href.to_ascii_lowercase().contains(".svg") {
                        1
                    } else {
                        2
                    };
                    found.push((rank, url));
                }
            }
        }
        start = end;
        if start >= bytes.len() {
            break;
        }
    }
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, url)| url).collect()
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{name}=");
    let index = lower.find(&needle)?;
    let rest = &tag[index + needle.len()..];
    let quote = rest.chars().next()?;
    if quote == '"' || quote == '\'' {
        let rest = &rest[1..];
        let end = rest.find(quote)?;
        Some(&rest[..end])
    } else {
        Some(rest.split_whitespace().next().unwrap_or("").trim_end_matches('>'))
    }
}

async fn fetch_one(client: &reqwest::Client, url: &Url) -> Option<String> {
    let response = client.get(url.clone()).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let kind = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = response.bytes().await.ok()?;
    if bytes.len() < 32 || bytes.len() > 180_000 {
        return None;
    }
    let mime = sniff(&bytes, &kind, url.as_str())?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("data:{mime};base64,{encoded}"))
}

#[cfg(test)]
mod tests {
    use super::cache_site_icon;

    #[test]
    fn saves_the_sites_png_favicon() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        // 1x1 png
        let png = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
        )
        .unwrap();
        let png_for_thread = png.clone();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let body = format!(
                "<html><head><link rel=\"icon\" href=\"/favicon.png\"></head><body>hi</body></html>"
            );
            let header = format!("HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body.as_bytes());
            drop(stream);
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut buf);
            let header = format!("HTTP/1.1 200 OK\r\ncontent-type: image/png\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", png_for_thread.len());
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&png_for_thread);
        });
        let icon = tauri::async_runtime::block_on(cache_site_icon(format!("http://127.0.0.1:{port}/"))).unwrap();
        let icon = icon.expect("favicon");
        assert!(icon.starts_with("data:image/png;base64,"), "{icon}");
    }
}

fn sniff(bytes: &[u8], content_type: &str, url: &str) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG") {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF8") {
        return Some("image/gif");
    }
    if bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return Some("image/x-icon");
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_ascii_lowercase();
    if head.contains("<svg") {
        return Some("image/svg+xml");
    }
    if content_type.contains("text/html") || head.contains("<!doctype") || head.contains("<html") {
        return None;
    }
    if content_type.contains("png") {
        return Some("image/png");
    }
    if url.to_ascii_lowercase().ends_with(".svg") || content_type.contains("svg") {
        return Some("image/svg+xml");
    }
    None
}
