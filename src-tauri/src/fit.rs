//! Fit-to-width. Some sites (Shopee Seller Centre, many admin consoles) pin their layout
//! with `min-width: 1200px`, so a ~950 CSS px pane gets a horizontal scrollbar however
//! exact our bounds are. The page script reports the document's scroll width when it
//! overflows; the tile is then zoomed out just enough to fit, never below MIN_FIT and
//! never above the user's own zoom. Widening the window brings the user's zoom back.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

pub const MIN_FIT: f64 = 0.67;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Need {
    Width(u32),
    /// The overflow grew with the viewport (e.g. `width: 110vw`): zoom cannot fix it.
    Unfittable,
}

#[derive(Default)]
struct Fit {
    /// (tile id, host) -> what the page needs.
    needs: HashMap<(String, String), Need>,
    /// tile id -> host of the page it shows now.
    hosts: HashMap<String, String>,
    /// tile id -> zoom last handed to WebView2.
    applied: HashMap<String, f64>,
}

static FIT: Mutex<Option<Fit>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Fit) -> R) -> R {
    let mut guard = FIT.lock().unwrap_or_else(|poison| poison.into_inner());
    f(guard.get_or_insert_with(Fit::default))
}

/// The zoom to use: the user's zoom, or less when the page needs more width than the pane.
pub fn fit_zoom(user: f64, pane_css_at_1: f64, need: Option<Need>) -> f64 {
    let Some(Need::Width(need)) = need else { return user };
    if need == 0 || pane_css_at_1 <= 0.0 {
        return user;
    }
    let fit = (pane_css_at_1 / f64::from(need) * 100.0).floor() / 100.0;
    if fit >= user {
        user
    } else if fit < MIN_FIT {
        // Tiny text is worse than a scrollbar; leave the page alone.
        user
    } else {
        fit
    }
}

/// Record an overflow report. Returns true when the tile's zoom should be recomputed.
pub fn report(id: &str, host: &str, need: u32, have: u32) -> bool {
    // A parked 1×1 webview reports have≈2 CSS px; fitting that would shrink the
    // real pane the next time the tile is shown.
    if have < 80 {
        return false;
    }
    with(|fit| {
        fit.hosts.insert(id.to_string(), host.to_string());
        let key = (id.to_string(), host.to_string());
        let applied = fit.applied.get(id).copied();
        let old = fit.needs.get(&key).copied();
        let next = match old {
            Some(Need::Unfittable) => return false,
            // Still overflowing after we fitted, and by more than before: the page widens
            // with the viewport, so stop chasing it.
            Some(Need::Width(prev)) if applied.is_some() && need > prev + prev / 50 && have > 0 => Need::Unfittable,
            Some(Need::Width(prev)) => Need::Width(prev.max(need)),
            None => Need::Width(need),
        };
        fit.needs.insert(key, next);
        old != Some(next)
    })
}

pub fn page_host(id: &str, host: &str) {
    with(|fit| {
        fit.hosts.insert(id.to_string(), host.to_string());
    });
}

pub fn forget(id: &str) {
    with(|fit| {
        fit.applied.remove(id);
        fit.hosts.remove(id);
        fit.needs.retain(|(tile, _), _| tile != id);
    });
}

fn need_for(id: &str) -> Option<Need> {
    with(|fit| {
        let host = fit.hosts.get(id)?.clone();
        fit.needs.get(&(id.to_string(), host)).copied()
    })
}

pub fn describe(id: &str) -> String {
    let applied = with(|fit| fit.applied.get(id).copied());
    format!("need={:?} applied={:?}", need_for(id), applied)
}

/// Width of the tile's viewport in CSS px at zoom 1.
fn pane_css(app: &AppHandle, id: &str) -> Option<f64> {
    if let Some(window) = app.get_webview_window(&crate::tiles::label(id)) {
        let scale = window.scale_factor().ok()?;
        let inner = window.inner_size().ok()?;
        return Some(f64::from(inner.width) / scale);
    }
    let window = crate::tiles::main_window(app)?;
    let scale = window.scale_factor().ok()?;
    let (_, size) = crate::tiles::content_rect(&window);
    Some(f64::from(size.width) / scale)
}

/// Push the right zoom to the tile's webview if it changed. Cheap to call often.
pub fn apply(app: &AppHandle, id: &str) {
    let Some(user) = crate::session::tile_zoom(id) else { return };
    let enabled = crate::session::fit_width_enabled();
    let want = match (enabled, pane_css(app, id)) {
        (true, Some(css)) => fit_zoom(user, css, need_for(id)),
        _ => user,
    };
    let changed = with(|fit| {
        let same = fit.applied.get(id).is_some_and(|last| (last - want).abs() < 0.005);
        if !same {
            fit.applied.insert(id.to_string(), want);
        }
        !same
    });
    if !changed {
        return;
    }
    if let Some(webview) = app.get_webview(&crate::tiles::label(id)) {
        crate::diag::line(&format!("zoom {id} user={user} applied={want} {}", describe(id)));
        let _ = webview.set_zoom(want);
    }
}

/// Force the next apply() to reach WebView2 (a fresh page resets its zoom).
pub fn invalidate(id: &str) {
    with(|fit| {
        fit.applied.remove(id);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_a_fixed_min_width_page() {
        // Shopee Seller: min-width 1200 in a 956 CSS px pane.
        assert_eq!(fit_zoom(1.0, 956.0, Some(Need::Width(1200))), 0.79);
        assert_eq!(fit_zoom(1.0, 1300.0, Some(Need::Width(1200))), 1.0);
        assert_eq!(fit_zoom(0.9, 1000.0, Some(Need::Width(1200))), 0.83);
        assert_eq!(fit_zoom(1.0, 600.0, Some(Need::Width(1200))), 1.0, "below MIN_FIT keep the user's zoom");
        assert_eq!(fit_zoom(1.0, 956.0, Some(Need::Unfittable)), 1.0);
        assert_eq!(fit_zoom(1.2, 956.0, None), 1.2);
    }

    #[test]
    fn viewport_relative_overflow_is_given_up() {
        assert!(report("t", "h", 1050, 956));
        with(|fit| fit.applied.insert("t".into(), 0.9));
        assert!(report("t", "h", 1200, 1060));
        assert_eq!(need_for("t"), Some(Need::Unfittable));
        assert!(!report("t", "h", 1300, 1060));
        forget("t");
        assert_eq!(need_for("t"), None);
    }
}
