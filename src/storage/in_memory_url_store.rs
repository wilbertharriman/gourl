//! Thread-safe in-memory implementation of [`UrlStore`].

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, RwLock};

use crate::storage::url_store::{UrlStore, normalize_alias, normalize_target};

/// Thread-safe in-memory store mapping short aliases to target URLs.
#[derive(Clone, Debug, Default)]
pub struct InMemoryUrlStore {
    entries: Arc<RwLock<HashMap<String, String>>>,
}

impl InMemoryUrlStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl UrlStore for InMemoryUrlStore {
    type Error = Infallible;

    fn resolve(&self, alias: &str) -> Result<Option<String>, Self::Error> {
        let normalized_alias = normalize_alias(alias);
        let entries = self
            .entries
            .read()
            .expect("URL store lock should not be poisoned");
        Ok(entries.get(&normalized_alias).cloned())
    }

    fn save(&self, alias: &str, target: &str) -> Result<String, Self::Error> {
        let normalized_alias = normalize_alias(alias);
        let normalized_target = normalize_target(target);
        let mut entries = self
            .entries
            .write()
            .expect("URL store lock should not be poisoned");
        entries.insert(normalized_alias, normalized_target.clone());
        Ok(normalized_target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_returns_none_for_unknown_alias() {
        let store = InMemoryUrlStore::new();
        assert_eq!(store.resolve("missing"), Ok(None));
    }

    #[test]
    fn save_and_resolve_normalize_alias_and_target() {
        let store = InMemoryUrlStore::new();

        assert_eq!(
            store.save("  GH  ", "  github.com  ").as_deref(),
            Ok("http://github.com")
        );
        assert_eq!(
            store.resolve("gh").unwrap().as_deref(),
            Some("http://github.com")
        );
        assert_eq!(
            store.resolve("  Gh ").unwrap().as_deref(),
            Some("http://github.com")
        );
    }

    #[test]
    fn save_overwrites_existing_alias() {
        let store = InMemoryUrlStore::new();
        assert_eq!(
            store.save("gh", "https://github.com").as_deref(),
            Ok("https://github.com")
        );
        assert_eq!(
            store.save("GH", "https://github.com/pulls").as_deref(),
            Ok("https://github.com/pulls")
        );

        assert_eq!(
            store.resolve("gh").unwrap().as_deref(),
            Some("https://github.com/pulls")
        );
    }

    #[test]
    fn write_after_clone_updates_shared_state() {
        let original = InMemoryUrlStore::new();
        assert_eq!(
            original.save("initial", "https://example.com").as_deref(),
            Ok("https://example.com")
        );

        let cloned = original.clone();

        // Writing through the original after cloning is visible to the clone.
        assert_eq!(
            original.save("from_original", "https://docs.rs").as_deref(),
            Ok("https://docs.rs")
        );
        assert_eq!(
            cloned.resolve("from_original").unwrap().as_deref(),
            Some("https://docs.rs")
        );

        // Writing and overwriting through the clone is visible to the original.
        assert_eq!(
            cloned.save("from_clone", "https://crates.io").as_deref(),
            Ok("https://crates.io")
        );
        assert_eq!(
            cloned
                .save("initial", "http://updated.example.com")
                .as_deref(),
            Ok("http://updated.example.com")
        );
        assert_eq!(
            original.resolve("from_clone").unwrap().as_deref(),
            Some("https://crates.io")
        );
        assert_eq!(
            original.resolve("initial").unwrap().as_deref(),
            Some("http://updated.example.com")
        );
    }
}
