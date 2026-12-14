//! Thread-safe in-memory storage for short URL aliases.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Thread-safe in-memory store mapping short aliases to target URLs.
#[derive(Clone, Debug)]
pub struct UrlStore {
    entries: Arc<RwLock<HashMap<String, String>>>,
}

impl UrlStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Creates a store pre-populated with built-in shortcut aliases.
    #[must_use]
    pub fn new_with_defaults() -> Self {
        let entries = HashMap::from([
            (String::from("google"), String::from("google.com")),
            (String::from("yt"), String::from("youtube.com")),
            (String::from("docs"), String::from("docs.google.com")),
            (String::from("maps"), String::from("google.com/maps")),
            (String::from("finance"), String::from("google.com/finance")),
            (String::from("gemini"), String::from("gemini.google.com")),
            (String::from("sheets"), String::from("sheets.google.com")),
            (String::from("drive"), String::from("drive.google.com")),
            (String::from("hackertube"), String::from("hackertube.org")),
            (String::from("music"), String::from("music.youtube.com")),
            (String::from("mail"), String::from("gmail.com")),
        ]);
        Self {
            entries: Arc::new(RwLock::new(entries)),
        }
    }

    /// Looks up the target URL for `alias` (case-insensitive, surrounding whitespace ignored).
    #[must_use]
    pub fn resolve(&self, alias: &str) -> Option<String> {
        let normalized_alias = normalize_alias(alias);
        let entries = self
            .entries
            .read()
            .expect("URL store lock should not be poisoned");
        entries.get(&normalized_alias).cloned()
    }

    /// Stores `target` under `alias` (case-insensitive, surrounding whitespace ignored),
    /// replacing any existing mapping.
    pub fn save(&self, alias: &str, target: &str) {
        let normalized_alias = normalize_alias(alias);
        let mut entries = self
            .entries
            .write()
            .expect("URL store lock should not be poisoned");
        entries.insert(normalized_alias, target.trim().to_owned());
    }
}

impl Default for UrlStore {
    fn default() -> Self {
        Self::new()
    }
}

fn normalize_alias(alias: &str) -> String {
    alias.trim().to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_returns_none_for_unknown_alias() {
        let store = UrlStore::new();
        assert_eq!(store.resolve("missing"), None);
    }

    #[test]
    fn save_and_resolve_normalize_alias_and_trim_target() {
        let store = UrlStore::new();
        store.save("  GH  ", "  github.com  ");

        assert_eq!(store.resolve("gh").as_deref(), Some("github.com"));
        assert_eq!(store.resolve("  Gh ").as_deref(), Some("github.com"));
    }

    #[test]
    fn save_overwrites_existing_alias() {
        let store = UrlStore::new();
        store.save("gh", "github.com");
        store.save("GH", "github.com/pulls");

        assert_eq!(store.resolve("gh").as_deref(), Some("github.com/pulls"));
    }

    #[test]
    fn write_after_clone_updates_shared_state() {
        let original = UrlStore::new();
        original.save("initial", "example.com");

        let cloned = original.clone();

        // Writing through the original after cloning is visible to the clone.
        original.save("from_original", "docs.rs");
        assert_eq!(cloned.resolve("from_original").as_deref(), Some("docs.rs"));

        // Writing and overwriting through the clone is visible to the original.
        cloned.save("from_clone", "crates.io");
        cloned.save("initial", "updated.example.com");
        assert_eq!(original.resolve("from_clone").as_deref(), Some("crates.io"));
        assert_eq!(
            original.resolve("initial").as_deref(),
            Some("updated.example.com")
        );
    }

    #[test]
    fn new_with_defaults_contains_builtin_shortcuts() {
        let store = UrlStore::new_with_defaults();

        assert_eq!(store.resolve("google").as_deref(), Some("google.com"));
        assert_eq!(store.resolve("YT").as_deref(), Some("youtube.com"));
        assert_eq!(store.resolve("maps").as_deref(), Some("google.com/maps"));
    }
}
