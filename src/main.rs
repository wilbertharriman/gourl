mod ui;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing;
use axum::{Form, Router};
use serde::Deserialize;
use tokio::net::TcpListener;

type ShortUrlMap = Arc<HashMap<String, String>>;

#[derive(Debug, Deserialize)]
struct CreateShortUrlForm {
    alias: String,
    url: String,
}

#[tokio::main]
async fn main() {
    let short_urls: ShortUrlMap = Arc::new(default_short_urls());
    let app = Router::new()
        .route("/", routing::get(root))
        .route("/_/create", routing::post(create_short_url))
        .route("/{alias}", routing::get(redirect_alias))
        .with_state(short_urls);
    let addr = SocketAddr::from(([127, 0, 0, 1], 18080));
    println!("Listening on http://{addr}");

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener on localhost");
    axum::serve(listener, app)
        .await
        .expect("HTTP server terminated unexpectedly");
}

fn default_short_urls() -> HashMap<String, String> {
    HashMap::from([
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
    ])
}

async fn root() -> Html<&'static str> {
    ui::index_page()
}

async fn create_short_url(Form(form): Form<CreateShortUrlForm>) -> Response {
    println!(
        "Received form submission: alias={:?}, url={:?}",
        form.alias, form.url
    );
    redirect(StatusCode::SEE_OTHER, "/")
}

async fn redirect_alias(
    State(short_urls): State<ShortUrlMap>,
    Path(raw_alias): Path<String>,
) -> Response {
    let alias = raw_alias.trim().to_ascii_lowercase();
    match short_urls.get(&alias) {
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
        let short_urls: ShortUrlMap = Arc::new(default_short_urls());

        let cases = [
            ("google", "https://google.com"),
            ("YT", "https://youtube.com"),
            ("docs", "https://docs.google.com"),
            ("maps", "https://google.com/maps"),
        ];

        for (alias, expected_location) in cases {
            let response =
                redirect_alias(State(Arc::clone(&short_urls)), Path(alias.to_owned())).await;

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
        let short_urls: ShortUrlMap = Arc::new(default_short_urls());

        let response = redirect_alias(State(short_urls), Path(String::from("unknown"))).await;

        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(response.headers().get(header::LOCATION).unwrap(), "/");
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
    }

    #[tokio::test]
    async fn create_short_url_redirects_back_to_index() {
        let form = CreateShortUrlForm {
            alias: String::from("gh"),
            url: String::from("https://github.com"),
        };

        let response = create_short_url(Form(form)).await;

        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(response.headers().get(header::LOCATION).unwrap(), "/");
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
    }
}
