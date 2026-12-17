//! Thread-safe in-memory implementation of [`UrlStore`].

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::storage::url_store::{UrlStore, normalize_alias, normalize_target};

/// Thread-safe in-memory store mapping short aliases to target URLs.
#[derive(Clone, Debug)]
pub struct InMemoryUrlStore {
    entries: Arc<RwLock<HashMap<String, String>>>,
}

impl InMemoryUrlStore {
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
            (String::from("google"), String::from("https://google.com")),
            (String::from("yt"), String::from("https://youtube.com")),
            (
                String::from("docs"),
                String::from("https://docs.google.com"),
            ),
            (
                String::from("maps"),
                String::from("https://google.com/maps"),
            ),
            (
                String::from("finance"),
                String::from("https://google.com/finance"),
            ),
            (
                String::from("gemini"),
                String::from("https://gemini.google.com"),
            ),
            (
                String::from("sheets"),
                String::from("https://sheets.google.com"),
            ),
            (
                String::from("drive"),
                String::from("https://drive.google.com"),
            ),
            (
                String::from("hackertube"),
                String::from("https://hackertube.org"),
            ),
            (
                String::from("music"),
                String::from("https://music.youtube.com"),
            ),
            (String::from("mail"), String::from("https://gmail.com")),
        ]);
        Self {
            entries: Arc::new(RwLock::new(entries)),
        }
    }
}

impl UrlStore for InMemoryUrlStore {
    fn resolve(&self, alias: &str) -> Option<String> {
        let normalized_alias = normalize_alias(alias);
        let entries = self
            .entries
            .read()
            .expect("URL store lock should not be poisoned");
        entries.get(&normalized_alias).cloned()
    }

    fn save(&self, alias: &str, target: &str) -> String {
        let normalized_alias = normalize_alias(alias);
        let normalized_target = normalize_target(target);
        let mut entries = self
            .entries
            .write()
            .expect("URL store lock should not be poisoned");
        entries.insert(normalized_alias, normalized_target.clone());
        normalized_target
    }
}

impl Default for InMemoryUrlStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_returns_none_for_unknown_alias() {
        let store = InMemoryUrlStore::new();
        assert_eq!(store.resolve("missing"), None);
    }

    #[test]
    fn save_and_resolve_normalize_alias_and_target() {
        let store = InMemoryUrlStore::new();
        let saved = store.save("  GH  ", "  github.com  ");

        assert_eq!(saved, "http://github.com");
        assert_eq!(store.resolve("gh").as_deref(), Some("http://github.com"));
        assert_eq!(store.resolve("  Gh ").as_deref(), Some("http://github.com"));
    }

    #[test]
    fn save_overwrites_existing_alias() {
        let store = InMemoryUrlStore::new();
        store.save("gh", "https://github.com");
        store.save("GH", "https://github.com/pulls");

        assert_eq!(
            store.resolve("gh").as_deref(),
            Some("https://github.com/pulls")
        );
    }

    #[test]
    fn write_after_clone_updates_shared_state() {
        let original = InMemoryUrlStore::new();
        original.save("initial", "https://example.com");

        let cloned = original.clone();

        // Writing through the original after cloning is visible to the clone.
        original.save("from_original", "https://docs.rs");
        assert_eq!(
            cloned.resolve("from_original").as_deref(),
            Some("https://docs.rs")
        );

        // Writing and overwriting through the clone is visible to the original.
        cloned.save("from_clone", "https://crates.io");
        cloned.save("initial", "http://updated.example.com");
        assert_eq!(
            original.resolve("from_clone").as_deref(),
            Some("https://crates.io")
        );
        assert_eq!(
            original.resolve("initial").as_deref(),
            Some("http://updated.example.com")
        );
    }

    #[test]
    fn new_with_defaults_contains_builtin_shortcuts() {
        let store = InMemoryUrlStore::new_with_defaults();

        assert_eq!(
            store.resolve("google").as_deref(),
            Some("https://google.com")
        );
        assert_eq!(store.resolve("YT").as_deref(), Some("https://youtube.com"));
        assert_eq!(
            store.resolve("maps").as_deref(),
            Some("https://google.com/maps")
        );
    }
}
