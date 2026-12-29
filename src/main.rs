mod storage;
mod ui;

use std::net::SocketAddr;

use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing;
use axum::{Form, Router};
use serde::Deserialize;
use tokio::net::TcpListener;

use crate::storage::{InMemoryUrlStore, UrlStore};

#[derive(Debug, Deserialize)]
struct CreateShortUrlForm {
    alias: String,
    url: String,
}

#[tokio::main]
async fn main() {
    let url_store = InMemoryUrlStore::new();
    let app = build_router(url_store);
    let addr = SocketAddr::from(([127, 0, 0, 1], 18080));
    println!("Listening on http://{addr}");

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener on localhost");
    axum::serve(listener, app)
        .await
        .expect("HTTP server terminated unexpectedly");
}

fn build_router<S>(url_store: S) -> Router
where
    S: UrlStore + Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/", routing::get(root))
        .route("/_/create", routing::post(create_short_url::<S>))
        .route("/{alias}", routing::get(redirect_alias::<S>))
        .with_state(url_store)
}

async fn root() -> Html<&'static str> {
    ui::index_page()
}

async fn create_short_url<S: UrlStore>(
    State(url_store): State<S>,
    Form(form): Form<CreateShortUrlForm>,
) -> Response {
    let url = match url_store.save(&form.alias, &form.url) {
        Ok(url) => url,
        Err(err) => {
            eprintln!("Failed to save alias {:?}: {err}", form.alias);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    println!(
        "Received form submission: alias={:?}, url={:?}",
        form.alias, url
    );
    redirect(StatusCode::SEE_OTHER, &url)
}

async fn redirect_alias<S: UrlStore>(
    State(url_store): State<S>,
    Path(alias): Path<String>,
) -> Response {
    let target = match url_store.resolve(&alias) {
        Ok(target) => target,
        Err(err) => {
            eprintln!("Failed to resolve alias {alias:?}: {err}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    match target {
        Some(target) => redirect(StatusCode::FOUND, &target),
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
    use std::error::Error;
    use std::fmt;

    use super::*;

    #[derive(Clone, Copy, Debug)]
    struct MockStoreError;

    impl fmt::Display for MockStoreError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("simulated store failure")
        }
    }

    impl Error for MockStoreError {}

    #[derive(Clone, Debug)]
    struct FailingUrlStore;

    impl UrlStore for FailingUrlStore {
        type Error = MockStoreError;

        fn resolve(&self, _alias: &str) -> Result<Option<String>, Self::Error> {
            Err(MockStoreError)
        }

        fn save(&self, _alias: &str, _target: &str) -> Result<String, Self::Error> {
            Err(MockStoreError)
        }
    }

    #[tokio::test]
    async fn known_alias_redirects_to_target_url() {
        let url_store = InMemoryUrlStore::new();

        let cases = [
            ("google", "https://google.com"),
            ("YT", "https://youtube.com"),
            ("docs", "https://docs.google.com"),
            ("maps", "https://google.com/maps"),
        ];

        for (alias, target_url) in cases {
            assert_eq!(url_store.save(alias, target_url).as_deref(), Ok(target_url));
        }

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
        let url_store = InMemoryUrlStore::new();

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
        let url_store = InMemoryUrlStore::new();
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
        let url_store = InMemoryUrlStore::new();
        let form = CreateShortUrlForm {
            alias: String::from("gh"),
            url: String::from("https://github.com"),
        };

        create_short_url(State(url_store.clone()), Form(form)).await;

        assert_eq!(
            url_store.resolve("gh").unwrap().as_deref(),
            Some("https://github.com")
        );

        let redirect_response = redirect_alias(State(url_store), Path(String::from("gh"))).await;
        assert_eq!(redirect_response.status(), StatusCode::FOUND);
        assert_eq!(
            redirect_response.headers().get(header::LOCATION).unwrap(),
            "https://github.com"
        );
    }

    #[tokio::test]
    async fn create_short_url_preserves_http_and_https_and_defaults_to_http() {
        let url_store = InMemoryUrlStore::new();
        let cases = [
            ("gh_www", "https://www.github.com", "https://www.github.com"),
            (
                "local_dev",
                "http://localhost:8080/dashboard",
                "http://localhost:8080/dashboard",
            ),
            (
                "example_www",
                "www.example.com/docs",
                "http://www.example.com/docs",
            ),
            (
                "js_scheme",
                "javascript:alert(1)",
                "http://javascript:alert(1)",
            ),
        ];

        for (alias, submitted_url, expected_url) in cases {
            let form = CreateShortUrlForm {
                alias: String::from(alias),
                url: String::from(submitted_url),
            };

            let create_response = create_short_url(State(url_store.clone()), Form(form)).await;
            assert_eq!(create_response.status(), StatusCode::SEE_OTHER);
            assert_eq!(
                create_response.headers().get(header::LOCATION).unwrap(),
                expected_url
            );
            assert_eq!(
                create_response
                    .headers()
                    .get(header::CACHE_CONTROL)
                    .unwrap(),
                "no-store"
            );

            assert_eq!(
                url_store.resolve(alias).unwrap().as_deref(),
                Some(expected_url),
                "unexpected stored target for {submitted_url:?}"
            );

            let redirect_response =
                redirect_alias(State(url_store.clone()), Path(String::from(alias))).await;
            assert_eq!(redirect_response.status(), StatusCode::FOUND);
            assert_eq!(
                redirect_response.headers().get(header::LOCATION).unwrap(),
                expected_url
            );
        }
    }

    #[tokio::test]
    async fn redirect_alias_returns_internal_server_error_on_store_failure() {
        let response = redirect_alias(State(FailingUrlStore), Path(String::from("gh"))).await;

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn create_short_url_returns_internal_server_error_on_store_failure() {
        let form = CreateShortUrlForm {
            alias: String::from("gh"),
            url: String::from("https://github.com"),
        };

        let response = create_short_url(State(FailingUrlStore), Form(form)).await;

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
