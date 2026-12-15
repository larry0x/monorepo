use std::sync::LazyLock;

use sha2::{Digest, Sha256};

/// A compiled-in static web asset with its precomputed content-derived strong
/// `ETag`.
#[derive(Debug, Clone, Copy)]
pub struct StaticAsset {
    pub content_type: &'static str,
    pub bytes: &'static [u8],
    pub etag: &'static str,
}

const STYLE_CSS_BYTES: &[u8] = include_bytes!("../assets/style.css");
const APP_JS_BYTES: &[u8] = include_bytes!("../assets/app.js");

static STYLE_CSS_ETAG: LazyLock<String> = LazyLock::new(|| compute_etag(STYLE_CSS_BYTES));
static APP_JS_ETAG: LazyLock<String> = LazyLock::new(|| compute_etag(APP_JS_BYTES));

/// Computes a strong quoted SHA-256 `ETag` value for `bytes`.
pub fn compute_etag(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!("\"{}\"", hex::encode(digest))
}

/// Looks up an embedded static asset by its URL path relative to `/assets/`.
pub fn lookup_asset(path: &str) -> Option<StaticAsset> {
    match path {
        "style.css" => Some(StaticAsset {
            content_type: "text/css; charset=utf-8",
            bytes: STYLE_CSS_BYTES,
            etag: STYLE_CSS_ETAG.as_str(),
        }),
        "app.js" => Some(StaticAsset {
            content_type: "application/javascript; charset=utf-8",
            bytes: APP_JS_BYTES,
            etag: APP_JS_ETAG.as_str(),
        }),
        _ => None,
    }
}

/// Evaluates whether an HTTP `If-None-Match` header value matches `etag`
/// (supporting exact strong quotes, weak `W/` tags, comma-separated tag lists,
/// and `*`).
pub fn if_none_match_matches(header_value: &str, etag: &str) -> bool {
    let target = strip_weak_prefix(etag.trim());
    header_value.split(',').any(|candidate| {
        let trimmed = candidate.trim();
        trimmed == "*" || strip_weak_prefix(trimmed) == target
    })
}

fn strip_weak_prefix(tag: &str) -> &str {
    tag.strip_prefix("W/")
        .or_else(|| tag.strip_prefix("w/"))
        .unwrap_or(tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_embedded_style_css_with_stable_sha256_etag() {
        let asset = lookup_asset("style.css").expect("style.css must be embedded");
        assert_eq!(asset.content_type, "text/css; charset=utf-8");
        assert!(!asset.bytes.is_empty());
        assert!(asset.etag.starts_with('"') && asset.etag.ends_with('"'));
        assert_eq!(asset.etag.len(), 66);
        let js_asset = lookup_asset("app.js").expect("app.js must be embedded");
        assert_eq!(
            js_asset.content_type,
            "application/javascript; charset=utf-8"
        );
        assert!(!js_asset.bytes.is_empty());
        assert_eq!(js_asset.etag.len(), 66);
        assert!(lookup_asset("../Cargo.toml").is_none());
        assert!(lookup_asset("missing.css").is_none());
    }

    #[test]
    fn if_none_match_handles_strong_weak_lists_and_wildcard() {
        let etag = "\"abc123\"";
        assert!(if_none_match_matches("\"abc123\"", etag));
        assert!(if_none_match_matches("W/\"abc123\"", etag));
        assert!(if_none_match_matches("\"other\", \"abc123\"", etag));
        assert!(if_none_match_matches("*", etag));
        assert!(!if_none_match_matches("\"different\"", etag));
    }
}
