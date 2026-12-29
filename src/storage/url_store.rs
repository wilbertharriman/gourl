//! Trait and shared normalization helpers for short URL alias storage.

use std::error::Error;

/// Storage mapping short aliases to target URLs.
pub trait UrlStore {
    /// Error type returned when a storage operation fails.
    type Error: Error;

    /// Looks up the target URL for `alias` (case-insensitive, surrounding whitespace ignored).
    ///
    /// # Errors
    /// Returns an error if the underlying storage lookup fails.
    fn resolve(&self, alias: &str) -> Result<Option<String>, Self::Error>;

    /// Stores `target` under `alias` (case-insensitive, surrounding whitespace ignored),
    /// replacing any existing mapping, and returns the stored target URL.
    ///
    /// Keeps `http://` and `https://` targets intact (lowercasing the scheme) and prepends
    /// `http://` to all other inputs.
    ///
    /// # Errors
    /// Returns an error if the underlying storage write fails.
    fn save(&self, alias: &str, target: &str) -> Result<String, Self::Error>;
}

pub(super) fn normalize_alias(alias: &str) -> String {
    alias.trim().to_ascii_lowercase()
}

pub(super) fn normalize_target(url: &str) -> String {
    let trimmed = url.trim();
    if let Some((scheme, rest)) = trimmed.split_once("://") {
        if scheme.eq_ignore_ascii_case("http") {
            return format!("http://{rest}");
        }
        if scheme.eq_ignore_ascii_case("https") {
            return format!("https://{rest}");
        }
    }
    // Unconditionally prepend `http://` to other schemes (e.g., `javascript:`, `data:`)
    // so they fail harmlessly instead of becoming XSS vectors if rendered as links.
    format!("http://{trimmed}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_target_keeps_http_and_https_and_prepends_http_otherwise() {
        assert_eq!(normalize_target("https://github.com"), "https://github.com");
        assert_eq!(
            normalize_target("https://www.github.com"),
            "https://www.github.com"
        );
        assert_eq!(
            normalize_target("http://example.com/path?q=1"),
            "http://example.com/path?q=1"
        );
        assert_eq!(
            normalize_target("HTTPS://Docs.Google.com"),
            "https://Docs.Google.com"
        );
        assert_eq!(
            normalize_target("  HTTP://localhost:8080  "),
            "http://localhost:8080"
        );
        assert_eq!(
            normalize_target("www.example.com/docs"),
            "http://www.example.com/docs"
        );
        assert_eq!(
            normalize_target("google.com/maps"),
            "http://google.com/maps"
        );
        assert_eq!(
            normalize_target("example.com/?next=https://other.com"),
            "http://example.com/?next=https://other.com"
        );
        assert_eq!(
            normalize_target("javascript:alert(1)"),
            "http://javascript:alert(1)"
        );
        assert_eq!(
            normalize_target("ftp://files.example.com"),
            "http://ftp://files.example.com"
        );
        assert_eq!(
            normalize_target("file:///etc/passwd"),
            "http://file:///etc/passwd"
        );
    }
}
