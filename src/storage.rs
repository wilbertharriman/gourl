//! Storage abstractions and implementations for short URL aliases.

mod in_memory_url_store;
mod url_store;

pub use in_memory_url_store::InMemoryUrlStore;
pub use url_store::UrlStore;
