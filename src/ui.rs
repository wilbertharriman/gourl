//! Server-rendered HTML views embedded at compile time.

use axum::response::Html;

const INDEX_HTML: &str = include_str!("../templates/index.html");

/// Returns the index page containing the link-creation form.
pub fn index_page() -> Html<&'static str> {
    Html(INDEX_HTML)
}
