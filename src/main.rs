mod ui;

use std::net::SocketAddr;

use axum::Router;
use axum::response::Html;
use axum::routing;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", routing::get(root));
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
