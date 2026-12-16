mod ui;
mod url_store;

use std::net::SocketAddr;

use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing;
use axum::{Form, Router};
use serde::Deserialize;
use tokio::net::TcpListener;

use crate::url_store::UrlStore;

#[derive(Debug, Deserialize)]
struct CreateShortUrlForm {
    alias: String,
    url: String,
}

#[tokio::main]
async fn main() {
    let url_store = UrlStore::new_with_defaults();
    let app = Router::new()
        .route("/", routing::get(root))
        .route("/_/create", routing::post(create_short_url))
        .route("/{alias}", routing::get(redirect_alias))
        .with_state(url_store);
    let addr = SocketAddr::from(([127, 0, 0, 1], 18080));
    println!("Listening on http://{addr}");

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener on localhost");
    axum::serve(listener, app)
        .await
        .expect("HTTP server terminated unexpectedly");
}

async fn root() -> Html<&'static str> {
    ui::index_page()
}

async fn create_short_url(
    State(url_store): State<UrlStore>,
    Form(form): Form<CreateShortUrlForm>,
) -> Response {
    let url = strip_http_prefix(&form.url);
    println!(
        "Received form submission: alias={:?}, url={:?}",
        form.alias, url
    );
    url_store.save(&form.alias, url);
    redirect(StatusCode::SEE_OTHER, &format!("https://{url}"))
}

fn strip_http_prefix(url: &str) -> &str {
    let trimmed = url.trim();
    if let Some((scheme, rest)) = trimmed.split_once("://")
        && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
    {
        rest
    } else {
        trimmed
    }
}

async fn redirect_alias(State(url_store): State<UrlStore>, Path(alias): Path<String>) -> Response {
    match url_store.resolve(&alias) {
        Some(target) => redirect(StatusCode::FOUND, &format!("https://{target}")),
        None => redirect(StatusCode::FOUND, "/"),
    }
}

fn redirect(status: StatusCode, location: &str) -> Response {
    let location = HeaderValue::from_str(location)
        .expect("redirect location must be a valid HTTP header value");
    (
        status,
        [
            (header::LOCATION, location),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn known_alias_redirects_to_target_url() {
        let url_store = UrlStore::new_with_defaults();

        let cases = [
            ("google", "https://google.com"),
            ("YT", "https://youtube.com"),
            ("docs", "https://docs.google.com"),
            ("maps", "https://google.com/maps"),
        ];

        for (alias, expected_location) in cases {
            let response = redirect_alias(State(url_store.clone()), Path(alias.to_owned())).await;

            assert_eq!(response.status(), StatusCode::FOUND);
            assert_eq!(
                response.headers().get(header::LOCATION).unwrap(),
                expected_location
            );
            assert_eq!(
                response.headers().get(header::CACHE_CONTROL).unwrap(),
                "no-store"
            );
        }
    }

    #[tokio::test]
    async fn unknown_alias_redirects_to_index_form() {
        let url_store = UrlStore::new_with_defaults();

        let response = redirect_alias(State(url_store), Path(String::from("unknown"))).await;

        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(response.headers().get(header::LOCATION).unwrap(), "/");
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
    }

    #[tokio::test]
    async fn create_short_url_redirects_to_target_url() {
        let url_store = UrlStore::new();
        let form = CreateShortUrlForm {
            alias: String::from("gh"),
            url: String::from("https://github.com"),
        };

        let response = create_short_url(State(url_store), Form(form)).await;

        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            response.headers().get(header::LOCATION).unwrap(),
            "https://github.com"
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
    }

    #[tokio::test]
    async fn create_short_url_saves_url_in_store() {
        let url_store = UrlStore::new();
        let form = CreateShortUrlForm {
            alias: String::from("gh"),
            url: String::from("https://github.com"),
        };

        create_short_url(State(url_store.clone()), Form(form)).await;

        assert_eq!(url_store.resolve("gh").as_deref(), Some("github.com"));

        let redirect_response = redirect_alias(State(url_store), Path(String::from("gh"))).await;
        assert_eq!(redirect_response.status(), StatusCode::FOUND);
        assert_eq!(
            redirect_response.headers().get(header::LOCATION).unwrap(),
            "https://github.com"
        );
    }

    #[tokio::test]
    async fn create_short_url_saves_and_resolves_www_links() {
        let url_store = UrlStore::new();
        let cases = [
            (
                "gh_www",
                "https://www.github.com",
                "www.github.com",
                "https://www.github.com",
            ),
            (
                "example_www",
                "www.example.com/docs",
                "www.example.com/docs",
                "https://www.example.com/docs",
            ),
        ];

        for (alias, submitted_url, expected_stored, expected_location) in cases {
            let form = CreateShortUrlForm {
                alias: String::from(alias),
                url: String::from(submitted_url),
            };

            let create_response = create_short_url(State(url_store.clone()), Form(form)).await;
            assert_eq!(create_response.status(), StatusCode::SEE_OTHER);
            assert_eq!(
                create_response.headers().get(header::LOCATION).unwrap(),
                expected_location
            );
            assert_eq!(
                create_response
                    .headers()
                    .get(header::CACHE_CONTROL)
                    .unwrap(),
                "no-store"
            );

            assert_eq!(
                url_store.resolve(alias).as_deref(),
                Some(expected_stored),
                "unexpected stored target for {submitted_url:?}"
            );

            let redirect_response =
                redirect_alias(State(url_store.clone()), Path(String::from(alias))).await;
            assert_eq!(redirect_response.status(), StatusCode::FOUND);
            assert_eq!(
                redirect_response.headers().get(header::LOCATION).unwrap(),
                expected_location
            );
        }
    }

    #[test]
    fn strip_http_prefix_removes_http_and_https_schemes() {
        assert_eq!(strip_http_prefix("https://github.com"), "github.com");
        assert_eq!(
            strip_http_prefix("https://www.github.com"),
            "www.github.com"
        );
        assert_eq!(
            strip_http_prefix("www.example.com/docs"),
            "www.example.com/docs"
        );
        assert_eq!(
            strip_http_prefix("http://example.com/path?q=1"),
            "example.com/path?q=1"
        );
        assert_eq!(
            strip_http_prefix("HTTPS://Docs.Google.com"),
            "Docs.Google.com"
        );
        assert_eq!(
            strip_http_prefix("  http://localhost:8080  "),
            "localhost:8080"
        );
        assert_eq!(strip_http_prefix("google.com/maps"), "google.com/maps");
        assert_eq!(
            strip_http_prefix("ftp://files.example.com"),
            "ftp://files.example.com"
        );
        assert_eq!(
            strip_http_prefix("example.com/?next=https://other.com"),
            "example.com/?next=https://other.com"
        );
    }
}
