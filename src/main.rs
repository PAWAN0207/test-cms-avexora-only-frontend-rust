use axum::{Router, http::StatusCode, response::Html, routing::get};
use std::net::SocketAddr;

const HOME: &str = include_str!("../static/index.html");
const JOURNAL: &str = include_str!("../static/journal.html");
const STYLES: &str = include_str!("../static/style.css");

async fn home() -> Html<&'static str> {
    Html(HOME)
}
async fn journal() -> Html<&'static str> {
    Html(JOURNAL)
}
async fn styles() -> ([(&'static str, &'static str); 1], &'static str) {
    ([("content-type", "text/css; charset=utf-8")], STYLES)
}
async fn not_found() -> (StatusCode, Html<&'static str>) {
    (
        StatusCode::NOT_FOUND,
        Html(
            "<main style='font:18px sans-serif;padding:4rem'><h1>Page not found</h1><a href='/'>Back home</a></main>",
        ),
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/journal", get(journal))
        .route("/style.css", get(styles))
        .fallback(not_found);
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("could not bind server");
    println!("Safar is running at http://localhost:{port}");
    axum::serve(listener, app).await.expect("server failed");
}
