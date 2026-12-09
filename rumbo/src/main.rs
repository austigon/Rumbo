//! Rumbo: a phone-friendly map of BLM land in Oregon where dispersed camping
//! is (generally) allowed. Click a spot to see who manages it and the rules.
//!
//! Server-side rendered with Axum. The map images and land records come
//! straight from BLM's and Esri's public ArcGIS servers.

mod bbox;
mod blm;
mod handlers;

use axum::{Router, routing::get};

use handlers::{base_handler, count_handler, map_handler, map_page, root};

/// Where the server listens.
const ADDR: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() {
    // One shared HTTP client, so connections to BLM/Esri get reused.
    let client = reqwest::Client::new();

    let app = Router::new()
        .route("/", get(root))
        .route("/count", get(count_handler))
        .route("/map.png", get(map_handler))
        .route("/base.png", get(base_handler))
        .route("/map", get(map_page))
        .with_state(client);

    let listener = tokio::net::TcpListener::bind(ADDR).await.unwrap();
    println!("listening on http://{ADDR}/map");

    axum::serve(listener, app).await.unwrap()
}
